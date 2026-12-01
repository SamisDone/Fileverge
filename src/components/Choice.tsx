/** A row of mutually exclusive options, shown as pressed buttons (same look as the status filters). */
export function Choice<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  /** Accessible name of the group. */
  label: string;
  options: readonly { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div role="group" aria-label={label} className="flex flex-wrap gap-1">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={value === option.value}
          onClick={() => {
            onChange(option.value);
          }}
          className={`h-7 rounded border px-2.5 ${
            value === option.value
              ? "border-line-strong bg-sunken font-semibold"
              : "border-transparent text-muted hover:bg-sunken hover:text-text"
          }`}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}
