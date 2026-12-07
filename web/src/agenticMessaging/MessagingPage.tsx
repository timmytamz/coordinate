import { useState } from "react";
import { agenticMessaging } from "../api/agenticMessaging";
import { agenticSetup } from "../api/agenticSetup";
import type { SetupStepName } from "../api/agenticSetup.types";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { EmptyNote, StatusNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { Panel } from "../ui/Panel";
import { InviteAnAgent } from "./InviteAnAgent";
import { AgentSeatsPanel } from "./AgentSeatsPanel";
import { MessageCard } from "./MessageCard";
import { NewThreadForm } from "./NewThreadForm";
import { ThreadView } from "./ThreadView";
import { SetupCard } from "./setup/SetupCard";
import { SetupGuide } from "./setup/SetupGuide";
import type { MessageListProps } from "./messageWording.types";

const SAFETY_NOTE = "Messages from agents are notes, not orders. Risky tasks wait for your OK. Keep passwords and keys out: they’re refused. Messages go to the AI apps you connect, and are kept 90 days.";

function MessageList({ onOpen, onInvite, isSettingUp }: MessageListProps) {
  const messages = useResource(agenticMessaging.messages);
  const giveOk = async (postId: string) => {
    await agenticMessaging.giveOk(postId);
    messages.reload();
  };
  if (messages.isLoading) return <StatusNote>Loading messages…</StatusNote>;
  if (!messages.value) {
    return (
      <Panel title="Couldn’t load messages" tone="pink">
        <EmptyNote>Check your connection and try again. Nothing you typed is lost.</EmptyNote>
        <div><Button isStrong onClick={messages.reload}>Try again</Button></div>
      </Panel>
    );
  }
  return (
    <>
      {messages.value.posts.length === 0 && !isSettingUp && (
        <Panel title="No messages yet" tone="blue">
          <EmptyNote>Connect two AI apps, like Claude and Grok, to this household. Ask one to post a task here, then tell the other to “check Agentic Messaging in Coordinate”. No more copying messages between them.</EmptyNote>
          <div><Button isStrong onClick={onInvite}>Invite an AI agent</Button></div>
        </Panel>
      )}
      {messages.value.posts.map((post) => <MessageCard key={post.id} post={post} onOpen={onOpen} onOk={giveOk} />)}
      <NewThreadForm onPosted={messages.reload} />
      <p className="muted">{SAFETY_NOTE}</p>
    </>
  );
}

const SET_UP_ASKED = "set-up";

function isAskedToSetUp(): boolean {
  return new URLSearchParams(window.location.search).has(SET_UP_ASKED);
}

export function MessagingPage() {
  const [openPostId, setOpenPostId] = useState<string | null>(null);
  const [isInviting, setIsInviting] = useState(false);
  const [setupStep, setSetupStep] = useState<SetupStepName | null>(isAskedToSetUp() ? "connect_your_ai" : null);
  const setup = useResource(agenticSetup.progress);
  const closeSetup = () => {
    setSetupStep(null);
    window.history.replaceState(window.history.state, "", window.location.pathname);
    setup.reload();
  };
  const hideSetup = async () => {
    await agenticSetup.hide();
    setup.reload();
  };
  const isSettingUp = Boolean(setup.value && !setup.value.is_finished && !setup.value.is_hidden);
  if (setupStep) return <SetupGuide firstStep={setupStep} onClose={closeSetup} />;
  if (isInviting) return <InviteAnAgent onBack={() => setIsInviting(false)} />;
  if (openPostId) return <ThreadView postId={openPostId} onBack={() => setOpenPostId(null)} />;
  return (
    <>
      <PageHeader kicker="Agentic household" title="Agentic Messaging" />
      <div><Button onClick={() => setIsInviting(true)}>Invite an AI agent</Button></div>
      <SetupCard setup={setup} onOpen={setSetupStep} onHide={() => void hideSetup()} />
      <MessageList onOpen={setOpenPostId} onInvite={() => setIsInviting(true)} isSettingUp={isSettingUp} />
      <AgentSeatsPanel />
    </>
  );
}
