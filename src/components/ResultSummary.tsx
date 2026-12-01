import type { ComparisonType } from "../bindings/ComparisonType";
import type { Outcome } from "../bindings/Outcome";
import type { Summary } from "../bindings/Summary";
import { formatBytes, formatCount, formatDuration } from "../lib/format";

interface Props {
  type: ComparisonType;
  outcome: Outcome;
  summary: Summary;
  durationMs: number;
}

const plural = (n: number, one: string, many: string) => `${formatCount(n)} ${n === 1 ? one : many}`;

/** Problems in order of severity, phrased for the verdict line. Errors come first. */
function problems(s: Summary): string[] {
  return [
    s.unableToCompare > 0 && `${plural(s.unableToCompare, "file", "files")} could not be compared`,
    s.foldersUnreadable > 0 && `${plural(s.foldersUnreadable, "folder", "folders")} could not be listed`,
    s.different > 0 && `${formatCount(s.different)} different`,
    s.onlyLeft > 0 && `${formatCount(s.onlyLeft)} only on the left`,
    s.onlyRight > 0 && `${formatCount(s.onlyRight)} only on the right`,
    s.foldersOnlyLeft > 0 && `${plural(s.foldersOnlyLeft, "folder", "folders")} only on the left`,
    s.foldersOnlyRight > 0 && `${plural(s.foldersOnlyRight, "folder", "folders")} only on the right`,
    s.skipped > 0 && `${formatCount(s.skipped)} skipped`,
  ].filter((p): p is string => typeof p === "string");
}

/** States what was actually verified. A partial or failed run is never described as a match. */
function verdict(type: ComparisonType, outcome: Outcome, s: Summary): { text: string; className: string } {
  if (outcome.kind === "failed")
    return { text: `Comparison failed. ${outcome.message}`, className: "text-unable" };
  if (outcome.kind === "cancelled") {
    return {
      text: "Cancelled. These results are incomplete: files that were not checked are listed as unable to compare.",
      className: "text-different",
    };
  }
  const found = problems(s);
  if (type === "file") {
    if (s.identical === 1)
      return {
        text: "The files are identical. Contents verified with SHA-256.",
        className: "text-identical",
      };
    if (s.different === 1) return { text: "The files are different.", className: "text-different" };
    return { text: "The files could not be compared.", className: "text-unable" };
  }
  if (found.length === 0) {
    if (s.identical === 0) return { text: "Both folders are empty.", className: "text-text" };
    return {
      text: `All ${plural(s.identical, "file matches", "files match")}. Contents verified with SHA-256.`,
      className: "text-identical",
    };
  }
  const errors = s.unableToCompare + s.foldersUnreadable > 0;
  return {
    text: `Not everything matches: ${found.join(", ")}.`,
    className: errors ? "text-unable" : "text-different",
  };
}

export function ResultSummary({ type, outcome, summary, durationMs }: Props) {
  const { text, className } = verdict(type, outcome, summary);
  const facts = [
    type === "folder" && plural(summary.filesExamined, "file examined", "files examined"),
    `${formatBytes(summary.bytesHashed)} read for verification`,
    formatDuration(durationMs),
    summary.identicalWithMetadataDifferences > 0 &&
      `${plural(summary.identicalWithMetadataDifferences, "identical file has", "identical files have")} a different modification time`,
  ].filter((f): f is string => typeof f === "string");

  return (
    <section aria-label="Summary" className="border-b border-line bg-panel px-4 py-2.5">
      <p role="status" className={`font-semibold ${className}`}>
        {text}
      </p>
      <p className="mt-0.5 tabular-nums text-muted">{facts.join(" · ")}</p>
    </section>
  );
}
