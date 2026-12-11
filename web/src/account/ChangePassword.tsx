import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function ChangePassword({ onDone, onCancel }: { onDone: () => void; onCancel?: () => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await account.changePassword(String(form.get("current")), String(form.get("new")));
    onDone();
  });
  return (
    <form className="form form-stack" onSubmit={submit}>
      <Field label="Current password" name="current" type="password" autoComplete="current-password" required />
      <Field label="New password" name="new" type="password" autoComplete="new-password" minLength={12} required />
      <p className="muted">At least 12 characters.</p>
      <div className="form-actions">
        <Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Saving…" : "Save new password"}</Button>
        {onCancel && <Button onClick={onCancel} disabled={isBusy}>Cancel</Button>}
      </div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
