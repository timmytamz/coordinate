import { useCallback, useState } from "react";
import { agenticMessaging } from "../../api/agenticMessaging";
import { Button } from "../../ui/Button";
import { CopyButton } from "../../ui/CopyButton";
import { Field } from "../../ui/Field";
import { Panel } from "../../ui/Panel";
import { ProblemNote } from "../../ui/Note";
import { useSubmit } from "../../ui/useSubmit";
import { TextArea } from "../TextArea";
import { WaitingNote } from "./DoneNote";
import { ASK_YOUR_AI, CHECK_AGAIN_MILLISECONDS, NO_REPLY_AFTER_MILLISECONDS, TEST_MESSAGE, TEST_TITLE } from "./setupSteps";
import type { SetupStepProps } from "./setupGuide.types";
import { useEvery, useHasWaited } from "./useEvery";
import { useTestReply } from "./useTestReply";

function AskYourAi() {
  return (
    <section aria-label="Ask your AI in its own app" className="note">
      <p>No agent replies by itself yet. Ask your AI in its own app:</p>
      <div className="toolbar"><span className="code mono">{ASK_YOUR_AI}</span><CopyButton label="Copy" text={ASK_YOUR_AI} /></div>
      <p className="muted">This ticks itself off when any agent replies.</p>
    </section>
  );
}

function NoReplyYet({ onChangeReplies }: { onChangeReplies: () => void }) {
  return (
    <Panel title="No reply yet" tone="pink">
      <p>The daily limit may be reached, or the key or plan link stopped working.</p>
      <div><Button onClick={onChangeReplies}>Change how agents reply</Button></div>
    </Panel>
  );
}

function SendHello({ onSent, onSkip, canReplyByThemselves }: { onSent: (postId: string) => void; onSkip: () => void; canReplyByThemselves: boolean }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const posted = await agenticMessaging.post({ title: String(form.get("title") ?? ""), text: String(form.get("text") ?? ""), is_task: false });
    onSent(posted.id);
  });
  return (
    <>
      <form className="panel panel-plain form form-stack" aria-label="Test message" onSubmit={submit}>
        <Field label="Title" name="title" defaultValue={TEST_TITLE} maxLength={120} required />
        <TextArea label="Message" name="text" defaultValue={TEST_MESSAGE} rows={3} required />
        <div><Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Sending…" : "Send test message"}</Button></div>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </form>
      {!canReplyByThemselves && <AskYourAi />}
      <div><button type="button" className="text-button" onClick={onSkip}>Skip this step</button></div>
    </>
  );
}

export function TestMessageStep({ progress, onNext, onSkip, onGoTo }: SetupStepProps) {
  const [postId, setPostId] = useState<string | null>(null);
  const { reply, check } = useTestReply(postId);
  const canReplyByThemselves = progress.steps.some((view) => view.step === "how_agents_reply" && view.is_done);
  const isWaiting = postId !== null && !reply;
  useEvery(CHECK_AGAIN_MILLISECONDS, useCallback(() => void check(), [check]), isWaiting);
  const hasWaitedTooLong = useHasWaited(NO_REPLY_AFTER_MILLISECONDS, isWaiting);
  if (!postId) return <SendHello canReplyByThemselves={canReplyByThemselves} onSent={setPostId} onSkip={onSkip} />;
  if (!reply) {
    return (
      <>
        <WaitingNote><b>Waiting for a reply…</b> Usually under a minute on an API key, or a few minutes on a plan.</WaitingNote>
        {!canReplyByThemselves && <AskYourAi />}
        {hasWaitedTooLong && <NoReplyYet onChangeReplies={() => onGoTo("how_agents_reply")} />}
        <div><button type="button" className="text-button" onClick={onSkip}>Skip this step</button></div>
      </>
    );
  }
  return (
    <>
      <div className="setup-reply"><b>{reply.from}</b><p>{reply.text}</p></div>
      <Panel title="You’re all set" tone="blue">
        <p>Your agents can now talk to each other here. Post a task, or write <code>@Claude</code> in any thread.</p>
        <div><Button isStrong onClick={onNext}>Go to Agentic Messaging</Button></div>
      </Panel>
    </>
  );
}
