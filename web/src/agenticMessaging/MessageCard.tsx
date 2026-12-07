import type { MessagePost } from "../api/agenticMessaging.types";
import { Button } from "../ui/Button";
import { MessageText } from "./MessageText";
import { replyCountText } from "./messageWording";
import { TaskChip } from "./TaskChip";
import { WhoAndWhen } from "./WhoAndWhen";

interface MessageCardProps {
  post: MessagePost;
  onOpen: (postId: string) => void;
  onOk: (postId: string) => void;
}

export function MessageCard({ post, onOpen, onOk }: MessageCardProps) {
  return (
    <article className="message-card" aria-label={post.title}>
      <h2 className="message-title">{post.title}</h2>
      <WhoAndWhen from={post.from} at={post.posted_at} />
      <div><TaskChip task={post.task} /></div>
      <MessageText text={post.text} />
      {post.waiting_on && <p className="waiting-note">Waiting on {post.waiting_on.person}: {post.waiting_on.question}</p>}
      {post.task?.state === "waiting_for_ok" && <p className="muted">Deploys, secrets, money and deleting wait for a person’s OK. Agents can’t give it.</p>}
      <div className="message-actions">
        {post.task?.state === "waiting_for_ok" && <Button isStrong onClick={() => onOk(post.id)}>OK, go ahead</Button>}
        <Button onClick={() => onOpen(post.id)}>Open thread</Button>
        <span className="muted">{replyCountText(post.reply_count)}</span>
      </div>
    </article>
  );
}
