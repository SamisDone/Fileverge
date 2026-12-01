// Typed wrappers around the Tauri commands. The backend owns all comparison logic.
import { Channel, invoke } from "@tauri-apps/api/core";
import type { CommandError } from "../bindings/CommandError";
import type { CompareOptions } from "../bindings/CompareOptions";
import type { ComparisonEvent } from "../bindings/ComparisonEvent";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Inspection } from "../bindings/Inspection";
import type { ResultPage } from "../bindings/ResultPage";
import type { ResultQuery } from "../bindings/ResultQuery";
import type { Side } from "../bindings/Side";

function isCommandError(value: unknown): value is CommandError {
  return typeof value === "object" && value !== null && "kind" in value && typeof value.kind === "string";
}

/** A structured error returned by a backend command. */
export class CommandFailure extends Error {
  constructor(readonly error: CommandError) {
    super(error.kind);
    this.name = "CommandFailure";
  }
}

/** Rejects with a `CommandFailure`, or a plain `Error` if the IPC layer itself failed. */
async function call<T>(command: string, args: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw isCommandError(error) ? new CommandFailure(error) : new Error(String(error));
  }
}

export const inspectLocation = (side: Side, path: string) =>
  call<ComparisonType>("inspect_location", { side, path });

/** Omitting `options` uses the engine defaults. */
export function startComparison(
  left: string,
  right: string,
  options: CompareOptions | null,
  onEvent: (event: ComparisonEvent) => void,
): Promise<string> {
  const channel = new Channel<ComparisonEvent>();
  channel.onmessage = onEvent;
  return call<string>("start_comparison", { left, right, options, onEvent: channel });
}

export const cancelComparison = (id: string) => call<null>("cancel_comparison", { id });

export const queryResults = (id: string, query: ResultQuery, offset: number, limit: number) =>
  call<ResultPage>("query_results", { id, query, offset, limit });

/** Opens the system file manager with the entry selected. */
export const revealEntry = (id: string, index: number, side: Side) =>
  call<null>("reveal_entry", { id, index, side });

/** Reads a differing result's two files again and explains how they differ. */
export const inspectEntry = (id: string, index: number, ticket: number) =>
  call<Inspection>("inspect_entry", { id, index, ticket });

/** Stops inspection `ticket` if it is still running; a newer inspection is left alone. */
export const cancelInspection = (ticket: number) => call<null>("cancel_inspection", { ticket });

export const copyText = (text: string) => call<null>("copy_text", { text });

export const discardComparison = (id: string) => call<null>("discard_comparison", { id });
