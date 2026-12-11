import { account } from "../api/account";
import { twoStep } from "../api/privacy";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function DeleteAccount({ onDeleted, onCancel }: { onDeleted: () => void; onCancel?: () => void }) {
  const status = useResource(twoStep.status);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await account.deleteAccount(String(form.get("password")), String(form.get("code") ?? ""));
    onDeleted();
  });
  return (
    <form className="form form-stack" onSubmit={submit}>
      <p className="muted">You leave every household. If you’re the only owner of a shared household, transfer ownership first.</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      {status.value?.is_on && <Field label="Code from your app, or a backup code" name="code" autoComplete="one-time-code" required />}
      <div className="form-actions">
        <Button type="submit" isStrong disabled={isBusy || status.isLoading}>{isBusy ? "Deleting…" : "Delete my account for good"}</Button>
        {onCancel && <Button onClick={onCancel} disabled={isBusy}>Cancel</Button>}
      </div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
