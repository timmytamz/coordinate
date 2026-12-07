import type { ChildrenProps } from "../../ui/ui.types";

export function DoneNote({ children }: ChildrenProps) {
  return <div role="status" className="note setup-done"><span aria-hidden="true">✓ </span>{children}</div>;
}

export function WaitingNote({ children }: ChildrenProps) {
  return <div role="status" className="note setup-waiting"><span className="loading-dot" aria-hidden="true" />{children}</div>;
}
