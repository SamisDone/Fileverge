import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type Ref } from "react";
import type { Inspection } from "../bindings/Inspection";
import type { Side } from "../bindings/Side";
import type { Span } from "../bindings/Span";
import type { TextSide } from "../bindings/TextSide";
import type { DiffLayout, DiffRow } from "../lib/diffLayout";
import { ENCODING, LINE_ENDINGS } from "../lib/describe";
import { formatCount } from "../lib/format";

export type TextInspection = Extract<Inspection, { kind: "text" }>;

const ROW_HEIGHT = 20;
const OVERSCAN = 20;
const TAB_WIDTH = 4;

interface Props {
  inspection: TextInspection;
  layout: DiffLayout;
  /** The difference to bring into view, or null when there are none. */
  current: number | null;
  leftPath: string | null;
  rightPath: string | null;
}

/** Side-by-side text comparison (PRD FR-07). Both panes scroll together; only visible rows render. */
export function TextDiff({ inspection, layout, current, leftPath, rightPath }: Props) {
  const leftPane = useRef<HTMLDivElement>(null);
  const rightPane = useRef<HTMLDivElement>(null);
  /** Panes whose next scroll event is one `sync` caused, and must not be mirrored back. */
  const echoes = useRef(new Set<HTMLDivElement>());
  const [scrollTop, setScrollTop] = useState(0);
  const [height, setHeight] = useState(0);
  const { left, right } = inspection;

  const columns = useMemo(() => Math.max(widest(left.lines), widest(right.lines)), [left, right]);
  const digits = String(Math.max(left.lines.length, right.lines.length, 1)).length;
  // Marker, line number and padding.
  const gutter = `${digits + 4}ch`;

  useLayoutEffect(() => {
    const pane = rightPane.current;
    if (pane === null) return;
    const observer = new ResizeObserver(() => {
      setHeight(pane.clientHeight);
    });
    observer.observe(pane);
    return () => {
      observer.disconnect();
    };
  }, []);

  useEffect(() => {
    rightPane.current?.focus({ preventScroll: true });
  }, []);

  // Bring the current difference into view, a third of the way down, unless it is already visible.
  useLayoutEffect(() => {
    const pane = rightPane.current;
    const difference = current === null ? undefined : layout.differences[current];
    if (pane === null || difference === undefined) return;
    const top = difference.start * ROW_HEIGHT;
    const bottom = difference.end * ROW_HEIGHT;
    if (top >= pane.scrollTop && bottom <= pane.scrollTop + pane.clientHeight) return;
    pane.scrollTop = Math.max(0, top - pane.clientHeight / 3);
    // Render the destination now rather than when the scroll event arrives a frame later.
    setScrollTop(pane.scrollTop);
  }, [current, layout]);

  // Mirrors the scrolled pane onto the other. The panes are sized alike, but text wider than its
  // estimate (wide characters) can make one scroll further sideways; the follower then stops at its
  // edge, and that clamped position must not be mirrored back onto the leader.
  const sync = (from: Side) => {
    const [source, target] =
      from === "left" ? [leftPane.current, rightPane.current] : [rightPane.current, leftPane.current];
    if (source === null || target === null) return;
    setScrollTop(source.scrollTop);
    if (echoes.current.delete(source)) return;
    const before = [target.scrollTop, target.scrollLeft];
    target.scrollTop = source.scrollTop;
    target.scrollLeft = source.scrollLeft;
    if (target.scrollTop !== before[0] || target.scrollLeft !== before[1]) echoes.current.add(target);
  };

  const first = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN);
  const last = Math.min(layout.rows.length, Math.ceil((scrollTop + height) / ROW_HEIGHT) + OVERSCAN);
  const shared = { layout, first, last, current, gutter, columns };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <Notice inspection={inspection} layout={layout} />
      <div className="grid shrink-0 grid-cols-2 border-b border-line bg-panel">
        <SideHeader side="left" path={leftPath} text={left} />
        <SideHeader side="right" path={rightPath} text={right} />
      </div>
      <div className="flex min-h-0 flex-1">
        <Pane
          side="left"
          text={left}
          {...shared}
          paneRef={leftPane}
          onScroll={() => {
            sync("left");
          }}
        />
        <div className="w-px shrink-0 bg-line" />
        <Pane
          side="right"
          text={right}
          {...shared}
          paneRef={rightPane}
          onScroll={() => {
            sync("right");
          }}
        />
      </div>
    </div>
  );
}

