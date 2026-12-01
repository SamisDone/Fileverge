import { useCallback, useRef, useState } from "react";
import type { ComparisonEvent } from "../bindings/ComparisonEvent";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Progress } from "../bindings/Progress";
import { cancelComparison, discardComparison, startComparison } from "./api";
import { describeError, describeSelectionError } from "./describe";

export type Finished = Extract<ComparisonEvent, { event: "finished" }>;

interface Locations {
  left: string;
  right: string;
  type: ComparisonType;
}

export type Run = Locations &
  (
    | { phase: "running"; startedAt: number; progress: Progress | null; cancelling: boolean }
    | { phase: "finished"; id: string; finished: Finished }
  );

/**
 * Owns the lifecycle of the current comparison: start, progress, cancel, finish.
 * Only one comparison is kept; starting another discards the previous one.
 */
export function useComparison(onRejected: (message: string) => void) {
  const [run, setRun] = useState<Run | null>(null);
  const runId = useRef<Promise<string> | null>(null);
  const finishedId = useRef<string | null>(null);

  const start = useCallback(
    (locations: Locations) => {
      if (finishedId.current !== null) void discardComparison(finishedId.current);
      finishedId.current = null;
      setRun({ ...locations, phase: "running", startedAt: Date.now(), progress: null, cancelling: false });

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
                r === null ? r : { ...locations, phase: "finished", id: finished, finished: event },
              );
            });
            break;
        }
      };

      const id = startComparison(locations.left, locations.right, null, onEvent);
      runId.current = id;
      id.catch((error: unknown) => {
        reject(describeError(error));
      });
    },
    [onRejected],
  );

  const cancel = useCallback(async () => {
    const id = await runId.current?.catch(() => null);
    if (id == null) return;
    setRun((r) => (r?.phase === "running" ? { ...r, cancelling: true } : r));
    await cancelComparison(id).catch(() => undefined); // Already finished: the finished event follows.
  }, []);

  return { run, start, cancel };
}
