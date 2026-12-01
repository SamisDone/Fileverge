import type { ComparisonInfo } from "../bindings/ComparisonInfo";
import type { VerdictTone } from "../bindings/VerdictTone";
import { formatBytes, formatCount, formatDuration } from "../lib/format";

const plural = (n: number, one: string, many: string) => `${formatCount(n)} ${n === 1 ? one : many}`;

const TONE: Record<VerdictTone, string> = {
  identical: "text-identical",
  different: "text-different",
  unable: "text-unable",
  neutral: "text-text",
};

/** The verdict (worded by the engine, as in reports) and the facts behind it (PRD FR-05). */
export function ResultSummary({ info }: { info: ComparisonInfo }) {
  const { summary, verdict } = info;
  const excluded = summary.excludedFiles + summary.excludedFolders;
  const facts = [
    info.comparisonType === "folder" && plural(summary.filesExamined, "file examined", "files examined"),
    `${formatBytes(summary.bytesHashed)} read for verification`,
    formatDuration(info.durationMs),
    excluded > 0 && `${plural(excluded, "item", "items")} excluded by rules`,
    summary.identicalWithMetadataDifferences > 0 &&
      `${plural(summary.identicalWithMetadataDifferences, "identical file has", "identical files have")} a different modification time`,
  ].filter((f): f is string => typeof f === "string");

  return (
    <section aria-label="Summary" className="border-b border-line bg-panel px-4 py-2.5">
      <p role="status" className={`font-semibold ${TONE[verdict.tone]}`}>
        {verdict.text}
      </p>
      <p className="mt-0.5 tabular-nums text-muted">{facts.join(" · ")}</p>
    </section>
  );
}
