import { useEffect, useState } from "react";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Progress } from "../bindings/Progress";
import { formatBytes, formatCount, formatElapsed } from "../lib/format";

interface Props {
  type: ComparisonType;
  progress: Progress | null;
  startedAt: number;
  cancelling: boolean;
  onCancel: () => void;
}

type Stage = "scanLeft" | "scanRight" | "verify";

const STAGE_LABEL: Record<Stage, string> = {
  scanLeft: "Scan left folder",
  scanRight: "Scan right folder",
  verify: "Verify contents",
};

function currentStage(progress: Progress | null): Stage {
  if (progress?.stage === "scanning") return progress.side === "left" ? "scanLeft" : "scanRight";
  return progress === null ? "scanLeft" : "verify";
}

/** Live progress (PRD FR-09): stage, counts, bytes, current file and elapsed time. */
export function RunProgress({ type, progress, startedAt, cancelling, onCancel }: Props) {
  const [now, setNow] = useState(startedAt);
  useEffect(() => {
    const timer = setInterval(() => {
      setNow(Date.now());
    }, 1000);
    return () => {
      clearInterval(timer);
    };
  }, []);

  const stages: Stage[] = type === "folder" ? ["scanLeft", "scanRight", "verify"] : ["verify"];
  const stage = type === "folder" ? currentStage(progress) : "verify";
  const active = stages.indexOf(stage);
  const comparing = progress?.stage === "comparing" ? progress : null;
  // Overall progress is only shown once it can be calculated: by bytes, during verification.
  const fraction =
    comparing === null ? null : comparing.bytesTotal > 0 ? comparing.bytesDone / comparing.bytesTotal : null;

  let detail = "Starting…";
  if (progress?.stage === "scanning") {
    detail = `${formatCount(progress.entriesFound)} entries found in the ${progress.side} folder`;
  } else if (comparing !== null) {
    detail =
      comparing.filesTotal === 0
        ? "Classifying results"
        : `${formatCount(comparing.filesDone)} of ${formatCount(comparing.filesTotal)} same-size file pairs verified · ${formatBytes(comparing.bytesDone)} of ${formatBytes(comparing.bytesTotal)} read`;
  }

  return (
    <section aria-label="Progress" className="border-b border-line bg-panel px-4 py-3">
      <div className="flex items-center gap-4">
        <p className="font-semibold">{cancelling ? "Cancelling…" : "Comparing…"}</p>
        {stages.length > 1 && (
          <ol className="flex items-center gap-4 text-muted">
            {stages.map((s, i) => (
              <li
                key={s}
                aria-current={i === active ? "step" : undefined}
                className={`flex items-center gap-1.5 ${i === active ? "text-text" : ""}`}
              >
                <StepMark state={i < active ? "done" : i === active ? "active" : "pending"} />
                {STAGE_LABEL[s]}
              </li>
            ))}
          </ol>
        )}
        <span className="ml-auto tabular-nums text-muted" title="Elapsed time">
          {formatElapsed(now - startedAt)}
        </span>
        <button
          type="button"
          onClick={onCancel}
          disabled={cancelling}
          className="h-7 shrink-0 rounded border border-line-strong bg-panel px-3 hover:bg-sunken disabled:opacity-50"
        >
          Cancel
        </button>
      </div>

      <div className="mt-2.5 flex min-w-0 items-center gap-3">
        <div
          role="progressbar"
          aria-label="Content verification"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={fraction === null ? undefined : Math.round(fraction * 100)}
          aria-valuetext={detail}
          className="h-1.5 w-48 shrink-0 overflow-hidden rounded-full bg-sunken"
        >
          {fraction !== null && (
            <div className="h-full bg-accent" style={{ width: `${(fraction * 100).toFixed(1)}%` }} />
          )}
        </div>
        <span className="shrink-0 tabular-nums text-muted">{detail}</span>
        {comparing?.currentPath != null && (
          <span className="min-w-0 truncate font-mono text-[12px] text-muted" title={comparing.currentPath}>
            {comparing.currentPath}
          </span>
        )}
      </div>
    </section>
  );
}

function StepMark({ state }: { state: "done" | "active" | "pending" }) {
  return (
    <svg
      viewBox="0 0 16 16"
      width="14"
      height="14"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      className={state === "active" ? "text-accent" : ""}
    >
      {state === "done" ? (
        <path d="M3.5 8.5l3 3 6-7" />
      ) : (
        <circle cx="8" cy="8" r="4.5" fill={state === "active" ? "currentColor" : "none"} />
      )}
    </svg>
  );
}