/** Widest line in character cells, counting a tab as a full tab stop. */
function widest(lines: string[]): number {
  let widest = 0;
  for (const line of lines) {
    let width = line.length;
    for (let at = line.indexOf("\t"); at !== -1; at = line.indexOf("\t", at + 1)) width += TAB_WIDTH - 1;
    if (width > widest) widest = width;
  }
  return widest;
}

function joinList(parts: string[]): string {
  if (parts.length <= 1) return parts.join("");
  return `${parts.slice(0, -1).join(", ")} and ${parts[parts.length - 1] ?? ""}`;
}

/** Byte-level differences the lines cannot show, and whether the alignment was simplified. */
function Notice({ inspection, layout }: { inspection: TextInspection; layout: DiffLayout }) {
  const { left, right, otherDifferences, simplified } = inspection;
  const parts = otherDifferences.map((difference) => {
    switch (difference) {
      case "encoding":
        return `encoding (left ${ENCODING[left.encoding]}, right ${ENCODING[right.encoding]})`;
      case "lineEndings":
        return `line breaks (left ${LINE_ENDINGS[left.lineEndings]}, right ${LINE_ENDINGS[right.lineEndings]})`;
      case "finalNewline":
        return `the final line break (only the ${left.finalNewline ? "left" : "right"} file ends with one)`;
    }
  });
  const messages: string[] = [];
  if (layout.differences.length === 0) {
    messages.push(
      parts.length > 0
        ? `Every line matches. The files differ only in ${joinList(parts)}.`
        : "Every line matches.",
    );
  } else if (parts.length > 0) {
    messages.push(`The files also differ in ${joinList(parts)}.`);
  }
  if (simplified) {
    messages.push(
      "These files are large or very different, so lines were aligned more coarsely than usual: some unchanged lines may be shown as changed.",
    );
  }
  if (messages.length === 0) return null;
  return (
    <div className="shrink-0 border-b border-line bg-panel px-3 py-1.5">
      {messages.map((message) => (
        <p key={message}>{message}</p>
      ))}
    </div>
  );
}

function SideHeader({ side, path, text }: { side: Side; path: string | null; text: TextSide }) {
  const details =
    text.lines.length === 0
      ? `${ENCODING[text.encoding]} · empty`
      : [
          ENCODING[text.encoding],
          LINE_ENDINGS[text.lineEndings],
          `${formatCount(text.lines.length)} ${text.lines.length === 1 ? "line" : "lines"}`,
        ].join(" · ");
  return (
    <div className={`min-w-0 px-3 py-1.5 ${side === "right" ? "border-l border-line" : ""}`}>
      <p className="flex min-w-0 items-baseline gap-2">
        <span className="font-semibold">{side === "left" ? "Left" : "Right"}</span>
        <span className="truncate text-muted">{details}</span>
      </p>
      {/* Truncated at the start, so the file name stays visible. */}
      <p
        className="selectable truncate text-left font-mono text-[12px] text-muted [direction:rtl]"
        title={path ?? undefined}
      >
        <bdi>{path}</bdi>
      </p>
    </div>
  );
}

interface PaneProps {
  side: Side;
  text: TextSide;
  layout: DiffLayout;
  first: number;
  last: number;
  current: number | null;
  gutter: string;
  columns: number;
  paneRef: Ref<HTMLDivElement>;
  onScroll: () => void;
}

