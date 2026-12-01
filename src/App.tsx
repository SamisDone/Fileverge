import { useCallback, useEffect, useRef, useState } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type { ComparisonEvent } from "./bindings/ComparisonEvent";
import type { Progress } from "./bindings/Progress";
import type { ResultPage } from "./bindings/ResultPage";
import type { Side } from "./bindings/Side";
import { EMPTY_LOCATION, LocationField, type Location } from "./components/LocationField";
import { ResultSummary } from "./components/ResultSummary";
import { ResultTable } from "./components/ResultTable";
import { RunProgress } from "./components/RunProgress";
import { cancelComparison, discardComparison, getResults, inspectLocation, startComparison } from "./lib/api";
import { describeError, describeSelectionError } from "./lib/describe";

type Finished = Extract<ComparisonEvent, { event: "finished" }>;

type Run =
  | { phase: "idle" }
  | { phase: "running"; progress: Progress | null; cancelling: boolean }
  | { phase: "finished"; id: string; finished: Finished; page: ResultPage | null }
  | { phase: "error"; message: string };

const RESULT_PAGE_SIZE = 1000;

export function App() {
  const [left, setLeft] = useState<Location>(EMPTY_LOCATION);
  const [right, setRight] = useState<Location>(EMPTY_LOCATION);
  const [run, setRun] = useState<Run>({ phase: "idle" });
  const [dropSide, setDropSide] = useState<Side | null>(null);
  const runId = useRef<Promise<string> | null>(null);
  const leftRef = useRef<HTMLDivElement>(null);
  const rightRef = useRef<HTMLDivElement>(null);
  const running = run.phase === "running";

  const setLocation = useCallback((side: Side, path: string) => {
    const set = side === "left" ? setLeft : setRight;
    set({ path, kind: null, error: null });
    if (path.trim() === "") return;
    inspectLocation(side, path.trim()).then(
      (kind) => {
        set((current) => (current.path === path ? { path, kind, error: null } : current));
      },
      (error: unknown) => {
        set((current) =>
          current.path === path ? { path, kind: null, error: describeError(error) } : current,
        );
      },
    );
  }, []);

  // Dropping onto either field fills that side; dropping two items fills both.
  useEffect(() => {
    const sideAt = (x: number, y: number): Side | null => {
      for (const [side, ref] of [
        ["left", leftRef],
        ["right", rightRef],
      ] as const) {
        const box = ref.current?.getBoundingClientRect();
        if (box && x >= box.left && x <= box.right && y >= box.top && y <= box.bottom) return side;
      }
      return null;
    };
    const unlisten = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "leave") {
        setDropSide(null);
        return;
      }
      const scale = window.devicePixelRatio;
      const side = sideAt(payload.position.x / scale, payload.position.y / scale);
      if (payload.type !== "drop") {
        setDropSide(side);
        return;
      }
      setDropSide(null);
      const [first, second] = payload.paths;
      if (first === undefined) return;
      if (second !== undefined) {
        setLocation("left", first);
        setLocation("right", second);
      } else if (side !== null) {
        setLocation(side, first);
      }
    });
    return () => {
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, [setLocation]);

  function swap() {
    setLeft(right);
    setRight(left);
  }

  async function start() {
    const previous = run.phase === "finished" ? run.id : null;
    if (previous !== null) void discardComparison(previous);
    setRun({ phase: "running", progress: null, cancelling: false });

    const onEvent = (event: ComparisonEvent) => {
      switch (event.event) {
        case "progress":
          setRun((r) => (r.phase === "running" ? { ...r, progress: event.progress } : r));
          break;
        case "rejected":
          setRun({ phase: "error", message: describeSelectionError(event.error) });
          break;
        case "finished":
          void runId.current?.then(async (id) => {
            setRun({ phase: "finished", id, finished: event, page: null });
            const page = await getResults(id, 0, RESULT_PAGE_SIZE);
            setRun((r) => (r.phase === "finished" && r.id === id ? { ...r, page } : r));
          });
          break;
      }
    };

    runId.current = startComparison(left.path.trim(), right.path.trim(), null, onEvent);
    try {
      await runId.current;
    } catch (error) {
      setRun({ phase: "error", message: describeError(error) });
    }
  }

  async function cancel() {
    const id = await runId.current;
    if (id === null) return;
    setRun((r) => (r.phase === "running" ? { ...r, cancelling: true } : r));
    await cancelComparison(id).catch(() => undefined); // Already finished: the finished event follows.
  }

  const canStart = !running && left.kind !== null && right.kind !== null && left.kind === right.kind;
  const mismatch = left.kind !== null && right.kind !== null && left.kind !== right.kind;

  return (
    <div className="flex h-full flex-col">
      <header className="flex h-10 shrink-0 items-center gap-3 border-b border-line bg-panel px-4">
        <span className="font-semibold tracking-tight">Fileverge</span>
        <span className="text-muted">New comparison</span>
      </header>

      <section aria-label="Locations" className="shrink-0 border-b border-line bg-panel px-4 py-3">
        <div className="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-2">
          <LocationField
            ref={leftRef}
            side="left"
            location={left}
            dropActive={dropSide === "left"}
            disabled={running}
            onChange={(path) => {
              setLocation("left", path);
            }}
          />
          <button
            type="button"
            onClick={swap}
            disabled={running}
            title="Swap left and right"
            aria-label="Swap left and right"
            className="flex h-8 w-8 items-center justify-center rounded border border-line-strong text-muted hover:bg-sunken hover:text-text disabled:opacity-50"
          >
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
            >
              <path d="M2 5h11M10 2l3 3-3 3M14 11H3M6 8l-3 3 3 3" />
            </svg>
          </button>
          <LocationField
            ref={rightRef}
            side="right"
            location={right}
            dropActive={dropSide === "right"}
            disabled={running}
            onChange={(path) => {
              setLocation("right", path);
            }}
          />
        </div>

        <div className="mt-3 flex min-h-7 items-center gap-3">
          {running ? (
            <button
              type="button"
              onClick={() => void cancel()}
              disabled={run.cancelling}
              className="h-7 shrink-0 rounded border border-line-strong bg-panel px-3 hover:bg-sunken disabled:opacity-50"
            >
              {run.cancelling ? "Cancelling…" : "Cancel"}
            </button>
          ) : (
            <button
              type="button"
              onClick={() => void start()}
              disabled={!canStart}
              className="h-7 shrink-0 rounded bg-accent px-3 font-semibold text-accent-text hover:brightness-110 disabled:opacity-40"
            >
              Compare
            </button>
          )}
          {running && <RunProgress progress={run.progress} />}
          {mismatch && !running && (
            <span className="text-unable">
              Choose two files or two folders. A file cannot be compared with a folder.
            </span>
          )}
          {run.phase === "error" && <span className="text-unable">{run.message}</span>}
        </div>
      </section>

      <main className="flex min-h-0 flex-1 flex-col">
        {run.phase === "finished" ? (
          <>
            <ResultSummary
              outcome={run.finished.outcome}
              summary={run.finished.summary}
              durationMs={run.finished.durationMs}
            />
            {run.page === null ? (
              <p className="p-4 text-muted">Loading results…</p>
            ) : (
              <ResultTable page={run.page} />
            )}
          </>
        ) : (
          !running && (
            <p className="p-4 text-muted">
              Choose two folders or two files. Fileverge only reads them; nothing is changed, moved or
              deleted.
            </p>
          )
        )}
      </main>
    </div>
  );
}
