import { useEffect } from "react";
import { BrandBadge } from "../extensions/BrandBadge";
import { ExtraAccountMenuItems } from "../extensions/ExtraAccountMenuItems";
import { useExtensions } from "../extensions/extensionsContext";
import { FEEDBACK_PLACE, HELP_PLACE, IDEAS_BOARD_PLACE, NOTIFICATIONS_PLACE, PRIVACY_PLACE, YOUR_ACCOUNT_SECTION } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { CloseIcon } from "../ui/Icons";
import { HouseholdChoiceLabel } from "../households/HouseholdChoiceLabel";
import { useHousehold } from "./householdContext";
import { GamesSwitch, SoundSwitch } from "./SettingSwitches";
import { TeamFeedbackLink } from "../teamFeedback/TeamFeedbackLink";
import { WhatsNewLink } from "../releases/WhatsNewLink";
import type { AccountSheetProps } from "./shell.types";

export function AccountSheet({ onClose, onSwitch, onChooseAnother }: AccountSheetProps) {
  const { overview, current, onSignOut } = useHousehold();
  const { brandBadge } = useExtensions();
  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  return (
    <>
      <button type="button" className="sheet-backdrop" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-modal="true" aria-label={overview.name} className="sheet account-sheet">
        <div className="sheet-head">
          <div>
            <h2 className="sheet-title">{overview.name}</h2>
            {brandBadge && <div className="muted sheet-brand">Coordinate <BrandBadge /></div>}
            <div className="muted">{overview.email}</div>
          </div>
          <Button aria-label="Close" className="round-button" onClick={onClose}><CloseIcon /></Button>
        </div>
        <div className="label only-phone">Household</div>
        <div className="sheet-list only-phone">
          {overview.households.map((summary) => (
            <button key={summary.id} type="button" className="sheet-choice" aria-current={summary.id === current.id} onClick={() => { onSwitch(summary.id); onClose(); }}>
              <HouseholdChoiceLabel household={summary} isCurrent={summary.id === current.id} />
            </button>
          ))}
          <Button isPill onClick={onChooseAnother}>+ Start or join another</Button>
        </div>
        <div className="sheet-list">
          <PlaceLink path={HELP_PLACE.path} className="sheet-link" onFollow={onClose}>Help <span className="muted">How to set up and use Coordinate</span></PlaceLink>
          <PlaceLink path={NOTIFICATIONS_PLACE.path} className="sheet-link" onFollow={onClose}>Notifications <span className="muted">Pings, reminders, quiet overnight</span></PlaceLink>
          <ExtraAccountMenuItems onFollow={onClose} />
          <PlaceLink path={FEEDBACK_PLACE.path} className="sheet-link" onFollow={onClose}>Send feedback <span className="muted">Ideas, problems, praise</span></PlaceLink>
          <PlaceLink path={IDEAS_BOARD_PLACE.path} className="sheet-link" onFollow={onClose}>Ideas board <span className="muted">Vote for what comes next</span></PlaceLink>
          <TeamFeedbackLink onFollow={onClose} />
          <PlaceLink path={PRIVACY_PLACE.path} className="sheet-link" onFollow={onClose}>Privacy & security <span className="muted">Two-step sign-in, devices, your data</span></PlaceLink>
          <PlaceLink path={`/people#${YOUR_ACCOUNT_SECTION}`} className="sheet-link" onFollow={onClose}>Your account <span className="muted">Password, devices, delete</span></PlaceLink>
          <WhatsNewLink onFollow={onClose} />
          <SoundSwitch />
          <GamesSwitch />
        </div>
        <Button isPill onClick={onSignOut}>Sign out</Button>
      </section>
    </>
  );
}
