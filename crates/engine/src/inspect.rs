//! On-demand inspection of one differing file pair (PRD FR-07, FR-08).
//!
//! The comparison decides *whether* two files differ; inspection explains *how*. Text files get
//! a line diff with changed segments marked inside paired lines. Anything else gets a byte-level
//! summary that locates the first difference.
//!
//! Inspection reads the files again, possibly long after the comparison ran. A file whose size or
//! modification time no longer matches what the comparison recorded is refused rather than shown,
//! so stored results are never presented as the current state of the disk (PRD §18.4).

use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use similar::{Algorithm, DiffOp, capture_diff_slices_deadline};
use ts_rs::TS;

use crate::cancel::CancelToken;
use crate::compare::unix_millis;
use crate::hash::HASH_BUFFER_BYTES;
use crate::model::{ComparisonReport, ComparisonStatus, EntryInfo, EntryKind, IoProblem, ResultRecord, Side};

/// Files larger than this are not decoded as text; they get a byte-level summary instead.
pub const MAX_TEXT_BYTES: u64 = 4 * 1024 * 1024;

/// Time allowed for aligning lines. Past it, the alignment found so far is completed more coarsely.
const LINE_DIFF_TIME: Duration = Duration::from_secs(2);
/// Time allowed for marking changed segments across all paired lines of one inspection.
const SEGMENT_DIFF_TIME: Duration = Duration::from_secs(1);
/// Paired lines longer than this (in characters) are not compared segment by segment.
const MAX_SEGMENT_LINE_CHARS: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextEncoding {
    Utf8,
    /// UTF-8 starting with a byte order mark.
    Utf8Bom,
    Utf16Le,
    Utf16Be,
}

/// The line terminators a text file uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum LineEndings {
    /// The file has no line breaks at all (empty, or a single unterminated line).
    None,
    Lf,
    CrLf,
    Cr,
    Mixed,
}

/// One side of a text comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TextSide {
    pub encoding: TextEncoding,
    pub line_endings: LineEndings,
    /// The last line ends with a line break.
    pub final_newline: bool,
    /// Lines without their terminators. An empty file has no lines.
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BlockKind {
    Equal,
    /// Lines only on the left.
    Removed,
    /// Lines only on the right.
    Added,
    /// Lines replaced: the i-th left line is shown beside the i-th right line, and the longer
    /// side continues alone.
    Changed,
}

/// A range in a line, in UTF-16 code units (the unit JavaScript strings are indexed by).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

/// Changed segments in one pair of lines of a [`BlockKind::Changed`] block. Both lists are empty
/// when the lines were not compared segment by segment (too long, too different, or out of time);
/// the whole lines are then the change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LinePair {
    pub left: Vec<Span>,
    pub right: Vec<Span>,
}

/// A run of lines with the same fate. Line numbers are zero-based indices into [`TextSide::lines`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DiffBlock {
    pub kind: BlockKind,
    pub left_start: u32,
    pub left_len: u32,
    pub right_start: u32,
    pub right_len: u32,
    /// For `Changed` blocks, one entry per paired line (the shorter side's length). Otherwise empty.
    pub pairs: Vec<LinePair>,
}

/// Byte-level differences that a line diff cannot show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TextDifference {
    /// Different encodings, including UTF-8 with and without a byte order mark.
    Encoding,
    /// Lines shown as equal end with different line breaks.
    LineEndings,
    /// One file ends with a line break and the other does not.
    FinalNewline,
}

/// What one side of a non-text inspection contains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ContentKind {
    Text {
        encoding: TextEncoding,
    },
    /// Contains zero bytes, which text never does.
    Binary,
    /// Neither valid UTF-8 nor UTF-16 with a byte order mark.
    UnknownEncoding,
    /// Larger than the text limit, so not examined as text.
    TooLarge {
        #[ts(type = "number")]
        limit: u64,
    },
}

