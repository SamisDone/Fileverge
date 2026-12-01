import { baseName } from "../lib/format";
import type { Run } from "../lib/useComparison";
import { Results } from "./Results";
import { RunProgress } from "./RunProgress";

interface Props {
  run: Run;
  /** False while another screen is shown; the workspace keeps its state but ignores shortcuts. */
  active: boolean;
  onCancel: () => void;
  onCompareAgain: () => void;
}

/** The comparison workspace (PRD §9.3): what is being compared, its progress, then its results. */
export function Workspace({ run, active, onCancel, onCompareAgain }: Props) {
  const running = run.phase === "running";
  return (
    <main hidden={!active} className="flex min-h-0 flex-1 flex-col">
      <section
        aria-label="Comparison"
        className="flex items-start gap-4 border-b border-line bg-panel px-4 py-2.5"
      >
        <div className="min-w-0 flex-1">
          <h1 className="truncate text-[14px] font-semibold">
            {baseName(run.left)} <span className="font-normal text-muted">and</span> {baseName(run.right)}
          </h1>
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
        <button
          type="button"
          onClick={onCompareAgain}
          disabled={running}
          title="Run this comparison again (F5)"
          className="h-7 shrink-0 rounded border border-line-strong bg-panel px-3 hover:bg-sunken disabled:opacity-40"
        >
          Compare again
        </button>
      </section>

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
        <Results key={run.id} id={run.id} type={run.type} finished={run.finished} active={active} />
      )}
    </main>
  );
}
