import type { StatusTone } from "../lib/describe";

const TONE_CLASS: Record<StatusTone, string> = {
  identical: "text-identical",
  different: "text-different",
  oneSide: "text-one-side",
  unable: "text-unable",
  neutral: "text-neutral",
};

export const toneClass = (tone: StatusTone) => TONE_CLASS[tone];

/** One small stroke icon set for statuses, always shown next to a text label. */
export function StatusIcon({ tone, side }: { tone: StatusTone; side?: "left" | "right" }) {
  const path = (() => {
    switch (tone) {
      case "identical":
        return <path d="M3.5 8.5l3 3 6-7" />;
      case "different":
        return (
          <>
            <path d="M3 6h10M3 10h10" />
            <path d="M10 3L6 13" />
          </>
        );
      case "oneSide":
        return side === "right" ? <path d="M3 8h9M9 5l3 3-3 3" /> : <path d="M13 8H4M7 5L4 8l3 3" />;
      case "unable":
        return (
          <>
            <path d="M8 2.5l6 11H2z" />
            <path d="M8 7v3M8 11.8v.2" />
          </>
        );
      case "neutral":
        return <path d="M3 8h10" />;
    }
  })();
  return (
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
      className={`shrink-0 ${TONE_CLASS[tone]}`}
    >
      {path}
    </svg>
  );
}
