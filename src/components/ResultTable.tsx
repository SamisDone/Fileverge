import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import type { ResultRow } from "../bindings/ResultRow";
import type { SortDirection } from "../bindings/SortDirection";
import type { SortKey } from "../bindings/SortKey";
import { STATUS, describeNote, describeReason } from "../lib/describe";
import { formatBytes, formatShortTimestamp } from "../lib/format";
import type { ResultView } from "../lib/useResultView";
import { StatusIcon } from "./StatusIcon";

const ROW_HEIGHT = 26;
const HEADER_HEIGHT = 28;
const OVERSCAN = 12;
const GRID =
  "grid grid-cols-[136px_minmax(150px,1.3fr)_minmax(120px,1fr)_84px_84px_124px_124px_minmax(180px,1.6fr)] min-w-[1030px]";

const COLUMNS: { label: string; sort: SortKey | null; align?: "right" }[] = [
  { label: "Status", sort: "status" },
  { label: "Name", sort: "name" },
  { label: "Folder", sort: "path" },
  { label: "Left size", sort: "leftSize", align: "right" },
  { label: "Right size", sort: "rightSize", align: "right" },
  { label: "Left modified", sort: "leftModified" },
  { label: "Right modified", sort: "rightModified" },
  { label: "Details", sort: null },
];

export function rowId(position: number) {
  return `result-row-${position}`;
}

export function splitPath(relativePath: string): { name: string; folder: string } {
  const slash = relativePath.lastIndexOf("/");
  return slash < 0
    ? { name: relativePath, folder: "" }
    : { name: relativePath.slice(slash + 1), folder: relativePath.slice(0, slash) };
}

export function isFolder(row: ResultRow) {
  return [row.record.left, row.record.right].every((e) => e === null || e.kind === "directory");
}

export function describeRow(row: ResultRow) {
  const { record } = row;
  return [describeReason(record.reason, record.status), ...record.notes.map(describeNote)].join(" · ");
}

interface Props {
  view: ResultView;
  sort: SortKey;
  direction: SortDirection;
  onSort: (key: SortKey) => void;
  cursor: number | null;
  onCursor: (position: number) => void;
  onActivate: () => void;
  onCopy: () => void;
  onMenu: (position: number, at: { x: number; y: number } | null) => void;
  empty: ReactNode;
  /** Scrolls back to the top whenever this changes (a new query). */
  scrollKey: string;
  /** Moves keyboard focus to the table whenever this increases. */
  focusRequest: number;
}

/**
 * Virtualised results table (PRD FR-06, §17): only the visible rows are rendered, and only their
 * pages are fetched. Rows have a fixed height so positions are computed, never measured.
 */
export function ResultTable({
  view,
  sort,
  direction,
  onSort,
  cursor,
  onCursor,
  onActivate,
  onCopy,
  onMenu,
  empty,
  scrollKey,
  focusRequest,
}: Props) {
  const scroller = useRef<HTMLDivElement>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [height, setHeight] = useState(0);
  const total = view.total ?? 0;

  useLayoutEffect(() => {
    const element = scroller.current;
    if (element === null) return;
    const observer = new ResizeObserver(() => {
      setHeight(element.clientHeight);
    });
    observer.observe(element);
    return () => {
      observer.disconnect();
    };
  }, []);

  const bodyTop = Math.max(0, scrollTop - HEADER_HEIGHT);
  const first = Math.max(0, Math.floor(bodyTop / ROW_HEIGHT) - OVERSCAN);
  const last = Math.min(total, Math.ceil((bodyTop + height) / ROW_HEIGHT) + OVERSCAN);
  const pageRows = Math.max(1, Math.floor((height - HEADER_HEIGHT) / ROW_HEIGHT) - 1);

  const { load, rowAt } = view;
  useEffect(() => {
    if (last > first) load(first, last);
  }, [first, last, load, rowAt]);

  useEffect(() => {
    scroller.current?.scrollTo({ top: 0 });
  }, [scrollKey]);

  useEffect(() => {
    if (focusRequest > 0) scroller.current?.focus();
  }, [focusRequest]);

  // Keep the cursor row in view when it moves by keyboard.
  useEffect(() => {
    const element = scroller.current;
    if (cursor === null || element === null) return;
    const top = HEADER_HEIGHT + cursor * ROW_HEIGHT;
    if (top - HEADER_HEIGHT < element.scrollTop) element.scrollTop = top - HEADER_HEIGHT;
    else if (top + ROW_HEIGHT > element.scrollTop + element.clientHeight)
      element.scrollTop = top + ROW_HEIGHT - element.clientHeight;
  }, [cursor]);

  function onKeyDown(e: KeyboardEvent<HTMLDivElement>) {
    if (total === 0) return;
    const move = (to: number) => {
      e.preventDefault();
      onCursor(Math.min(total - 1, Math.max(0, to)));
    };
    const at = cursor ?? -1;
    switch (e.key) {
      case "ArrowDown":
        move(at + 1);
        return;
      case "ArrowUp":
        move(cursor === null ? 0 : at - 1);
        return;
      case "PageDown":
        move(at + pageRows);
        return;
      case "PageUp":
        move(at - pageRows);
        return;
      case "Home":
        move(0);
        return;
      case "End":
        move(total - 1);
        return;
      case "Enter":
        if (cursor !== null) {
          e.preventDefault();
          onActivate();
        }
        return;
      case "ContextMenu":
        if (cursor !== null) {
          e.preventDefault();
          onMenu(cursor, null);
        }
        return;
      case "F10":
        if (e.shiftKey && cursor !== null) {
          e.preventDefault();
          onMenu(cursor, null);
        }
        return;
      case "c":
        if ((e.ctrlKey || e.metaKey) && cursor !== null) {
          e.preventDefault();
          onCopy();
        }
        return;
    }
  }

  const rows = Array.from({ length: Math.max(0, last - first) }, (_, i) => first + i).map((position) => (
    <Row
      key={position}
      position={position}
      row={rowAt(position)}
      selected={position === cursor}
      onSelect={() => {
        onCursor(position);
      }}
      onActivate={onActivate}
      onMenu={(at) => {
        onCursor(position);
        onMenu(position, at);
      }}
    />
  ));

  const activeRendered = cursor !== null && cursor >= first && cursor < last;

  return (
    <div
      ref={scroller}
      role="grid"
      aria-label="Results"
      aria-rowcount={total + 1}
      aria-activedescendant={activeRendered ? rowId(cursor) : undefined}
      tabIndex={0}
      onKeyDown={onKeyDown}
      onScroll={(e) => {
        setScrollTop(e.currentTarget.scrollTop);
      }}
      className="relative min-h-0 flex-1 overflow-auto bg-panel focus-visible:outline-offset-[-2px]"
    >
      <div
        role="row"
        aria-rowindex={1}
        className={`${GRID} sticky top-0 z-10 border-b border-line bg-panel text-muted`}
        style={{ height: HEADER_HEIGHT }}
      >
        {COLUMNS.map((column) => (
          <HeaderCell key={column.label} column={column} sort={sort} direction={direction} onSort={onSort} />
        ))}
      </div>
      {view.total === 0 ? (
        <div className="sticky left-0 w-fit">{empty}</div>
      ) : (
        <div role="rowgroup" className="relative min-w-[1030px]" style={{ height: total * ROW_HEIGHT }}>
          {rows}
        </div>
      )}
    </div>
  );
}

