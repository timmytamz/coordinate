import { useState } from "react";
import { trips } from "../api/trips";
import type { NewPlan, Trip } from "../api/trips.types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { Sheet } from "../ui/Sheet";
import { centsFromTyped, dayParts } from "./tripWords";
import type { TripControls } from "./useTrip";

interface PlanSheetProps {
  trip: Trip;
  day: string;
  controls: TripControls;
  onClose: () => void;
}

function planFrom(form: FormData, day: string): NewPlan {
  const typed = (name: string) => String(form.get(name) ?? "").trim();
  const cents = centsFromTyped(typed("cost"));
  return {
    day,
    title: typed("title"),
    ...(typed("time") ? { time: typed("time") } : {}),
    ...(typed("detail") ? { detail: typed("detail") } : {}),
    is_booked: form.get("is_booked") === "on",
    ...(cents ? { cost: cents / 100 } : {}),
  };
}

export function PlanSheet({ trip, day, controls, onClose }: PlanSheetProps) {
  const [isBooked, setIsBooked] = useState(false);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await controls.change(() => trips.addPlan(trip.id, planFrom(form, day)));
    onClose();
  });
  const { weekday, date } = dayParts(day);
  return (
    <Sheet title={`Add to ${weekday} ${date}`} onClose={onClose}>
      <form className="trip-form" onSubmit={submit}>
        <Field label="What’s the plan?" name="title" required autoFocus />
        <div className="trip-form-pair">
          <Field label="Time (optional)" name="time" type="time" />
          <Field label="Cost (optional)" name="cost" inputMode="decimal" placeholder="$0.00" />
        </div>
        <Field label="Where or booking ref (optional)" name="detail" />
        <label className="trip-check">
          <input type="checkbox" name="is_booked" checked={isBooked} onChange={(event) => setIsBooked(event.target.checked)} />
          It’s booked
        </label>
        <p className="trip-small">A cost here also goes on Costs, paid by you and split between everyone.</p>
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <Button type="submit" isStrong isPill disabled={isBusy}>Add to {weekday}</Button>
      </form>
    </Sheet>
  );
}
