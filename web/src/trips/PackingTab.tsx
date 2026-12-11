import { useState } from "react";
import { trips } from "../api/trips";
import type { PackingItem, Trip } from "../api/trips.types";
import { Button } from "../ui/Button";
import { AddOneLine } from "./AddOneLine";
import { nameOf } from "./People";
import { packedWords } from "./tripWords";
import type { TripControls } from "./useTrip";

function PackingRow({ trip, item, controls }: { trip: Trip; item: PackingItem; controls: TripControls }) {
  const [pending, setPending] = useState<boolean | null>(null);
  const isPacked = pending ?? item.is_packed;
  const pack = (packed: boolean) => {
    setPending(packed);
    controls.change(() => trips.pack(trip.id, item.id, packed)).finally(() => setPending(null));
  };
  return (
    <li className="trip-row">
      <label className="trip-check trip-row-main">
        <input type="checkbox" checked={isPacked} onChange={(event) => pack(event.target.checked)} />
        <span className={isPacked ? "trip-packed" : ""}>{item.name}</span>
      </label>
      <span className="chip tone-stone">{item.bringer ? nameOf(trip.people, item.bringer) : "Anyone"}</span>
      <Button isPill aria-label={`Remove ${item.name}`} onClick={() => controls.removeWithUndo("packing", item.id, item.name)}>×</Button>
    </li>
  );
}

export function PackingTab({ trip, controls }: { trip: Trip; controls: TripControls }) {
  return (
    <div className="trip-stack">
      <div className="trip-heading-row">
        <h2 className="trip-heading">What to bring</h2>
        {trip.packing.length > 0 && <span className="chip tone-butter">{packedWords(trip.packed_count, trip.packing.length)}</span>}
      </div>
      {trip.packing.length === 0 ? (
        <p className="trip-small">Nothing on the packing list yet.</p>
      ) : (
        <ul aria-label="What to bring" className="trip-list">
          {trip.packing.map((item) => <PackingRow key={item.id} trip={trip} item={item} controls={controls} />)}
        </ul>
      )}
      <AddOneLine label="Something to bring" button="Add to packing" onAdd={(name) => controls.change(() => trips.addPacking(trip.id, name, null))} />
    </div>
  );
}
