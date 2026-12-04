import { ask } from "@tauri-apps/plugin-dialog";
import { useCallback, useEffect, useState } from "react";
import type { ComparisonInfo } from "../bindings/ComparisonInfo";
import type { HistoryList } from "../bindings/HistoryList";
import { clearHistory, deleteHistory, listHistory, openHistory } from "../lib/api";
import { PRESET, describeError } from "../lib/describe";
import { formatBytes, formatCount, formatTimestamp } from "../lib/format";
import { StatusIcon, toneClass } from "./StatusIcon";

interface Props {
  /** A comparison is running; saved ones cannot be opened or rerun until it ends. */
  busy: boolean;
  /** An update is being installed; Fileverge restarts when it is done. */
  installing: boolean;
  /** Comparisons kept, from Settings. */
  limit: number;
  onOpen: (info: ComparisonInfo) => void;
  onRerun: (info: ComparisonInfo) => void;
  onSettings: () => void;
}

const buttonClass =
  "h-7 rounded border border-line-strong bg-panel px-2.5 hover:bg-sunken disabled:opacity-40";

/** Previous comparisons (PRD §10, FR-11). Saved results are shown as saved, never as current. */
export function History({ busy, installing, limit, onOpen, onRerun, onSettings }: Props) {
  const [list, setList] = useState<HistoryList | null>(null);
  const [error, setError] = useState<string | null>(null);

  const reload = useCallback(() => {
    listHistory().then(
      (loaded) => {
        setList(loaded);
        setError(null);
      },
      (e: unknown) => {
        setError(describeError(e));
      },
    );
  }, []);
  useEffect(reload, [reload]);

  const act = (work: Promise<unknown>) => {
    work.then(reload, (e: unknown) => {
      setError(describeError(e));
    });
  };

  const open = (info: ComparisonInfo) => {
    openHistory(info.id).then(onOpen, (e: unknown) => {
      setError(`Could not open “${info.title}”: ${describeError(e)}`);
    });
  };

  const clear = async () => {
    const count = list?.entries.length ?? 0;
    const confirmed = await ask(
      `Remove ${count === 1 ? "the saved comparison" : `all ${formatCount(count)} saved comparisons`} and their results? This cannot be undone. Your files are not affected.`,
      { title: "Clear history", kind: "warning", okLabel: "Clear history", cancelLabel: "Keep" },
    );
    if (confirmed) act(clearHistory());
  };

  const entries = list?.entries ?? [];
  return (
    <main className="min-h-0 flex-1 overflow-auto px-4 pt-6 pb-8">
      <div className="mx-auto w-full max-w-[1100px]">
        <div className="flex flex-wrap items-end gap-x-4 gap-y-2">
          <div className="min-w-0 flex-1">
            <h1 className="text-[15px] font-semibold">History</h1>
            <p className="mt-0.5 text-muted">
              {list === null
                ? "Loading…"
                : `${formatCount(entries.length)} saved ${entries.length === 1 ? "comparison" : "comparisons"} · ${formatBytes(list.bytes)} on disk · the newest ${formatCount(limit)} are kept`}
              {" · "}
              <button
                type="button"
                onClick={onSettings}
                className="text-accent underline-offset-2 hover:underline"
              >
                Change
              </button>
            </p>
          </div>
          <button
            type="button"
            onClick={() => {
              void clear();
            }}
            disabled={entries.length === 0}
            className={buttonClass}
          >
            Clear history
          </button>
        </div>

        {error !== null && (
          <p role="alert" className="mt-3 text-unable">
            {error}
          </p>
        )}
        {busy && entries.length > 0 && (
          <p className="mt-3 text-muted">
            {installing
              ? "Fileverge is installing an update and will restart."
              : "A comparison is running. Saved comparisons can be opened when it finishes."}
          </p>
        )}

        {list !== null && entries.length === 0 ? (
          <p className="mt-6 text-muted">
            Comparisons you run are saved here, with their results, so you can open, export or repeat them
            later.
          </p>
        ) : (
          <ul aria-label="Saved comparisons" className="mt-4 border-t border-line">
            {entries.map((info) => (
              <Entry
                key={info.id}
                info={info}
                busy={busy}
                onOpen={() => {
                  open(info);
                }}
                onRerun={() => {
                  onRerun(info);
                }}
                onDelete={() => {
                  act(deleteHistory(info.id));
                }}
              />
            ))}
          </ul>
        )}
      </div>
    </main>
  );
}

function Entry({
  info,
  busy,
  onOpen,
  onRerun,
  onDelete,
}: {
  info: ComparisonInfo;
  busy: boolean;
  onOpen: () => void;
  onRerun: () => void;
  onDelete: () => void;
}) {
  const { verdict } = info;
  return (
    <li className="flex flex-wrap items-start gap-x-4 gap-y-2 border-b border-line py-3">
      <div className="min-w-0 flex-1 basis-[420px]">
        <p className="flex items-center gap-1.5">
          <StatusIcon tone={verdict.tone} />
          <span className="truncate font-semibold">{info.title}</span>
        </p>
        <p className="text-muted tabular-nums">
          {formatTimestamp(info.startedAtMs)} · {PRESET[info.options.preset].label} ·{" "}
          {info.comparisonType === "folder" ? "two folders" : "two files"}
        </p>
        <p className={`mt-1 ${toneClass(verdict.tone)}`}>{verdict.text}</p>
        <dl className="mt-1 grid grid-cols-[auto_minmax(0,1fr)] gap-x-2 text-muted">
          <dt>Left</dt>
          <dd className="selectable truncate font-mono text-[12px] leading-[19px]" title={info.leftRoot}>
            {info.leftRoot}
          </dd>
          <dt>Right</dt>
          <dd className="selectable truncate font-mono text-[12px] leading-[19px]" title={info.rightRoot}>
            {info.rightRoot}
          </dd>
        </dl>
      </div>
      <div className="flex shrink-0 gap-1.5">
        <button
          type="button"
          onClick={onOpen}
          disabled={busy}
          title="Show the saved results"
          className={buttonClass}
        >
          Open
        </button>
        <button
          type="button"
          onClick={onRerun}
          disabled={busy}
          title="Compare these locations again with the same settings"
          className={buttonClass}
        >
          Compare again
        </button>
        <button type="button" onClick={onDelete} title="Remove from history" className={buttonClass}>
          Delete
        </button>
      </div>
    </li>
  );
}