/// Where two files' bytes part ways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum ByteDifference {
    /// The first byte that differs, counted from zero.
    At {
        #[ts(type = "number")]
        offset: u64,
    },
    /// The shorter file matches the start of the longer one, which carries on past it.
    Prefix {
        longer: Side,
        #[ts(type = "number")]
        common: u64,
    },
    /// The bytes are the same.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum Inspection {
    Text {
        left: TextSide,
        right: TextSide,
        blocks: Vec<DiffBlock>,
        other_differences: Vec<TextDifference>,
        /// The files were too large or too different to align in the time allowed, so some
        /// equal lines may be shown as changed. Every difference shown is still real.
        simplified: bool,
    },
    Binary {
        left: ContentKind,
        right: ContentKind,
        difference: ByteDifference,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum InspectError {
    /// Only two files with differing content can be inspected.
    NotInspectable,
    /// The file's size or modification time no longer matches the comparison.
    Changed {
        side: Side,
    },
    Io {
        side: Side,
        problem: IoProblem,
        message: String,
    },
    Cancelled,
}

/// True for the records [`inspect`] accepts: two regular files whose contents differ.
pub fn is_inspectable(record: &ResultRecord) -> bool {
    let is_file = |entry: &Option<EntryInfo>| entry.as_ref().is_some_and(|e| e.kind == EntryKind::File);
    record.status == ComparisonStatus::Different && is_file(&record.left) && is_file(&record.right)
}

/// Explains how the files of record `index` differ, reading them again from disk.
pub fn inspect(report: &ComparisonReport, index: usize, cancel: &CancelToken) -> Result<Inspection, InspectError> {
    let record = report.records.get(index).filter(|r| is_inspectable(r)).ok_or(InspectError::NotInspectable)?;
    let source = |side: Side, entry: &Option<EntryInfo>| {
        let path = report.entry_path(index, side).ok_or(InspectError::NotInspectable)?;
        let entry = entry.as_ref().ok_or(InspectError::NotInspectable)?;
        Ok::<_, InspectError>(Source { side, path, size: entry.size.unwrap_or(0), modified_ms: entry.modified_ms })
    };
    inspect_files(&source(Side::Left, &record.left)?, &source(Side::Right, &record.right)?, cancel)
}

/// A file to inspect and what the comparison recorded about it.
struct Source {
    side: Side,
    path: PathBuf,
    size: u64,
    modified_ms: Option<i64>,
}

impl Source {
    fn io_error(&self, error: &io::Error) -> InspectError {
        InspectError::Io { side: self.side, problem: IoProblem::classify(error), message: error.to_string() }
    }

    fn open(&self) -> Result<File, InspectError> {
        let file = File::open(&self.path).map_err(|e| self.io_error(&e))?;
        self.ensure_unchanged(&file)?;
        Ok(file)
    }

    fn ensure_unchanged(&self, file: &File) -> Result<(), InspectError> {
        let metadata = file.metadata().map_err(|e| self.io_error(&e))?;
        let modified_ms = metadata.modified().ok().and_then(unix_millis);
        if metadata.len() != self.size || modified_ms != self.modified_ms {
            return Err(InspectError::Changed { side: self.side });
        }
        Ok(())
    }

    /// The whole file, if it is small enough to be examined as text.
    fn read_small(&self, cancel: &CancelToken) -> Result<Option<Vec<u8>>, InspectError> {
        if self.size > MAX_TEXT_BYTES {
            return Ok(None);
        }
        let mut file = self.open()?;
        let mut bytes = Vec::with_capacity(usize::try_from(self.size).unwrap_or(0));
        let mut chunk = vec![0; HASH_BUFFER_BYTES];
        loop {
            if cancel.is_cancelled() {
                return Err(InspectError::Cancelled);
            }
            match fill(&mut file, &mut chunk).map_err(|e| self.io_error(&e))? {
                0 => break,
                read => bytes.extend_from_slice(&chunk[..read]),
            }
            if bytes.len() as u64 > self.size {
                return Err(InspectError::Changed { side: self.side });
            }
        }
        if bytes.len() as u64 != self.size {
            return Err(InspectError::Changed { side: self.side });
        }
        self.ensure_unchanged(&file)?;
        Ok(Some(bytes))
    }
}

fn inspect_files(left: &Source, right: &Source, cancel: &CancelToken) -> Result<Inspection, InspectError> {
    let left_bytes = left.read_small(cancel)?;
    let right_bytes = right.read_small(cancel)?;
    let left_content = left_bytes.as_deref().map(decode);
    let right_content = right_bytes.as_deref().map(decode);
    if let (Some(Decoded::Text { encoding: le, text: lt }), Some(Decoded::Text { encoding: re, text: rt })) =
        (&left_content, &right_content)
    {
        return Ok(text_inspection(text_side(*le, lt), text_side(*re, rt)));
    }

    let kind = |content: Option<Decoded>| match content {
        None => ContentKind::TooLarge { limit: MAX_TEXT_BYTES },
        Some(Decoded::Text { encoding, .. }) => ContentKind::Text { encoding },
        Some(Decoded::Binary) => ContentKind::Binary,
        Some(Decoded::UnknownEncoding) => ContentKind::UnknownEncoding,
    };
    let difference = match (&left_bytes, &right_bytes) {
        (Some(l), Some(r)) => byte_difference(l, r),
        _ => first_difference(left, right, cancel)?,
    };
    Ok(Inspection::Binary { left: kind(left_content), right: kind(right_content), difference })
}

/// Reads until `buffer` is full or the file ends. Returns the number of bytes read.
fn fill(file: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

// ---------------------------------------------------------------------------------------------
// Bytes

fn byte_difference(left: &[u8], right: &[u8]) -> ByteDifference {
    match left.iter().zip(right).position(|(l, r)| l != r) {
        Some(offset) => ByteDifference::At { offset: offset as u64 },
        None if left.len() == right.len() => ByteDifference::None,
        None => {
            let longer = if left.len() > right.len() { Side::Left } else { Side::Right };
            ByteDifference::Prefix { longer, common: left.len().min(right.len()) as u64 }
        }
    }
}

/// Streams both files side by side until their bytes part ways.
fn first_difference(left: &Source, right: &Source, cancel: &CancelToken) -> Result<ByteDifference, InspectError> {
    let (mut left_file, mut right_file) = (left.open()?, right.open()?);
    let (mut left_chunk, mut right_chunk) = (vec![0; HASH_BUFFER_BYTES], vec![0; HASH_BUFFER_BYTES]);
    let mut offset: u64 = 0;
    let difference = loop {
        if cancel.is_cancelled() {
            return Err(InspectError::Cancelled);
        }
        let l = fill(&mut left_file, &mut left_chunk).map_err(|e| left.io_error(&e))?;
        let r = fill(&mut right_file, &mut right_chunk).map_err(|e| right.io_error(&e))?;
        match byte_difference(&left_chunk[..l], &right_chunk[..r]) {
            ByteDifference::At { offset: within } => break ByteDifference::At { offset: offset + within },
            ByteDifference::Prefix { longer, common } => {
                break ByteDifference::Prefix { longer, common: offset + common };
            }
            ByteDifference::None if l < left_chunk.len() => break ByteDifference::None,
            ByteDifference::None => offset += l as u64,
        }
    };
    left.ensure_unchanged(&left_file)?;
    right.ensure_unchanged(&right_file)?;
    Ok(difference)
}

// ---------------------------------------------------------------------------------------------
// Text detection

#[derive(Debug, PartialEq, Eq)]
enum Decoded {
    Text { encoding: TextEncoding, text: String },
    Binary,
    UnknownEncoding,
}

/// Decides whether `bytes` are text, by content rather than file name. UTF-8 is accepted with or
/// without a byte order mark; UTF-16 only with one. Text never contains NUL characters.
fn decode(bytes: &[u8]) -> Decoded {
    let decoded = if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        std::str::from_utf8(rest).ok().map(|text| (TextEncoding::Utf8Bom, text.to_owned()))
    } else if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        decode_utf16(rest, u16::from_le_bytes).map(|text| (TextEncoding::Utf16Le, text))
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        decode_utf16(rest, u16::from_be_bytes).map(|text| (TextEncoding::Utf16Be, text))
    } else if bytes.contains(&0) {
        return Decoded::Binary;
    } else {
        std::str::from_utf8(bytes).ok().map(|text| (TextEncoding::Utf8, text.to_owned()))
    };
    match decoded {
        Some((_, text)) if text.contains('\0') => Decoded::Binary,
        Some((encoding, text)) => Decoded::Text { encoding, text },
        None => Decoded::UnknownEncoding,
    }
}

