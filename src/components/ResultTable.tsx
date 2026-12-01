import type { ResultPage } from "../bindings/ResultPage";
import type { ResultRecord } from "../bindings/ResultRecord";
import { STATUS, describeNote, describeReason } from "../lib/describe";
import { formatBytes, formatCount, formatTimestamp } from "../lib/format";
import { StatusIcon } from "./StatusIcon";

const size = (bytes: number | null | undefined) => (bytes == null ? "—" : formatBytes(bytes));

function Row({ record }: { record: ResultRecord }) {
  const { label, tone } = STATUS[record.status];
  const isFolder = [record.left, record.right].every((e) => e === null || e.kind === "directory");
  const details = [describeReason(record.reason, record.status), ...record.notes.map(describeNote)].join(
    " · ",
  );
  return (
    <tr className="border-b border-line align-top hover:bg-sunken">
      <td className="whitespace-nowrap px-3 py-1">
        <span className="flex items-center gap-1.5">
          <StatusIcon tone={tone} side={record.status === "onlyRight" ? "right" : "left"} />
          {label}
        </span>
      </td>
      <td className="selectable px-3 py-1 font-mono text-[12px] break-all">
        {record.relativePath}
        {isFolder && <span className="text-muted">/</span>}
      </td>
      <td className="whitespace-nowrap px-3 py-1 text-right tabular-nums">{size(record.left?.size)}</td>
      <td className="whitespace-nowrap px-3 py-1 text-right tabular-nums">{size(record.right?.size)}</td>
      <td className="whitespace-nowrap px-3 py-1 tabular-nums text-muted">
        {formatTimestamp(record.left?.modifiedMs ?? null)}
      </td>
      <td className="whitespace-nowrap px-3 py-1 tabular-nums text-muted">
        {formatTimestamp(record.right?.modifiedMs ?? null)}
      </td>
      <td className="px-3 py-1 text-muted">{details}</td>
    </tr>
  );
}

/** Interim results list: shows the first page. Virtualised sorting and filtering arrive in Phase 2. */
export function ResultTable({ page }: { page: ResultPage }) {
  if (page.total === 0) {
    return <p className="p-4 text-muted">No files or folders were found in either location.</p>;
  }
  return (
    <div className="min-h-0 flex-1 overflow-auto">
      <table className="w-full border-collapse text-left">
        <thead className="sticky top-0 bg-panel shadow-[inset_0_-1px_0_var(--line)]">
          <tr className="text-muted">
            <th className="px-3 py-1.5 font-normal">Status</th>
            <th className="px-3 py-1.5 font-normal">Path</th>
            <th className="px-3 py-1.5 text-right font-normal">Left size</th>
            <th className="px-3 py-1.5 text-right font-normal">Right size</th>
            <th className="px-3 py-1.5 font-normal">Left modified</th>
            <th className="px-3 py-1.5 font-normal">Right modified</th>
            <th className="px-3 py-1.5 font-normal">Details</th>
          </tr>
        </thead>
        <tbody>
          {page.records.map((record, index) => (
            // Paths alone are not unique: case collisions list the same path once per side.
            <Row key={index} record={record} />
          ))}
        </tbody>
      </table>
      {page.records.length < page.total && (
        <p className="px-3 py-2 text-muted tabular-nums">
          Showing the first {formatCount(page.records.length)} of {formatCount(page.total)} results.
        </p>
      )}
    </div>
  );
}
