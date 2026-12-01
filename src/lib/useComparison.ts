import { useCallback, useRef, useState } from "react";
import type { CompareOptions } from "../bindings/CompareOptions";
import type { ComparisonEvent } from "../bindings/ComparisonEvent";
import type { ComparisonInfo } from "../bindings/ComparisonInfo";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Progress } from "../bindings/Progress";
import { cancelComparison, discardComparison, startComparison } from "./api";
import { describeError, describeSelectionError } from "./describe";

/** Everything needed to run a comparison, or run it again. */
export interface Setup {
  left: string;
  right: string;
  type: ComparisonType;
  options: CompareOptions;
}

export type Run = Setup &
  (
    | { phase: "running"; startedAt: number; progress: Progress | null; cancelling: boolean }
    | {
        phase: "finished";
        info: ComparisonInfo;
        /** Opened from history: the results describe the files as they were back then. */
        fromHistory: boolean;
        /** Why the results could not be added to history, if they could not. */
        historyProblem: string | null;
      }
  );

export const setupOf = (info: ComparisonInfo): Setup => ({
  left: info.leftRoot,
  right: info.rightRoot,
  type: info.comparisonType,
  options: info.options,
});

/**
 * Owns the lifecycle of the comparison on screen: start, progress, cancel, finish, or one opened
 * from history. Only one is kept in memory; showing another discards the previous one.
 */
export function useComparison(onRejected: (message: string) => void) {
  const [run, setRun] = useState<Run | null>(null);
  const runId = useRef<Promise<string> | null>(null);
  const finishedId = useRef<string | null>(null);

  const forgetFinished = useCallback((keep?: string) => {
    if (finishedId.current !== null && finishedId.current !== keep)
      void discardComparison(finishedId.current);
    finishedId.current = null;
  }, []);

  const start = useCallback(
    (setup: Setup) => {
      forgetFinished();
      setRun({ ...setup, phase: "running", startedAt: Date.now(), progress: null, cancelling: false });

      const reject = (message: string) => {
        setRun(null);
        onRejected(message);
      };
      const onEvent = (event: ComparisonEvent) => {
        switch (event.event) {
          case "progress":
            setRun((r) => (r?.phase === "running" ? { ...r, progress: event.progress } : r));
            break;
          case "rejected":
            reject(describeSelectionError(event.error));
            break;
          case "finished":
            void id.then((finished) => {
              finishedId.current = finished;
              setRun((r) =>
                r === null
                  ? r
                  : {
                      ...setup,
                      phase: "finished",
                      info: event.info,
                      fromHistory: false,
                      historyProblem: null,
                    },
              );
            });
            break;
          case "notSaved":
            // Registered after the "finished" handler on the same promise, so it runs after it.
            void id.then((finished) => {
              setRun((r) =>
                r?.phase === "finished" && r.info.id === finished
                  ? { ...r, historyProblem: event.message }
                  : r,
              );
            });
            break;
        }
      };

      const id = startComparison(setup.left, setup.right, setup.options, onEvent);
      runId.current = id;
      id.catch((error: unknown) => {
        reject(describeError(error));
      });
    },
    [onRejected, forgetFinished],
  );

  /** Shows a comparison loaded from history. Not while one is running. */
  const show = useCallback(
    (info: ComparisonInfo) => {
      forgetFinished(info.id);
      finishedId.current = info.id;
      runId.current = null;
      setRun({ ...setupOf(info), phase: "finished", info, fromHistory: true, historyProblem: null });
    },
    [forgetFinished],
  );

  const cancel = useCallback(async () => {
    const id = await runId.current?.catch(() => null);
    if (id == null) return;
    setRun((r) => (r?.phase === "running" ? { ...r, cancelling: true } : r));
    await cancelComparison(id).catch(() => undefined); // Already finished: the finished event follows.
  }, []);

  return { run, start, show, cancel };
}
