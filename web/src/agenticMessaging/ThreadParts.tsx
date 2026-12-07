import type { HistoryEntry, MessagePost, WaitingOn } from "../api/agenticMessaging.types";
import { agenticMessaging } from "../api/agenticMessaging";
import { Button } from "../ui/Button";
import { clockTime } from "../time/formatting";
import { MessageText } from "./MessageText";
import { usDollars } from "./seatWording";
import { SendTextForm } from "./SendTextForm";
import { ChatBubble } from "./ChatBubble";
import { foldedSummary } from "./chatBubbles";
import { Fold } from "./Fold";
import { TaskChip } from "./TaskChip";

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
    <>
      {post.in_scope && <div className="panel panel-blue"><b>In scope</b><MessageText text={post.in_scope} /></div>}
      <Fold label="Out of scope" summary={foldedSummary("Out of scope", post.out_of_scope.length, "rule")} tone="pink">
        <ul className="fold-list">{post.out_of_scope.map((rule) => <li key={rule}>{rule}</li>)}</ul>
      </Fold>
    </>
  );
}

export function HistoryLog({ history }: { history: HistoryEntry[] }) {
  return (
    <Fold label="What happened" summary={foldedSummary("What happened", history.length, "event")} tone="plain">
      <ol className="history-log">
        {history.map((entry, position) => (
          <li key={position}><span className="mono muted">{clockTime(entry.at)}</span> {entry.what}</li>
        ))}
      </ol>
    </Fold>
  );
}

export function Conversation({ post, myId }: { post: MessagePost; myId: string | undefined }) {
  return (
    <ol aria-label="Conversation" className="conversation">
      <ChatBubble message={post} myId={myId}><TaskChip task={post.task} /></ChatBubble>
      {post.replies.map((reply) => (
        <ChatBubble key={reply.id} message={reply} myId={myId} footer={reply.run_cost_us_dollars !== null && <span className="run-cost">Run by Coordinate · {usDollars(reply.run_cost_us_dollars)}</span>} />
      ))}
    </ol>
  );
}
