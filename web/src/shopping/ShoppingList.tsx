import type { Member, ShoppingEntry } from "../api/household.types";
import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";

interface ShoppingListProps {
  label: string;
  emptyText: string;
  entries: ShoppingEntry[];
  members: Member[];
  onBought: (entry: ShoppingEntry) => void;
}

export function ShoppingList({ label, emptyText, entries, members, onBought }: ShoppingListProps) {
  const nameOf = (memberId: string) => members.find((member) => member.id === memberId)?.name ?? "someone";
  if (entries.length === 0) return <EmptyNote>{emptyText}</EmptyNote>;
  return (
    <ul aria-label={label} className="shopping-rows">
      {entries.map((entry) => (
        <li key={entry.id} className="shopping-row" data-found-id={entry.id} data-found-name={entry.name}>
          <div className="shopping-row-text">
            <strong>{entry.name}</strong>
            <span className="muted">Added by {nameOf(entry.added_by)}</span>
          </div>
          <Button isPill aria-label={`Bought ${entry.name}`} onClick={() => onBought(entry)}>Bought</Button>
        </li>
      ))}
    </ul>
  );
}
