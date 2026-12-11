import { useState } from "react";
import { teamFeedbackApi } from "../api/teamFeedback";
import { ApiProblem } from "../api/problems";
import { feedbackKindChoice, sentAtLabel } from "../feedback/feedbackWording";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Chip } from "../ui/Chip";
import { ProblemNote } from "../ui/Note";
import type { SharedFeedbackCardProps, TriageChanges, TriageStatus } from "./teamFeedback.types";
import { BoardChoice } from "./BoardChoice";
import { TRIAGE_STATUSES, tagsFromText, triageStatusLabel } from "./teamFeedbackWording";

const STATUS_CHOICES = TRIAGE_STATUSES.map((status) => ({ value: status, label: triageStatusLabel(status) }));
const NOT_SAVED = "That didn’t save. Check your connection, then try again.";

export function SharedFeedbackCard({ feedback, onChanged }: SharedFeedbackCardProps) {
  const [tagText, setTagText] = useState(feedback.tags.join(", "));
  const [problem, setProblem] = useState<string | null>(null);
  const kind = feedbackKindChoice(feedback.kind);
  const save = async (changes: TriageChanges) => {
    setProblem(null);
    await teamFeedbackApi.triage(feedback.id, changes).then(onChanged, (failure) => {
      setProblem(failure instanceof ApiProblem && failure.kind === "refused" ? failure.message : NOT_SAVED);
    });
  };
  return (
    <article className="card shared-feedback" aria-label={feedback.message.slice(0, 60)}>
      <span className="toolbar">
        <Chip text={kind.label} tone={kind.tone} />
        {feedback.tags.map((tag) => <Chip key={tag} text={tag} tone="pink" />)}
      </span>
      <span className="feedback-words">{feedback.message}</span>
      <span className="toolbar mono muted">{sentAtLabel(feedback.received_at)} · v{feedback.app_version}</span>
      {feedback.reply_email && <span>Reply email: <a href={`mailto:${feedback.reply_email}`}>{feedback.reply_email}</a></span>}
      <ChoiceGroup label="Set status" choices={STATUS_CHOICES} chosen={feedback.status} onChoose={(status) => save({ status: status as TriageStatus })} />
      <form className="inline-form" onSubmit={(event) => { event.preventDefault(); save({ tags: tagsFromText(tagText) }); }}>
        <label className="field">
          Tags (separate with commas)
          <input className="input" value={tagText} onChange={(event) => setTagText(event.target.value)} />
        </label>
        <Button type="submit" isPill>Save tags</Button>
      </form>
      <BoardChoice feedback={feedback} onSave={save} />
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </article>
  );
}
