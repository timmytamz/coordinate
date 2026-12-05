import { Panel } from "../ui/Panel";
import { Row } from "../ui/Row";

const ONLY_YOU = <span className="chip tone-butter">Only you</span>;

export function WhoSeesWhatPanel({ householdName }: { householdName: string }) {
  return (
    <Panel title="Who sees what" tone="cream">
      <p className="muted">Coordinate sends nothing to other websites and keeps no tracking. Everything lives in your household's own database.</p>
      <Row>Your name, colour and avatar <span className="muted">Everyone in {householdName}</span></Row>
      <Row>Chores, inventory, shopping and meal plans <span className="muted">Everyone in {householdName}, shared on purpose</span></Row>
      <Row end={ONLY_YOU}>Your email address <span className="muted">Never shown to the household</span></Row>
      <Row end={ONLY_YOU}>Your feedback, calendar link, pings settings and security activity</Row>
      <Row>What happened in the household <span className="muted">Owners see which action ran and when, never what was typed</span></Row>
      <Row>Your AI apps <span className="muted">Act as you in {householdName}. Disconnect them on People &amp; agents.</span></Row>
    </Panel>
  );
}
