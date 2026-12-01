import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { ResultQuery } from "../bindings/ResultQuery";
import type { ResultRow } from "../bindings/ResultRow";
import type { Side } from "../bindings/Side";
import type { SortDirection } from "../bindings/SortDirection";
import type { SortKey } from "../bindings/SortKey";
import { copyText, revealEntry } from "../lib/api";
import { describeError } from "../lib/describe";
import { formatCount } from "../lib/format";
import { showRowMenu } from "../lib/rowMenu";
import type { Finished } from "../lib/useComparison";
import { useResultView } from "../lib/useResultView";
import { DetailsPanel } from "./DetailsPanel";
import { FileView } from "./FileView";
import { FilterBar, statusesFor, type Filter } from "./FilterBar";
import { ResultSummary } from "./ResultSummary";
import { ResultTable, rowId } from "./ResultTable";

const SEARCH_DELAY_MS = 150;
const MESSAGE_MS = 4000;
const DETAILS_WIDTH = { min: 260, initial: 360, max: 640 };

interface Props {
  id: string;
  type: ComparisonType;
  finished: Finished;
  active: boolean;
}

/**
 * The results of one finished comparison. Mounted per comparison, so filters start fresh.
 * Opening a differing file shows its contents over the results, which keep their state underneath.
 */
