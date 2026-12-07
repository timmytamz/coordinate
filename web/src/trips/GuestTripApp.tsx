import { useEffect, useState } from "react";
import { trips } from "../api/trips";
import type { InvitePreview } from "../api/trips.types";
import { CelebrationProvider } from "../motion/CelebrationProvider";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { ToastProvider } from "../ui/Toast";
import { useSubmit } from "../ui/useSubmit";
import { goTo } from "../navigation/useCurrentPath";
import { LinkStopped, TripPage } from "./TripPage";
import { tripDates } from "./tripWords";

const JOIN_PATH = /^\/t\/([0-9a-f]{32})\/?$/;
const GUEST_TRIP_PATH = /^\/trip\/([0-9a-f-]{36})\/?$/;

export function isGuestTripPath(path: string): boolean {
  return JOIN_PATH.test(path) || GUEST_TRIP_PATH.test(path);
}

function JoinTrip({ token }: { token: string }) {
  const [preview, setPreview] = useState<InvitePreview | null | "stopped">(null);
  useEffect(() => {
    trips.preview(token).then(setPreview, () => setPreview("stopped"));
  }, [token]);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const joined = await trips.join(token, String(form.get("name") ?? ""));
    goTo(`/trip/${joined.trip_id}`);
  });
  if (preview === "stopped") return <LinkStopped />;
  if (!preview) return null;
  return (
    <div className="trip-join">
      <section aria-label={preview.trip_name} className={`trip-hero tone-${preview.colour}`}>
        <span className="trip-small"><b>{preview.invited_by}</b> invited you to plan</span>
        <h1 className="trip-name">{preview.trip_name}</h1>
        <span className="trip-when">{tripDates(preview.starts_on, preview.ends_on)} · {preview.first_names.length} people so far</span>
      </section>
      <form className="trip-form" onSubmit={submit}>
        <Field label="Your name" name="name" required autoFocus autoComplete="given-name" />
        {problem && <ProblemNote>{problem}</ProblemNote>}
        <Button type="submit" isStrong isPill disabled={isBusy}>Join the trip</Button>
      </form>
      <p className="trip-small">No account needed. We keep your name and what you add to this trip, seen only by the people on it. This device remembers you, and you can leave any time.</p>
    </div>
  );
}

function GuestTrip({ tripId }: { tripId: string }) {
  const leave = async () => {
    await trips.leave(tripId);
    goTo("/");
  };
  return (
    <>
      <TripPage tripId={tripId} onBack={null} />
      <Button className="trip-text-button" onClick={leave}>Leave this trip</Button>
    </>
  );
}

export function GuestTripApp({ path }: { path: string }) {
  const joining = JOIN_PATH.exec(path);
  const guestTrip = GUEST_TRIP_PATH.exec(path);
  return (
    <ToastProvider>
      <CelebrationProvider>
        <main className="trip-guest-page">
          <span className="trip-guest-brand">Coordinate</span>
          {joining && <JoinTrip token={joining[1]} />}
          {guestTrip && <GuestTrip tripId={guestTrip[1]} />}
        </main>
      </CelebrationProvider>
    </ToastProvider>
  );
}
