import type { BlockKind } from "../bindings/BlockKind";
import type { DiffBlock } from "../bindings/DiffBlock";
import type { LinePair } from "../bindings/LinePair";

/** One row of the side-by-side view. `left` and `right` are zero-based line indices. */
export interface DiffRow {
  kind: BlockKind;
  left: number | null;
  right: number | null;
  /** Changed segments, for rows that pair two changed lines. */
  pair: LinePair | null;
  /** Index into `differences`, or null for unchanged rows. */
  difference: number | null;
}

export interface DiffLayout {
  rows: DiffRow[];
  /** Each run of differing rows, as `[start, end)` row positions. */
  differences: { start: number; end: number }[];
  /** Line counts: paired changed lines, lines only on the right, lines only on the left. */
  changed: number;
  added: number;
  removed: number;
}

/**
 * Expands the engine's blocks into display rows. A changed block shows its i-th left line beside
 * its i-th right line (the pairing the engine compared segment by segment); the longer side
 * continues alone.
 */
export function layoutDiff(blocks: DiffBlock[]): DiffLayout {
  const rows: DiffRow[] = [];
  const differences: DiffLayout["differences"] = [];
  let [changed, added, removed] = [0, 0, 0];
  for (const block of blocks) {
    const difference = block.kind === "equal" ? null : differences.length;
    const start = rows.length;
    const length = Math.max(block.leftLen, block.rightLen);
    for (let i = 0; i < length; i += 1) {
      const left = i < block.leftLen ? block.leftStart + i : null;
      const right = i < block.rightLen ? block.rightStart + i : null;
      rows.push({ kind: block.kind, left, right, pair: block.pairs[i] ?? null, difference });
      if (block.kind === "equal") continue;
      if (left !== null && right !== null) changed += 1;
      else if (left !== null) removed += 1;
      else added += 1;
    }
    if (difference !== null) differences.push({ start, end: rows.length });
  }
  return { rows, differences, changed, added, removed };
}
