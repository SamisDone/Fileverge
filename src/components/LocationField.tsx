import { open } from "@tauri-apps/plugin-dialog";
import type { Ref } from "react";
import type { ComparisonType } from "../bindings/ComparisonType";
import type { Side } from "../bindings/Side";

export interface Location {
  path: string;
  /** What the path turned out to be, once inspected. */
  kind: ComparisonType | null;
  error: string | null;
}

export const EMPTY_LOCATION: Location = { path: "", kind: null, error: null };

interface Props {
  side: Side;
  location: Location;
  dropActive: boolean;
  disabled: boolean;
  onChange: (path: string) => void;
  ref?: Ref<HTMLDivElement>;
}

const buttonClass =
  "h-7 rounded border border-line-strong bg-panel px-2.5 text-text hover:bg-sunken disabled:opacity-50";

export function LocationField({ side, location, dropActive, disabled, onChange, ref }: Props) {
  const label = side === "left" ? "Left" : "Right";
  const inputId = `location-${side}`;

  async function browse(directory: boolean) {
    const picked = await open({
      directory,
      multiple: false,
      title: `Choose the ${side} ${directory ? "folder" : "file"}`,
    });
    if (typeof picked === "string") onChange(picked);
  }

  return (
    <div
      ref={ref}
      className={`min-w-0 rounded border p-2.5 ${dropActive ? "border-focus bg-sunken" : "border-line bg-panel"}`}
    >
      <div className="mb-1.5 flex items-center justify-between">
        <label htmlFor={inputId} className="font-semibold">
          {label}
        </label>
        <span className="text-muted">
          {location.kind === null ? "" : location.kind === "folder" ? "Folder" : "File"}
        </span>
      </div>
      <input
        id={inputId}
        value={location.path}
        disabled={disabled}
        onChange={(e) => {
          onChange(e.target.value);
        }}
        placeholder="Browse, paste a path, or drop a file or folder here"
        spellCheck={false}
        className="selectable h-7 w-full rounded border border-line bg-sunken px-2 font-mono text-[12px] text-text placeholder:font-sans placeholder:text-muted"
      />
      <div className="mt-2 flex items-center gap-1.5">
        <button type="button" className={buttonClass} disabled={disabled} onClick={() => void browse(true)}>
          Folder…
        </button>
        <button type="button" className={buttonClass} disabled={disabled} onClick={() => void browse(false)}>
          File…
        </button>
        {location.path !== "" && (
          <button
            type="button"
            className="ml-auto h-7 px-2 text-muted hover:text-text disabled:opacity-50"
            disabled={disabled}
            onClick={() => {
              onChange("");
            }}
          >
            Clear
          </button>
        )}
      </div>
      {location.error !== null && (
        <p role="alert" className="mt-1.5 text-unable">
          {location.error}
        </p>
      )}
    </div>
  );
}