fn decode_utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, rest) = bytes.as_chunks::<2>();
    if !rest.is_empty() {
        return None;
    }
    let units = pairs.iter().map(|pair| unit(*pair));
    char::decode_utf16(units).collect::<Result<String, _>>().ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ending {
    None,
    Lf,
    CrLf,
    Cr,
}

/// A decoded text split into lines, keeping each line's terminator.
struct Lines {
    lines: Vec<String>,
    endings: Vec<Ending>,
}

fn split_lines(text: &str) -> Lines {
    let (mut lines, mut endings) = (Vec::new(), Vec::new());
    let mut rest = text;
    while !rest.is_empty() {
        let Some(at) = rest.find(['\n', '\r']) else {
            lines.push(rest.to_owned());
            endings.push(Ending::None);
            break;
        };
        let (ending, width) = match &rest.as_bytes()[at..] {
            [b'\r', b'\n', ..] => (Ending::CrLf, 2),
            [b'\r', ..] => (Ending::Cr, 1),
            _ => (Ending::Lf, 1),
        };
        lines.push(rest[..at].to_owned());
        endings.push(ending);
        rest = &rest[at + width..];
    }
    Lines { lines, endings }
}

/// A side ready for diffing, with the terminators kept aside for byte-level explanations.
struct PreparedSide {
    side: TextSide,
    endings: Vec<Ending>,
}

