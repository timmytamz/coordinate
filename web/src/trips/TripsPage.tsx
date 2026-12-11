import { useState } from "react";
import { trips } from "../api/trips";
import type { TripSummary } from "../api/trips.types";
import { useResource } from "../api/useResource";
import { useHouseholdChanges } from "../quickAdd/QuickAddProvider";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { PageHeader } from "../ui/PageHeader";
import { StartTripSheet } from "./StartTripSheet";
import { TripPage } from "./TripPage";
import { dollars, countdownWords, tripDates } from "./tripWords";
import { openTrip, useTripChoice } from "./useTripChoice";

function TripCard({ trip }: { trip: TripSummary }) {
  const spent = trip.spent_cents > 0 ? ` · ${dollars(trip.spent_cents)} so far` : "";
  return (
    <a href={`/trips?trip=${trip.id}`} className={`trip-card tone-${trip.colour}`} onClick={(event) => (event.preventDefault(), openTrip(trip.id))}>
      <span className="trip-countdown">{countdownWords(trip.days_to_go, trip.is_over)}</span>
      <span className="trip-card-name">{trip.name}</span>
      <span className="trip-when">{tripDates(trip.starts_on, trip.ends_on)} · {trip.plan_count} {trip.plan_count === 1 ? "plan" : "plans"}{spent}</span>
    </a>
  );
}

function NoTripsYet() {
  return (
    <section aria-label="Going somewhere?" className="meal-prep-first-run">
      <h2 className="meal-prep-title">Going somewhere?</h2>
      <p>A weekend away, a birthday, a wedding. Plan it here with your home and friends, or just tell your AI:</p>
      <p className="meal-prep-example">“Start a trip to Byron for the long weekend and invite Sam and Priya.”</p>
    </section>
  );
}

function TripList() {
  const list = useResource(trips.list, useHouseholdChanges());
  const [isStarting, setIsStarting] = useState(false);
  return (
    <>
      <PageHeader kicker="Coordinate" title="Trips & events" />
      <p className="trip-small">Plan together, with your own AIs or right here.</p>
      {list.isLoading && !list.value && <LoadingPlaceholder label="Loading your trips" panels={2} />}
      {list.value?.length === 0 && <NoTripsYet />}
      {list.value && list.value.length > 0 && (
        <div className="trip-cards">{list.value.map((trip) => <TripCard key={trip.id} trip={trip} />)}</div>
      )}
      <Button isStrong isPill className="self-start" onClick={() => setIsStarting(true)}>Start a trip or event</Button>
      {isStarting && <StartTripSheet onClose={() => setIsStarting(false)} onStarted={(trip) => openTrip(trip.id)} />}
    </>
  );
}

export function TripsPage() {
  const tripId = useTripChoice();
  return tripId ? <TripPage tripId={tripId} onBack={() => openTrip(null)} /> : <TripList />;
}
