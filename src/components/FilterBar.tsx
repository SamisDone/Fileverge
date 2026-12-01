import type { ReactNode, Ref } from "react";
import type { ComparisonStatus } from "../bindings/ComparisonStatus";
import type { StatusCounts } from "../bindings/StatusCounts";
import { STATUS } from "../lib/describe";
import { formatCount } from "../lib/format";
import { StatusIcon, toneClass } from "./StatusIcon";

/** Everything, everything that is not identical, or one status. */
export type Filter = "all" | "notIdentical" | ComparisonStatus;

const STATUSES: ComparisonStatus[] = [
  "identical",
  "different",
  "onlyLeft",
  "onlyRight",
  "unableToCompare",
  "skipped",
  "excluded",
];

export function statusesFor(filter: Filter): ComparisonStatus[] {
  if (filter === "all") return [];
  if (filter === "notIdentical") return STATUSES.filter((s) => s !== "identical");
  return [filter];
}

interface Props {
  search: string;
  onSearch: (search: string) => void;
  filter: Filter;
  onFilter: (filter: Filter) => void;
  /** Counts for the current search; null while the first page loads. */
  counts: StatusCounts | null;
  searchRef: Ref<HTMLInputElement>;
  /** Controls placed at the end of the bar. */
  actions?: ReactNode;
}

/** Search and status filters. The status counts double as the summary statistics (PRD FR-05). */
export function FilterBar({ search, onSearch, filter, onFilter, counts, searchRef, actions }: Props) {
  const total = counts === null ? null : STATUSES.reduce((sum, s) => sum + counts[s], 0);
  const options: { value: Filter; label: string; count: number | null; status?: ComparisonStatus }[] = [
    { value: "all", label: "All", count: total },
    {
      value: "notIdentical",
      label: "Not identical",
      count: total === null || counts === null ? null : total - counts.identical,
    },
    ...STATUSES.map((status) => ({
      value: status,
      label: STATUS[status].label,
      count: counts === null ? null : counts[status],
      status,
    })),
  ];

  return (
    <div className="flex flex-wrap items-center gap-x-3 gap-y-2 border-b border-line bg-panel px-4 py-2">
      <div className="relative order-1 w-64 shrink-0">
        <svg
          viewBox="0 0 16 16"
          width="14"
          height="14"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.6"
          strokeLinecap="round"
          aria-hidden="true"
          className="pointer-events-none absolute top-1/2 left-2 -translate-y-1/2 text-muted"
        >
          <circle cx="7" cy="7" r="4.5" />
          <path d="M10.5 10.5L14 14" />
        </svg>
        <input
          ref={searchRef}
          type="search"
          value={search}
          onChange={(e) => {
            onSearch(e.target.value);
          }}
          onKeyDown={(e) => {
            if (e.key === "Escape" && search !== "") {
              e.stopPropagation();
              onSearch("");
            }
          }}
          placeholder="Search paths (Ctrl+F)"
          aria-label="Search paths"
          spellCheck={false}
          className="selectable h-7 w-full rounded border border-line bg-sunken pr-2 pl-7 text-text placeholder:text-muted"
        />
      </div>

      <div
        role="group"
        aria-label="Show results"
        className="order-3 flex basis-full flex-wrap items-center gap-1 min-[1400px]:order-2 min-[1400px]:basis-auto"
      >
        {options.map(({ value, label, count, status }) => {
          const checked = filter === value;
          const tone = status === undefined ? null : STATUS[status].tone;
          return (
            <button
              key={value}
              type="button"
              aria-pressed={checked}
              onClick={() => {
                onFilter(value);
              }}
              className={`flex h-7 items-center gap-1.5 rounded border px-2 tabular-nums ${
                checked
                  ? "border-line-strong bg-sunken text-text"
                  : "border-transparent text-muted hover:bg-sunken"
              } ${count === 0 && !checked ? "opacity-60" : ""}`}
            >
              {status !== undefined && tone !== null && (
                <StatusIcon tone={tone} side={status === "onlyRight" ? "right" : "left"} />
              )}
              <span className={checked ? "text-text" : ""}>{label}</span>
              <span
                className={`font-semibold ${count !== null && count > 0 && tone !== null ? toneClass(tone) : ""}`}
              >
                {count === null ? "…" : formatCount(count)}
              </span>
            </button>
          );
        })}
      </div>
      {/* Below 1400px the filters take a row of their own and the actions join the search. */}
      {actions !== undefined && (
        <div className="order-2 ml-auto flex items-center gap-1.5 min-[1400px]:order-3">{actions}</div>
      )}
    </div>
  );
}
