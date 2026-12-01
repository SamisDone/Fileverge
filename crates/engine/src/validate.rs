//! Checks a pair of selected locations before any scanning starts (PRD FR-01).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::model::{ComparisonType, IoProblem, Side};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum SelectionError {
    Empty {
        side: Side,
    },
    NotAbsolute {
        side: Side,
    },
    NotFound {
        side: Side,
    },
    Unreadable {
        side: Side,
        problem: IoProblem,
        message: String,
    },
    /// Neither a regular file nor a folder.
    Unsupported {
        side: Side,
    },
    /// One side is a file and the other a folder.
    KindMismatch,
    SamePath,
}

/// What a single selected location turned out to be.
pub fn inspect_location(side: Side, path: &Path) -> Result<ComparisonType, SelectionError> {
    if path.as_os_str().is_empty() {
        return Err(SelectionError::Empty { side });
    }
    if !path.is_absolute() {
        return Err(SelectionError::NotAbsolute { side });
    }
    let unreadable = |error: std::io::Error| match IoProblem::classify(&error) {
        IoProblem::NotFound => SelectionError::NotFound { side },
        problem => SelectionError::Unreadable { side, problem, message: error.to_string() },
    };
    // The user picked this path, so a symbolic link here is followed.
    let metadata = fs::metadata(path).map_err(unreadable)?;
    if metadata.is_dir() {
        fs::read_dir(path).map_err(unreadable)?;
        Ok(ComparisonType::Folder)
    } else if metadata.is_file() {
        fs::File::open(path).map_err(unreadable)?;
        Ok(ComparisonType::File)
    } else {
        Err(SelectionError::Unsupported { side })
    }
}

pub fn validate_selection(left: &Path, right: &Path) -> Result<ComparisonType, SelectionError> {
    let left_type = inspect_location(Side::Left, left)?;
    let right_type = inspect_location(Side::Right, right)?;
    if left_type != right_type {
        return Err(SelectionError::KindMismatch);
    }
    if let (Ok(l), Ok(r)) = (fs::canonicalize(left), fs::canonicalize(right))
        && l == r
    {
        return Err(SelectionError::SamePath);
    }
    Ok(left_type)
}
