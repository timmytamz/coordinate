import { useId } from "react";
import type { InputHTMLAttributes } from "react";

interface FieldProps extends InputHTMLAttributes<HTMLInputElement> {
  label: string;
  hint?: string;
}

export function Field({ label, hint, ...input }: FieldProps) {
  const hintId = useId();
  return (
    <label className="field">
      {label}
      <input className="input" aria-describedby={hint ? hintId : undefined} {...input} />
      {hint && <span id={hintId} className="field-hint">{hint}</span>}
    </label>
  );
}