function HeaderCell({
  column,
  sort,
  direction,
  onSort,
}: {
  column: (typeof COLUMNS)[number];
  sort: SortKey;
  direction: SortDirection;
  onSort: (key: SortKey) => void;
}) {
  const active = column.sort !== null && column.sort === sort;
  const ariaSort = active ? (direction === "ascending" ? "ascending" : "descending") : undefined;
  const justify = column.align === "right" ? "justify-end text-right" : "";
  if (column.sort === null) {
    return (
      <div role="columnheader" className="flex items-center px-3">
        {column.label}
      </div>
    );
  }
  const key = column.sort;
  return (
    <div role="columnheader" aria-sort={ariaSort} className="flex">
      <button
        type="button"
        onClick={() => {
          onSort(key);
        }}
        title={`Sort by ${column.label.toLowerCase()}`}
        className={`flex w-full min-w-0 items-center gap-1 px-3 hover:text-text ${justify} ${active ? "text-text" : ""}`}
      >
        <span className="truncate">{column.label}</span>
        <svg
          viewBox="0 0 16 16"
          width="10"
          height="10"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
          className={`shrink-0 transition-transform duration-150 ${active ? "" : "invisible"} ${
            direction === "descending" ? "rotate-180" : ""
          }`}
        >
          <path d="M4 10l4-4 4 4" />
        </svg>
      </button>
    </div>
  );
}

const size = (bytes: number | null | undefined) => (bytes == null ? "—" : formatBytes(bytes));

function Row({
  position,
  row,
  selected,
  onSelect,
  onActivate,
  onMenu,
}: {
  position: number;
  row: ResultRow | undefined;
  selected: boolean;
  onSelect: () => void;
  onActivate: () => void;
  onMenu: (at: { x: number; y: number }) => void;
}) {
  const style = { height: ROW_HEIGHT, transform: `translateY(${position * ROW_HEIGHT}px)` };
  const base = `${GRID} absolute top-0 left-0 w-full items-center border-b border-line`;
  if (row === undefined) {
    return (
      <div role="row" aria-rowindex={position + 2} className={`${base} text-muted`} style={style}>
        <div role="gridcell" className="px-3">
          …
        </div>
      </div>
    );
  }
  const { record } = row;
  const { label, tone } = STATUS[record.status];
  const { name, folder } = splitPath(record.relativePath);
  const details = describeRow(row);
  return (
    <div
      id={rowId(position)}
      role="row"
      aria-rowindex={position + 2}
      aria-selected={selected}
      onMouseDown={(e) => {
        if (e.button === 0) onSelect();
      }}
      onDoubleClick={onActivate}
      onContextMenu={(e) => {
        e.preventDefault();
        onMenu({ x: e.clientX, y: e.clientY });
      }}
      className={`${base} ${selected ? "bg-selected" : "hover:bg-sunken"}`}
      style={style}
    >
      <div role="gridcell" className="flex min-w-0 items-center gap-1.5 px-3">
        <StatusIcon tone={tone} side={record.status === "onlyRight" ? "right" : "left"} />
        <span className="truncate">{label}</span>
      </div>
      <div role="gridcell" className="truncate px-3" title={name}>
        {name}
        {isFolder(row) && <span className="text-muted">/</span>}
      </div>
      <div role="gridcell" className="truncate px-3 font-mono text-[12px] text-muted" title={folder}>
        {folder}
      </div>
      <div role="gridcell" className="px-3 text-right tabular-nums">
        {size(record.left?.size)}
      </div>
      <div role="gridcell" className="px-3 text-right tabular-nums">
        {size(record.right?.size)}
      </div>
      <div role="gridcell" className="truncate px-3 tabular-nums text-muted">
        {formatShortTimestamp(record.left?.modifiedMs ?? null)}
      </div>
      <div role="gridcell" className="truncate px-3 tabular-nums text-muted">
        {formatShortTimestamp(record.right?.modifiedMs ?? null)}
      </div>
      <div role="gridcell" className="truncate px-3 text-muted" title={details}>
        {details}
      </div>
    </div>
  );
}
