import { useState } from "react";
import { privacy } from "../api/privacy";
import { useHousehold } from "../app/householdContext";
import { DeleteAccount } from "../account/DeleteAccount";
import { NOTIFICATIONS_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { Button } from "../ui/Button";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

export function YourDataPanel() {
  const { onSignOut } = useHousehold();
  const [isDeleting, setIsDeleting] = useState(false);
  return (
    <Panel title="Your data" tone="pink">
      <Row end={<Button onClick={() => privacy.downloadMyData().catch(() => undefined)}>Download my data</Button>}>
        Your account, devices, AI apps, feedback and security activity <span className="muted">One file. Never your password or codes.</span>
      </Row>
      <Row end={<PlaceLink path="/people#backups" className="button">Open Backup</PlaceLink>}>Household backup <span className="muted">Chores, inventory and shopping belong to the household. Owners download them.</span></Row>
      <Row end={<PlaceLink path={NOTIFICATIONS_PLACE.path} className="button">Notification settings</PlaceLink>}>Pings and reminders <span className="muted">Which devices buzz, and when</span></Row>
      <Row end={<Button onClick={() => setIsDeleting(!isDeleting)}>Delete…</Button>}>Delete my account <span className="muted">Leaves every household and erases your account for good</span></Row>
      {isDeleting && <DeleteAccount onDeleted={onSignOut} onCancel={() => setIsDeleting(false)} />}
    </Panel>
  );
}
