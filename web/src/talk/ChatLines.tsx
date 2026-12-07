import type { ChangeLine, ChatLine, WaitingChange } from "../api/talk.types";
import { Button } from "../ui/Button";
import type { ChatLinesProps, Talking } from "./talkViews.types";

const MANY_CHANGES = 2;

function ChangeRow({ change, talking }: { change: ChangeLine; talking: Talking }) {
  const isUndone = talking.undone.has(change.activity_id);
  return (
    <li className="talk-change">
      <span>{change.summary}</span>
      {isUndone ? (
        <span className="muted">Undone</span>
      ) : (
        <Button isPill aria-label={`Undo: ${change.summary}`} disabled={talking.isWorking} onClick={() => talking.undo(change)}>
          Undo
        </Button>
      )}
    </li>
  );
}

function ChangeRows({ changes, talking }: { changes: ChangeLine[]; talking: Talking }) {
  const stillDone = changes.filter((change) => !talking.undone.has(change.activity_id));
  const undoAll = () => stillDone.reduce((previous, change) => previous.then(() => talking.undo(change)), Promise.resolve());
  return (
    <ul className="talk-changes" aria-label="What your AI changed">
      {changes.map((change) => (
        <ChangeRow key={change.activity_id} change={change} talking={talking} />
      ))}
      {stillDone.length >= MANY_CHANGES && (
        <li className="talk-change talk-change-all">
          <Button isPill onClick={undoAll} disabled={talking.isWorking}>
            Undo all
          </Button>
        </li>
      )}
    </ul>
  );
}

function WaitingCard({ waiting, talking }: { waiting: WaitingChange; talking: Talking }) {
  return (
    <div className="talk-waiting" role="group" aria-label={waiting.question}>
      <strong>{waiting.question}</strong>
      <div className="talk-waiting-actions">
        <Button isStrong isPill disabled={talking.isWorking} onClick={() => talking.answer(waiting.id, true)}>
          Yes, do it
        </Button>
        <Button isPill disabled={talking.isWorking} onClick={() => talking.answer(waiting.id, false)}>
          Not now
        </Button>
      </div>
    </div>
  );
}

function Line({ line, talking }: { line: ChatLine; talking: Talking }) {
  return (
    <li className={`talk-line talk-line-${line.speaker}`}>
      {line.text && <p className="talk-bubble">{line.text}</p>}
      {line.changes.length > 0 && <ChangeRows changes={line.changes} talking={talking} />}
      {line.waiting_change && <WaitingCard waiting={line.waiting_change} talking={talking} />}
    </li>
  );
}

export function ChatLines({ talking }: ChatLinesProps) {
  return (
    <ol className="talk-lines" aria-live="polite">
      {talking.lines.map((line, position) => (
        <Line key={`${line.said_at}-${position}`} line={line} talking={talking} />
      ))}
      {talking.isWorking && (
        <li className="talk-line talk-line-ai">
          <p className="talk-bubble talk-thinking" role="status">Working on it…</p>
        </li>
      )}
    </ol>
  );
}
