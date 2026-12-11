import type { MemberProfile } from "../api/household.types";
import { CopyButton } from "../ui/CopyButton";
import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

export function CalendarsAndApps({ me }: { me: MemberProfile | null }) {
  const calendarLink = me ? `${window.location.origin}${me.calendar_path}` : "";
  return (
    <Panel title="Calendars and to-do apps" tone="cream">
      <Row end={<CopyButton label="Copy calendar link" text={calendarLink} disabled={!me} />}>
        Subscribe in Apple Calendar or Outlook to see your chores there.
      </Row>
      <Row>Todoist: connect Todoist in your AI app to sync chores there.</Row>
    </Panel>
  );
}
