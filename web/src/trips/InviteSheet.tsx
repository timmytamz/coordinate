import { useEffect, useState } from "react";
import { trips } from "../api/trips";
import type { Trip } from "../api/trips.types";
import { Button } from "../ui/Button";
import { CopyButton } from "../ui/CopyButton";
import { PersonFace } from "./People";
import { Sheet } from "../ui/Sheet";
import type { TripControls } from "./useTrip";

interface InviteSheetProps {
  trip: Trip;
  controls: TripControls;
  onClose: () => void;
}

function useInviteLink(trip: Trip, controls: TripControls) {
  const [linkPath, setLinkPath] = useState(trip.invite?.link_path ?? null);
  const [isTurnedOff, setIsTurnedOff] = useState(false);
  useEffect(() => {
    if (linkPath || isTurnedOff) return;
    trips.inviteOn(trip.id).then((invite) => setLinkPath(invite.link_path));
  }, [trip.id, linkPath, isTurnedOff]);
  const turnOff = async () => {
    await trips.inviteOff(trip.id);
    setIsTurnedOff(true);
    setLinkPath(null);
    controls.reload();
  };
  const turnOn = async () => {
    const invite = await trips.inviteOn(trip.id);
    setIsTurnedOff(false);
    setLinkPath(invite.link_path);
    controls.reload();
  };
  return { link: linkPath ? `${window.location.origin}${linkPath}` : null, isTurnedOff, turnOff, turnOn };
}

export function InviteSheet({ trip, controls, onClose }: InviteSheetProps) {
  const { link, isTurnedOff, turnOff, turnOn } = useInviteLink(trip, controls);
  const share = () => navigator.share?.({ title: trip.name, url: link ?? undefined }).catch(() => undefined);
  const removeGuest = async (guestId: string) => {
    await trips.removeGuest(trip.id, guestId);
    controls.reload();
  };
  return (
    <Sheet title="Invite friends" onClose={onClose}>
      <p>Anyone with this link can join <b>this trip only</b>. They won’t see your home, chores or inventory.</p>
      {link && (
        <div className="trip-address">
          <span className="trip-address-text" aria-label="Invite link">{link}</span>
          <CopyButton label="Copy" text={link} />
        </div>
      )}
      {link && "share" in navigator && <Button isStrong isPill className="self-start" onClick={share}>Share link</Button>}
      {isTurnedOff && <Button isStrong isPill className="self-start" onClick={turnOn}>Turn invite link back on</Button>}
      <h3 className="trip-heading">On this trip</h3>
      <ul aria-label="On this trip" className="trip-list">
        {trip.people.filter((person) => !person.has_left).map((person) => (
          <li key={person.id} className="trip-row">
            <PersonFace person={person} />
            <span className="trip-row-main">{person.name}</span>
            {person.is_guest ? <Button isPill aria-label={`Remove ${person.name}`} onClick={() => removeGuest(person.id)}>Remove</Button> : <span className="chip tone-stone">Your home</span>}
          </li>
        ))}
      </ul>
      {link && <Button className="trip-text-button" onClick={turnOff}>Turn off this invite link</Button>}
      <p className="trip-small">Turning it off stops new people joining. Guests already in stay until you remove them.</p>
    </Sheet>
  );
}
