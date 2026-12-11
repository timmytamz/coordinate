import { useEffect } from "react";
import { Button } from "../ui/Button";
import { ChevronUpIcon, MicIcon } from "../ui/Icons";
import { Conversation } from "./Conversation";
import { LinkFirst } from "./LinkFirst";
import { useTalk } from "./TalkProvider";
import { TellCoordinateBar } from "./TellCoordinateBar";
import type { TalkControls } from "./talkViews.types";

function lastAiWords(controls: TalkControls): string {
  if (controls.talking.isWorking) return "Working on it…";
  const aiLines = controls.talking.lines.filter((line) => line.speaker === "ai");
  return aiLines.at(-1)?.text ?? "Tell Coordinate…";
}

function SmallTalk({ controls }: { controls: TalkControls }) {
  const { listening } = controls;
  return (
    <aside className="talk-dock talk-dock-small" aria-label="Talk">
      <p className="talk-small-words" aria-live="polite">{listening.isListening ? "Listening…" : lastAiWords(controls)}</p>
      <Button isPill className="talk-icon-button" aria-label="Make Talk bigger" onClick={() => controls.showDock("open")}>
        <ChevronUpIcon />
      </Button>
      {listening.isAvailable && (
        <Button isPill className="talk-mic" aria-pressed={listening.isListening} aria-label={listening.isListening ? "Stop listening" : "Speak"} onClick={listening.isListening ? listening.stop : listening.start}>
          <MicIcon />
        </Button>
      )}
    </aside>
  );
}

export function TalkDock({ currentPath }: { currentPath: string }) {
  const controls = useTalk();
  useEffect(() => {
    if (controls.dock !== "open") return;
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") controls.showDock("closed"); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [controls]);
  if (controls.dock === "closed") return <TellCoordinateBar currentPath={currentPath} onOpen={() => controls.showDock("open")} />;
  if (controls.dock === "small") return <SmallTalk controls={controls} />;
  const linked = controls.status?.linked;
  return (
    <aside className="talk-dock talk-dock-open" aria-label="Talk">
      {linked ? <Conversation linked={linked} controls={controls} /> : <LinkFirst onClose={() => controls.showDock("closed")} />}
    </aside>
  );
}
