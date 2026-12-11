import { useState } from "react";
import { trips } from "../api/trips";
import type { Transfer, Trip } from "../api/trips.types";
import { useCelebrations } from "../motion/CelebrationProvider";
import { Button } from "../ui/Button";
import { CostSheet } from "./CostSheet";
import { PersonFace, nameOf } from "./People";
import { dollars } from "./tripWords";
import type { TripControls } from "./useTrip";

function SettleRow({ trip, transfer, controls }: { trip: Trip; transfer: Transfer; controls: TripControls }) {
  const { celebrateTick } = useCelebrations();
  const payer = trip.people.find((person) => person.id === transfer.from);
  const [from, to] = [nameOf(trip.people, transfer.from), nameOf(trip.people, transfer.to)];
  const markPaid = async (button: Element) => {
    await controls.change(() => trips.markPaid(trip.id, transfer.from, transfer.to, transfer.cents));
    celebrateTick(button);
  };
  return (
    <li className="trip-settle">
      {payer && <PersonFace person={payer} />}
      <span className="trip-settle-words"><b>{from}</b> pays <b>{to}</b></span>
      <span className="trip-money">{dollars(transfer.cents, trip.currency)}</span>
      <Button isPill aria-label={`${from} paid ${to}`} onClick={(event) => markPaid(event.currentTarget)}>Paid</Button>
    </li>
  );
}

function shareWords(trip: Trip, shareCount: number): string {
  if (shareCount === trip.people.filter((person) => !person.has_left).length) return "split between everyone";
  return shareCount === 1 ? "1 person" : `split ${shareCount} ways`;
}

export function CostsTab({ trip, controls }: { trip: Trip; controls: TripControls }) {
  const [isAdding, setIsAdding] = useState(false);
  return (
    <div className="trip-stack">
      <section aria-label="Spent together" className="budget-panel">
        <span className="budget-label">Spent together</span>
        <span className="budget-spend">{dollars(trip.spent_cents, trip.currency)}</span>
      </section>
      <h2 className="trip-heading">To settle up</h2>
      {trip.settle_up.length === 0 ? (
        <p className="trip-small">Everyone’s square.</p>
      ) : (
        <ul aria-label="To settle up" className="trip-list">
          {trip.settle_up.map((transfer) => <SettleRow key={`${transfer.from}-${transfer.to}`} trip={trip} transfer={transfer} controls={controls} />)}
        </ul>
      )}
      <h2 className="trip-heading">Paid so far</h2>
      {trip.costs.length === 0 ? (
        <p className="trip-small">No costs added yet.</p>
      ) : (
        <ul aria-label="Paid so far" className="trip-list">
          {trip.costs.map((cost) => (
            <li key={cost.id} className="trip-row">
              <div className="trip-row-main">
                <b>{cost.what}</b>
                <span className="trip-small">{nameOf(trip.people, cost.paid_by)} paid · {shareWords(trip, cost.shares.length)}</span>
              </div>
              <span className="trip-money">{dollars(cost.cents, trip.currency)}</span>
              <Button isPill aria-label={`Remove ${cost.what}`} onClick={() => controls.removeWithUndo("costs", cost.id, cost.what)}>×</Button>
            </li>
          ))}
        </ul>
      )}
      <Button isPill className="self-start" onClick={() => setIsAdding(true)}>+ Add a cost</Button>
      {isAdding && <CostSheet trip={trip} controls={controls} onClose={() => setIsAdding(false)} />}
    </div>
  );
}
