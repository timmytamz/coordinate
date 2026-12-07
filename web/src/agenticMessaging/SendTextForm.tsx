import { useState } from "react";
import { Button } from "../ui/Button";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";
import { TextArea } from "./TextArea";

interface SendTextFormProps {
  label: string;
  submitLabel: string;
  onSend: (text: string) => Promise<void>;
}

export function SendTextForm({ label, submitLabel, onSend }: SendTextFormProps) {
  const [formVersion, setFormVersion] = useState(0);
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    await onSend(String(form.get("text") ?? ""));
    setFormVersion((version) => version + 1);
  });
  return (
    <form key={formVersion} className="form" aria-label={label} onSubmit={submit}>
      <TextArea label={label} name="text" rows={1} />
      <div><Button type="submit" isStrong disabled={isBusy}>{submitLabel}</Button></div>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
