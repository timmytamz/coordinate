import { useState } from "react";
import { trips } from "../api/trips";
import type { NewTrip, Trip, TripColour } from "../api/trips.types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { Sheet } from "../ui/Sheet";

const COLOURS: { value: TripColour; label: string }[] = [
  { value: "salmon", label: "Salmon" },
  { value: "butter", label: "Butter" },
  { value: "pink", label: "Pink" },
  { value: "sky", label: "Sky" },
];

function tripFrom(form: FormData, colour: TripColour): NewTrip {
  const typed = (name: string) => String(form.get(name) ?? "").trim();
  return {
    name: typed("name"),
    starts_on: typed("starts_on"),
    colour,
    ...(typed("place") ? { place: typed("place") } : {}),
    ...(typed("ends_on") ? { ends_on: typed("ends_on") } : {}),
  };
}

export function StartTripSheet({ onStarted, onClose }: { onStarted: (trip: Trip) => void; onClose: () => void }) {
  const [colour, setColour] = useState<TripColour>("sky");
  const { submit, problem, isBusy } = useSubmit(async (form) => onStarted(await trips.start(tripFrom(form, colour))));
  return (
    <Sheet title="Start a trip or event" onClose={onClose}>
      <form className="trip-form" onSubmit={submit}>
        <Field label="What is it?" name="name" required autoFocus placeholder="Byron Bay long weekend" />
        <Field label="Where (optional)" name="place" />
        <div className="trip-form-pair">
          <Field label="From" name="starts_on" type="date" required />
          <Field label="To (optional)" name="ends_on" type="date" />
        </div>
        <fieldset className="trip-colours">
          <legend className="field-legend">Colour</legend>
          {COLOURS.map((choice) => (
            <label key={choice.value} className={`trip-colour tone-${choice.value}`}>
              <input type="radio" name="colour" aria-label={choice.label} checked={colour === choice.value} onChange={() => setColour(choice.value)} />
              <span aria-hidden="true">{colour === choice.value ? "✓" : ""}</span>
            </label>
          ))}
        </fieldset>
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <Button type="submit" isStrong isPill disabled={isBusy}>Start it</Button>
      </form>
    </Sheet>
  );
}
