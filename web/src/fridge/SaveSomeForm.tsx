import { useState } from "react";
import { savings } from "../api/savings";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Field } from "../ui/Field";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import type { SaveSomeFormProps } from "./saving.types";

const FOR_ME = "";

export function SaveSomeForm({ item, members, myId, onSaved, onCancel }: SaveSomeFormProps) {
  const [forPerson, setForPerson] = useState(FOR_ME);
  const others = members.filter((member) => member.id !== myId);
  const choices = [{ value: FOR_ME, label: "Me" }, ...others.map((member) => ({ value: member.name, label: member.name }))];
  const { submit, problem } = useSubmit(async (form) => {
    const amount = String(form.get("quantity") ?? "");
    const outcome = await savings.save({
      name: item.name,
      quantity: amount ? Number(amount) : null,
      unit: item.unit,
      purpose: String(form.get("purpose") ?? ""),
      needed_by: String(form.get("neededBy") ?? "") || null,
      for_person: forPerson || null,
    });
    onSaved(outcome.short_by);
  });
  return (
    <form className="form" aria-label={`Save some ${item.name}`} onSubmit={submit}>
      <Field label="How much" name="quantity" type="number" min={0} step="any" placeholder={`up to ${item.free}`} />
      <Field label="What for" name="purpose" placeholder="e.g. lemon tart" />
      <Field label="When it’s needed" name="neededBy" type="date" />
      {others.length > 0 && <ChoiceGroup label="For" choices={choices} chosen={forPerson} onChoose={setForPerson} />}
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel="Save" onCancel={onCancel} />
    </form>
  );
}
