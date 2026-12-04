import { useCallback, useEffect, useRef } from "react";
import type { ReportFormat } from "../bindings/ReportFormat";
import { PRESET, describeError } from "../lib/describe";
import { saveReport, showExportMenu } from "../lib/exportReport";
import { baseName, formatShortTimestamp, formatTimestamp } from "../lib/format";
import type { Run } from "../lib/useComparison";
import { useMessage } from "../lib/useMessage";
import { Results } from "./Results";
import { RunProgress } from "./RunProgress";

interface Props {
  run: Run;
  /** False while another screen is shown; the workspace keeps its state but ignores shortcuts. */
  active: boolean;
  /** An update is being installed; Fileverge restarts when it is done. */
  installing: boolean;
  onCancel: () => void;
  onCompareAgain: () => void;
}

const buttonClass =
  "h-7 shrink-0 rounded border border-line-strong bg-panel px-3 hover:bg-sunken disabled:opacity-40";

/** The comparison workspace (PRD §9.3): what is being compared, its progress, then its results. */
export function Workspace({ run, active, installing, onCancel, onCompareAgain }: Props) {
  const running = run.phase === "running";
  const info = run.phase === "finished" ? run.info : null;
  const [message, setMessage] = useMessage();
  const exportRef = useRef<HTMLButtonElement>(null);

  const exportAs = useCallback(
    (format: ReportFormat) => {
      if (info === null) return;
      saveReport(info, format).then(
        (done) => {
          if (done !== null) setMessage({ text: done, error: false });
        },
        (error: unknown) => {
          setMessage({ text: `The report was not saved. ${describeError(error)}`, error: true });
        },
      );
    },
    [info, setMessage],
  );

  const openExportMenu = () => {
    const box = exportRef.current?.getBoundingClientRect();
    if (box === undefined) return;
    showExportMenu(exportAs, { x: box.left, y: box.bottom + 2 }).catch((error: unknown) => {
      setMessage({ text: `Could not open the menu: ${describeError(error)}`, error: true });
    });
  };

  useEffect(() => {
    if (!active || info === null) return;
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        exportAs("html");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [active, info, exportAs]);

  // Saved results get their date in the notice below instead.
  const when =
    run.phase === "finished" && !run.fromHistory ? formatShortTimestamp(run.info.startedAtMs) : null;

  return (
    <main hidden={!active} className="flex min-h-0 flex-1 flex-col">
      <section
        aria-label="Comparison"
        className="flex items-start gap-4 border-b border-line bg-panel px-4 py-2.5"
      >
        <div className="min-w-0 flex-1">
          <div className="flex min-w-0 items-baseline gap-2">
            <h1 className="truncate text-[14px] font-semibold">
              {baseName(run.left)} <span className="font-normal text-muted">and</span> {baseName(run.right)}
            </h1>
            <span className="shrink-0 text-muted">
              {PRESET[run.options.preset].label}
              {when !== null && ` · ${when}`}
            </span>
          </div>
          <dl className="mt-0.5 grid grid-cols-[auto_minmax(0,1fr)] gap-x-2 text-muted">
            <dt>Left</dt>
            <dd className="selectable truncate font-mono text-[12px] leading-[19px]" title={run.left}>
              {run.left}
            </dd>
            <dt>Right</dt>
            <dd className="selectable truncate font-mono text-[12px] leading-[19px]" title={run.right}>
              {run.right}
            </dd>
          </dl>
        </div>
        <div className="flex shrink-0 gap-1.5">
          <button
            ref={exportRef}
            type="button"
            onClick={openExportMenu}
            disabled={info === null}
            title="Save a report of these results (Ctrl+S for HTML)"
            aria-haspopup="menu"
            className={buttonClass}
          >
            Export
          </button>
          <button
            type="button"
            onClick={onCompareAgain}
            disabled={running || installing}
            title={
              installing
                ? "Fileverge is installing an update and will restart."
                : "Run this comparison again (F5)"
            }
            className={buttonClass}
          >
            Compare again
          </button>
        </div>
      </section>

      {run.phase === "finished" && run.fromHistory && (
        <p
          className="truncate border-b border-line bg-sunken px-4 py-1.5"
          title="The files may have changed since these results were saved. Compare again to check them as they are now."
        >
          Saved results from {formatTimestamp(run.info.startedAtMs)}. The files may have changed since.
        </p>
      )}
      {run.phase === "finished" && run.historyProblem !== null && (
        <p role="alert" className="border-b border-line bg-panel px-4 py-1.5 text-unable">
          These results could not be added to history: {run.historyProblem}
        </p>
      )}

      {run.phase === "running" ? (
        <>
          <RunProgress
            type={run.type}
            progress={run.progress}
            startedAt={run.startedAt}
            cancelling={run.cancelling}
            onCancel={onCancel}
          />
          <p className="p-4 text-muted">Results appear here when the comparison finishes.</p>
        </>
      ) : (
        <Results key={run.info.id} info={run.info} active={active} message={message} onMessage={setMessage} />
      )}
    </main>
  );
}
