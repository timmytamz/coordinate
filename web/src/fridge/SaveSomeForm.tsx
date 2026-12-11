import { useState } from "react";
import { savings } from "../api/savings";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Field } from "../ui/Field";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { amountToSend } from "../ui/howMany";
import { useSubmit } from "../ui/useSubmit";
import { freeNow, howMuchLabel } from "./savingWords";
import type { SaveSomeFormProps } from "./saving.types";

const FOR_ME = "";

export function SaveSomeForm({ item, members, myId, onSaved, onCancel }: SaveSomeFormProps) {
  const [forPerson, setForPerson] = useState(FOR_ME);
  const others = members.filter((member) => member.id !== myId);
  const choices = [{ value: FOR_ME, label: "Me" }, ...others.map((member) => ({ value: member.name, label: member.name }))];
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const typed = String(form.get("quantity") ?? "");
    const outcome = await savings.save({
      name: item.name,
      quantity: typed.trim() ? amountToSend(typed) : null,
      unit: item.unit,
      purpose: String(form.get("purpose") ?? ""),
      needed_by: String(form.get("neededBy") ?? "") || null,
      for_person: forPerson || null,
    });
    onSaved(outcome.short_by);
  });
  return (
    <form className="form form-stack" aria-label={`Save some ${item.name}`} onSubmit={submit}>
      <Field label={howMuchLabel(item.unit)} name="quantity" inputMode="decimal" />
      <p className="muted">{freeNow(item)}</p>
      <Field label="What for" name="purpose" placeholder="e.g. lemon tart" />
      <Field label="When it’s needed" name="neededBy" type="date" />
      {others.length > 0 && <ChoiceGroup label="For" choices={choices} chosen={forPerson} onChoose={setForPerson} />}
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel="Save" onCancel={onCancel} isBusy={isBusy} />
    </form>
  );
}
