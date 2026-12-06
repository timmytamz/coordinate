import { useCallback, useState } from "react";
import type { AiLinkStatus, LinkedAi } from "../api/talk.types";
import { talkApi } from "../api/talk";
import { useResource } from "../api/useResource";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { ProblemNote } from "../ui/Note";
import { ChatsView } from "./ChatsView";
import { Conversation } from "./Conversation";
import { LinkYourAi } from "./LinkYourAi";
import type { TalkView } from "./talk.types";
import { useOpenRouterReturn } from "./useOpenRouterReturn";
import { useSpeaking } from "./useSpeaking";
import { useTalking } from "./useTalking";
import { YourAiView } from "./YourAiView";

function LinkedTalk({ linked, onUnlinked }: { linked: LinkedAi; onUnlinked: () => void }) {
  const [view, setView] = useState<TalkView>("talk");
  const talking = useTalking(useSpeaking(linked.can_speak));
  const showTalk = () => setView("talk");
  if (view === "your-ai") return <YourAiView linked={linked} onBack={showTalk} onUnlinked={onUnlinked} />;
  if (view === "chats") {
    const newChat = () => (talking.startNew(), showTalk());
    const openChat = (chatId: string) => (talking.open(chatId), showTalk());
    return <ChatsView onOpen={openChat} onNewChat={newChat} />;
  }
  return <Conversation linked={linked} talking={talking} onShow={setView} />;
}

export function TalkPage() {
  const status = useResource(talkApi.status);
  const [justLinked, setJustLinked] = useState<AiLinkStatus | null>(null);
  const onLinked = useCallback((linkedStatus: AiLinkStatus) => setJustLinked(linkedStatus), []);
  const returnProblem = useOpenRouterReturn(onLinked);
  const current = justLinked ?? status.value;
  const unlinked = () => {
    setJustLinked(null);
    status.reload();
  };
  if (!current) return <LoadingPlaceholder label="Loading your AI" rows={3} />;
  return (
    <>
      {returnProblem && <ProblemNote>{returnProblem}</ProblemNote>}
      {current.linked ? <LinkedTalk linked={current.linked} onUnlinked={unlinked} /> : <LinkYourAi status={current} onLinked={onLinked} />}
    </>
  );
}
