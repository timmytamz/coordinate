import { account } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function ChangePassword({ onDone }: { onDone: () => void }) {
  const { submit, problem } = useSubmit(async (form) => {
    await account.changePassword(String(form.get("current")), String(form.get("new")));
    onDone();
  });
  return (
    <form className="form" onSubmit={submit}>
      <Field label="Current password" name="current" type="password" autoComplete="current-password" required />
      <Field label="New password" name="new" type="password" autoComplete="new-password" required />
      <Button type="submit" isStrong>Save new password</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
