import { account } from "../api/account";
import { twoStep } from "../api/privacy";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function DeleteAccount({ onDeleted }: { onDeleted: () => void }) {
  const status = useResource(twoStep.status);
  const { submit, problem } = useSubmit(async (form) => {
    await account.deleteAccount(String(form.get("password")), String(form.get("code") ?? ""));
    onDeleted();
  });
  return (
    <form className="form" onSubmit={submit}>
      <p className="muted">You leave every household. If you're the only owner of a household with other people, hand it over first.</p>
      <Field label="Your password" name="password" type="password" autoComplete="current-password" required />
      {status.value?.is_on && <Field label="Code from your app, or a backup code" name="code" autoComplete="one-time-code" required />}
      <Button type="submit" isStrong>Delete my account for good</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
