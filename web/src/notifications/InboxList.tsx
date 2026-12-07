import type { Member } from "../api/household.types";
import type { InboxItem, InboxKind } from "../api/notifications.types";
import { WHATS_NEW_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { inboxDays, inboxLine, inboxTitle } from "./inboxWording";

const KIND_NAMES: Record<InboxKind, string> = { ping: "Ping", reminder: "Reminder", chore: "Chore", update: "Update" };
const KIND_TONES: Record<InboxKind, string> = { ping: "tone-pink", reminder: "tone-butter", chore: "tone-sky", update: "tone-salmon" };

interface InboxListProps {
  items: InboxItem[];
  myId: string;
  people: Member[];
  onPingBack: (person: Member) => void;
}

function SeeWhatsNew({ item }: { item: InboxItem }) {
  return item.kind === "update" ? <PlaceLink path={WHATS_NEW_PLACE.path} className="button">See what’s new</PlaceLink> : null;
}

function PingBack({ item, people, onPingBack }: { item: InboxItem; people: Member[]; onPingBack: (person: Member) => void }) {
  const sender = people.find((person) => person.id === item.from_member_id);
  if (item.kind !== "ping" || !sender) return null;
  return <Button aria-label={`Ping ${sender.name} back`} onClick={() => onPingBack(sender)}>Ping back</Button>;
}

export function InboxList({ items, myId, people, onPingBack }: InboxListProps) {
  return inboxDays(items, new Date()).map((day) => (
    <section key={day.title} aria-label={day.title} className="inbox-day">
      <h2 className="inbox-day-title">{day.title}</h2>
      {day.items.map((item) => (
        <div key={`${item.kind}-${item.id}-${item.at}`} className="inbox-item">
          {item.is_new ? <span className="chip inbox-new">New</span> : <span className="inbox-new-space" />}
          <span className="inbox-item-text">
            <span className="inbox-item-meta"><span className={`chip ${KIND_TONES[item.kind]}`}>{KIND_NAMES[item.kind]}</span> {inboxLine(item, myId)}</span>
            <strong>{inboxTitle(item)}</strong>
          </span>
          <PingBack item={item} people={people} onPingBack={onPingBack} />
          <SeeWhatsNew item={item} />
        </div>
      ))}
    </section>
  ));
}
