import { useState } from "react";
import { Button } from "../ui/Button";

export function CopyableInstructions({ text }: { text: string }) {
  const [isCopied, setIsCopied] = useState(false);
  const copy = async () => {
    await navigator.clipboard?.writeText(text);
    setIsCopied(true);
  };
  return (
    <div className="copyable">
      <p className="mono copyable-text">{text}</p>
      <Button onClick={copy}>{isCopied ? "Copied" : "Copy the instructions"}</Button>
    </div>
  );
}
