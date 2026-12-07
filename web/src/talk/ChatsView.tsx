import type { MouseEvent } from "react";
import { talkApi } from "../api/talk";
import { useResource } from "../api/useResource";
import { useConfirm } from "../people/useConfirm";
import { Button } from "../ui/Button";
import { Dialog } from "../ui/Dialog";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import type { ChatsViewProps } from "./talkViews.types";

export function ChatsView({ aiName, onOpen, onNewChat, onShowYourAi }: ChatsViewProps) {
  const chats = useResource(talkApi.chats);
  const confirm = useConfirm<true>();
  const openChat = (event: MouseEvent, chatId: string) => {
    event.preventDefault();
    onOpen(chatId);
  };
  const clear = async () => {
    await talkApi.forgetChats();
    confirm.cancel();
    chats.reload();
  };
  return (
    <section className="talk" aria-label="Your chats">
      <header className="talk-header">
        <h1 className="page-title">Your chats</h1>
        <div className="talk-header-actions">
          <Button isPill className="talk-ai-pill" onClick={onShowYourAi}>{aiName}</Button>
          <Button isStrong isPill onClick={onNewChat}>New chat</Button>
        </div>
      </header>
      <p className="muted">Only you can see these. Kept 30 days.</p>
      {chats.isLoading && <LoadingPlaceholder label="Loading your chats" rows={3} />}
      {chats.value?.length === 0 && <EmptyNote>No chats yet. Say something to start one.</EmptyNote>}
      <ul className="talk-chats">
        {chats.value?.map((chat) => (
          <li key={chat.id}>
            <a href={`/talk#${chat.id}`} className="talk-chat-link" onClick={(event) => openChat(event, chat.id)}>
              <span>{chat.title}</span>
              <span className="mono muted">{new Date(chat.last_said_at).toLocaleDateString()}</span>
            </a>
          </li>
        ))}
      </ul>
      {(chats.value?.length ?? 0) > 0 && <Button isPill onClick={() => confirm.ask(true)}>Clear my chats</Button>}
      {confirm.question && (
        <Dialog title="Clear all your chats?">
          <p>Your chats are deleted. Changes your AI made stay.</p>
          <div className="talk-waiting-actions">
            <Button isStrong isPill onClick={clear}>Clear my chats</Button>
            <Button isPill onClick={confirm.cancel}>Keep them</Button>
          </div>
        </Dialog>
      )}
    </section>
  );
}
