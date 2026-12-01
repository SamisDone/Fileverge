import { useEffect, useState } from "react";
import type { Inspection } from "../bindings/Inspection";
import { CommandFailure, cancelInspection, inspectEntry } from "./api";
import { describeError } from "./describe";

export type InspectionState =
  { status: "loading" } | { status: "ready"; inspection: Inspection } | { status: "failed"; message: string };

let nextTicket = 1;

const isCancelled = (error: unknown) =>
  error instanceof CommandFailure && error.error.kind === "inspect" && error.error.error.kind === "cancelled";

/**
 * Inspects one result's files. Leaving the result (or the view) stops the read in the backend,
 * so a large file does not keep the disk busy after the user has moved on.
 */
export function useInspection(id: string, index: number): InspectionState & { retry: () => void } {
  const [attempt, setAttempt] = useState(0);
  const key = `${id}:${index}:${attempt}`;
  const [settled, setSettled] = useState<{ key: string; state: InspectionState } | null>(null);

  useEffect(() => {
    const ticket = nextTicket++;
    let live = true;
    inspectEntry(id, index, ticket).then(
      (inspection) => {
        if (live) setSettled({ key, state: { status: "ready", inspection } });
      },
      (error: unknown) => {
        if (live && !isCancelled(error)) {
          setSettled({ key, state: { status: "failed", message: describeError(error) } });
        }
      },
    );
    return () => {
      live = false;
      cancelInspection(ticket).catch(() => {
        // Nothing to stop if it already finished.
      });
    };
  }, [id, index, key]);

  const state: InspectionState = settled?.key === key ? settled.state : { status: "loading" };
  return {
    ...state,
    retry: () => {
      setAttempt((n) => n + 1);
    },
  };
}
