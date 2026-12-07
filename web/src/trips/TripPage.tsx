import { useState, type ReactElement } from "react";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { ProblemNote } from "../ui/Note";
import { Button } from "../ui/Button";
import { AgentAddress } from "./AgentAddress";
import { CostsTab } from "./CostsTab";
import { IdeasTab } from "./IdeasTab";
import { InviteSheet } from "./InviteSheet";
import { EditTripSheet } from "./EditTripSheet";
import { PackingTab } from "./PackingTab";
import { PlanTab } from "./PlanTab";
import { TripHero } from "./TripHero";
import { TRIP_TABS, TripTabs, type TripTab } from "./TripTabs";
import { useTrip, type TripControls } from "./useTrip";
import type { Trip } from "../api/trips.types";

const TAB_CONTENT: Record<TripTab, (props: { trip: Trip; controls: TripControls }) => ReactElement> = {
  Plan: PlanTab,
  Costs: CostsTab,
  Packing: PackingTab,
  Ideas: IdeasTab,
};

interface TripPageProps {
  tripId: string;
  onBack: (() => void) | null;
}

export function LinkStopped() {
  return (
    <section aria-label="This invite has stopped working" className="trip-stopped">
      <h1 className="meal-prep-title">This invite has stopped working</h1>
      <p>The trip’s organiser turned off this link, or you were taken off the trip. Ask them for a new one.</p>
    </section>
  );
}

export function TripPage({ tripId, onBack }: TripPageProps) {
  const controls = useTrip(tripId);
  const [tab, setTab] = useState<TripTab>("Plan");
  const [isInviting, setIsInviting] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const { trip, problem } = controls;
  return (
    <div className="trip-page">
      {onBack && <Button className="trip-back" onClick={onBack}>‹ Trips</Button>}
      {problem && !trip && !onBack && <LinkStopped />}
      {problem && !trip && onBack && (
        <ProblemNote>
          Couldn’t load this trip. {problem} <Button onClick={controls.reload}>Try again</Button>
        </ProblemNote>
      )}
      {!trip && !problem && <LoadingPlaceholder label="Loading the trip" panels={2} rows={3} />}
      {trip && (
        <>
          <TripHero trip={trip} onInvite={trip.you.is_guest ? null : () => setIsInviting(true)} onEdit={trip.you.is_guest ? null : () => setIsEditing(true)} />
          {trip.agent_path && <AgentAddress tripId={trip.id} agentPath={trip.agent_path} />}
          <TripTabs current={tab} onChoose={setTab} />
          <div className="trip-panels">
            {TRIP_TABS.map((name) => {
              const Content = TAB_CONTENT[name];
              return (
                <div key={name} role="tabpanel" aria-label={name} className={`trip-panel trip-panel-${name.toLowerCase()}${name === tab ? " trip-panel-current" : ""}`}>
                  <Content trip={trip} controls={controls} />
                </div>
              );
            })}
          </div>
          {isEditing && <EditTripSheet trip={trip} onSaved={() => { setIsEditing(false); controls.reload(); }} onDeleted={() => onBack?.()} onClose={() => setIsEditing(false)} />}
          {isInviting && <InviteSheet trip={trip} controls={controls} onClose={() => setIsInviting(false)} />}
        </>
      )}
    </div>
  );
}
