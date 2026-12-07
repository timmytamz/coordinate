import type { ReactNode } from "react";
import { Button } from "./Button";
import { Sheet } from "./Sheet";

interface ConfirmSheetProps {
  title: string;
  words: string;
  confirmLabel: string;
  keepLabel: string;
  onConfirm: () => void;
  onKeep: () => void;
  children?: ReactNode;
}

export function ConfirmSheet({ title, words, confirmLabel, keepLabel, onConfirm, onKeep, children }: ConfirmSheetProps) {
  return (
    <Sheet title={title} onClose={onKeep}>
      {children}
      <p className="muted">{words}</p>
      <div className="sheet-actions">
        <Button isStrong isPill isDanger onClick={onConfirm}>{confirmLabel}</Button>
        <Button isPill onClick={onKeep}>{keepLabel}</Button>
      </div>
    </Sheet>
  );
}
