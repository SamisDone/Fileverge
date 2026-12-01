import { useCallback, useEffect, useState } from "react";
import type { ComparisonType } from "./bindings/ComparisonType";
import { NewComparison } from "./components/NewComparison";
import { Workspace } from "./components/Workspace";
import { useComparison } from "./lib/useComparison";
import { useLocations } from "./lib/useLocations";

type Screen = "new" | "workspace";

export function App() {
  const { left, right, setLocation, swap } = useLocations();
  const [screen, setScreen] = useState<Screen>("new");
  const [startError, setStartError] = useState<string | null>(null);

  // A comparison that cannot start goes back to the selection, where it can be fixed.
  const onRejected = useCallback((message: string) => {
    setStartError(message);
    setScreen("new");
  }, []);
  const { run, start, cancel } = useComparison(onRejected);
  const running = run?.phase === "running";

  const begin = useCallback(
    (leftPath: string, rightPath: string, type: ComparisonType) => {
      setStartError(null);
      start({ left: leftPath, right: rightPath, type });
      setScreen("workspace");
    },
    [start],
  );

  const compareAgain = useCallback(() => {
    if (run?.phase === "finished") begin(run.left, run.right, run.type);
  }, [run, begin]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setScreen("new");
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
        <span className="mr-4 flex items-center font-semibold tracking-tight">Fileverge</span>
        <nav aria-label="Main" className="flex items-stretch">
          {tab("new", "New comparison", "Ctrl+N")}
          {run !== null && tab("workspace", running ? "Comparing…" : "Results")}
        </nav>
      </header>

      {/* The workspace stays mounted while hidden, so its filters, selection and scroll survive. */}
      {run !== null && (
        <Workspace
          run={run}
          active={screen === "workspace"}
          onCancel={() => {
            void cancel();
          }}
          onCompareAgain={compareAgain}
        />
      )}
      {(screen === "new" || run === null) && (
        <NewComparison
          left={left}
          right={right}
          setLocation={setLocation}
          swap={swap}
          busy={running}
          error={startError}
          onStart={begin}
        />
      )}
    </div>
  );
}
