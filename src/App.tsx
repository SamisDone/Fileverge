import { useCallback, useEffect, useState } from "react";
import type { ComparisonInfo } from "./bindings/ComparisonInfo";
import type { ComparisonType } from "./bindings/ComparisonType";
import type { Preset } from "./bindings/Preset";
import { BrandMark } from "./components/BrandMark";
import { History } from "./components/History";
import { NewComparison } from "./components/NewComparison";
import { SettingsScreen } from "./components/SettingsScreen";
import { UpdateNotice } from "./components/UpdateNotice";
import { Workspace } from "./components/Workspace";
import { setupOf, useComparison, type Setup } from "./lib/useComparison";
import { useLocations } from "./lib/useLocations";
import { useSettings } from "./lib/useSettings";
import { useUpdates } from "./lib/useUpdates";

type Screen = "new" | "workspace" | "history" | "settings";

export function App() {
  const { settings, problem, loadError, update } = useSettings();
  const { left, right, setLocation, swap } = useLocations();
  const [screen, setScreen] = useState<Screen>("new");
  const [startError, setStartError] = useState<string | null>(null);
  // The preset for the next comparison; starts as the default from Settings.
  const [preset, setPreset] = useState<Preset | null>(null);
  const [exclusionsRequest, setExclusionsRequest] = useState(0);

  // A comparison that cannot start goes back to the selection, where it can be fixed.
  const onRejected = useCallback((message: string) => {
    setStartError(message);
    setScreen("new");
  }, []);
  const { run, start, show, cancel } = useComparison(onRejected);
  const running = run?.phase === "running";
  const updates = useUpdates(settings?.updateChecks ?? null);
  const installing = updates.state.kind === "installing";
  const chosenPreset = preset ?? settings?.defaultPreset ?? "general";

  const begin = useCallback(
    (setup: Setup) => {
      setStartError(null);
      start(setup);
      setScreen("workspace");
    },
    [start],
  );

  /** Runs a previous comparison again with its own settings, so the results are comparable. */
  const repeat = useCallback(
    (setup: Setup) => {
      // Shown in the form too, so a location that has gone missing can be fixed there.
      setLocation("left", setup.left);
      setLocation("right", setup.right);
      setPreset(setup.options.preset);
      begin(setup);
    },
    [begin, setLocation],
  );

  // Never while an update installs: Fileverge restarts when it is done.
  const compareAgain = useCallback(() => {
    if (run?.phase === "finished" && !installing) repeat(run);
  }, [run, repeat, installing]);

  const openSaved = useCallback(
    (info: ComparisonInfo) => {
      show(info);
      setScreen("workspace");
    },
    [show],
  );

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const ctrl = e.ctrlKey || e.metaKey;
      const key = e.key.toLowerCase();
      if (ctrl && key === "n") {
        e.preventDefault();
        setScreen("new");
      } else if (ctrl && key === "h") {
        e.preventDefault();
        setScreen("history");
      } else if (ctrl && key === ",") {
        e.preventDefault();
        setScreen("settings");
      } else if (e.key === "F5") {
        // Never reload the window; in the workspace, F5 runs the comparison again.
        e.preventDefault();
        if (screen === "workspace") compareAgain();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
    };
  }, [screen, compareAgain]);

  if (loadError !== null) {
    return <p className="p-4 text-unable">Fileverge could not start: {loadError}</p>;
  }
  // Settings load from local storage in a moment; waiting avoids a flash of the wrong theme.
  if (settings === null) return null;

  const tab = (target: Screen, label: string, shortcut?: string) => (
    <button
      type="button"
      aria-current={screen === target ? "page" : undefined}
      title={shortcut}
      onClick={() => {
        setScreen(target);
      }}
      className={`h-full border-b-2 px-2.5 ${
        screen === target ? "border-accent text-text" : "border-transparent text-muted hover:text-text"
      }`}
    >
      {label}
    </button>
  );

  return (
    <div className="flex h-full flex-col">
      <header className="flex h-9 shrink-0 items-stretch gap-1 border-b border-line bg-panel px-4">
        <span className="mr-4 flex items-center gap-1.5 font-semibold tracking-tight">
          <BrandMark />
          Fileverge
        </span>
        <nav aria-label="Main" className="flex flex-1 items-stretch">
          {tab("new", "New comparison", "Ctrl+N")}
          {run !== null && tab("workspace", running ? "Comparing…" : "Results")}
          {tab("history", "History", "Ctrl+H")}
          <span className="flex-1" />
          {tab("settings", "Settings", "Ctrl+,")}
        </nav>
      </header>
      <UpdateNotice
        state={updates.state}
        ask={settings.updateChecks === null && screen === "new"}
        comparing={running}
        onAnswer={(allow) => {
          update({ updateChecks: allow });
        }}
        onInstall={updates.install}
        onLater={updates.later}
      />

      {/* The workspace stays mounted while hidden, so its filters, selection and scroll survive. */}
      {run !== null && (
        <Workspace
          run={run}
          active={screen === "workspace"}
          installing={installing}
          onCancel={() => {
            void cancel();
          }}
          onCompareAgain={compareAgain}
        />
      )}
      {(screen === "new" || (screen === "workspace" && run === null)) && (
        <NewComparison
          left={left}
          right={right}
          setLocation={setLocation}
          swap={swap}
          busy={running || installing}
          installing={installing}
          error={startError}
          preset={chosenPreset}
          onPreset={setPreset}
          exclusions={settings.exclusions[chosenPreset]}
          onEditExclusions={() => {
            setExclusionsRequest((n) => n + 1);
            setScreen("settings");
          }}
          onStart={(leftPath: string, rightPath: string, type: ComparisonType) => {
            begin({
              left: leftPath,
              right: rightPath,
              type,
              options: {
                preset: chosenPreset,
                casePolicy: settings.casePolicy,
                concurrency: settings.concurrency,
                exclusions: settings.exclusions[chosenPreset],
              },
            });
          }}
        />
      )}
      {screen === "history" && (
        <History
          busy={running || installing}
          installing={installing}
          limit={settings.historyLimit}
          onOpen={openSaved}
          onRerun={(info) => {
            repeat(setupOf(info));
          }}
          onSettings={() => {
            setScreen("settings");
          }}
        />
      )}
      {screen === "settings" && (
        <SettingsScreen
          settings={settings}
          problem={problem}
          onChange={update}
          onCheckForUpdate={updates.checkNow}
          exclusionPreset={chosenPreset}
          focusExclusions={exclusionsRequest}
        />
      )}
    </div>
  );
}
