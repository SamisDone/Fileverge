import { open } from "@tauri-apps/plugin-dialog";
import type { Ref } from "react";
import type { Side } from "../bindings/Side";
import { baseName } from "../lib/format";
import type { Location } from "../lib/useLocations";

interface Props {
  side: Side;
  location: Location;
  dropActive: boolean;
  onChange: (path: string) => void;
  ref?: Ref<HTMLDivElement>;
}

const buttonClass = "h-7 rounded border border-line-strong bg-panel px-2.5 text-text hover:bg-sunken";

/** One side of the selection: a drop target with a path field and browse buttons. */
export function LocationField({ side, location, dropActive, onChange, ref }: Props) {
  const label = side === "left" ? "Left" : "Right";
  const inputId = `location-${side}`;
  const hasPath = location.path.trim() !== "";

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
      className={`flex min-w-0 flex-col rounded-md border p-3 ${
        dropActive ? "border-focus bg-sunken" : "border-line bg-panel"
      }`}
    >
      <div className="flex items-baseline justify-between gap-2">
        <label htmlFor={inputId} className="font-semibold">
          {label}
        </label>
        <span className="text-muted">
          {location.kind === "folder" ? "Folder" : location.kind === "file" ? "File" : ""}
        </span>
      </div>

      {/* Fixed height so the layout does not jump as a location is chosen or cleared. */}
      <div className="flex h-16 min-w-0 flex-col justify-center">
        {hasPath ? (
          <p className="truncate text-[15px] font-semibold" title={location.path}>
            {baseName(location.path)}
          </p>
        ) : (
          <p className="text-muted">Drop a folder or file here, or browse.</p>
        )}
      </div>

      <input
        id={inputId}
        value={location.path}
        onChange={(e) => {
          onChange(e.target.value);
        }}
        placeholder="Full path"
        spellCheck={false}
        aria-invalid={location.error !== null}
        aria-describedby={location.error !== null ? `${inputId}-error` : undefined}
        className="selectable h-7 w-full rounded border border-line bg-sunken px-2 font-mono text-[12px] text-text placeholder:font-sans placeholder:text-muted"
      />
      <div className="mt-2 flex items-center gap-1.5">
        <button type="button" className={buttonClass} onClick={() => void browse(true)}>
          Folder…
        </button>
        <button type="button" className={buttonClass} onClick={() => void browse(false)}>
          File…
        </button>
        {hasPath && (
          <button
            type="button"
            className="ml-auto h-7 px-2 text-muted hover:text-text"
            onClick={() => {
              onChange("");
            }}
          >
            Clear
          </button>
        )}
      </div>
      <p id={`${inputId}-error`} role="alert" className="mt-1.5 min-h-[1.45em] text-unable">
        {location.error}
      </p>
    </div>
  );
}
