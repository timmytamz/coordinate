import { useState } from "react";
import { clearing } from "../api/clearing";
import type { ShoppingEntry, ShoppingSection } from "../api/household.types";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { ConfirmSheet } from "../ui/ConfirmSheet";
import { clearShoppingQuestion, things } from "../undo/clearingWords";
import { useUndoableChange } from "../undo/useUndoableChange";
import { entriesIn, SECTION_NAMES } from "./sections";

const BOTH = "both";

interface ClearShoppingProps {
  section: ShoppingSection;
  entries: ShoppingEntry[];
  onCleared: () => void;
}

export function ClearShopping({ section, entries, onCleared }: ClearShoppingProps) {
  const [chosen, setChosen] = useState<string | null>(null);
  const runUndoable = useUndoableChange(onCleared);
  const counts = { everyday: entriesIn(entries, "everyday").length, meal_prep: entriesIn(entries, "meal_prep").length };
  if (entries.length === 0) return null;
  const choices = [
    { value: "everyday", label: `Everyday · ${counts.everyday}` },
    { value: "meal_prep", label: `Meal prep · ${counts.meal_prep}` },
    { value: BOTH, label: `Both lists · ${entries.length}` },
  ];
  const which = chosen === BOTH ? null : ((chosen ?? section) as ShoppingSection);
  const howMany = which === null ? entries.length : counts[which];
  const clear = () => {
    setChosen(null);
    void runUndoable({
      act: () => clearing.clearShopping(which),
      doneWords: `Took ${things(howMany)} off the list.`,
      failedWords: "Couldn’t clear the list, so nothing was taken off.",
    });
  };
  return (
    <>
      <Button isPill isDanger onClick={() => setChosen(section)}>Clear {SECTION_NAMES[section]}…</Button>
      {chosen !== null && (
        <ConfirmSheet {...clearShoppingQuestion(which, counts)} keepLabel="Keep them" onConfirm={clear} onKeep={() => setChosen(null)}>
          <ChoiceGroup label="What to clear" choices={choices} chosen={chosen} onChoose={setChosen} />
        </ConfirmSheet>
      )}
    </>
  );
}
