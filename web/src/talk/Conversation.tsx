import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { ChatLines } from "./ChatLines";
import { Composer } from "./Composer";
import { problemWording, SUGGESTIONS } from "./talkWording";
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

function TalkProblem({ talking, onShow }: Pick<ConversationProps, "talking" | "onShow">) {
  if (!talking.problem) return null;
  const wording = problemWording(talking.problem.code, talking.problem.message);
  const fixesTheLink = wording.action === "Fix the link" || wording.action === "Link your AI";
  return (
    <ProblemNote>
      {wording.text}{" "}
      {fixesTheLink && (
        <Button isPill onClick={() => onShow("your-ai")}>
          {wording.action}
        </Button>
      )}
    </ProblemNote>
  );
}

export function Conversation({ linked, talking, onShow }: ConversationProps) {
  return (
    <section className="talk" aria-label="Talk">
      <header className="talk-header">
        <h1 className="page-title">Talk</h1>
        <div className="talk-header-actions">
          <Button isPill className="talk-ai-pill" onClick={() => onShow("your-ai")}>
            {linked.name}
          </Button>
          <Button isPill onClick={() => onShow("chats")}>
            Your chats
          </Button>
        </div>
      </header>
      {talking.lines.length === 0 && !talking.isWorking && <Suggestions talking={talking} />}
      <ChatLines talking={talking} />
      <TalkProblem talking={talking} onShow={onShow} />
      <Composer isWorking={talking.isWorking} onSay={talking.say} />
    </section>
  );
}
