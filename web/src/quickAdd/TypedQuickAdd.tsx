import type { Member, Place, ShoppingSection } from "../api/household.types";
import { PLACE_NAMES, PLACES } from "../fridge/places";
import { SECTION_NAMES, SHOPPING_SECTIONS } from "../shopping/sections";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { HowManyField } from "../ui/HowManyField";
import { ProblemNote } from "../ui/Note";
import type { TypedKind } from "./quickAdd.types";
import { QUICK_ADD_WORDS } from "./quickAddKinds";
import { useQuickAdd } from "./QuickAddProvider";
import { useQuickAddSaving } from "./useQuickAddSaving";

interface TypedQuickAddProps {
  kind: TypedKind;
  people: Member[];
  myId: string | undefined;
}

const ANYONE = "";

function whoChoices(people: Member[], myId: string | undefined) {
  return [{ value: ANYONE, label: "Anyone" }, ...people.map((person) => ({ value: person.id, label: person.id === myId ? `${person.name} (you)` : person.name }))];
}

const WHERE_CHOICES = PLACES.map((place) => ({ value: place, label: PLACE_NAMES[place] }));

const LIST_CHOICES = SHOPPING_SECTIONS.map((section) => ({ value: section, label: SECTION_NAMES[section] }));

export function TypedQuickAdd({ kind, people, myId }: TypedQuickAddProps) {
  const quickAdd = useQuickAdd();
  const saving = useQuickAddSaving(kind);
  const words = QUICK_ADD_WORDS[kind];
  return (
    <form className="quick-add-form" onSubmit={saving.add} noValidate>
      {saving.justAdded && (
        <div role="status" className="quick-add-added">
          <span>{saving.justAdded.text}</span>
          <Button onClick={saving.undo}>Undo</Button>
        </div>
      )}
      <label className="field field-strong">
        {words.boxLabel}
        <input className="input" autoFocus value={quickAdd.typed} placeholder={words.placeholder} onChange={(event) => quickAdd.setTyped(event.target.value)} aria-invalid={saving.problem ? "true" : "false"} />
      </label>
      {kind !== "chore" && <HowManyField howMany={saving.howMany} onChange={saving.setHowMany} isRefused={Boolean(saving.problem)} />}
      {kind === "chore" && <ChoiceGroup label="Who" choices={whoChoices(people, myId)} chosen={saving.assigneeId ?? ANYONE} onChoose={(value) => saving.setAssigneeId(value || null)} />}
      {kind === "item" && <ChoiceGroup label="Where" choices={WHERE_CHOICES} chosen={saving.place} onChoose={(value) => saving.setPlace(value as Place)} />}
      {kind === "shopping" && <ChoiceGroup label="Which list" choices={LIST_CHOICES} chosen={saving.section} onChoose={(value) => saving.setSection(value as ShoppingSection)} />}
      <span className="muted">{words.hint}</span>
      {saving.problem && <ProblemNote>{saving.problem}</ProblemNote>}
      <div className="form-actions">
        <Button type="submit" isStrong disabled={saving.isSaving}>{saving.isSaving ? "Adding…" : "Add"}</Button>
        <Button onClick={quickAdd.close}>Close</Button>
      </div>
    </form>
  );
}
