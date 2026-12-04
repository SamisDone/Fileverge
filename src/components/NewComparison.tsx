import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useEffect, useRef, useState } from "react";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Preset } from "../bindings/Preset";
import type { Side } from "../bindings/Side";
import { PRESET, PRESET_OPTIONS } from "../lib/describe";
import type { Location } from "../lib/useLocations";
import { Choice } from "./Choice";
import { LocationField } from "./LocationField";

interface Props {
  left: Location;
  right: Location;
  setLocation: (side: Side, path: string) => void;
  swap: () => void;
  /** A comparison is still running; another cannot start yet. */
  busy: boolean;
  /** An update is being installed; Fileverge restarts when it is done. */
  installing: boolean;
  error: string | null;
  preset: Preset;
  onPreset: (preset: Preset) => void;
  /** The chosen preset's exclusion rules, as they will be applied. */
  exclusions: string[];
  onEditExclusions: () => void;
  onStart: (left: string, right: string, type: ComparisonType) => void;
}

/** The default screen: choose two locations and start (PRD §9.3). */
export function NewComparison({
  left,
  right,
  setLocation,
  swap,
  busy,
  installing,
  error,
  preset,
  onPreset,
  exclusions,
  onEditExclusions,
  onStart,
}: Props) {
  const [dropSide, setDropSide] = useState<Side | null>(null);
  const leftRef = useRef<HTMLDivElement>(null);
  const rightRef = useRef<HTMLDivElement>(null);
  const emptySide = useRef<Side>("left");
  useEffect(() => {
    emptySide.current = left.path.trim() === "" || right.path.trim() !== "" ? "left" : "right";
  }, [left.path, right.path]);

  // Dropping onto a side fills it; dropping two items fills both; dropping elsewhere fills the
  // first empty side.
  useEffect(() => {
    const sideAt = (x: number, y: number): Side | null => {
      for (const [side, ref] of [
        ["left", leftRef],
        ["right", rightRef],
      ] as const) {
        const box = ref.current?.getBoundingClientRect();
        if (box && x >= box.left && x <= box.right && y >= box.top && y <= box.bottom) return side;
      }
      return null;
    };
    const unlisten = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "leave") {
        setDropSide(null);
        return;
      }
      const scale = window.devicePixelRatio;
      const side = sideAt(payload.position.x / scale, payload.position.y / scale);
      if (payload.type !== "drop") {
        setDropSide(side);
        return;
      }
      setDropSide(null);
      const [first, second] = payload.paths;
      if (first === undefined) return;
      if (second !== undefined) {
        setLocation("left", first);
        setLocation("right", second);
      } else {
        setLocation(side ?? emptySide.current, first);
      }
    });
    return () => {
      void unlisten.then((stop) => {
        stop();
      });
    };
  }, [setLocation]);

  const ready = left.kind !== null && right.kind !== null;
  const mismatch = ready && left.kind !== right.kind;
  const canStart = ready && !mismatch && !busy;
  const start = () => {
    if (canStart && left.kind !== null) onStart(left.path.trim(), right.path.trim(), left.kind);
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        start();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  });

  const message = installing
    ? "Fileverge is installing an update and will restart."
    : busy
      ? "A comparison is running. Cancel it or wait for it to finish before starting another."
      : mismatch
        ? "Choose two files or two folders. A file cannot be compared with a folder."
        : error;

  return (
    <main className="min-h-0 flex-1 overflow-auto px-4 pt-[8vh] pb-6">
      <div className="mx-auto w-full max-w-[960px]">
        <h1 className="mb-3 text-[15px] font-semibold">Choose two folders or two files to compare</h1>

        <section
          aria-label="Locations"
          className="grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-center gap-2"
        >
          <LocationField
            ref={leftRef}
            side="left"
            location={left}
            dropActive={dropSide === "left"}
            onChange={(path) => {
              setLocation("left", path);
            }}
          />
          <button
            type="button"
            onClick={swap}
            title="Swap left and right"
            aria-label="Swap left and right"
            className="flex h-8 w-8 items-center justify-center rounded border border-line-strong bg-panel text-muted hover:bg-sunken hover:text-text"
          >
            <svg
              viewBox="0 0 16 16"
              width="14"
              height="14"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.6"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="M2 5h11M10 2l3 3-3 3M14 11H3M6 8l-3 3 3 3" />
            </svg>
          </button>
          <LocationField
            ref={rightRef}
            side="right"
            location={right}
            dropActive={dropSide === "right"}
            onChange={(path) => {
              setLocation("right", path);
            }}
          />
        </section>

        <section aria-label="Preset" className="mt-5">
          <Choice label="Preset" options={PRESET_OPTIONS} value={preset} onChange={onPreset} />
          <p className="mt-1.5 max-w-[70ch] text-muted">{PRESET[preset].description}</p>
          <p className="mt-1 flex flex-wrap items-baseline gap-x-1.5 gap-y-0.5 text-muted">
            {left.kind === "file" && right.kind === "file" ? (
              <span>Exclusion rules apply only when comparing folders.</span>
            ) : exclusions.length === 0 ? (
              <span>Nothing is excluded: every file is compared.</span>
            ) : (
              <>
                <span>Not compared:</span>
                {exclusions.map((rule) => (
                  <code
                    key={rule}
                    className="selectable rounded bg-sunken px-1 font-mono text-[12px] text-text"
                  >
                    {rule}
                  </code>
                ))}
              </>
            )}
            <button
              type="button"
              onClick={onEditExclusions}
              className="text-accent underline-offset-2 hover:underline"
            >
              Edit rules
            </button>
          </p>
        </section>

        <div className="mt-4 flex min-h-8 items-center gap-3">
          <button
            type="button"
            onClick={start}
            disabled={!canStart}
            title="Compare (Ctrl+Enter)"
            className="h-8 shrink-0 rounded bg-accent px-4 font-semibold text-accent-text hover:brightness-110 disabled:opacity-40"
          >
            Compare
          </button>
          {message !== null && (
            <p role="alert" className={busy ? "text-muted" : "text-unable"}>
              {message}
            </p>
          )}
        </div>

        <p className="mt-6 text-muted">
          Fileverge only reads these locations. Nothing in them is changed, moved or deleted. Same-size files
          are verified by reading both copies completely and comparing SHA-256 hashes.
        </p>
      </div>
    </main>
  );
}