fn text_side(encoding: TextEncoding, text: &str) -> PreparedSide {
    let Lines { lines, endings } = split_lines(text);
    let mut styles = endings.iter().filter(|e| **e != Ending::None);
    let line_endings = match styles.next() {
        None => LineEndings::None,
        Some(first) if styles.all(|e| e == first) => match first {
            Ending::Lf => LineEndings::Lf,
            Ending::CrLf => LineEndings::CrLf,
            Ending::Cr => LineEndings::Cr,
            Ending::None => unreachable!("filtered out above"),
        },
        Some(_) => LineEndings::Mixed,
    };
    let final_newline = endings.last().is_some_and(|e| *e != Ending::None);
    PreparedSide { side: TextSide { encoding, line_endings, final_newline, lines }, endings }
}

// ---------------------------------------------------------------------------------------------
// Line diff

fn text_inspection(left: PreparedSide, right: PreparedSide) -> Inspection {
    let deadline = Instant::now() + LINE_DIFF_TIME;
    let ops = capture_diff_slices_deadline(Algorithm::Histogram, &left.side.lines, &right.side.lines, Some(deadline));
    let simplified = Instant::now() > deadline;
    let mut blocks = blocks_from_ops(&ops);

    let segment_deadline = Instant::now() + SEGMENT_DIFF_TIME;
    for block in blocks.iter_mut().filter(|b| b.kind == BlockKind::Changed) {
        let paired = block.left_len.min(block.right_len);
        block.pairs = (0..paired)
            .map(|i| {
                let l = &left.side.lines[(block.left_start + i) as usize];
                let r = &right.side.lines[(block.right_start + i) as usize];
                changed_segments(l, r, segment_deadline)
            })
            .collect();
    }

    let other_differences = other_differences(&left, &right, &blocks);
    Inspection::Text { left: left.side, right: right.side, blocks, other_differences, simplified }
}

fn to_u32(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Turns diff operations into blocks, merging a removal next to an addition into one change.
fn blocks_from_ops(ops: &[DiffOp]) -> Vec<DiffBlock> {
    let mut blocks: Vec<DiffBlock> = Vec::with_capacity(ops.len());
    for op in ops {
        let (kind, left_start, left_len, right_start, right_len) = match *op {
            DiffOp::Equal { old_index, new_index, len } => (BlockKind::Equal, old_index, len, new_index, len),
            DiffOp::Delete { old_index, old_len, new_index } => (BlockKind::Removed, old_index, old_len, new_index, 0),
            DiffOp::Insert { old_index, new_index, new_len } => (BlockKind::Added, old_index, 0, new_index, new_len),
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                (BlockKind::Changed, old_index, old_len, new_index, new_len)
            }
        };
        if left_len == 0 && right_len == 0 {
            continue;
        }
        let block = DiffBlock {
            kind,
            left_start: to_u32(left_start),
            left_len: to_u32(left_len),
            right_start: to_u32(right_start),
            right_len: to_u32(right_len),
            pairs: Vec::new(),
        };
        match blocks.last_mut() {
            Some(previous) if previous.kind != BlockKind::Equal && block.kind != BlockKind::Equal => {
                previous.kind = BlockKind::Changed;
                previous.left_len += block.left_len;
                previous.right_len += block.right_len;
            }
            Some(previous) if previous.kind == BlockKind::Equal && block.kind == BlockKind::Equal => {
                previous.left_len += block.left_len;
                previous.right_len += block.right_len;
            }
            _ => blocks.push(block),
        }
    }
    for block in &mut blocks {
        if block.kind == BlockKind::Changed && block.left_len == 0 {
            block.kind = BlockKind::Added;
        } else if block.kind == BlockKind::Changed && block.right_len == 0 {
            block.kind = BlockKind::Removed;
        }
    }
    blocks
}

