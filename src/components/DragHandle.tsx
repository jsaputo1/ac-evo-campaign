import type { ButtonHTMLAttributes } from "react";

export function DragHandle({
  label,
  disabled,
  ...props
}: {
  label: string;
  disabled?: boolean;
} & ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      type="button"
      className={`round-drag-handle${disabled ? " is-disabled" : ""}`}
      title={disabled ? undefined : "Drag to reorder"}
      aria-label={label}
      disabled={disabled}
      {...(disabled ? {} : props)}
    >
      <span aria-hidden>⋮⋮</span>
    </button>
  );
}
