// Every user-facing sentence about statuses, reasons and errors lives here.
import type { CommandError } from "../bindings/CommandError";
import type { ComparisonStatus } from "../bindings/ComparisonStatus";
import type { IoProblem } from "../bindings/IoProblem";
import type { Note } from "../bindings/Note";
import type { Reason } from "../bindings/Reason";
import type { SelectionError } from "../bindings/SelectionError";
import type { Side } from "../bindings/Side";
import { CommandFailure } from "./api";

export type StatusTone = "identical" | "different" | "oneSide" | "unable" | "neutral";

export const STATUS: Record<ComparisonStatus, { label: string; tone: StatusTone }> = {
  identical: { label: "Identical", tone: "identical" },
  different: { label: "Different", tone: "different" },
  onlyLeft: { label: "Only left", tone: "oneSide" },
  onlyRight: { label: "Only right", tone: "oneSide" },
  unableToCompare: { label: "Unable to compare", tone: "unable" },
  skipped: { label: "Skipped", tone: "neutral" },
};

const side = (s: Side) => (s === "left" ? "left" : "right");

const PROBLEM: Record<IoProblem, string> = {
  permissionDenied: "permission denied",
  notFound: "disappeared during the comparison",
  inUse: "in use by another program",
  other: "read error",
};

export function describeReason(reason: Reason, status: ComparisonStatus): string {
  switch (reason.kind) {
    case "contentVerified":
      return "Same content (SHA-256 verified)";
    case "sizeDiffers":
      return "Different size";
    case "contentDiffers":
      return "Same size, different content";
    case "kindDiffers":
      return "File on one side, folder on the other";
    case "missing":
      return status === "onlyLeft" ? "Not in the right location" : "Not in the left location";
    case "io": {
      const detail = reason.problem === "other" ? `: ${reason.message}` : "";
      return `Could not read the ${side(reason.side)} file — ${PROBLEM[reason.problem]}${detail}`;
    }
    case "folderUnreadable":
      return `The ${side(reason.side)} folder could not be listed — ${PROBLEM[reason.problem]}`;
    case "changedDuringComparison":
      return `The ${side(reason.side)} file changed while it was being compared`;
    case "caseCollision":
      return `Several ${side(reason.side)} names differ only by letter case`;
    case "cancelled":
      return "Not checked — the comparison was cancelled";
    case "symlink":
      return "Symbolic link — not followed";
    case "specialEntry":
      return "Special system entry — not compared";
  }
}

export function describeNote(note: Note): string {
  switch (note.kind) {
    case "modifiedTimeDiffers":
      return "Modification times differ";
    case "nameCaseDiffers":
      return `Spelled “${note.rightName}” on the right`;
    case "caseOnlyCounterpart":
      return `Differs only in letter case from “${note.otherPath}”`;
  }
}

export function describeSelectionError(error: SelectionError): string {
  switch (error.kind) {
    case "empty":
      return `Choose a ${side(error.side)} location.`;
    case "notAbsolute":
      return `The ${side(error.side)} path must be a full path.`;
    case "notFound":
      return `The ${side(error.side)} location does not exist.`;
    case "unreadable":
      return `The ${side(error.side)} location cannot be opened: ${PROBLEM[error.problem]}.`;
    case "unsupported":
      return `The ${side(error.side)} location is neither a file nor a folder.`;
    case "kindMismatch":
      return "Choose two files or two folders. A file cannot be compared with a folder.";
    case "samePath":
      return "Both sides point to the same location.";
  }
}

export function describeError(error: unknown): string {
  if (!(error instanceof CommandFailure)) return error instanceof Error ? error.message : String(error);
  const commandError: CommandError = error.error;
  switch (commandError.kind) {
    case "selection":
      return describeSelectionError(commandError.error);
    case "unknownComparison":
      return "This comparison is no longer available.";
    case "stillRunning":
      return "The comparison is still running.";
    case "noEntry":
      return "That side has no file or folder for this result.";
    case "system":
      return commandError.message;
    case "internal":
      return `Something went wrong: ${commandError.message}`;
  }
}
