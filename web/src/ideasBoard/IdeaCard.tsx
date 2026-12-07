import { useState } from "react";
import { ideasBoardApi } from "../api/ideasBoard";
import { feedbackKindChoice } from "../feedback/feedbackWording";
import { triageStatusLabel } from "../teamFeedback/teamFeedbackWording";
import { Chip } from "../ui/Chip";
import { ProblemNote } from "../ui/Note";
import type { IdeaCardProps, VoteCount } from "./ideasBoard.types";
import { sharedMonthLabel, voteButtonLabel, votedOnce } from "./ideasBoardWording";

const VOTE_NOT_SAVED = "Your vote didn’t save, so the count is back as it was. Try again.";

export function IdeaCard({ idea }: IdeaCardProps) {
  const [count, setCount] = useState<VoteCount>({ votes: idea.votes, has_my_vote: idea.has_my_vote });
  const [problem, setProblem] = useState<string | null>(null);
  const [isSaving, setIsSaving] = useState(false);
  const shown = { ...idea, ...count };
  const kind = feedbackKindChoice(idea.kind);
  const canVote = idea.status !== "done";
  const press = async () => {
    const before = count;
    setProblem(null);
    setIsSaving(true);
    setCount(votedOnce(shown));
    const saving = before.has_my_vote ? ideasBoardApi.takeBackVote(idea.id) : ideasBoardApi.vote(idea.id);
    await saving.then(
      (saved) => setCount(saved),
      () => { setCount(before); setProblem(VOTE_NOT_SAVED); },
    );
    setIsSaving(false);
  };
  return (
    <article className="card idea-card">
      <button type="button" className="vote-button" aria-pressed={count.has_my_vote} aria-label={voteButtonLabel(shown)} disabled={!canVote || isSaving} onClick={press}>
        <span aria-hidden="true">▲</span>
        <span className="mono">{count.votes}</span>
      </button>
      <div className="idea-body">
        <span className="toolbar">
          <Chip text={kind.label} tone={kind.tone} />
          {idea.status !== "new" && <Chip text={triageStatusLabel(idea.status)} tone="mint" />}
        </span>
        <span className="feedback-words">{idea.message}</span>
        <span className="mono muted">{sharedMonthLabel(idea.shared_month)}</span>
        {problem && <ProblemNote>{problem}</ProblemNote>}
      </div>
    </article>
  );
}
