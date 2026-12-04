// User-facing sentences about statuses and errors. Sentences explaining a result or a whole
// comparison come from the engine (`reasonText`, `noteTexts`, `verdict`), so reports match the screen.
import type { CommandError } from "../bindings/CommandError";
import type { ComparisonStatus } from "../bindings/ComparisonStatus";
import type { ContentKind } from "../bindings/ContentKind";
import type { InspectError } from "../bindings/InspectError";
import type { IoProblem } from "../bindings/IoProblem";
import type { LineEndings } from "../bindings/LineEndings";
import type { Preset } from "../bindings/Preset";
import type { SelectionError } from "../bindings/SelectionError";
import type { Side } from "../bindings/Side";
import type { TextEncoding } from "../bindings/TextEncoding";
import { CommandFailure } from "./api";
import { formatBytes } from "./format";

export type StatusTone = "identical" | "different" | "oneSide" | "unable" | "neutral";

export const STATUS: Record<ComparisonStatus, { label: string; tone: StatusTone }> = {
  identical: { label: "Identical", tone: "identical" },
  different: { label: "Different", tone: "different" },
  onlyLeft: { label: "Only left", tone: "oneSide" },
  onlyRight: { label: "Only right", tone: "oneSide" },
  unableToCompare: { label: "Unable to compare", tone: "unable" },
  skipped: { label: "Skipped", tone: "neutral" },
  excluded: { label: "Excluded", tone: "neutral" },
};

export const PRESET: Record<Preset, { label: string; description: string }> = {
  general: { label: "General", description: "Compares every file in both locations." },
  backup: {
    label: "Backup verification",
    description:
      "Left is the original, right is the backup. Files missing from the backup are what matter; extra files in the backup are listed but are not a failure.",
  },
  developer: {
    label: "Developer project",
    description: "Leaves out version control data, dependencies and build output.",
  },
};

export const PRESET_OPTIONS = (["general", "backup", "developer"] as const).map((value) => ({
  value,
  label: PRESET[value].label,
}));

const side = (s: Side) => (s === "left" ? "left" : "right");

const PROBLEM: Record<IoProblem, string> = {
  permissionDenied: "permission denied",
  notFound: "disappeared during the comparison",
  inUse: "in use by another program",
  other: "read error",
};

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
    case "inspect":
      return describeInspectError(commandError.error);
    case "storage":
      return commandError.message;
    case "reportInsideComparedFolder":
      return `Choose a folder outside the ${side(commandError.side)} location. Saving the report there would change the folder being compared.`;
    case "update":
      return commandError.message;
    case "system":
      return commandError.message;
    case "internal":
      return `Something went wrong: ${commandError.message}`;
  }
}

export function describeInspectError(error: InspectError): string {
  switch (error.kind) {
    case "notInspectable":
      return "Only two files with different contents can be compared line by line.";
    case "changed":
      return `The ${side(error.side)} file has changed since the comparison. Compare again to see its current state.`;
    case "io": {
      const detail = error.problem === "other" ? `: ${error.message}` : "";
      return `Could not read the ${side(error.side)} file — ${PROBLEM[error.problem]}${detail}`;
    }
    case "cancelled":
      return "Reading the files was stopped.";
  }
}

export const ENCODING: Record<TextEncoding, string> = {
  utf8: "UTF-8",
  utf8Bom: "UTF-8 with BOM",
  utf16Le: "UTF-16 LE",
  utf16Be: "UTF-16 BE",
};

export const LINE_ENDINGS: Record<LineEndings, string> = {
  none: "no line breaks",
  lf: "LF",
  crLf: "CRLF",
  cr: "CR",
  mixed: "mixed line breaks",
};

export function describeContent(content: ContentKind): string {
  switch (content.kind) {
    case "text":
      return `Text (${ENCODING[content.encoding]})`;
    case "binary":
      return "Binary data";
    case "unknownEncoding":
      return "Not UTF-8 or UTF-16 text";
    case "tooLarge":
      return `Over ${formatBytes(content.limit)}, not read as text`;
  }
}
