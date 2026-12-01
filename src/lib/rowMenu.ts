import { LogicalPosition } from "@tauri-apps/api/dpi";
import { Menu } from "@tauri-apps/api/menu";
import type { ResultRow } from "../bindings/ResultRow";
import type { Side } from "../bindings/Side";

interface Actions {
  inspect: () => void;
  reveal: (side: Side) => void;
  copy: (text: string, what: string) => void;
}

/** Shows the native context menu for a result. `at` is in CSS pixels; null opens at the pointer. */
export async function showRowMenu(row: ResultRow, actions: Actions, at: { x: number; y: number } | null) {
  const { leftPath, rightPath } = row;
  const menu = await Menu.new({
    items: [
      {
        text: "Compare contents",
        enabled: row.inspectable,
        action: actions.inspect,
      },
      { item: "Separator" },
      {
        text: "Show left in folder",
        enabled: leftPath !== null,
        action: () => {
          actions.reveal("left");
        },
      },
      {
        text: "Show right in folder",
        enabled: rightPath !== null,
        action: () => {
          actions.reveal("right");
        },
      },
      { item: "Separator" },
      {
        text: "Copy left path",
        enabled: leftPath !== null,
        action: () => {
          if (leftPath !== null) actions.copy(leftPath, "left path");
        },
      },
      {
        text: "Copy right path",
        enabled: rightPath !== null,
        action: () => {
          if (rightPath !== null) actions.copy(rightPath, "right path");
        },
      },
      {
        text: "Copy relative path",
        action: () => {
          actions.copy(row.record.relativePath, "relative path");
        },
      },
    ],
  });
  await menu.popup(at === null ? undefined : new LogicalPosition(at.x, at.y));
}
