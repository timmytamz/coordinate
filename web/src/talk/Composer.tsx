import { useState } from "react";
import type { FormEvent } from "react";
import { Button } from "../ui/Button";
import { MicIcon } from "../ui/Icons";
import { SPEECH_PRIVACY } from "./talkWording";
import type { ComposerProps } from "./talkViews.types";

export function Composer({ isWorking, listening, onSay }: ComposerProps) {
  const [text, setText] = useState("");
  const send = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!text.trim() || isWorking) return;
    onSay(text.trim(), false);
    setText("");
  };
  const hasText = text.trim().length > 0;
  return (
    <form className="talk-composer" onSubmit={send}>
      {listening.isListening && <p className="talk-listening muted" role="status">Listening… {SPEECH_PRIVACY}</p>}
      <div className="talk-composer-row">
        <label className="visually-hidden" htmlFor="talk-message">Message your AI</label>
        <input id="talk-message" className="input talk-input" placeholder="Tell Coordinate…" value={text} onChange={(event) => setText(event.target.value)} autoComplete="off" />
        {hasText && (
          <Button type="submit" isStrong isPill disabled={isWorking}>
            Send
          </Button>
        )}
        {(!hasText || listening.isListening) && listening.isAvailable && (
          <Button isPill className="talk-mic" aria-pressed={listening.isListening} aria-label={listening.isListening ? "Stop listening" : "Speak"} onClick={listening.isListening ? listening.stop : listening.start}>
            <MicIcon />
          </Button>
        )}
      </div>
    </form>
  );
}
