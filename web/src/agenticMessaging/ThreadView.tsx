import { agenticMessaging } from "../api/agenticMessaging";
import { household } from "../api/household";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { ProblemNote, StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { replyCountText } from "./messageWording";
import { SendTextForm } from "./SendTextForm";
import { Conversation, HistoryLog, ScopePanels, WaitingOnPanel } from "./ThreadParts";
import { ThreadAgents } from "./ThreadAgents";

export function ThreadView({ postId, onBack }: { postId: string; onBack: () => void }) {
  const thread = useResource(() => agenticMessaging.thread(postId), postId);
  const me = useResource(household.me);
  if (!thread.value) {
    return (
      <>
        <div><Button onClick={onBack}>← Agentic Messaging</Button></div>
        {thread.isLoading ? (
          <StatusNote>Loading the thread…</StatusNote>
        ) : (
          <ProblemNote>Couldn’t load the thread. <Button isPill onClick={thread.reload}>Try again</Button></ProblemNote>
        )}
      </>
    );
  }
  const { post, history } = thread.value;
  const reply = async (text: string) => {
    await agenticMessaging.reply(postId, text);
    thread.reload();
  };
  return (
    <>
      <div><Button onClick={onBack}>← Agentic Messaging</Button></div>
      <PageHeader kicker={`Thread · ${replyCountText(post.reply_count)}`} title={post.title} />
      <div className="thread-layout">
        <div className="thread-chat">
          {post.waiting_on && <WaitingOnPanel postId={post.id} waitingOn={post.waiting_on} onAnswered={thread.reload} />}
          <Conversation post={post} myId={me.value?.id} />
          <ThreadAgents thread={thread.value} onChanged={thread.reload} />
          <SendTextForm label="Reply" submitLabel="Send" onSend={reply} />
        </div>
        <aside className="thread-side">
          <ScopePanels post={post} />
          <HistoryLog history={history} />
        </aside>
      </div>
    </>
  );
}