export function Results({ id, type, finished, active }: Props) {
  const [search, setSearch] = useState("");
  const [appliedSearch, setAppliedSearch] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [sort, setSort] = useState<{ key: SortKey; direction: SortDirection }>({
    key: "path",
    direction: "ascending",
  });
  const query: ResultQuery = {
    statuses: statusesFor(filter),
    search: appliedSearch.trim(),
    sort: sort.key,
    direction: sort.direction,
  };
  const queryKey = JSON.stringify(query);
  const view = useResultView(id, query);

  // A single-file comparison has one result: select it and show its details straight away.
  const [cursor, setCursor] = useState<{ key: string; position: number } | null>(
    type === "file" ? { key: queryKey, position: 0 } : null,
  );
  const [selected, setSelected] = useState<ResultRow | null>(null);
  const [detailsOpen, setDetailsOpen] = useState(type === "file");
  const [detailsWidth, setDetailsWidth] = useState(DETAILS_WIDTH.initial);
  const [message, setMessage] = useState<{ text: string; error: boolean } | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const [tableFocus, setTableFocus] = useState(0);

  // Comparing two files that differ goes straight to their contents, until the user leaves them.
  const [opened, setOpened] = useState<ResultRow | null>(null);
  const [leftAutoOpen, setLeftAutoOpen] = useState(false);
  const firstRow = type === "file" && !leftAutoOpen ? view.rowAt(0) : undefined;
  const inspecting = opened ?? (firstRow?.inspectable === true ? firstRow : null);

  // The cursor belongs to one query; the details panel keeps showing the last selected result.
  const position = cursor?.key === queryKey ? cursor.position : null;
  const shown = (position === null ? undefined : view.rowAt(position)) ?? selected;

  useEffect(() => {
    const timer = setTimeout(() => {
      setAppliedSearch(search);
    }, SEARCH_DELAY_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [search]);

  useEffect(() => {
    if (message === null) return;
    const timer = setTimeout(() => {
      setMessage(null);
    }, MESSAGE_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [message]);

  const showingContents = inspecting !== null;
  useEffect(() => {
    if (!active || showingContents) return;
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        searchRef.current?.focus();
        searchRef.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [active, showingContents]);

  const moveCursor = (to: number) => {
    setCursor({ key: queryKey, position: to });
    const row = view.rowAt(to);
    if (row !== undefined) setSelected(row);
  };

  /** Shows a differing file's contents, or the details of anything else. */
  const open = (row: ResultRow) => {
    if (row.inspectable) setOpened(row);
    else setDetailsOpen(true);
  };

  const closeContents = useCallback(() => {
    setOpened(null);
    setLeftAutoOpen(true);
    setTableFocus((n) => n + 1);
  }, []);

  const reveal = useCallback(
    (row: ResultRow, side: Side) => {
      revealEntry(id, row.index, side).catch((error: unknown) => {
        setMessage({ text: `Could not show the ${side} item: ${describeError(error)}`, error: true });
      });
    },
    [id],
  );

  const copy = useCallback((text: string, what: string) => {
    copyText(text).then(
      () => {
        setMessage({ text: `Copied the ${what}.`, error: false });
      },
      (error: unknown) => {
        setMessage({ text: `Could not copy the ${what}: ${describeError(error)}`, error: true });
      },
    );
  }, []);

  function openMenu(at: number, point: { x: number; y: number } | null) {
    const row = view.rowAt(at);
    if (row === undefined) return;
    let position = point;
    if (position === null) {
      const box = document.getElementById(rowId(at))?.getBoundingClientRect();
      position = box === undefined ? null : { x: box.left + 24, y: box.bottom };
    }
    showRowMenu(
      row,
      {
        inspect: () => {
          setOpened(row);
        },
        reveal: (side) => {
          reveal(row, side);
        },
        copy,
      },
      position,
    ).catch((error: unknown) => {
      setMessage({ text: `Could not open the menu: ${describeError(error)}`, error: true });
    });
  }

  function sortBy(key: SortKey) {
    setSort((s) =>
      s.key === key
        ? { key, direction: s.direction === "ascending" ? "descending" : "ascending" }
        : { key, direction: "ascending" },
    );
  }

  function startResize(e: ReactPointerEvent<HTMLDivElement>) {
    const handle = e.currentTarget;
    handle.setPointerCapture(e.pointerId);
    const startX = e.clientX;
    const startWidth = detailsWidth;
    const onMove = (move: PointerEvent) => {
      const width = startWidth + (startX - move.clientX);
      setDetailsWidth(Math.min(DETAILS_WIDTH.max, Math.max(DETAILS_WIDTH.min, width)));
    };
    const onUp = () => {
      handle.removeEventListener("pointermove", onMove);
      handle.removeEventListener("pointerup", onUp);
    };
    handle.addEventListener("pointermove", onMove);
    handle.addEventListener("pointerup", onUp);
  }

  const filtered = filter !== "all" || query.search !== "";
  const empty = filtered ? (
    <div className="flex items-center gap-3 p-4">
      <p className="text-muted">No results match the current search and filter.</p>
      <button
        type="button"
        onClick={() => {
          setSearch("");
          setAppliedSearch("");
          setFilter("all");
        }}
        className="h-7 rounded border border-line-strong bg-panel px-2.5 hover:bg-sunken"
      >
        Show all results
      </button>
    </div>
  ) : (
    <p className="p-4 text-muted">
      {finished.outcome.kind === "completed"
        ? "No files or folders were found in either location."
        : "There are no results to show."}
    </p>
  );

  return (
    <>
      <div className="relative flex min-h-0 flex-1 flex-col">
        {/* Hidden, not unmounted, so the table keeps its scroll position and selection. */}
        <div className={`flex min-h-0 flex-1 flex-col ${showingContents ? "invisible" : ""}`}>
          <ResultSummary
            type={type}
            outcome={finished.outcome}
            summary={finished.summary}
            durationMs={finished.durationMs}
          />
          <FilterBar
            search={search}
            onSearch={setSearch}
            filter={filter}
            onFilter={setFilter}
            counts={view.counts}
            searchRef={searchRef}
            actions={
              <button
                type="button"
                aria-pressed={detailsOpen}
                onClick={() => {
                  setDetailsOpen((open) => !open);
                }}
                className={`h-7 rounded border px-2.5 ${
                  detailsOpen ? "border-line-strong bg-sunken" : "border-line-strong bg-panel hover:bg-sunken"
                }`}
              >
                Details
              </button>
            }
          />
          {view.error !== null && (
            <div
              role="alert"
              className="flex items-center gap-3 border-b border-line bg-panel px-4 py-2 text-unable"
            >
              <span>Could not load results: {view.error}</span>
              <button
                type="button"
                onClick={view.retry}
                className="h-7 rounded border border-line-strong bg-panel px-2.5 text-text hover:bg-sunken"
              >
                Try again
              </button>
            </div>
          )}

          <div className="flex min-h-0 flex-1">
            <div className="flex min-w-0 flex-1 flex-col">
              <ResultTable
                view={view}
                sort={sort.key}
                direction={sort.direction}
                onSort={sortBy}
                cursor={position}
                onCursor={moveCursor}
                onActivate={() => {
                  const row = position === null ? undefined : view.rowAt(position);
                  if (row !== undefined) open(row);
                }}
                onCopy={() => {
                  const row = position === null ? undefined : view.rowAt(position);
                  if (row === undefined) return;
                  if (row.leftPath !== null) copy(row.leftPath, "left path");
                  else if (row.rightPath !== null) copy(row.rightPath, "right path");
                }}
                onMenu={openMenu}
                empty={empty}
                scrollKey={queryKey}
                focusRequest={tableFocus}
              />
            </div>
            {detailsOpen && (
              <>
                <div
                  role="separator"
                  aria-orientation="vertical"
                  aria-label="Resize details"
                  onPointerDown={startResize}
                  className="w-1 shrink-0 cursor-col-resize border-l border-line bg-bg hover:bg-line-strong"
                />
                <div className="shrink-0" style={{ width: detailsWidth }}>
                  <DetailsPanel
                    row={shown}
                    onInspect={(row) => {
                      setOpened(row);
                    }}
                    onReveal={reveal}
                    onCopy={copy}
                    onClose={() => {
                      setDetailsOpen(false);
                    }}
                  />
                </div>
              </>
            )}
          </div>
        </div>
        {inspecting !== null && (
          <div className="absolute inset-0 flex flex-col bg-bg">
            <FileView
              key={inspecting.index}
              comparisonId={id}
              row={inspecting}
              active={active}
              onClose={closeContents}
            />
          </div>
        )}
      </div>

      <footer className="flex h-7 shrink-0 items-center gap-4 border-t border-line bg-panel px-4 text-muted">
        <span className="tabular-nums">
          {view.total === null
            ? "Loading results…"
            : `${formatCount(view.total)} of ${formatCount(finished.recordCount)} results`}
        </span>
        <span
          role="status"
          className={`ml-auto min-w-0 truncate ${message?.error === true ? "text-unable" : ""}`}
        >
          {message?.text}
        </span>
      </footer>
    </>
  );
}
