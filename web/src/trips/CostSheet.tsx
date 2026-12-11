import { useState } from "react";
import { ApiProblem } from "../api/problems";
import { trips } from "../api/trips";
import type { Trip } from "../api/trips.types";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { Sheet } from "../ui/Sheet";
import { centsFromTyped, dollars } from "./tripWords";
import type { TripControls } from "./useTrip";

interface CostSheetProps {
  trip: Trip;
  controls: TripControls;
  onClose: () => void;
}

const NO_AMOUNT = "Give an amount, like 240.00.";

export function CostSheet({ trip, controls, onClose }: CostSheetProps) {
  const here = trip.people.filter((person) => !person.has_left);
  const [paidBy, setPaidBy] = useState(trip.you.person_id);
  const [sharers, setSharers] = useState(here.map((person) => person.id));
  const [amount, setAmount] = useState("");
  const cents = centsFromTyped(amount);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    if (!cents || cents <= 0) throw new ApiProblem("refused", NO_AMOUNT);
    await controls.change(() => trips.addCost(trip.id, { what: String(form.get("what") ?? ""), amount: cents / 100, paid_by: paidBy, shared_by: sharers }));
    onClose();
  });
  const toggle = (personId: string) => setSharers((current) => (current.includes(personId) ? current.filter((id) => id !== personId) : [...current, personId]));
  const eachShare = cents && cents > 0 && sharers.length > 0 ? dollars(Math.floor(cents / sharers.length), trip.currency) : "";
  return (
    <Sheet title="Add a cost" onClose={onClose}>
      <form className="trip-form" onSubmit={submit}>
        <Field label="What for?" name="what" required autoFocus />
        <Field label={`How much (${trip.currency})`} inputMode="decimal" value={amount} onChange={(event) => setAmount(event.target.value)} required />
        <ChoiceGroup label="Who paid?" choices={here.map((person) => ({ value: person.id, label: person.name }))} chosen={paidBy} onChoose={setPaidBy} />
        <fieldset className="trip-sharers">
          <legend className="field-legend">Split between</legend>
          {here.map((person) => (
            <label key={person.id} className="trip-check">
              <input type="checkbox" checked={sharers.includes(person.id)} onChange={() => toggle(person.id)} />
              <span className="trip-row-main">{person.name}</span>
              {sharers.includes(person.id) && <span className="trip-money">{eachShare}</span>}
            </label>
          ))}
        </fieldset>
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <Button type="submit" isStrong isPill disabled={isBusy || sharers.length === 0}>Add cost</Button>
      </form>
    </Sheet>
  );
}
