import { useEffect, useRef, useState, type ReactNode } from "react";
import type { CasePolicy } from "../bindings/CasePolicy";
import type { Preset } from "../bindings/Preset";
import type { Settings } from "../bindings/Settings";
import type { Theme } from "../bindings/Theme";
import { PRESET, PRESET_OPTIONS } from "../lib/describe";
import { Choice } from "./Choice";

interface Props {
  settings: Settings;
  /** Why settings could not be loaded or saved, if so. */
  problem: string | null;
  onChange: (patch: Partial<Settings>) => void;
  /** Exclusion rules shown first, and scrolled to when `focusExclusions` increases. */
  exclusionPreset: Preset;
  focusExclusions: number;
}

const THEMES: { value: Theme; label: string }[] = [
  { value: "system", label: "Match the system" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

const CASE_POLICIES: { value: CasePolicy; label: string }[] = [
  { value: "insensitive", label: "Ignore case" },
  { value: "sensitive", label: "Match case" },
];

const CONCURRENCY = [1, 2, 4, 8, 16];
const HISTORY_LIMITS = [10, 25, 50, 100];

const SHORTCUTS: [string, string][] = [
  ["Ctrl+N", "New comparison"],
  ["Ctrl+H", "History"],
  ["Ctrl+,", "Settings"],
  ["Ctrl+Enter", "Start the comparison"],
  ["F5", "Compare again"],
  ["Ctrl+S", "Save an HTML report of the results"],
  ["Ctrl+F", "Search the results"],
  ["↑ ↓ Page Up Page Down Home End", "Move through the results"],
  ["Enter", "Open a result: its contents if the files differ, otherwise its details"],
  ["Ctrl+C", "Copy the selected result's path"],
  ["Shift+F10, Menu key", "Actions for the selected result"],
  ["Alt+↓ Alt+↑", "Next and previous difference in a file"],
  ["Esc", "Back from a file's contents to the results"],
];

const selectClass = "h-7 rounded border border-line-strong bg-panel px-1.5 text-text";

/** Preferences (PRD FR-12). Every change is saved as soon as it is made. */
export function SettingsScreen({ settings, problem, onChange, exclusionPreset, focusExclusions }: Props) {
  const exclusionsRef = useRef<HTMLElement>(null);
  useEffect(() => {
    if (focusExclusions > 0) exclusionsRef.current?.scrollIntoView({ block: "start" });
  }, [focusExclusions]);

  return (
    <main className="min-h-0 flex-1 overflow-auto px-4 pt-6 pb-10">
      <div className="mx-auto w-full max-w-[760px]">
        <h1 className="text-[15px] font-semibold">Settings</h1>
        <p className="mt-0.5 text-muted">Changes are saved as you make them.</p>
        {problem !== null && (
          <p role="alert" className="mt-3 text-unable">
            {problem}
          </p>
        )}

        <Section title="Appearance">
          <Row label="Theme">
            <Choice
              label="Theme"
              options={THEMES}
              value={settings.theme}
              onChange={(theme) => {
                onChange({ theme });
              }}
            />
          </Row>
        </Section>

        <Section title="Comparisons">
          <Row
            label="Default preset"
            hint="Chosen for each new comparison. You can pick another before starting."
          >
            <Choice
              label="Default preset"
              options={PRESET_OPTIONS}
              value={settings.defaultPreset}
              onChange={(defaultPreset) => {
                onChange({ defaultPreset });
              }}
            />
          </Row>
          <Row
            label="Letter case in names"
            hint="Whether “Report.pdf” and “report.pdf” are the same file. Windows ignores case; Linux does not."
          >
            <Choice
              label="Letter case in names"
              options={CASE_POLICIES}
              value={settings.casePolicy}
              onChange={(casePolicy) => {
                onChange({ casePolicy });
              }}
            />
          </Row>
          <Row
            label="Files verified at once"
            hint="More can be faster on solid-state drives; fewer is gentler on hard disks and network drives."
            htmlFor="concurrency"
          >
            <select
              id="concurrency"
              value={settings.concurrency}
              onChange={(e) => {
                onChange({ concurrency: Number(e.target.value) });
              }}
              className={selectClass}
            >
              {CONCURRENCY.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
          </Row>
        </Section>

        <section ref={exclusionsRef} aria-labelledby="exclusions-title" className="mt-8 scroll-mt-4">
          <h2 id="exclusions-title" className="border-b border-line pb-1.5 font-semibold">
            Exclusion rules
          </h2>
          <ExclusionEditor
            key={exclusionPreset}
            settings={settings}
            initialPreset={exclusionPreset}
            onChange={onChange}
          />
        </section>

        <Section title="History">
          <Row
            label="Keep the newest"
            hint="Older comparisons are removed when a new one is saved. History stays on this computer."
            htmlFor="history-limit"
          >
            <select
              id="history-limit"
              value={settings.historyLimit}
              onChange={(e) => {
                onChange({ historyLimit: Number(e.target.value) });
              }}
              className={selectClass}
            >
              {HISTORY_LIMITS.map((n) => (
                <option key={n} value={n}>
                  {n} comparisons
                </option>
              ))}
            </select>
          </Row>
        </Section>

        <Section title="Reports">
          <Row
            label="Identical files"
            hint="When off, reports give the number of identical files but list only the results that need attention."
            htmlFor="report-identical"
          >
            <label className="flex h-7 items-center gap-2">
              <input
                id="report-identical"
                type="checkbox"
                checked={settings.reportIdenticalFiles}
                onChange={(e) => {
                  onChange({ reportIdenticalFiles: e.target.checked });
                }}
                className="h-4 w-4 accent-accent"
              />
              List them in reports
            </label>
          </Row>
        </Section>

        <Section title="Keyboard shortcuts">
          <table className="w-full">
            <tbody>
              {SHORTCUTS.map(([keys, action]) => (
                <tr key={keys} className="border-b border-line last:border-b-0">
                  <th scope="row" className="w-[220px] py-1.5 pr-4 text-left font-normal">
                    <kbd className="font-mono text-[12px]">{keys}</kbd>
                  </th>
                  <td className="py-1.5 text-muted">{action}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </Section>
      </div>
    </main>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="mt-8">
      <h2 className="border-b border-line pb-1.5 font-semibold">{title}</h2>
      <div className="mt-1">{children}</div>
    </section>
  );
}

function Row({
  label,
  hint,
  htmlFor,
  children,
}: {
  label: string;
  hint?: string;
  htmlFor?: string;
  children: ReactNode;
}) {
  return (
    <div className="grid grid-cols-[minmax(0,200px)_minmax(0,1fr)] gap-x-4 py-2.5">
      {htmlFor === undefined ? (
        <span className="pt-1">{label}</span>
      ) : (
        <label htmlFor={htmlFor} className="pt-1">
          {label}
        </label>
      )}
      <div className="min-w-0">
        {children}
        {hint !== undefined && <p className="mt-1 text-muted">{hint}</p>}
      </div>
    </div>
  );
}

/**
 * One rule per line, per preset. Edits are saved when the field loses focus; the saved, tidied
 * rules are shown otherwise.
 */
function ExclusionEditor({
  settings,
  initialPreset,
  onChange,
}: {
  settings: Settings;
  initialPreset: Preset;
  onChange: (patch: Partial<Settings>) => void;
}) {
  const [preset, setPreset] = useState<Preset>(initialPreset);
  const [draft, setDraft] = useState<string | null>(null);
  const saved = settings.exclusions[preset].join("\n");

  const commit = () => {
    if (draft !== null && draft !== saved) {
      onChange({ exclusions: { ...settings.exclusions, [preset]: draft.split("\n") } });
    }
    setDraft(null);
  };

  return (
    <div className="mt-2.5">
      <Choice label="Preset" options={PRESET_OPTIONS} value={preset} onChange={setPreset} />
      <label htmlFor="exclusions" className="mt-3 block">
        Not compared in {PRESET[preset].label.toLowerCase()}
      </label>
      <textarea
        id="exclusions"
        value={draft ?? saved}
        onFocus={() => {
          setDraft(saved);
        }}
        onChange={(e) => {
          setDraft(e.target.value);
        }}
        onBlur={commit}
        rows={7}
        spellCheck={false}
        placeholder="Nothing is excluded"
        className="selectable mt-1 block w-full resize-y rounded border border-line-strong bg-sunken px-2 py-1.5 font-mono text-[12px] leading-[19px] text-text placeholder:text-muted"
      />
      <div className="mt-1.5 space-y-1 text-muted">
        <p>
          One rule per line. <Code>name</Code> matches a file or folder with that name anywhere;{" "}
          <Code>name/</Code> matches folders only. <Code>*</Code> and <Code>?</Code> are wildcards, as in{" "}
          <Code>*.log</Code>. A rule with a <Code>/</Code> inside is matched from the top of the compared
          folder, as in <Code>docs/build</Code>, and there <Code>**</Code> stands for any number of folders.
        </p>
        <p>
          Excluded files and folders are still listed in the results and reports, so nothing is left out
          silently. Nothing inside an excluded folder is read.
        </p>
      </div>
    </div>
  );
}

function Code({ children }: { children: ReactNode }) {
  return <code className="rounded bg-sunken px-1 font-mono text-[12px] text-text">{children}</code>;
}
