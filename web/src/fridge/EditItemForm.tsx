import { useState } from "react";
import type { ItemChanges } from "../api/clearing.types";
import type { ItemView, Place } from "../api/household.types";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Field } from "../ui/Field";
import { FormActions } from "../ui/FormActions";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { PLACE_NAMES, PLACES } from "./places";

const PLACE_CHOICES = PLACES.map((place) => ({ value: place, label: PLACE_NAMES[place] }));

function changesFrom(form: FormData, place: Place): ItemChanges {
  const lowAt = String(form.get("lowAt") ?? "");
  return {
    name: String(form.get("name") ?? ""),
    place,
    unit: String(form.get("unit") ?? ""),
    use_by: String(form.get("useBy") ?? "") || null,
    low_at: lowAt ? Number(lowAt) : null,
  };
}

interface EditItemFormProps {
  item: ItemView;
  onSave: (changes: ItemChanges) => Promise<void>;
  onCancel: () => void;
}

export function EditItemForm({ item, onSave, onCancel }: EditItemFormProps) {
  const [place, setPlace] = useState<Place>(item.place);
  const { submit, problem } = useSubmit((form) => onSave(changesFrom(form, place)));
  return (
    <form className="form" onSubmit={submit} aria-label={`Edit ${item.name}`}>
      <Field label="Name" name="name" defaultValue={item.name} required />
      <ChoiceGroup label="Where it lives" choices={PLACE_CHOICES} chosen={place} onChoose={(chosen) => setPlace(chosen as Place)} />
      <Field label="Unit" name="unit" defaultValue={item.unit} placeholder="L, kg, bag" />
      <Field label="Use by" name="useBy" type="date" defaultValue={item.use_by ?? ""} />
      <Field label="Warn when down to" name="lowAt" type="number" min={0} step="any" defaultValue={item.low_at ?? ""} placeholder="optional" />
      <p className="muted">Change the amount with − and + on the list.</p>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <FormActions submitLabel="Save" onCancel={onCancel} />
    </form>
  );
}
