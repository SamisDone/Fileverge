import { LogicalPosition } from "@tauri-apps/api/dpi";
import { Menu } from "@tauri-apps/api/menu";
import { save } from "@tauri-apps/plugin-dialog";
import type { ComparisonInfo } from "../bindings/ComparisonInfo";
import type { ReportFormat } from "../bindings/ReportFormat";
import { exportReport } from "./api";

const FORMATS: Record<ReportFormat, { extension: string; filter: string; done: string }> = {
  html: { extension: "html", filter: "HTML report", done: "HTML report" },
  csv: { extension: "csv", filter: "CSV spreadsheet", done: "CSV spreadsheet" },
};

/** e.g. "Photos and Backup 2026-12-01.html"; an unfinished run says so in the name. */
function suggestedName(info: ComparisonInfo, format: ReportFormat) {
  const date = new Date(info.startedAtMs);
  const pad = (n: number) => String(n).padStart(2, "0");
  const day = `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
  const title = info.title.replace(/[\\/:*?"<>|]+/g, "-").trim();
  const incomplete = info.outcome.kind === "completed" ? "" : " (incomplete)";
  return `${title} ${day}${incomplete}.${FORMATS[format].extension}`;
}

/**
 * Asks where to save, then has the backend write the report. Resolves with a confirmation, or
 * null if the user closed the dialog. Rejects with the backend's error.
 */
export async function saveReport(info: ComparisonInfo, format: ReportFormat): Promise<string | null> {
  const { extension, filter, done } = FORMATS[format];
  const path = await save({
    title: `Save ${filter.toLowerCase()}`,
    defaultPath: suggestedName(info, format),
    filters: [{ name: filter, extensions: [extension] }],
  });
  if (path === null) return null;
  await exportReport(info.id, format, path);
  return `Saved the ${done.toLowerCase()} to ${path}`;
}

/** The export menu, opened under the Export button. `at` is in CSS pixels. */
export async function showExportMenu(onChoose: (format: ReportFormat) => void, at: { x: number; y: number }) {
  const menu = await Menu.new({
    items: [
      {
        text: "HTML report…",
        action: () => {
          onChoose("html");
        },
      },
      {
        text: "CSV spreadsheet…",
        action: () => {
          onChoose("csv");
        },
      },
    ],
  });
  await menu.popup(new LogicalPosition(at.x, at.y));
}