/// Explains byte differences the line diff hides: encoding, line breaks, the final line break.
fn other_differences(left: &PreparedSide, right: &PreparedSide, blocks: &[DiffBlock]) -> Vec<TextDifference> {
    let mut found = Vec::new();
    if left.side.encoding != right.side.encoding {
        found.push(TextDifference::Encoding);
    }
    // Only terminators of lines shown as equal: changed lines are already marked. A missing
    // terminator can only be on a file's last line, which `FinalNewline` reports.
    let mut equal_pairs = blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Equal)
        .flat_map(|b| (0..b.left_len).map(move |i| ((b.left_start + i) as usize, (b.right_start + i) as usize)));
    let endings_differ = equal_pairs.any(|(l, r)| {
        let (l, r) = (left.endings[l], right.endings[r]);
        l != r && l != Ending::None && r != Ending::None
    });
    if endings_differ {
        found.push(TextDifference::LineEndings);
    }
    if !left.side.lines.is_empty()
        && !right.side.lines.is_empty()
        && left.side.final_newline != right.side.final_newline
    {
        found.push(TextDifference::FinalNewline);
    }
    found
}

// ---------------------------------------------------------------------------------------------
// Changed segments within a pair of lines

/// Splits a line into words, runs of whitespace, and single other characters.
fn tokens(line: &str) -> Vec<&str> {
    #[derive(PartialEq)]
    enum Class {
        Word,
        Space,
        Other,
    }
    let class = |c: char| {
        if c.is_alphanumeric() || c == '_' {
            Class::Word
        } else if c.is_whitespace() {
            Class::Space
        } else {
            Class::Other
        }
    };
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut previous: Option<Class> = None;
    for (at, c) in line.char_indices() {
        let current = class(c);
        let continues = previous.as_ref().is_some_and(|p| *p == current && current != Class::Other);
        if !continues && at > start {
            tokens.push(&line[start..at]);
            start = at;
        }
        previous = Some(current);
    }
    if start < line.len() {
        tokens.push(&line[start..]);
    }
    tokens
}

fn utf16_len(text: &str) -> u32 {
    to_u32(text.encode_utf16().count())
}

/// Marks the segments that differ between two paired lines, in UTF-16 code units.
fn changed_segments(left: &str, right: &str, deadline: Instant) -> LinePair {
    let too_long = left.chars().count() > MAX_SEGMENT_LINE_CHARS || right.chars().count() > MAX_SEGMENT_LINE_CHARS;
    if too_long || Instant::now() > deadline {
        return LinePair::default();
    }
    let (left_tokens, right_tokens) = (tokens(left), tokens(right));
    let ops = capture_diff_slices_deadline(Algorithm::Myers, &left_tokens, &right_tokens, Some(deadline));

    // Lines that share almost nothing are a rewrite; marking every segment would only add noise.
    let shared: u32 = ops
        .iter()
        .filter_map(|op| match *op {
            DiffOp::Equal { old_index, len, .. } => {
                Some(left_tokens[old_index..old_index + len].iter().map(|t| utf16_len(t)).sum::<u32>())
            }
            _ => None,
        })
        .sum();
    let longest = utf16_len(left).max(utf16_len(right));
    if shared * 4 < longest {
        return LinePair::default();
    }

    let offsets = |tokens: &[&str]| {
        let mut offsets = Vec::with_capacity(tokens.len() + 1);
        let mut at = 0;
        offsets.push(0);
        for token in tokens {
            at += utf16_len(token);
            offsets.push(at);
        }
        offsets
    };
    let (left_at, right_at) = (offsets(&left_tokens), offsets(&right_tokens));
    let mut pair = LinePair::default();
    for op in &ops {
        match *op {
            DiffOp::Equal { .. } => {}
            DiffOp::Delete { old_index, old_len, .. } => mark(&mut pair.left, &left_at, old_index, old_len),
            DiffOp::Insert { new_index, new_len, .. } => mark(&mut pair.right, &right_at, new_index, new_len),
            DiffOp::Replace { old_index, old_len, new_index, new_len } => {
                mark(&mut pair.left, &left_at, old_index, old_len);
                mark(&mut pair.right, &right_at, new_index, new_len);
            }
        }
    }
    pair
}

