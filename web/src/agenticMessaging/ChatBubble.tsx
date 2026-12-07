import type { ReactNode } from "react";
import { ActorAvatar } from "../avatars/ActorAvatar";
import { useAvatarBook } from "../avatars/avatarBook";
import { clockTime } from "../time/formatting";
import { toneClass } from "../ui/tones";
import { bubbleSide, bubbleTone } from "./chatBubbles";
import type { ChatMessage } from "./chatBubbles.types";
import { MessageText } from "./MessageText";
import { WhoAndWhen } from "./WhoAndWhen";

interface ChatBubbleProps {
  message: ChatMessage;
  myId: string | undefined;
  children?: ReactNode;
  footer?: ReactNode;
}

export function ChatBubble({ message, myId, children, footer }: ChatBubbleProps) {
  const book = useAvatarBook();
  const actor = { member_id: message.member_id, agent: message.agent };
  const side = bubbleSide(actor, myId);
  const who = side === "mine" ? "You" : message.from;
  return (
    <li className={`chat-row chat-row-${side}`}>
      {side === "theirs" && <ActorAvatar actor={actor} />}
      <article className={`chat-bubble chat-bubble-${side} ${toneClass(bubbleTone(book, actor))}`} aria-label={`${who}, ${clockTime(message.posted_at)}`}>
        <WhoAndWhen from={who} at={message.posted_at} />
        {children}
        <MessageText text={message.text} />
        {footer}
      </article>
    </li>
  );
}
