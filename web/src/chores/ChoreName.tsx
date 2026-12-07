import type { Chore } from "../api/household.types";
import { useChoreOpening } from "./choreOpening";

export function ChoreName({ chore }: { chore: Chore }) {
  const open = useChoreOpening();
  return <button type="button" className="item-name-button" aria-label={`Edit ${chore.title}`} onClick={() => open(chore)}>{chore.title}</button>;
}
