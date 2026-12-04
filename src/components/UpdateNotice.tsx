import type { ReactNode } from "react";
import { openReleasePage } from "../lib/api";
import type { UpdateState } from "../lib/useUpdates";

interface Props {
  state: UpdateState;
  /** Ask whether to check for updates: the user hasn't answered yet. */
  ask: boolean;
  /** A comparison is running, so installing (which restarts Fileverge) waits. */
  comparing: boolean;
  onAnswer: (allow: boolean) => void;
  onInstall: () => void;
  onLater: () => void;
}

const buttonClass =
  "h-7 shrink-0 rounded border border-line-strong bg-panel px-2.5 hover:bg-sunken disabled:opacity-40 disabled:hover:bg-panel";
const primaryClass =
  "h-7 shrink-0 rounded bg-accent px-2.5 font-semibold text-accent-text hover:brightness-110 disabled:opacity-40 disabled:hover:brightness-100";

function openRelease(version: string) {
  // The browser not opening is shown by nothing happening; the release is also on GitHub.
  openReleasePage(version).catch(() => undefined);
}

/** One line under the header: the question about update checks, or a new version. */
export function UpdateNotice({ state, ask, comparing, onAnswer, onInstall, onLater }: Props) {
  if (state.kind === "none" && !ask) return null;

  let text: string;
  let actions: ReactNode;
  if (state.kind === "none") {
    text = "Fileverge can check for a new version when it starts. It sends nothing about you or your files.";
    actions = (
      <>
        <button
          type="button"
          className={primaryClass}
          onClick={() => {
            onAnswer(true);
          }}
        >
          Check for updates
        </button>
        <button
          type="button"
          className={buttonClass}
          onClick={() => {
            onAnswer(false);
          }}
        >
          Don&apos;t check
        </button>
      </>
    );
  } else if (state.kind === "failed") {
    text = `Fileverge ${state.info.version} could not be installed: ${state.message}`;
    const { version } = state.info;
    actions = (
      <>
        <button
          type="button"
          className={primaryClass}
          onClick={() => {
            openRelease(version);
          }}
        >
          Download
        </button>
        <button type="button" className={buttonClass} onClick={onLater}>
          Later
        </button>
      </>
    );
  } else {
    const installing = state.kind === "installing";
    const { version } = state.info;
    text = installing ? `Installing Fileverge ${version}…` : `Fileverge ${version} is available.`;
    actions = (
      <>
        <button
          type="button"
          className={buttonClass}
          disabled={installing}
          onClick={() => {
            openRelease(version);
          }}
        >
          What&apos;s new
        </button>
        <button
          type="button"
          className={primaryClass}
          disabled={installing || comparing}
          title={comparing ? "Available when the comparison has finished" : undefined}
          onClick={onInstall}
        >
          Install and restart
        </button>
        <button type="button" className={buttonClass} disabled={installing} onClick={onLater}>
          Later
        </button>
      </>
    );
  }

  return (
    <div role="status" className="flex h-10 shrink-0 items-center gap-2 border-b border-line bg-panel px-4">
      <p className="mr-auto min-w-0 truncate" title={text}>
        {text}
      </p>
      {actions}
    </div>
  );
}
