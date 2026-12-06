import { useState } from "react";
import { feedbackApi } from "../api/feedback";
import { ApiProblem } from "../api/problems";
import { Chip } from "../ui/Chip";
import { Button } from "../ui/Button";
import { EmptyNote, ProblemNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import type { SentFeedback, TeamSharing } from "./feedback.types";
import { feedbackKindChoice, sentAtLabel } from "./feedbackWording";
import { deleteLabel, sharingAction, sharingLabel, takeOffBoardLabel } from "./sharingWording";

const SHARING_TONES: Record<TeamSharing, string> = { only_here: "stone", sent_to_team: "mint", could_not_reach_team: "salmon" };
const DID_NOT_WORK = "That didn’t work. Check your connection, then try again.";

function problemFrom(failure: unknown): string {
  return failure instanceof ApiProblem && failure.kind === "refused" ? failure.message : DID_NOT_WORK;
}

function SentFeedbackRow({ feedback, onChanged }: { feedback: SentFeedback; onChanged: () => void }) {
  const [problem, setProblem] = useState<string | null>(null);
  const choice = feedbackKindChoice(feedback.kind);
  const action = sharingAction(feedback.team_sharing);
  const attempt = (work: () => Promise<unknown>) => async () => {
    setProblem(null);
    await work().then(onChanged, (failure) => setProblem(problemFrom(failure)));
  };
  return (
    <div className="card">
      <span className="toolbar">
        <Chip text={choice.label} tone={choice.tone} />
        <span className="mono muted">{sentAtLabel(feedback.sent_at)}</span>
        <Chip text={sharingLabel(feedback.team_sharing)} tone={SHARING_TONES[feedback.team_sharing]} />
        {feedback.asked_for_board && <Chip text="Asked for the ideas board" tone="butter" />}
      </span>
      <span className="feedback-words">{feedback.message}</span>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <span className="toolbar">
        {action && <Button isPill onClick={attempt(() => feedbackApi.shareWithTeam(feedback.id))}>{action}</Button>}
        {feedback.asked_for_board && (
          <Button isPill aria-label={takeOffBoardLabel(feedback.message)} onClick={attempt(() => feedbackApi.takeOffBoard(feedback.id))}>Take off the board</Button>
        )}
        <Button className="feedback-delete" aria-label={deleteLabel(feedback.message, feedback.team_sharing)} onClick={attempt(() => feedbackApi.remove(feedback.id))}>
          {feedback.team_sharing === "sent_to_team" ? "Delete here and from the team" : "Delete"}
        </Button>
      </span>
    </div>
  );
}

export function SentFeedbackList({ sent, onChanged }: { sent: SentFeedback[]; onChanged: () => void }) {
  return (
    <Panel title="What you’ve sent" tone="blue" count={sent.length}>
      {sent.length === 0 && <EmptyNote>Nothing sent yet. Ideas, bugs and praise all help. Please leave out passwords, keys and other people’s private details.</EmptyNote>}
      {sent.map((feedback) => <SentFeedbackRow key={feedback.id} feedback={feedback} onChanged={onChanged} />)}
    </Panel>
  );
}
