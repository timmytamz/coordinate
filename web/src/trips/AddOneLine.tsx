import { useState } from "react";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { ProblemNote } from "../ui/Note";
import { useSubmit } from "../ui/useSubmit";

interface AddOneLineProps {
  label: string;
  button: string;
  onAdd: (text: string) => Promise<unknown>;
}

export function AddOneLine({ label, button, onAdd }: AddOneLineProps) {
  const [text, setText] = useState("");
  const { submit, problem, isBusy } = useSubmit(async () => {
    await onAdd(text);
    setText("");
  });
  return (
    <form className="trip-add-line" onSubmit={submit}>
      <Field label={label} value={text} onChange={(event) => setText(event.target.value)} required />
      <Button type="submit" isStrong isPill disabled={isBusy}>{button}</Button>
      {problem && <ProblemNote>{problem}</ProblemNote>}
    </form>
  );
}
