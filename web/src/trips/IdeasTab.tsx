import { trips } from "../api/trips";
import type { Trip, TripIdea } from "../api/trips.types";
import { useCelebrations } from "../motion/CelebrationProvider";
import { Button } from "../ui/Button";
import { AddOneLine } from "./AddOneLine";
import { authorWords } from "./People";
import { dayParts } from "./tripWords";
import type { TripControls } from "./useTrip";

function IdeaCard({ trip, idea, controls }: { trip: Trip; idea: TripIdea; controls: TripControls }) {
  const { celebrateTick } = useCelebrations();
  const heart = async (button: Element) => {
    await controls.change(() => trips.vote(trip.id, idea.id, !idea.has_my_vote));
    if (!idea.has_my_vote) celebrateTick(button);
  };
  return (
    <article aria-label={idea.title} className="trip-idea">
      <div className="trip-row-main">
        <h3 className="trip-plan-title">{idea.title}</h3>
        <span className="trip-small">{authorWords(idea.added_by)}</span>
      </div>
      <Button isPill className={idea.has_my_vote ? "tone-pink" : ""} aria-pressed={idea.has_my_vote} aria-label={`Vote for ${idea.title}`} onClick={(event) => heart(event.currentTarget)}>
        ♥ {idea.votes}
      </Button>
      <Button isPill aria-label={`Remove ${idea.title}`} onClick={() => controls.removeWithUndo("ideas", idea.id, idea.title)}>×</Button>
    </article>
  );
}

function FavouriteOntoDay({ trip, controls }: { trip: Trip; controls: TripControls }) {
  const favourite = trip.ideas[0];
  const firstDay = trip.days[0]?.day;
  if (!favourite || favourite.votes === 0 || !firstDay) return null;
  const { weekday } = dayParts(firstDay);
  return (
    <Button isStrong isPill onClick={() => controls.change(() => trips.ideaOntoDay(trip.id, favourite.id, firstDay))}>
      Put “{favourite.title}” on {weekday}
    </Button>
  );
}

export function IdeasTab({ trip, controls }: { trip: Trip; controls: TripControls }) {
  return (
    <div className="trip-stack">
      <p className="trip-small">Everyone, and their AIs, can drop ideas. Tap the heart to vote. Most loved first.</p>
      {trip.ideas.map((idea) => <IdeaCard key={idea.id} trip={trip} idea={idea} controls={controls} />)}
      <FavouriteOntoDay trip={trip} controls={controls} />
      <AddOneLine label="An idea" button="Add idea" onAdd={(title) => controls.change(() => trips.addIdea(trip.id, title))} />
    </div>
  );
}
