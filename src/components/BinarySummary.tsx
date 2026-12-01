import type { ContentKind } from "../bindings/ContentKind";
import type { EntryInfo } from "../bindings/EntryInfo";
import type { Inspection } from "../bindings/Inspection";
import type { ResultRecord } from "../bindings/ResultRecord";
import type { Side } from "../bindings/Side";
import { describeContent } from "../lib/describe";
import { formatBytes, formatCount, formatExactBytes, formatTimestamp } from "../lib/format";

type BinaryInspection = Extract<Inspection, { kind: "binary" }>;

/** A concise byte-level comparison for files that are not shown as text (PRD FR-08, §9.3). */
export function BinarySummary({
  record,
  inspection,
}: {
  record: ResultRecord;
  inspection: BinaryInspection;
}) {
  const { headline, detail } = describeDifference(inspection, record);
  const hashMissing = record.reason.kind === "sizeDiffers" ? "Not needed: the sizes differ" : "Not computed";
  const facts: { label: string; values: [string, string]; mono?: boolean }[] = [
    { label: "Content", values: [describeContent(inspection.left), describeContent(inspection.right)] },
    { label: "Size", values: [size(record.left), size(record.right)] },
    {
      label: "Modified",
      values: [
        formatTimestamp(record.left?.modifiedMs ?? null),
        formatTimestamp(record.right?.modifiedMs ?? null),
      ],
    },
    {
      label: "SHA-256",
      values: [record.left?.sha256 ?? hashMissing, record.right?.sha256 ?? hashMissing],
      mono: record.left?.sha256 != null,
    },
  ];

  return (
    <div className="min-h-0 flex-1 overflow-auto bg-panel p-4">
      <div className="max-w-[960px]">
        <p className="text-[14px] font-semibold">{headline}</p>
        {detail !== null && <p className="mt-0.5">{detail}</p>}
        <p className="mt-0.5 text-muted">{whyNotText(inspection.left, inspection.right)}</p>

        <table className="mt-4 w-full table-fixed border-collapse">
          <thead>
            <tr className="border-b border-line text-left text-muted">
              <th scope="col" className="w-28 py-1.5 pr-3 font-normal">
                <span className="sr-only">Property</span>
              </th>
              <th scope="col" className="py-1.5 pr-3 font-normal">
                Left
              </th>
              <th scope="col" className="py-1.5 font-normal">
                Right
              </th>
            </tr>
          </thead>
          <tbody>
            {facts.map(({ label, values: [left, right], mono }) => (
              <tr key={label} className="border-b border-line align-top">
                <th scope="row" className="py-1.5 pr-3 text-left font-normal text-muted">
                  {label}
                  {left !== right && <span className="block text-[12px] text-different">Differs</span>}
                </th>
                {[left, right].map((value, i) => (
                  <td
                    key={i}
                    className={`py-1.5 pr-3 break-all ${mono === true ? "selectable font-mono text-[12px]" : "tabular-nums"}`}
                  >
                    {value}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

const size = (entry: EntryInfo | null) => (entry?.size == null ? "—" : formatExactBytes(entry.size));

const hex = (offset: number) => `0x${offset.toString(16).toUpperCase()}`;

function describeDifference(
  { difference }: BinaryInspection,
  record: ResultRecord,
): { headline: string; detail: string | null } {
  switch (difference.kind) {
    case "at":
      return difference.offset === 0
        ? { headline: "The files differ from the first byte", detail: null }
        : {
            headline: `First difference at offset ${formatCount(difference.offset)} (${hex(difference.offset)})`,
            detail: `The first ${formatExactBytes(difference.offset)} are identical.`,
          };
    case "prefix": {
      const longer: Side = difference.longer;
      const shorter = longer === "left" ? "right" : "left";
      const longerSize = (longer === "left" ? record.left : record.right)?.size ?? difference.common;
      return {
        headline: `The ${longer} file starts with the whole ${shorter} file`,
        detail: `All ${formatExactBytes(difference.common)} of the ${shorter} file match; the ${longer} file continues with ${formatBytes(longerSize - difference.common)} more.`,
      };
    }
    case "none":
      return { headline: "No byte differences were found", detail: null };
  }
}

function whyNotText(left: ContentKind, right: ContentKind): string {
  if (left.kind === "binary" && right.kind === "binary") {
    return "Both files contain binary data, so they are compared byte by byte.";
  }
  if (left.kind === "tooLarge" && right.kind === "tooLarge") {
    return `Both files are larger than ${formatBytes(left.limit)}, the limit for line-by-line comparison, so they are compared byte by byte.`;
  }
  const reasons = (["left", "right"] as const).flatMap((side) => {
    const content = side === "left" ? left : right;
    switch (content.kind) {
      case "text":
        return [];
      case "binary":
        return [`The ${side} file contains binary data.`];
      case "unknownEncoding":
        return [`The ${side} file is not UTF-8 or UTF-16 text.`];
      case "tooLarge":
        return [
          `The ${side} file is larger than ${formatBytes(content.limit)}, the limit for line-by-line comparison.`,
        ];
    }
  });
  return [...reasons, "The files are compared byte by byte."].join(" ");
}
