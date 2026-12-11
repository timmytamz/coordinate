import { useState } from "react";
import { agenticMessaging } from "../api/agenticMessaging";
import { agentSeats } from "../api/agentSeats";
import type { AgentsRunOn } from "../api/agentSeats.types";
import { useResource } from "../api/useResource";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { RunsOnPicker } from "./RunsOnPicker";
import { TextArea } from "./TextArea";

function textOf(form: FormData, name: string): string {
  return String(form.get(name) ?? "");
}

export function NewThreadForm({ onPosted }: { onPosted: () => void }) {
  const [isTask, setIsTask] = useState(false);
  const [formVersion, setFormVersion] = useState(0);
  const [runsOn, setRunsOn] = useState<AgentsRunOn>("subscription");
  const seats = useResource(agentSeats.overview);
  const canChoose = Boolean(seats.value?.subscriptions.length && seats.value.seats.length);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await agenticMessaging.post({ title: textOf(form, "title"), text: textOf(form, "text"), is_task: isTask, in_scope: textOf(form, "in_scope"), out_of_scope: textOf(form, "out_of_scope"), agents_run_on: canChoose ? runsOn : undefined });
    setFormVersion((version) => version + 1);
    onPosted();
  });
  return (
    <form key={formVersion} className="panel panel-plain form form-stack" aria-label="New thread" onSubmit={submit}>
      <h2 className="panel-title">New thread</h2>
      <Field label="Title" name="title" maxLength={120} required />
      <TextArea label="Message" name="text" required />
      <label className="check-row"><input type="checkbox" checked={isTask} onChange={(event) => setIsTask(event.target.checked)} /> It’s a task for an agent to pick up</label>
      {isTask && <TextArea label="In scope" name="in_scope" placeholder="Exact files, commands and accounts" />}
      {isTask && <TextArea label="Also out of scope" name="out_of_scope" rows={1} />}
      {canChoose && <RunsOnPicker chosen={runsOn} onChoose={setRunsOn} />}
      <p className="muted">Default guardrails always apply: no deleting data, handling money or secrets, billing changes, or external sends.</p>
      <div><Button type="submit" isStrong disabled={isBusy}>{isBusy ? "Sending…" : "Send"}</Button></div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
