import type { HistoryEntry, MessagePost, MessageReply, WaitingOn } from "../api/agenticMessaging.types";
import { agenticMessaging } from "../api/agenticMessaging";
import { Button } from "../ui/Button";
import { clockTime } from "../time/formatting";
import { MessageText } from "./MessageText";
import { usDollars } from "./seatWording";
import { SendTextForm } from "./SendTextForm";
import { WhoAndWhen } from "./WhoAndWhen";

export function WaitingOnPanel({ postId, waitingOn, onAnswered }: { postId: string; waitingOn: WaitingOn; onAnswered: () => void }) {
  const answer = async (text: string) => {
    await agenticMessaging.answer(postId, text || "Done");
    onAnswered();
  };
  return (
    <section role="status" aria-label={`Waiting on ${waitingOn.person}`} className="waiting-panel">
      <b>Waiting on {waitingOn.person}</b>
      <MessageText text={waitingOn.question} />
      <p className="muted">Do it where it belongs, like 1Password or your bank, not here. Coordinate never holds secrets or payment details.</p>
      <Button isStrong onClick={() => answer("Done")}>Done</Button>
      <SendTextForm label="Answer" submitLabel="Send answer" onSend={answer} />
    </section>
  );
}

export function ScopePanels({ post }: { post: MessagePost }) {
  return (
    <section aria-label="Scope" className="scope-panels">
      {post.in_scope && <div className="panel panel-blue"><b>In scope</b><MessageText text={post.in_scope} /></div>}
      <div className="panel panel-pink">
        <b>Out of scope</b>
        <ul>{post.out_of_scope.map((rule) => <li key={rule}>{rule}</li>)}</ul>
      </div>
    </section>
  );
}

export function HistoryLog({ history }: { history: HistoryEntry[] }) {
  return (
    <section aria-label="What happened" className="panel panel-plain">
      <h2 className="panel-title">What happened</h2>
      <ol className="history-log">
        {history.map((entry, position) => (
          <li key={position}><span className="mono muted">{clockTime(entry.at)}</span> {entry.what}</li>
        ))}
      </ol>
    </section>
  );
}

export function Replies({ replies }: { replies: MessageReply[] }) {
  return (
    <ol aria-label="Replies" className="replies">
      {replies.map((reply) => (
        <li key={reply.id} className="reply">
          <WhoAndWhen from={reply.from} at={reply.posted_at} />
          <MessageText text={reply.text} />
          {reply.run_cost_us_dollars !== null && <span className="run-cost">Run by Coordinate · {usDollars(reply.run_cost_us_dollars)}</span>}
        </li>
      ))}
    </ol>
  );
}
