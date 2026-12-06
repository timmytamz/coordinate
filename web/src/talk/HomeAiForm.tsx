import { talkApi } from "../api/talk";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import type { LinkedProps } from "./talkViews.types";

const OLLAMA_ADDRESS = "http://localhost:11434";

export function HomeAiForm({ onLinked }: LinkedProps) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const model = String(form.get("model") ?? "").trim();
    onLinked(await talkApi.link({ provider: "ollama", address: String(form.get("address") ?? "").trim(), ...(model ? { model } : {}) }));
  });
  return (
    <form className="talk-card" onSubmit={submit}>
      <p className="muted">Runs on your own computer with Ollama, so nothing leaves your home.</p>
      <Field label="Ollama address" name="address" defaultValue={OLLAMA_ADDRESS} required />
      <Field label="Model (optional)" name="model" placeholder="qwen3:8b" />
      {problem && <ProblemNote>{problem}</ProblemNote>}
      <Button type="submit" isStrong isPill disabled={isBusy}>
        {isBusy ? "Checking…" : "Check and save"}
      </Button>
    </form>
  );
}
