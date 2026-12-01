import type { Progress } from "../bindings/Progress";
import { formatBytes, formatCount } from "../lib/format";

export function RunProgress({ progress }: { progress: Progress | null }) {
  if (progress === null) return <span className="text-muted">Starting…</span>;

  if (progress.stage === "scanning") {
    return (
      <span className="text-muted" aria-live="polite">
        Scanning {progress.side} folder · {formatCount(progress.entriesFound)} entries found
      </span>
    );
  }

  const fraction = progress.bytesTotal > 0 ? progress.bytesDone / progress.bytesTotal : null;
  return (
    <div className="flex min-w-0 flex-1 items-center gap-3">
      <div
        role="progressbar"
        aria-label="Verifying file contents"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={fraction === null ? undefined : Math.round(fraction * 100)}
        className="h-1.5 w-40 shrink-0 overflow-hidden rounded-full bg-sunken"
      >
        <div className="h-full bg-accent" style={{ width: `${((fraction ?? 0) * 100).toFixed(1)}%` }} />
      </div>
      <span className="shrink-0 tabular-nums text-muted">
        Verifying {formatCount(progress.filesDone)} of {formatCount(progress.filesTotal)} files ·{" "}
        {formatBytes(progress.bytesDone)} of {formatBytes(progress.bytesTotal)}
      </span>
      {progress.currentPath !== null && (
        <span className="min-w-0 truncate font-mono text-[12px] text-muted" title={progress.currentPath}>
          {progress.currentPath}
        </span>
      )}
    </div>
  );
}
