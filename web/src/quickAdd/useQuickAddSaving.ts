import { useState, type FormEvent } from "react";
import { household, undoLatestChangeTo } from "../api/household";
import type { Place, ShoppingSection } from "../api/household.types";
import { ApiProblem } from "../api/problems";
import { START_WITH_ONE } from "../ui/howMany";
import type { HowMany } from "../ui/ui.types";
import type { JustAdded, TypedKind } from "./quickAdd.types";
import { shoppingDraftFor } from "../shopping/shoppingAmount";
import { addedToShopping, choreDraftFor, hasWords, itemDraftFor, QUICK_ADD_WORDS } from "./quickAddKinds";
import { useQuickAdd } from "./QuickAddProvider";

const COULD_NOT_SAVE = "That didn’t save, your words are still here. Check your connection and tap Add again.";

interface QuickAddChoices {
  assigneeId: string | null;
  place: Place;
  section: ShoppingSection;
  howMany: HowMany;
}

async function saveTyped(kind: TypedKind, typed: string, choices: QuickAddChoices): Promise<string> {
  if (kind === "chore") return (await household.addChore(choreDraftFor(typed, choices.assigneeId))).id;
  if (kind === "item") return (await household.addItem(itemDraftFor(typed, choices.place, choices.howMany))).id;
  return (await household.addToShopping(shoppingDraftFor(typed, choices.section, choices.howMany))).id;
}

function addedWords(kind: TypedKind, name: string, section: ShoppingSection): string {
  return kind === "shopping" ? addedToShopping(name, section) : QUICK_ADD_WORDS[kind].added(name);
}

export function useQuickAddSaving(kind: TypedKind) {
  const quickAdd = useQuickAdd();
  const [assigneeId, setAssigneeId] = useState<string | null>(null);
  const [place, setPlace] = useState<Place>("fridge");
  const [section, setSection] = useState<ShoppingSection>("everyday");
  const [howMany, setHowMany] = useState<HowMany>(START_WITH_ONE);
  const [problem, setProblem] = useState<string | null>(null);
  const [justAdded, setJustAdded] = useState<JustAdded | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const add = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!hasWords(quickAdd.typed)) return setProblem(QUICK_ADD_WORDS[kind].nothingTyped);
    setIsSaving(true);
    try {
      const recordId = await saveTyped(kind, quickAdd.typed, { assigneeId, place, section, howMany });
      setJustAdded({ text: addedWords(kind, quickAdd.typed.trim(), section), recordId });
      setProblem(null);
      quickAdd.setTyped("");
      setHowMany(START_WITH_ONE);
      quickAdd.noteChange();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem && failure.kind === "refused" ? failure.message : COULD_NOT_SAVE);
    } finally {
      setIsSaving(false);
    }
  };
  const undo = async () => {
    if (!justAdded) return;
    await undoLatestChangeTo(justAdded.recordId);
    setJustAdded(null);
    quickAdd.noteChange();
  };
  return { assigneeId, setAssigneeId, place, setPlace, section, setSection, howMany, setHowMany, problem, justAdded, isSaving, add, undo };
}
