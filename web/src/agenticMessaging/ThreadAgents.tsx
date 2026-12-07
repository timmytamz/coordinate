import { agenticMessaging } from "../api/agenticMessaging";
import type { MessageThread } from "../api/agenticMessaging.types";
import { AgentsReplying } from "./AgentsReplying";
import { RunsOnPicker } from "./RunsOnPicker";

export function ThreadAgents({ thread, onChanged }: { thread: MessageThread; onChanged: () => void }) {
  const choose = async (wanted: "subscription" | "api_key") => {
    await agenticMessaging.chooseRunsOn(thread.post.id, wanted);
    onChanged();
  };
  return (
    <>
      <AgentsReplying seats={thread.agents_replying} onTheirWay={thread.agents_on_their_way} onCheckAgain={onChanged} />
      <p className="muted">Write <code>@Claude</code> or <code>@Grok</code> to ask an agent Coordinate runs.</p>
      {thread.can_choose_how_agents_run && thread.agents_run_on && <RunsOnPicker chosen={thread.agents_run_on} onChoose={choose} />}
    </>
  );
}
