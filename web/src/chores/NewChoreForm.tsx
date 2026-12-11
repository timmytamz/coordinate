import { useState, type FormEvent } from "react";
import { household } from "../api/household";
import type { Member } from "../api/household.types";
import { ApiProblem } from "../api/problems";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { ChoreFields, choreDraftFrom } from "./ChoreFields";

export function NewChoreForm({ members, onAdded, onCancel }: { members: Member[]; onAdded: () => void; onCancel: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const add = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setIsBusy(true);
    try {
      await household.addChore(choreDraftFrom(new FormData(event.currentTarget)));
      onAdded();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem ? failure.message : "That didn't save.");
    } finally {
      setIsBusy(false);
    }
  };
  return (
    <form className="form form-sheet" onSubmit={add} aria-label="New chore">
      <ChoreFields members={members} />
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel="Add chore" onCancel={onCancel} isBusy={isBusy} />
    </form>
  );
}
