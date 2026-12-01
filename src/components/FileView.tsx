import { useEffect, useMemo, useState } from "react";
import type { ResultRow } from "../bindings/ResultRow";
import { layoutDiff } from "../lib/diffLayout";
import { formatCount } from "../lib/format";
import { useInspection } from "../lib/useInspection";
import { BinarySummary } from "./BinarySummary";
import { splitPath } from "./ResultTable";
import { TextDiff } from "./TextDiff";

interface Props {
  comparisonId: string;
  row: ResultRow;
  /** False while another screen is shown; shortcuts are ignored then. */
  active: boolean;
  onClose: () => void;
}

const buttonClass =
  "flex h-7 items-center gap-1 rounded border border-line-strong bg-panel px-2 hover:bg-sunken disabled:opacity-40 disabled:hover:bg-panel";

/** How the two files of one differing result differ (PRD §9.3 File Detail View). */
export function FileView({ comparisonId, row, active, onClose }: Props) {
  const inspection = useInspection(comparisonId, row.index);
  const ready = inspection.status === "ready" ? inspection.inspection : null;
  const text = ready?.kind === "text" ? ready : null;
  const layout = useMemo(() => (text === null ? null : layoutDiff(text.blocks)), [text]);
  const count = layout?.differences.length ?? 0;
  const [chosen, setChosen] = useState(0);
  const current = count === 0 ? null : Math.min(chosen, count - 1);

  const step = (by: number) => {
    if (current !== null) setChosen(Math.min(count - 1, Math.max(0, current + by)));
  };

  useEffect(() => {
    if (!active) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      } else if (e.altKey && (e.key === "ArrowDown" || e.key === "ArrowUp") && current !== null) {
        e.preventDefault();
        setChosen(Math.min(count - 1, Math.max(0, current + (e.key === "ArrowDown" ? 1 : -1))));
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [active, onClose, current, count]);

  const { name, folder } = splitPath(row.record.relativePath);

  return (
    <section aria-label={`Contents of ${name}`} className="flex min-h-0 flex-1 flex-col">
      <div className="flex h-10 shrink-0 items-center gap-3 border-b border-line bg-panel px-3">
        <button type="button" onClick={onClose} title="Back to the results (Esc)" className={buttonClass}>
          <svg
            viewBox="0 0 16 16"
            width="12"
            height="12"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M10 3L5 8l5 5" />
          </svg>
          Results
        </button>
        <h2 className="flex min-w-0 flex-1 items-baseline gap-2">
          <span className="truncate font-semibold">{name}</span>
          {folder !== "" && (
            <span className="truncate font-mono text-[12px] font-normal text-muted" title={folder}>
              {folder}
            </span>
          )}
        </h2>
        {layout !== null && (
          <>
            <span className="hidden shrink-0 text-muted tabular-nums lg:inline">
              {lineCounts(layout.changed, layout.added, layout.removed)}
            </span>
            <span className="shrink-0 tabular-nums" aria-live="polite">
              {current === null
                ? "No line differences"
                : `Difference ${formatCount(current + 1)} of ${formatCount(count)}`}
            </span>
            <div className="flex shrink-0 gap-1">
              <NavButton
                direction="up"
                label="Previous difference (Alt+Up)"
                disabled={current === null || current === 0}
                onClick={() => {
                  step(-1);
                }}
              />
              <NavButton
                direction="down"
                label="Next difference (Alt+Down)"
                disabled={current === null || current === count - 1}
                onClick={() => {
                  step(1);
                }}
              />
            </div>
          </>
        )}
      </div>

      {inspection.status === "loading" && <p className="bg-panel p-4 text-muted">Reading the files…</p>}
      {inspection.status === "failed" && (
        <div className="flex items-center gap-3 bg-panel p-4">
          <p role="alert" className="text-unable">
            {inspection.message}
          </p>
          <button type="button" onClick={inspection.retry} className={buttonClass}>
            Try again
          </button>
        </div>
      )}
      {text !== null && layout !== null && (
        <TextDiff
          inspection={text}
          layout={layout}
          current={current}
          leftPath={row.leftPath}
          rightPath={row.rightPath}
        />
      )}
      {ready?.kind === "binary" && <BinarySummary record={row.record} inspection={ready} />}
    </section>
  );
}

function lineCounts(changed: number, added: number, removed: number): string {
  const lines = (n: number) => `${formatCount(n)} ${n === 1 ? "line" : "lines"}`;
  const parts = [
    changed > 0 ? `${lines(changed)} changed` : null,
    added > 0 ? `${lines(added)} only right` : null,
    removed > 0 ? `${lines(removed)} only left` : null,
  ].filter((part) => part !== null);
  return parts.join(" · ");
}

function NavButton({
  direction,
  label,
  disabled,
  onClick,
}: {
  direction: "up" | "down";
  label: string;
  disabled: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      title={label}
      aria-label={label}
      className={`${buttonClass} w-7 justify-center px-0`}
    >
      <svg
        viewBox="0 0 16 16"
        width="12"
        height="12"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
      >
        <path d={direction === "up" ? "M4 10l4-4 4 4" : "M4 6l4 4 4-4"} />
      </svg>
    </button>
  );
}
