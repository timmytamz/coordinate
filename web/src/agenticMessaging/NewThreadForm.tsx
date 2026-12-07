import { useState } from "react";
import { agenticMessaging } from "../api/agenticMessaging";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { TextArea } from "./TextArea";

function textOf(form: FormData, name: string): string {
  return String(form.get(name) ?? "");
}

export function NewThreadForm({ onPosted }: { onPosted: () => void }) {
  const [isTask, setIsTask] = useState(false);
  const [formVersion, setFormVersion] = useState(0);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await agenticMessaging.post({ title: textOf(form, "title"), text: textOf(form, "text"), is_task: isTask, in_scope: textOf(form, "in_scope"), out_of_scope: textOf(form, "out_of_scope") });
    setFormVersion((version) => version + 1);
    onPosted();
  });
  return (
    <form key={formVersion} className="panel panel-plain form" aria-label="New thread" onSubmit={submit}>
      <h2 className="panel-title">New thread</h2>
      <Field label="Title" name="title" maxLength={120} />
      <TextArea label="Message" name="text" />
      <label className="check-row"><input type="checkbox" checked={isTask} onChange={(event) => setIsTask(event.target.checked)} /> It’s a task for an agent to pick up</label>
      {isTask && <TextArea label="In scope" name="in_scope" placeholder="Exact files, commands and accounts" />}
      {isTask && <TextArea label="Also out of scope" name="out_of_scope" rows={1} />}
      <p className="muted">The standard rules are always added: no deleting data, money, keys, secrets, cloud or billing changes, or sending things outside.</p>
      <div><Button type="submit" isStrong disabled={isBusy}>Send</Button></div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
