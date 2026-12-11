import { useEffect, useRef, useState } from "react";
import { listeningEngine } from "./listeningEngine";
import type { HeardSpeech, ListeningSession, ListeningWindow } from "./talk.types";
import type { Listening } from "./talkViews.types";

function everythingHeard(heard: HeardSpeech): string {
  return Array.from(heard.results, (result) => result[0]?.transcript ?? "").join(" ").trim();
}

export function useListening(onHeard: (text: string) => void): Listening {
  const engine = listeningEngine(window as unknown as ListeningWindow);
  const session = useRef<ListeningSession | null>(null);
  const [isListening, setIsListening] = useState(false);
  useEffect(() => () => session.current?.stop(), []);
  const start = () => {
    if (!engine) return;
    const listening = new engine();
    listening.lang = navigator.language;
    listening.interimResults = false;
    listening.onresult = (heard) => onHeard(everythingHeard(heard));
    listening.onend = () => setIsListening(false);
    session.current = listening;
    setIsListening(true);
    try {
      listening.start();
    } catch {
      setIsListening(false);
    }
  };
  const stop = () => {
    setIsListening(false);
    session.current?.stop();
  };
  return { isAvailable: engine !== null, isListening, start, stop };
}
