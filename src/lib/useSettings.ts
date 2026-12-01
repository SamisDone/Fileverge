import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Settings } from "../bindings/Settings";
import type { Theme } from "../bindings/Theme";
import { getSettings, saveSettings } from "./api";
import { describeError } from "./describe";

function applyTheme(theme: Theme) {
  const root = document.documentElement;
  if (theme === "system") delete root.dataset.theme;
  else root.dataset.theme = theme;
  // Also themes the native title bar. Cosmetic, so a refusal is ignored.
  getCurrentWindow()
    .setTheme(theme === "system" ? null : theme)
    .catch(() => undefined);
}

/**
 * The saved settings. Changes apply at once and are saved in the background; if saving fails, the
 * change still applies for this session and `problem` says why it was not kept.
 */
export function useSettings() {
  const [settings, setSettings] = useState<Settings | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const latest = useRef<Settings | null>(null);

  useEffect(() => {
    getSettings().then(
      (loaded) => {
        latest.current = loaded.settings;
        setSettings(loaded.settings);
        setProblem(loaded.problem);
      },
      (error: unknown) => {
        setLoadError(describeError(error));
      },
    );
  }, []);

  const theme = settings?.theme;
  useEffect(() => {
    if (theme !== undefined) applyTheme(theme);
  }, [theme]);

  const update = useCallback((patch: Partial<Settings>) => {
    if (latest.current === null) return;
    const next = { ...latest.current, ...patch };
    latest.current = next;
    setSettings(next);
    saveSettings(next).then(
      (saved) => {
        // A later change supersedes this response.
        if (latest.current !== next) return;
        latest.current = saved;
        setSettings(saved);
        setProblem(null);
      },
      (error: unknown) => {
        setProblem(`Settings could not be saved: ${describeError(error)}`);
      },
    );
  }, []);

  return { settings, problem, loadError, update };
}
