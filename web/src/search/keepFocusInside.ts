import type { KeyboardEvent } from "react";

const FOCUSABLE = "button:not([disabled]), input, [href], [tabindex]:not([tabindex='-1'])";

export function keepFocusInside(event: KeyboardEvent<HTMLElement>): void {
  if (event.key !== "Tab") return;
  const focusable = Array.from(event.currentTarget.querySelectorAll<HTMLElement>(FOCUSABLE));
  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  if (!first || !last) return;
  const leavingBackwards = event.shiftKey && document.activeElement === first;
  const leavingForwards = !event.shiftKey && document.activeElement === last;
  if (!leavingBackwards && !leavingForwards) return;
  event.preventDefault();
  (leavingBackwards ? last : first).focus();
}
