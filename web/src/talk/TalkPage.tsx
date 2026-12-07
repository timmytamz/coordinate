import { useEffect, useState } from "react";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { ProblemNote } from "../ui/Note";
import { ChatsView } from "./ChatsView";
import { LinkYourAi } from "./LinkYourAi";
import { useTalk } from "./TalkProvider";
import { useOpenRouterReturn } from "./useOpenRouterReturn";
import { YourAiView } from "./YourAiView";

const YOUR_AI_HASH = "#your-ai";

function useShowsYourAi() {
  const [showsYourAi, setShowsYourAi] = useState(window.location.hash === YOUR_AI_HASH);
  useEffect(() => {
    const follow = () => setShowsYourAi(window.location.hash === YOUR_AI_HASH);
    window.addEventListener("hashchange", follow);
    return () => window.removeEventListener("hashchange", follow);
  }, []);
  return [showsYourAi, setShowsYourAi] as const;
}

export function TalkPage() {
  const controls = useTalk();
  const returnProblem = useOpenRouterReturn(controls.onLinked);
  const [showsYourAi, setShowsYourAi] = useShowsYourAi();
  const linked = controls.status?.linked;
  if (!controls.status) return <LoadingPlaceholder label="Loading your AI" rows={3} />;
  const openChat = (chatId: string) => {
    controls.talking.open(chatId);
    controls.showDock("open");
  };
  const newChat = () => {
    controls.talking.startNew();
    controls.showDock("open");
  };
  return (
    <>
      {returnProblem && <ProblemNote>{returnProblem}</ProblemNote>}
      {!linked && <LinkYourAi status={controls.status} onLinked={controls.onLinked} />}
      {linked && showsYourAi && <YourAiView linked={linked} onBack={() => setShowsYourAi(false)} onUnlinked={controls.onUnlinked} />}
      {linked && !showsYourAi && <ChatsView onOpen={openChat} onNewChat={newChat} onShowYourAi={() => setShowsYourAi(true)} aiName={linked.name} />}
    </>
  );
}
