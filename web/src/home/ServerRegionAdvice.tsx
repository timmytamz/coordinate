import { hosting } from "../api/hosting";
import { useResource } from "../api/useResource";
import { useHousehold } from "../app/householdContext";
import { Panel } from "../ui/Panel";

const VERCEL_DASHBOARD = "https://vercel.com/dashboard";

function OwnersRegionAdvice() {
  const advice = useResource(hosting.regionAdvice).value;
  if (!advice) return null;
  return (
    <Panel title="Make Coordinate faster" tone="pink">
      <p>Coordinate runs in {advice.runs_in}, while your database is in {advice.database_in}, which slows pages down.</p>
      <ol className="steps">
        <li>Open your project in Vercel</li>
        <li>Settings › Functions › Function Region</li>
        <li>Choose {advice.move_to} ({advice.move_to_code}) and save</li>
        <li>Deployments › Redeploy</li>
      </ol>
      <a className="button button-strong self-start" href={VERCEL_DASHBOARD} target="_blank" rel="noreferrer">Open Vercel</a>
      <p className="muted">Only owners see this. It disappears once both are in the same region.</p>
    </Panel>
  );
}

export function ServerRegionAdvice() {
  const { current } = useHousehold();
  return current.role === "owner" ? <OwnersRegionAdvice /> : null;
}
