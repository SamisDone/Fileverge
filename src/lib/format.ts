const count = new Intl.NumberFormat();

export const formatCount = (n: number) => count.format(n);

const UNITS = ["bytes", "KB", "MB", "GB", "TB"] as const;

/** Binary multiples with conventional labels, e.g. 1536 → "1.5 KB". */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${count.format(bytes)} ${bytes === 1 ? "byte" : "bytes"}`;
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return `${value.toFixed(value < 10 ? 1 : 0)} ${UNITS[unit] ?? ""}`;
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms} ms`;
  const seconds = ms / 1000;
  if (seconds < 60) return `${seconds.toFixed(1)} s`;
  const minutes = Math.floor(seconds / 60);
  return `${minutes} min ${Math.round(seconds % 60)} s`;
}

const dateTime = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "medium" });

export const formatTimestamp = (ms: number | null) => (ms === null ? "—" : dateTime.format(new Date(ms)));

const shortDateTime = new Intl.DateTimeFormat(undefined, { dateStyle: "short", timeStyle: "short" });

/** Compact form for table cells; the details panel shows the full timestamp. */
export const formatShortTimestamp = (ms: number | null) =>
  ms === null ? "—" : shortDateTime.format(new Date(ms));

/** Exact size with the readable form, e.g. "1,536 bytes (1.5 KB)". */
export function formatExactBytes(bytes: number): string {
  const exact = `${count.format(bytes)} ${bytes === 1 ? "byte" : "bytes"}`;
  return bytes < 1024 ? exact : `${exact} (${formatBytes(bytes)})`;
}

/** Running clock for long operations, e.g. "0:07" or "1:02:15". */
export function formatElapsed(ms: number): string {
  const total = Math.floor(ms / 1000);
  const [h, m, s] = [Math.floor(total / 3600), Math.floor((total % 3600) / 60), total % 60];
  const pad = (n: number) => String(n).padStart(2, "0");
  return h > 0 ? `${h}:${pad(m)}:${pad(s)}` : `${m}:${pad(s)}`;
}

/** Last component of a path in either separator style. */
export function baseName(path: string): string {
  const trimmed = path.replace(/[\\/]+$/, "");
  return trimmed.split(/[\\/]/).pop() || trimmed || path;
}
