import { TALK_PLACE } from "../navigation/places";
import { goTo } from "../navigation/useCurrentPath";
import { Button } from "../ui/Button";
import { ChevronDownIcon } from "../ui/Icons";
import { ProblemNote } from "../ui/Note";
import { ChatLines } from "./ChatLines";
import { Composer } from "./Composer";
import { problemWording, SUGGESTIONS, YOUR_AI_ADDRESS } from "./talkWording";
import type { ConversationProps, Talking } from "./talkViews.types";

function Suggestions({ talking }: { talking: Talking }) {
  return (
    <div className="talk-suggestions">
      <p className="muted">Try saying</p>
      {SUGGESTIONS.map((suggestion) => (
        <Button key={suggestion} isPill className="talk-suggestion" onClick={() => talking.say(suggestion, false)}>
          {suggestion}
        </Button>
      ))}
    </div>
  );
}

function TalkProblem({ talking }: { talking: Talking }) {
  if (!talking.problem) return null;
  const wording = problemWording(talking.problem.code, talking.problem.message);
  const fixesTheLink = wording.action === "Fix the link" || wording.action === "Link your AI";
  return (
    <ProblemNote>
      {wording.text}{" "}
      {fixesTheLink && (
        <Button isPill onClick={() => goTo(YOUR_AI_ADDRESS)}>
          {wording.action}
        </Button>
      )}
    </ProblemNote>
  );
}

export function Conversation({ linked, controls }: ConversationProps) {
  const { talking } = controls;
  return (
    <>
      <header className="talk-header">
        <h2 className="talk-title">Talk</h2>
        <Button isPill className="talk-ai-pill" onClick={() => goTo(YOUR_AI_ADDRESS)}>
          {linked.name}
        </Button>
        <Button isPill onClick={() => goTo(TALK_PLACE.path)}>
          Your chats
        </Button>
        <Button isPill className="talk-icon-button" aria-label="Make Talk smaller" onClick={() => controls.showDock("small")}>
          <ChevronDownIcon />
        </Button>
        <Button isPill className="talk-icon-button" aria-label="Close Talk" onClick={() => controls.showDock("closed")}>
          ×
        </Button>
      </header>
      <div className="talk-scroll">
        {talking.lines.length === 0 && !talking.isWorking && <Suggestions talking={talking} />}
        <ChatLines talking={talking} />
        <TalkProblem talking={talking} />
      </div>
      <Composer isWorking={talking.isWorking} listening={controls.listening} onSay={talking.say} />
    </>
  );
}
