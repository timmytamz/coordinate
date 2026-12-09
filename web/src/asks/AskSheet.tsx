import { useState } from "react";
import type { AskAnswer } from "../api/asks.types";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { Sheet } from "../ui/Sheet";
import { NOT_YOU_WORDS, answerProblemWords, askedLine } from "./asksWording";
import type { AskSheetProps } from "./asks.types";

export function AskSheet({ ask, onAnswer, onClose }: AskSheetProps) {
  const [isSaving, setIsSaving] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const answer = async (chosen: AskAnswer) => {
    setIsSaving(true);
    setProblem(null);
    try {
      await onAnswer(chosen);
    } catch (caught) {
      setProblem(answerProblemWords(caught));
      setIsSaving(false);
    }
  };
  return (
    <Sheet title={ask.question} onClose={onClose}>
      <p>{ask.words}</p>
      <p className="muted">Asked by {askedLine(ask)}</p>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <div className="sheet-actions">
        <Button isPill autoFocus disabled={isSaving} onClick={() => void answer("refuse")}>Don’t allow</Button>
        <Button isStrong isPill isDanger={ask.cannot_be_undone} disabled={isSaving} onClick={() => void answer("allow")}>Allow once</Button>
      </div>
      <p role="status" className="muted">{isSaving ? "Saving your answer…" : NOT_YOU_WORDS}</p>
    </Sheet>
  );
}
