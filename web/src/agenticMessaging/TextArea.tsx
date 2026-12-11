import type { TextareaHTMLAttributes } from "react";

interface TextAreaProps extends TextareaHTMLAttributes<HTMLTextAreaElement> {
  label: string;
}

export function TextArea({ label, rows = 2, ...textArea }: TextAreaProps) {
  return (
    <label className="field">
      {label}
      <textarea className="input textarea" rows={rows} {...textArea} />
    </label>
  );
}