function Pane({ side, text, layout, first, last, current, gutter, columns, paneRef, onScroll }: PaneProps) {
  const lines: ReactNode[] = [];
  for (let position = first; position < last; position += 1) {
    const row = layout.rows[position];
    if (row === undefined) break;
    lines.push(
      <Line
        key={position}
        position={position}
        row={row}
        side={side}
        text={text}
        gutter={gutter}
        isCurrent={row.difference !== null && row.difference === current}
      />,
    );
  }
  return (
    <div
      ref={paneRef}
      tabIndex={0}
      aria-label={side === "left" ? "Left file" : "Right file"}
      onScroll={onScroll}
      className="relative min-h-0 min-w-0 flex-1 overflow-auto bg-panel font-mono text-[12px] focus-visible:outline-offset-[-2px]"
      style={{ tabSize: TAB_WIDTH }}
    >
      <div
        className="relative"
        style={{
          height: layout.rows.length * ROW_HEIGHT,
          // Gutter, text, and the text's own padding (pl-2 + pr-6).
          width: `calc(${gutter} + ${columns}ch + 2rem)`,
          minWidth: "100%",
        }}
      >
        {lines}
      </div>
    </div>
  );
}

const MARKER = {
  changed: { symbol: "~", title: "Changed line", className: "text-different" },
  left: { symbol: "−", title: "Only in the left file", className: "text-one-side" },
  right: { symbol: "+", title: "Only in the right file", className: "text-one-side" },
};

function Line({
  position,
  row,
  side,
  text,
  gutter,
  isCurrent,
}: {
  position: number;
  row: DiffRow;
  side: Side;
  text: TextSide;
  gutter: string;
  isCurrent: boolean;
}) {
  const line = side === "left" ? row.left : row.right;
  const tint =
    line === null
      ? "bg-diff-filler"
      : row.kind === "equal"
        ? "bg-panel"
        : row.kind === "changed"
          ? "bg-diff-changed"
          : "bg-diff-one-side";
  const marker =
    line === null || row.kind === "equal"
      ? null
      : row.left !== null && row.right !== null
        ? MARKER.changed
        : MARKER[side];
  const spans = side === "left" ? row.pair?.left : row.pair?.right;
  return (
    <div
      className={`absolute top-0 left-0 flex w-full leading-5 ${tint}`}
      style={{ height: ROW_HEIGHT, transform: `translateY(${position * ROW_HEIGHT}px)` }}
    >
      <span
        className={`sticky left-0 z-[1] flex shrink-0 justify-between pr-2 pl-1.5 text-muted tabular-nums ${tint} ${
          isCurrent ? "shadow-[inset_3px_0_0_var(--color-accent)]" : ""
        }`}
        style={{ width: gutter }}
      >
        <span aria-hidden="true" title={marker?.title} className={marker?.className}>
          {marker?.symbol}
        </span>
        <span>{line === null ? "" : line + 1}</span>
      </span>
      {line !== null && (
        <span className="selectable pr-6 pl-2 whitespace-pre">
          <Highlighted text={text.lines[line] ?? ""} spans={spans} />
        </span>
      )}
    </div>
  );
}

/** A line with its changed segments marked. Spans are UTF-16 offsets, as JavaScript indexes strings. */
function Highlighted({ text, spans }: { text: string; spans: Span[] | undefined }) {
  if (spans === undefined || spans.length === 0) return text;
  const pieces: ReactNode[] = [];
  let at = 0;
  for (const { start, end } of spans) {
    if (start > at) pieces.push(text.slice(at, start));
    pieces.push(
      <mark key={start} className="rounded-[2px] bg-diff-changed-strong text-text">
        {text.slice(start, end)}
      </mark>,
    );
    at = end;
  }
  if (at < text.length) pieces.push(text.slice(at));
  return pieces;
}
