import { useState } from "react";
import { households } from "../api/account";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

export function RenameHousehold({ currentName, onRenamed }: { currentName: string; onRenamed: () => void }) {
  const [isRenaming, setIsRenaming] = useState(false);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await households.rename(String(form.get("name")));
    setIsRenaming(false);
    onRenamed();
  });
  if (!isRenaming) return <Button onClick={() => setIsRenaming(true)}>Rename household</Button>;
  return (
    <form className="inline-form" onSubmit={submit}>
      <Field label="Household name" name="name" defaultValue={currentName} required />
      <Button type="submit" isStrong disabled={isBusy}>Save name</Button>
      <Button onClick={() => setIsRenaming(false)} disabled={isBusy}>Cancel</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
