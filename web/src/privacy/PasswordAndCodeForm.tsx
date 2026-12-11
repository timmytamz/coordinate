import type { ReactNode } from "react";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

interface PasswordAndCodeFormProps {
  title: string;
  explanation: ReactNode;
  action: string;
  cancelLabel: string;
  onConfirmed: (password: string, code: string) => Promise<void>;
  onCancel: () => void;
}

export function PasswordAndCodeForm({ title, explanation, action, cancelLabel, onConfirmed, onCancel }: PasswordAndCodeFormProps) {
  const { submit, problem, isBusy } = useSubmit((form) => onConfirmed(String(form.get("password")), String(form.get("code"))));
  return (
    <form className="form form-stack" onSubmit={submit}>
      <h2 className="sheet-title">{title}</h2>
      <p>{explanation}</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      <Field label="Code from your app, or a backup code" name="code" autoComplete="one-time-code" required />
      <div className="toolbar">
        <Button type="submit" isStrong disabled={isBusy}>{action}</Button>
        <Button onClick={onCancel}>{cancelLabel}</Button>
      </div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
