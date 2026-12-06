import { useState } from "react";
import { talkApi } from "../api/talk";
import { useConfirm } from "../people/useConfirm";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { Dialog } from "../ui/Dialog";
import type { VoiceChoice } from "./talk.types";
import type { YourAiViewProps } from "./talkViews.types";
import { useSpeaking } from "./useSpeaking";
import { chooseVoice, voiceToUse } from "./voiceChoice";

const SAMPLE = "Hi, I'm your AI in Coordinate. Tell me what needs doing.";

function voiceChoices(canSpeak: boolean) {
  const natural = canSpeak ? [{ value: "natural", label: "Natural voice" }] : [];
  return [...natural, { value: "device", label: "This device’s voice" }, { value: "off", label: "Don’t read aloud" }];
}

export function YourAiView({ linked, onBack, onUnlinked }: YourAiViewProps) {
  const [voice, setVoice] = useState<VoiceChoice>(voiceToUse(linked.can_speak));
  const speak = useSpeaking(linked.can_speak);
  const confirm = useConfirm<true>();
  const choose = (choice: string) => {
    chooseVoice(choice as VoiceChoice);
    setVoice(choice as VoiceChoice);
  };
  const unlink = async () => {
    await talkApi.unlink();
    onUnlinked();
  };
  return (
    <section className="talk" aria-label="Your AI">
      <header className="talk-header">
        <h1 className="page-title">Your AI</h1>
        <Button isPill onClick={onBack}>Back to your chats</Button>
      </header>
      <div className="talk-card">
        <strong>{linked.name}</strong>
        <span className="mono muted">{linked.model}</span>
      </div>
      <ChoiceGroup label="Reading replies aloud, when you speak" choices={voiceChoices(linked.can_speak)} chosen={voice} onChoose={choose} />
      {voice !== "off" && <Button isPill onClick={() => speak(SAMPLE)}>Hear a sample</Button>}
      <Button isPill onClick={() => confirm.ask(true)}>Unlink {linked.name}</Button>
      {confirm.question && (
        <Dialog title={`Unlink ${linked.name}?`}>
          <p>Coordinate forgets your key. Your chats stay for 30 days.</p>
          <div className="talk-waiting-actions">
            <Button isStrong isPill onClick={unlink}>Unlink</Button>
            <Button isPill onClick={confirm.cancel}>Keep it</Button>
          </div>
        </Dialog>
      )}
    </section>
  );
}
