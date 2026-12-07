import { useState } from "react";
import { clearing } from "../api/clearing";
import type { ItemView, Place } from "../api/household.types";
import { Button } from "../ui/Button";
import { ConfirmSheet } from "../ui/ConfirmSheet";
import { clearPlaceQuestion, things } from "../undo/clearingWords";
import { useUndoableChange } from "../undo/useUndoableChange";
import { PLACE_NAMES } from "./places";

const isKept = (item: ItemView) => (item.saved_for ?? []).length > 0;

export function ClearPlace({ place, items, onCleared }: { place: Place; items: ItemView[]; onCleared: () => void }) {
  const [isAsking, setIsAsking] = useState(false);
  const runUndoable = useUndoableChange(onCleared);
  if (items.length === 0) return null;
  const placeName = PLACE_NAMES[place].toLowerCase();
  const clear = () => {
    setIsAsking(false);
    void runUndoable({
      act: () => clearing.clearPlace(place),
      doneWords: `Cleared ${things(items.length)} from the ${placeName}. Undo here, or later from What changed.`,
      failedWords: `Couldn’t clear the ${placeName}, so nothing was taken out.`,
    });
  };
  return (
    <>
      <Button isPill isDanger onClick={() => setIsAsking(true)}>Clear {placeName}…</Button>
      {isAsking && <ConfirmSheet {...clearPlaceQuestion(PLACE_NAMES[place], items.length, items.filter(isKept).length)} keepLabel="Keep them" onConfirm={clear} onKeep={() => setIsAsking(false)} />}
    </>
  );
}
