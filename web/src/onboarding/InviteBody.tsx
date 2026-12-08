import { InviteSomeone } from "../households/invite/InviteSomeone";
import type { TourStepBodyProps } from "./beginnerTour.types";

export function InviteBody({ householdName }: TourStepBodyProps) {
  return (
    <>
      <InviteSomeone householdName={householdName} />
      <p className="muted">You can invite more people later on People &amp; agents.</p>
    </>
  );
}