/// Adds the UTF-16 range of tokens `start..start + len` to `spans`, joining it to the previous one if adjacent.
fn mark(spans: &mut Vec<Span>, offsets: &[u32], start: usize, len: usize) {
    if len == 0 {
        return;
    }
    let span = Span { start: offsets[start], end: offsets[start + len] };
    match spans.last_mut() {
        Some(last) if last.end == span.start => last.end = span.end,
        _ => spans.push(span),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    /// Inspects two files directly, as if a comparison had recorded their current state. For tests.
    fn inspect_paths(left: &Path, right: &Path) -> Result<Inspection, InspectError> {
        let source = |side, path: &Path| {
            let metadata = std::fs::metadata(path).unwrap();
            Source {
                side,
                path: path.to_path_buf(),
                size: metadata.len(),
                modified_ms: metadata.modified().ok().and_then(unix_millis),
            }
        };
        inspect_files(&source(Side::Left, left), &source(Side::Right, right), &CancelToken::new())
    }

    fn inspect_bytes(left: &[u8], right: &[u8]) -> Inspection {
        let dir = tempfile::tempdir().unwrap();
        let (l, r) = (dir.path().join("l"), dir.path().join("r"));
        fs::write(&l, left).unwrap();
        fs::write(&r, right).unwrap();
        inspect_paths(&l, &r).unwrap()
    }

    fn text(left: &str, right: &str) -> (Vec<DiffBlock>, Vec<TextDifference>) {
        match inspect_bytes(left.as_bytes(), right.as_bytes()) {
            Inspection::Text { blocks, other_differences, simplified, .. } => {
                assert!(!simplified);
                (blocks, other_differences)
            }
            other => panic!("expected text, got {other:?}"),
        }
    }

    fn shape(blocks: &[DiffBlock]) -> Vec<(BlockKind, u32, u32)> {
        blocks.iter().map(|b| (b.kind, b.left_len, b.right_len)).collect()
    }

    fn utf16(units: &[u16], bom: [u8; 2], to_bytes: fn(u16) -> [u8; 2]) -> Vec<u8> {
        bom.into_iter().chain(units.iter().flat_map(|u| to_bytes(*u))).collect()
    }

    #[test]
    fn detects_text_by_content() {
        assert_eq!(decode(b"plain"), Decoded::Text { encoding: TextEncoding::Utf8, text: "plain".into() });
        assert_eq!(decode(b""), Decoded::Text { encoding: TextEncoding::Utf8, text: String::new() });
        assert_eq!(decode(b"\xEF\xBB\xBFbom"), Decoded::Text { encoding: TextEncoding::Utf8Bom, text: "bom".into() });
        let units: Vec<u16> = "hé😀".encode_utf16().collect();
        let le = utf16(&units, [0xFF, 0xFE], u16::to_le_bytes);
        let be = utf16(&units, [0xFE, 0xFF], u16::to_be_bytes);
        assert_eq!(decode(&le), Decoded::Text { encoding: TextEncoding::Utf16Le, text: "hé😀".into() });
        assert_eq!(decode(&be), Decoded::Text { encoding: TextEncoding::Utf16Be, text: "hé😀".into() });
        assert_eq!(decode(b"PK\x03\x04\x00\x00"), Decoded::Binary);
        assert_eq!(decode(b"caf\xE9"), Decoded::UnknownEncoding, "Latin-1 is not guessed at");
        assert_eq!(decode(&[0xFF, 0xFE, 0x41]), Decoded::UnknownEncoding, "odd-length UTF-16");
        assert_eq!(decode(&[0xFF, 0xFE, 0x00, 0xD8]), Decoded::UnknownEncoding, "unpaired surrogate");
        assert_eq!(decode(&utf16(&[0x41, 0], [0xFF, 0xFE], u16::to_le_bytes)), Decoded::Binary);
    }

    #[test]
    fn splits_lines_on_every_kind_of_break() {
        let Lines { lines, endings } = split_lines("a\r\nb\nc\rd");
        assert_eq!(lines, ["a", "b", "c", "d"]);
        assert_eq!(endings, [Ending::CrLf, Ending::Lf, Ending::Cr, Ending::None]);
        let Lines { lines, endings } = split_lines("a\n\n");
        assert_eq!(lines, ["a", ""]);
        assert_eq!(endings, [Ending::Lf, Ending::Lf]);
        assert!(split_lines("").lines.is_empty());
        assert_eq!(text_side(TextEncoding::Utf8, "a\r\nb\n").side.line_endings, LineEndings::Mixed);
        assert_eq!(text_side(TextEncoding::Utf8, "a\r\nb\r\n").side.line_endings, LineEndings::CrLf);
        let single = text_side(TextEncoding::Utf8, "no break").side;
        assert_eq!((single.line_endings, single.final_newline), (LineEndings::None, false));
    }

    #[test]
    fn aligns_added_removed_and_changed_lines() {
        let (blocks, other) = text("a\nb\nc\nd\n", "a\nB\nc\nd\ne\n");
        assert_eq!(
            shape(&blocks),
            [(BlockKind::Equal, 1, 1), (BlockKind::Changed, 1, 1), (BlockKind::Equal, 2, 2), (BlockKind::Added, 0, 1)]
        );
        assert_eq!((blocks[3].left_start, blocks[3].right_start), (4, 4));
        assert!(other.is_empty());

        let (blocks, _) = text("keep\ndrop\nkeep too\n", "keep\nkeep too\n");
        assert_eq!(shape(&blocks), [(BlockKind::Equal, 1, 1), (BlockKind::Removed, 1, 0), (BlockKind::Equal, 1, 1)]);
    }

    #[test]
    fn a_changed_block_pairs_lines_and_the_longer_side_continues() {
        let (blocks, _) = text("x\none\ny\n", "x\nuno\ndos\ntres\ny\n");
        assert_eq!(shape(&blocks), [(BlockKind::Equal, 1, 1), (BlockKind::Changed, 1, 3), (BlockKind::Equal, 1, 1)]);
        assert_eq!(blocks[1].pairs.len(), 1);
    }

    #[test]
    fn empty_files_compare_as_text() {
        let (blocks, other) = text("", "first\nsecond\n");
        assert_eq!(shape(&blocks), [(BlockKind::Added, 0, 2)]);
        assert!(other.is_empty(), "an empty file has no final line to compare");
    }

    #[test]
    fn marks_changed_segments_in_utf16_units() {
        let (blocks, _) = text("let total = count + 1;\n", "let total = amount + 1;\n");
        let pair = &blocks[0].pairs[0];
        assert_eq!(pair.left, [Span { start: 12, end: 17 }]);
        assert_eq!(pair.right, [Span { start: 12, end: 18 }]);

        // "😀" is two UTF-16 code units, so the change starts at 5 rather than at character 4.
        let pair = changed_segments("😀 a b", "😀 a c", Instant::now() + LINE_DIFF_TIME);
        assert_eq!(pair.left, [Span { start: 5, end: 6 }]);
        assert_eq!(pair.right, [Span { start: 5, end: 6 }]);
    }

    #[test]
    fn rewritten_and_very_long_lines_are_not_split_into_segments() {
        let rewrite = changed_segments("alpha beta gamma", "completely other words", Instant::now() + LINE_DIFF_TIME);
        assert_eq!(rewrite, LinePair::default());
        let long = "x".repeat(MAX_SEGMENT_LINE_CHARS + 1);
        let pair = changed_segments(&long, &format!("{long}y"), Instant::now() + LINE_DIFF_TIME);
        assert_eq!(pair, LinePair::default());
    }

    #[test]
    fn explains_differences_hidden_from_the_line_diff() {
        let (blocks, other) = text("a\nb\n", "a\r\nb\r\n");
        assert_eq!(shape(&blocks), [(BlockKind::Equal, 2, 2)]);
        assert_eq!(other, [TextDifference::LineEndings]);

        let (blocks, other) = text("a\nb", "a\nb\n");
        assert_eq!(shape(&blocks), [(BlockKind::Equal, 2, 2)]);
        assert_eq!(other, [TextDifference::FinalNewline]);

        let Inspection::Text { blocks, other_differences, left, right, .. } =
            inspect_bytes(b"same\n", b"\xEF\xBB\xBFsame\n")
        else {
            panic!("expected text");
        };
        assert_eq!(shape(&blocks), [(BlockKind::Equal, 1, 1)]);
        assert_eq!(other_differences, [TextDifference::Encoding]);
        assert_eq!((left.encoding, right.encoding), (TextEncoding::Utf8, TextEncoding::Utf8Bom));
    }

    #[test]
    fn binary_files_report_where_bytes_part_ways() {
        let Inspection::Binary { left, right, difference } = inspect_bytes(b"\x00\x01\x02\x03", b"\x00\x01\xFF\x03")
        else {
            panic!("expected binary");
        };
        assert_eq!((left, right), (ContentKind::Binary, ContentKind::Binary));
        assert_eq!(difference, ByteDifference::At { offset: 2 });

        let Inspection::Binary { left, difference, .. } = inspect_bytes(b"\x00abc", b"\x00abcdef") else {
            panic!("expected binary");
        };
        assert_eq!(left, ContentKind::Binary);
        assert_eq!(difference, ByteDifference::Prefix { longer: Side::Right, common: 4 });
    }

    #[test]
    fn text_against_binary_is_summarised_as_binary() {
        let Inspection::Binary { left, right, difference } = inspect_bytes(b"text\n", b"te\x00t\n") else {
            panic!("expected binary");
        };
        assert_eq!(left, ContentKind::Text { encoding: TextEncoding::Utf8 });
        assert_eq!(right, ContentKind::Binary);
        assert_eq!(difference, ByteDifference::At { offset: 2 });
    }

    #[test]
    fn large_files_are_streamed_rather_than_decoded() {
        let size = usize::try_from(MAX_TEXT_BYTES).unwrap() + HASH_BUFFER_BYTES + 10;
        let left = vec![b'a'; size];
        let mut right = left.clone();
        right[size - 3] = b'b';
        let Inspection::Binary { left, right, difference } = inspect_bytes(&left, &right) else {
            panic!("expected binary");
        };
        assert_eq!(left, ContentKind::TooLarge { limit: MAX_TEXT_BYTES });
        assert_eq!(right, ContentKind::TooLarge { limit: MAX_TEXT_BYTES });
        assert_eq!(difference, ByteDifference::At { offset: size as u64 - 3 });

        let short = vec![b'a'; size - 1];
        let long = vec![b'a'; size];
        let Inspection::Binary { difference, .. } = inspect_bytes(&long, &short) else {
            panic!("expected binary");
        };
        assert_eq!(difference, ByteDifference::Prefix { longer: Side::Left, common: size as u64 - 1 });
    }

    #[test]
    fn refuses_files_that_changed_since_the_comparison() {
        let dir = tempfile::tempdir().unwrap();
        let (l, r) = (dir.path().join("l"), dir.path().join("r"));
        fs::write(&l, "one\n").unwrap();
        fs::write(&r, "two\n").unwrap();
        let recorded = |side, path: &Path| Source {
            side,
            path: path.to_path_buf(),
            size: fs::metadata(path).unwrap().len(),
            modified_ms: fs::metadata(path).unwrap().modified().ok().and_then(unix_millis),
        };
        let (left, right) = (recorded(Side::Left, &l), recorded(Side::Right, &r));
        fs::write(&r, "two, edited\n").unwrap();
        let result = inspect_files(&left, &right, &CancelToken::new());
        assert_eq!(result, Err(InspectError::Changed { side: Side::Right }));
    }

    #[test]
    fn honours_cancellation() {
        let dir = tempfile::tempdir().unwrap();
        let (l, r) = (dir.path().join("l"), dir.path().join("r"));
        fs::write(&l, "one\n").unwrap();
        fs::write(&r, "two\n").unwrap();
        let cancel = CancelToken::new();
        cancel.cancel();
        let source = |side, path: &Path| Source {
            side,
            path: path.to_path_buf(),
            size: 4,
            modified_ms: fs::metadata(path).unwrap().modified().ok().and_then(unix_millis),
        };
        let result = inspect_files(&source(Side::Left, &l), &source(Side::Right, &r), &cancel);
        assert_eq!(result, Err(InspectError::Cancelled));
    }
}
