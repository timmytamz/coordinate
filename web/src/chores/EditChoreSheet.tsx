import type { Chore, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { Sheet } from "../ui/Sheet";
import { useSubmit } from "../ui/useSubmit";
import { ChoreFields, choreDraftFrom } from "./ChoreFields";
import type { ChoreEditing } from "./useChoreEditing.types";

export function EditChoreSheet({ chore, members, editing }: { chore: Chore; members: Member[]; editing: ChoreEditing }) {
  const { submit, problem } = useSubmit((form) => editing.save(chore, choreDraftFrom(form)));
  return (
    <Sheet title="Edit chore" onClose={editing.close}>
      <form className="form" onSubmit={submit} aria-label={`Edit ${chore.title}`}>
        <ChoreFields members={members} chore={chore} />
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <FormActions submitLabel="Save" onCancel={editing.close} />
      </form>
      <div className="sheet-actions sheet-actions-apart">
        <Button isPill isDanger onClick={() => editing.remove(chore)}>Delete chore</Button>
      </div>
    </Sheet>
  );
}
