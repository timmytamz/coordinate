import { agents } from "../api/agents";
import { useResource } from "../api/useResource";
import { EmptyNote, StatusNote } from "../ui/Note";

export function ConnectedAgents() {
  const connected = useResource(agents.list);
  return (
    <section aria-label="Connected here" className="connected-agents">
      <h2>Connected here</h2>
      {connected.isLoading && <StatusNote>Loading…</StatusNote>}
      {connected.value?.length === 0 && <EmptyNote>No AI connected yet. Follow the steps, then come back.</EmptyNote>}
      <ul className="rows">
        {connected.value?.map((agent) => <li key={`${agent.member_id}-${agent.given_name}`} className="row">{agent.name}</li>)}
      </ul>
    </section>
  );
}
