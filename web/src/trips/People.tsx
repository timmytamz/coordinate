import type { TripPerson } from "../api/trips.types";
import { toneClass } from "../ui/tones";

export function PersonFace({ person }: { person: TripPerson }) {
  return (
    <span role="img" aria-label={person.name} className={`trip-face ${toneClass(person.colour)}`}>
      {person.name.slice(0, 1)}
    </span>
  );
}

export function Faces({ people }: { people: TripPerson[] }) {
  return (
    <span className="trip-faces">
      {people.filter((person) => !person.has_left).map((person) => <PersonFace key={person.id} person={person} />)}
    </span>
  );
}

export function nameOf(people: TripPerson[], personId: string): string {
  const person = people.find((someone) => someone.id === personId);
  if (!person) return "Someone";
  return person.has_left ? `${person.name} (left)` : person.name;
}

export function authorWords(author: { name: string; agent: string | null }): string {
  return author.agent ? `added by ${author.name}’s ${author.agent}` : `added by ${author.name}`;
}
