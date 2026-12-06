import { useState } from "react";
import { trips } from "../api/trips";
import type { Trip, TripPlan } from "../api/trips.types";
import { useCelebrations } from "../motion/CelebrationProvider";
import { Button } from "../ui/Button";
import { PlanSheet } from "./PlanSheet";
import { authorWords } from "./People";
import { dayParts, planTime } from "./tripWords";
import type { TripControls } from "./useTrip";

function PlanCard({ trip, plan, controls }: { trip: Trip; plan: TripPlan; controls: TripControls }) {
  const { celebrateTick } = useCelebrations();
  const toggleBooked = async (from: Element) => {
    await controls.change(() => trips.book(trip.id, plan.id, !plan.is_booked));
    if (!plan.is_booked) celebrateTick(from);
  };
  return (
    <article aria-label={plan.title} className="trip-plan">
      <span className="trip-plan-time">{plan.time ? planTime(plan.time) : ""}</span>
      <div className="trip-plan-body">
        <h3 className="trip-plan-title">{plan.title}</h3>
        {plan.detail && <div className="trip-small">{plan.detail}</div>}
        <div className="trip-small">{authorWords(plan.added_by)}</div>
        <div className="trip-plan-actions">
          <Button isPill className={plan.is_booked ? "tone-butter" : ""} aria-pressed={plan.is_booked} onClick={(event) => toggleBooked(event.currentTarget)}>
            {plan.is_booked ? "Booked ✓" : "Mark booked"}
          </Button>
          <Button isPill aria-label={`Remove ${plan.title}`} onClick={() => controls.removeWithUndo("plans", plan.id, plan.title)}>Remove</Button>
        </div>
      </div>
    </article>
  );
}

function DayMarker({ day, isFirst }: { day: string; isFirst: boolean }) {
  const { weekday, date } = dayParts(day);
  return (
    <div className="trip-day-marker" aria-hidden="true">
      <div className={`trip-day-date${isFirst ? " tone-butter" : ""}`}>
        <span className="trip-day-weekday">{weekday}</span>
        <span className="trip-day-number">{date}</span>
      </div>
      <div className="trip-day-line" />
    </div>
  );
}

export function PlanTab({ trip, controls }: { trip: Trip; controls: TripControls }) {
  const [addingTo, setAddingTo] = useState<string | null>(null);
  return (
    <div className="trip-days">
      {trip.days.map(({ day, plans }, index) => (
        <section key={day} aria-label={`${dayParts(day).weekday} ${dayParts(day).date}`} className="trip-day">
          <DayMarker day={day} isFirst={index === 0} />
          <div className="trip-day-plans">
            {plans.map((plan) => <PlanCard key={plan.id} trip={trip} plan={plan} controls={controls} />)}
            <Button isPill className="trip-add-to-day" onClick={() => setAddingTo(day)}>+ Add to {dayParts(day).weekday} {dayParts(day).date}</Button>
          </div>
        </section>
      ))}
      {addingTo && <PlanSheet trip={trip} day={addingTo} controls={controls} onClose={() => setAddingTo(null)} />}
    </div>
  );
}
