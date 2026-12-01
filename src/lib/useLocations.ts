import { useCallback, useState } from "react";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Side } from "../bindings/Side";
import { inspectLocation } from "./api";
import { describeError } from "./describe";

export interface Location {
  path: string;
  /** What the path turned out to be, once inspected. */
  kind: ComparisonType | null;
  error: string | null;
}

const EMPTY: Location = { path: "", kind: null, error: null };

/** The two locations being chosen, each checked by the backend as it changes. */
export function useLocations() {
  const [left, setLeft] = useState<Location>(EMPTY);
  const [right, setRight] = useState<Location>(EMPTY);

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

  // Re-inspected rather than swapped, so error messages name the right side.
  const swap = useCallback(() => {
    setLocation("left", right.path);
    setLocation("right", left.path);
  }, [left.path, right.path, setLocation]);

  return { left, right, setLocation, swap };
}
