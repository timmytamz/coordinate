import { useState } from "react";
import { trips } from "../api/trips";
import type { Trip } from "../api/trips.types";
import { useQuickAdd } from "../quickAdd/QuickAddProvider";
import { Button } from "../ui/Button";
import { ConfirmSheet } from "../ui/ConfirmSheet";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { Sheet } from "../ui/Sheet";
import { useSubmit } from "../ui/useSubmit";
import { deleteTripQuestion } from "../undo/clearingWords";
import { useUndoableChange } from "../undo/useUndoableChange";

interface EditTripSheetProps {
  trip: Trip;
  onSaved: () => void;
  onDeleted: () => void;
  onClose: () => void;
}

function changesFrom(form: FormData) {
  const typed = (name: string) => String(form.get(name) ?? "").trim();
  return { name: typed("name"), place: typed("place"), starts_on: typed("starts_on"), ends_on: typed("ends_on") || null };
}

export function EditTripSheet({ trip, onSaved, onDeleted, onClose }: EditTripSheetProps) {
  const [isAsking, setIsAsking] = useState(false);
  const runUndoable = useUndoableChange(useQuickAdd().noteChange);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await trips.change(trip.id, changesFrom(form));
    onSaved();
  });
  const guests = trip.people.filter((person) => person.is_guest && !person.has_left).length;
  const deleteTrip = () => {
    const act = async () => {
      const receipt = await trips.forget(trip.id);
      onDeleted();
      return receipt;
    };
    void runUndoable({ act, doneWords: `Deleted ${trip.name}. Undo here, or later from What changed.`, failedWords: `Couldn’t delete ${trip.name}. It’s still there.` });
  };
  if (isAsking) return <ConfirmSheet {...deleteTripQuestion(trip.name, guests)} keepLabel="Keep the trip" onConfirm={deleteTrip} onKeep={() => setIsAsking(false)} />;
  return (
    <Sheet title="Edit trip" onClose={onClose}>
      <form className="trip-form" onSubmit={submit}>
        <Field label="Trip name" name="name" required defaultValue={trip.name} />
        <Field label="Where (optional)" name="place" defaultValue={trip.place ?? ""} />
        <div className="trip-form-pair">
          <Field label="From" name="starts_on" type="date" required defaultValue={trip.starts_on} />
          <Field label="To (optional)" name="ends_on" type="date" defaultValue={trip.ends_on ?? ""} />
        </div>
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <div className="sheet-actions">
          <Button type="submit" isStrong isPill disabled={isBusy}>Save</Button>
          <Button isPill onClick={onClose}>Cancel</Button>
        </div>
      </form>
      <div className="sheet-actions sheet-actions-apart">
        <Button isPill isDanger onClick={() => setIsAsking(true)}>Delete trip…</Button>
      </div>
    </Sheet>
  );
}
