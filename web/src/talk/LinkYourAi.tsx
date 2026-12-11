import { useState } from "react";
import { talkApi } from "../api/talk";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { problemText } from "../ui/problemText";
import { HomeAiForm } from "./HomeAiForm";
import { KeyForm } from "./KeyForm";
import { DATA_SHARING, SUBSCRIPTIONS_NOTE } from "./talkWording";
import type { LinkYourAiProps } from "./talkViews.types";

type LinkWay = "key" | "home" | null;

export function LinkYourAi({ status, onLinked }: LinkYourAiProps) {
  const [way, setWay] = useState<LinkWay>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [isOpening, setIsOpening] = useState(false);
  const signInWithOpenRouter = async () => {
    setIsOpening(true);
    setProblem(null);
    try {
      window.location.assign((await talkApi.startOpenRouter()).address);
    } catch (failure) {
      setProblem(problemText(failure));
      setIsOpening(false);
    }
  };
  return (
    <section className="talk talk-link" aria-label="Link your AI">
      <h1 className="page-title">Talk to Coordinate with your own AI</h1>
      <p>Say or type what needs doing. Your AI sorts it out in Coordinate, and you can undo anything.</p>
      <p className="muted">{DATA_SHARING}</p>
      <Button isStrong isPill disabled={isOpening} onClick={signInWithOpenRouter}>{isOpening ? "Opening OpenRouter…" : "Sign in with OpenRouter (easiest)"}</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <Button isPill aria-expanded={way === "key"} onClick={() => setWay(way === "key" ? null : "key")}>Use a key from your AI</Button>
      {way === "key" && <KeyForm onLinked={onLinked} />}
      {status.home_ai_allowed && (
        <Button isPill aria-expanded={way === "home"} onClick={() => setWay(way === "home" ? null : "home")}>An AI on your home computer</Button>
      )}
      {way === "home" && <HomeAiForm onLinked={onLinked} />}
      <p className="muted talk-small">{SUBSCRIPTIONS_NOTE}</p>
    </section>
  );
}
