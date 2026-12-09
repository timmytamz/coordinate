import { useState } from "react";
import type { Ask, AskAnswer } from "../api/asks.types";
import { ProblemNote, StatusNote } from "../ui/Note";
import { AskCard } from "./AskCard";
import { AskSheet } from "./AskSheet";
import { answerProblemWords, answeredWords, asksOnCards } from "./asksWording";
import { useAsks } from "./useAsks";

export function AskCards() {
  const { asks, answer } = useAsks();
  const [reviewing, setReviewing] = useState<Ask | null>(null);
  const [news, setNews] = useState<string | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const answerAndSay = async (ask: Ask, chosen: AskAnswer) => {
    await answer(ask, chosen);
    setReviewing(null);
    setProblem(null);
    setNews(answeredWords(ask, chosen));
  };
  const takeBack = (ask: Ask) => void answerAndSay(ask, "take-back").catch((caught) => setProblem(answerProblemWords(caught)));
  return (
    <>
      {news && <StatusNote>{news}</StatusNote>}
      {problem && <ProblemNote>{problem}</ProblemNote>}
      {asksOnCards(asks).map((ask) => (
        <AskCard key={ask.id} ask={ask} onReview={setReviewing} onTakeBack={takeBack} />
      ))}
      {reviewing && <AskSheet ask={reviewing} onAnswer={(chosen) => answerAndSay(reviewing, chosen)} onClose={() => setReviewing(null)} />}
    </>
  );
}
