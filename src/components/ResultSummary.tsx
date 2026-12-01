import type { ComparisonStatus } from "../bindings/ComparisonStatus";
import type { Outcome } from "../bindings/Outcome";
import type { Summary } from "../bindings/Summary";
import { STATUS } from "../lib/describe";
import { formatBytes, formatCount, formatDuration } from "../lib/format";
import { StatusIcon, toneClass } from "./StatusIcon";

interface Props {
  outcome: Outcome;
  summary: Summary;
  durationMs: number;
}

const COUNTS: [ComparisonStatus, keyof Summary][] = [
  ["identical", "identical"],
  ["different", "different"],
  ["onlyLeft", "onlyLeft"],
  ["onlyRight", "onlyRight"],
  ["unableToCompare", "unableToCompare"],
  ["skipped", "skipped"],
];

/** States what was actually verified. A partial run is never described as a match. */
function headline(outcome: Outcome, s: Summary): { text: string; className: string } {
  if (outcome.kind === "failed")
    return { text: `Comparison failed. ${outcome.message}`, className: "text-unable" };
  if (outcome.kind === "cancelled") {
    return {
      text: "Cancelled. These results are incomplete; files that were not checked are listed as unable to compare.",
      className: "text-different",
    };
  }
  const problems =
    s.different +
    s.onlyLeft +
    s.onlyRight +
    s.unableToCompare +
    s.skipped +
    s.foldersOnlyLeft +
    s.foldersOnlyRight +
    s.foldersUnreadable;
  if (problems === 0) {
    const files = s.identical === 1 ? "file matches" : "files match";
    return {
      text: `All ${formatCount(s.identical)} ${files}. Contents verified with SHA-256.`,
      className: "text-identical",
    };
  }
  return { text: "Comparison complete. Not everything matches.", className: "text-text" };
}

export function ResultSummary({ outcome, summary, durationMs }: Props) {
  const { text, className } = headline(outcome, summary);
  const folderNotes = [
    summary.foldersOnlyLeft > 0 && `${formatCount(summary.foldersOnlyLeft)} folders only left`,
    summary.foldersOnlyRight > 0 && `${formatCount(summary.foldersOnlyRight)} folders only right`,
    summary.foldersUnreadable > 0 && `${formatCount(summary.foldersUnreadable)} folders could not be listed`,
  ].filter((note): note is string => typeof note === "string");

  return (
    <div className="border-b border-line bg-panel px-4 py-2.5">
      <p className={`font-semibold ${className}`}>{text}</p>
      <dl className="mt-1.5 flex flex-wrap items-center gap-x-5 gap-y-1 tabular-nums">
        {COUNTS.map(([status, key]) => {
          const { label, tone } = STATUS[status];
          const value = summary[key];
          return (
            <div key={status} className={`flex items-center gap-1.5 ${value === 0 ? "opacity-60" : ""}`}>
              <StatusIcon tone={tone} side={status === "onlyRight" ? "right" : "left"} />
              <dt>{label}</dt>
              <dd className={`font-semibold ${value > 0 ? toneClass(tone) : ""}`}>{formatCount(value)}</dd>
            </div>
          );
        })}
      </dl>
      <p className="mt-1 text-muted tabular-nums">
        {formatCount(summary.filesExamined)} files examined · {formatBytes(summary.bytesHashed)} read for
        verification · {formatDuration(durationMs)}
        {summary.identicalWithMetadataDifferences > 0 &&
          ` · ${formatCount(summary.identicalWithMetadataDifferences)} identical files have different modification times`}
        {folderNotes.length > 0 && ` · ${folderNotes.join(" · ")}`}
      </p>
    </div>
  );
}
