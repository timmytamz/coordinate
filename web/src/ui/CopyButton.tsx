import { useEffect, useState } from "react";
import { Button } from "./Button";

interface CopyButtonProps {
  label: string;
  text: string;
  disabled?: boolean;
  className?: string;
}

export function CopyButton({ label, text, disabled, className }: CopyButtonProps) {
  const [copiedText, setCopiedText] = useState<string | null>(null);
  const isCopied = copiedText === text;
  useEffect(() => {
    if (!isCopied) return;
    const timer = window.setTimeout(() => setCopiedText(null), 2000);
    return () => window.clearTimeout(timer);
  }, [isCopied]);
  const copy = async () => {
    if (!navigator.clipboard?.writeText) return;
    try {
      await navigator.clipboard.writeText(text);
      setCopiedText(text);
    } catch {
      setCopiedText(null);
    }
  };
  return <Button onClick={copy} disabled={disabled} className={className}>{isCopied ? "Copied" : label}</Button>;
}
