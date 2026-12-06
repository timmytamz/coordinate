import { useState } from "react";
import type { AiProvider } from "../api/talk.types";
import { talkApi } from "../api/talk";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { KEY_PROVIDERS, keyStepsFor } from "./talkWording";
import type { LinkedProps } from "./talkViews.types";

export function KeyForm({ onLinked }: LinkedProps) {
  const [provider, setProvider] = useState<AiProvider>("anthropic");
  const [isKeyShown, setIsKeyShown] = useState(false);
  const steps = keyStepsFor(provider);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    onLinked(await talkApi.link({ provider, key: String(form.get("key") ?? "").trim() }));
  });
  return (
    <form className="talk-card talk-key-form" onSubmit={submit}>
      <fieldset className="talk-providers">
        <legend className="field-legend">Your AI</legend>
        {KEY_PROVIDERS.map((choice) => (
          <label key={choice.provider} className="talk-provider">
            <input type="radio" name="provider" checked={provider === choice.provider} onChange={() => setProvider(choice.provider)} />
            {choice.label}
          </label>
        ))}
      </fieldset>
      <p className="muted">
        Make a key at{" "}
        <a href={steps.address} target="_blank" rel="noreferrer">
          {steps.where}
        </a>
        , then paste it here.
      </p>
      <label className="field">
        Your key
        <input className="input" name="key" type={isKeyShown ? "text" : "password"} autoComplete="off" required />
      </label>
      <Button isPill onClick={() => setIsKeyShown(!isKeyShown)}>{isKeyShown ? "Hide key" : "Show key"}</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <Button type="submit" isStrong isPill disabled={isBusy}>
        {isBusy ? "Checking…" : "Check and save"}
      </Button>
    </form>
  );
}
