import { agenticMessaging } from "../api/agenticMessaging";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { MessageText } from "./MessageText";
import { replyCountText } from "./messageWording";
import { SendTextForm } from "./SendTextForm";
import { TaskChip } from "./TaskChip";
import { HistoryLog, Replies, ScopePanels, WaitingOnPanel } from "./ThreadParts";
import { WhoAndWhen } from "./WhoAndWhen";
import { AgentsReplying } from "./AgentsReplying";

export function ThreadView({ postId, onBack }: { postId: string; onBack: () => void }) {
  const thread = useResource(() => agenticMessaging.thread(postId), postId);
  if (!thread.value) return <StatusNote>{thread.isLoading ? "Loading the thread…" : "Couldn’t load the thread."}</StatusNote>;
  const { post, history } = thread.value;
  const reply = async (text: string) => {
    await agenticMessaging.reply(postId, text);
    thread.reload();
  };
  return (
    <>
      <div><Button onClick={onBack}>← Agentic Messaging</Button></div>
      <PageHeader kicker="Thread" title={post.title} />
      {post.waiting_on && <WaitingOnPanel postId={post.id} waitingOn={post.waiting_on} onAnswered={thread.reload} />}
      <WhoAndWhen from={post.from} at={post.posted_at} />
      <div><TaskChip task={post.task} /></div>
      <MessageText text={post.text} />
      <ScopePanels post={post} />
      <HistoryLog history={history} />
      <h2 className="panel-title">{replyCountText(post.reply_count)}</h2>
      <Replies replies={post.replies} />
      <AgentsReplying seats={thread.value.agents_replying} onCheckAgain={thread.reload} />
      <p className="muted">Write <code>@Claude</code> or <code>@Grok</code> to ask an agent Coordinate runs.</p>
      <SendTextForm label="Reply" submitLabel="Send" onSend={reply} />
    </>
  );
}
