import type { EntryInfo } from "../bindings/EntryInfo";
import type { EntryKind } from "../bindings/EntryKind";
import type { ResultRow } from "../bindings/ResultRow";
import type { Side } from "../bindings/Side";
import { STATUS } from "../lib/describe";
import { formatExactBytes, formatTimestamp } from "../lib/format";
import { isFolder, splitPath } from "./ResultTable";
import { StatusIcon, toneClass } from "./StatusIcon";

const KIND: Record<EntryKind, string> = {
  file: "File",
  directory: "Folder",
  symlink: "Symbolic link",
  other: "Special system entry",
  unknown: "Unknown (details could not be read)",
};

interface Props {
  row: ResultRow | null;
  /** Opens the contents of a result whose two files differ. */
  onInspect: (row: ResultRow) => void;
  onReveal: (row: ResultRow, side: Side) => void;
  onCopy: (text: string, what: string) => void;
  onClose: () => void;
}

/** Everything known about one result (PRD §9.3). File contents open in their own view. */
export function DetailsPanel({ row, onInspect, onReveal, onCopy, onClose }: Props) {
  return (
    <aside aria-label="Details" className="flex h-full min-w-0 flex-col bg-panel">
      <div className="flex h-9 shrink-0 items-center justify-between border-b border-line px-3">
        <h2 className="font-semibold">Details</h2>
        <button
          type="button"
          onClick={onClose}
          title="Close details"
          aria-label="Close details"
          className="flex h-7 w-7 items-center justify-center rounded text-muted hover:bg-sunken hover:text-text"
        >
          <svg
            viewBox="0 0 16 16"
            width="12"
            height="12"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            strokeLinecap="round"
            aria-hidden="true"
          >
            <path d="M4 4l8 8M12 4l-8 8" />
          </svg>
        </button>
      </div>
      {row === null ? (
        <p className="p-3 text-muted">Select a result to see its details.</p>
      ) : (
        <RowDetails row={row} onInspect={onInspect} onReveal={onReveal} onCopy={onCopy} />
      )}
    </aside>
  );
}

function RowDetails({
  row,
  onInspect,
  onReveal,
  onCopy,
}: { row: ResultRow } & Pick<Props, "onInspect" | "onReveal" | "onCopy">) {
  const { record } = row;
  const { label, tone } = STATUS[record.status];
  const { name, folder } = splitPath(record.relativePath);
  const sameHash =
    record.left?.sha256 != null && record.right?.sha256 != null && record.left.sha256 === record.right.sha256;
  const noHash =
    record.reason.kind === "sizeDiffers"
      ? "Not needed: the sizes differ"
      : record.status === "excluded"
        ? "Not computed: excluded by a rule"
        : "Not computed";

  return (
    <div className="min-h-0 flex-1 overflow-auto p-3">
      <p className="selectable text-[14px] font-semibold break-all">
        {name}
        {isFolder(row) && <span className="text-muted">/</span>}
      </p>
      {folder !== "" && <p className="selectable font-mono text-[12px] break-all text-muted">{folder}</p>}

      <p className={`mt-3 flex items-center gap-1.5 font-semibold ${toneClass(tone)}`}>
        <StatusIcon tone={tone} side={record.status === "onlyRight" ? "right" : "left"} />
        {label}
      </p>
      <p className="mt-0.5">{row.reasonText}</p>
      {record.reason.kind === "io" || record.reason.kind === "folderUnreadable" ? (
        <p className="selectable mt-0.5 text-muted">System message: {record.reason.message}</p>
      ) : null}
      {row.noteTexts.length > 0 && (
        <ul className="mt-1.5 list-disc pl-5 text-muted">
          {row.noteTexts.map((note, i) => (
            <li key={i}>{note}</li>
          ))}
        </ul>
      )}
      {row.inspectable && (
        <button
          type="button"
          title="Show how the contents differ (Enter)"
          onClick={() => {
            onInspect(row);
          }}
          className="mt-2.5 h-7 rounded border border-accent bg-accent px-2.5 text-accent-text hover:opacity-90"
        >
          Compare contents
        </button>
      )}

      <SideDetails
        side="left"
        entry={record.left}
        path={row.leftPath}
        hashMatches={sameHash}
        noHash={noHash}
        onReveal={() => {
          onReveal(row, "left");
        }}
        onCopy={onCopy}
      />
      <SideDetails
        side="right"
        entry={record.right}
        path={row.rightPath}
        hashMatches={sameHash}
        noHash={noHash}
        onReveal={() => {
          onReveal(row, "right");
        }}
        onCopy={onCopy}
      />
    </div>
  );
}

const actionClass = "h-7 rounded border border-line-strong bg-panel px-2.5 hover:bg-sunken";

function SideDetails({
  side,
  entry,
  path,
  hashMatches,
  noHash,
  onReveal,
  onCopy,
}: {
  side: Side;
  entry: EntryInfo | null;
  path: string | null;
  hashMatches: boolean;
  noHash: string;
  onReveal: () => void;
  onCopy: (text: string, what: string) => void;
}) {
  const title = side === "left" ? "Left" : "Right";
  return (
    <section aria-label={title} className="mt-4 border-t border-line pt-3">
      <h3 className="font-semibold">{title}</h3>
      {entry === null || path === null ? (
        <p className="mt-1 text-muted">Not present in the {side} location.</p>
      ) : (
        <>
          <dl className="mt-1.5 grid grid-cols-[88px_minmax(0,1fr)] gap-x-2 gap-y-1">
            <dt className="text-muted">Path</dt>
            <dd className="selectable font-mono text-[12px] break-all">{path}</dd>
            <dt className="text-muted">Type</dt>
            <dd>{KIND[entry.kind]}</dd>
            {entry.size !== null && (
              <>
                <dt className="text-muted">Size</dt>
                <dd className="tabular-nums">{formatExactBytes(entry.size)}</dd>
              </>
            )}
            <dt className="text-muted">Modified</dt>
            <dd className="tabular-nums">{formatTimestamp(entry.modifiedMs)}</dd>
            {entry.kind === "file" && (
              <>
                <dt className="text-muted">SHA-256</dt>
                <dd
                  className={
                    entry.sha256 === null ? "text-muted" : "selectable font-mono text-[12px] break-all"
                  }
                >
                  {entry.sha256 ?? noHash}
                  {entry.sha256 !== null && hashMatches && (
                    <span className="ml-1 font-sans text-[13px] text-identical">(matches)</span>
                  )}
                </dd>
              </>
            )}
          </dl>
          <div className="mt-2 flex flex-wrap gap-1.5">
            <button type="button" className={actionClass} onClick={onReveal}>
              Show in folder
            </button>
            <button
              type="button"
              className={actionClass}
              onClick={() => {
                onCopy(path, `${side} path`);
              }}
            >
              Copy path
            </button>
          </div>
        </>
      )}
    </section>
  );
}
