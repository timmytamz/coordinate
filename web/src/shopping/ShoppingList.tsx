import type { AisleName, Member, ShoppingEntry } from "../api/household.types";
import { EmptyNote } from "../ui/Note";
import { aisleNameOf, groupedByAisle } from "./aisleGroups";
import { aisleToneClass } from "./aisleTones";
import type { ListOrder } from "./shopping.types";
import { ShoppingRow } from "./ShoppingRow";

interface ShoppingListProps {
  label: string;
  emptyText: string;
  entries: ShoppingEntry[];
  members: Member[];
  aisles: AisleName[];
  order: ListOrder;
  onChangeAisle: (entry: ShoppingEntry) => void;
  onBought: (entry: ShoppingEntry) => void;
}

const NOT_SURE_HINT = "Not sure where these go. Tap Aisle to sort them.";

export function ShoppingList({ label, emptyText, entries, members, aisles, order, onChangeAisle, onBought }: ShoppingListProps) {
  const nameOf = (memberId: string) => members.find((member) => member.id === memberId)?.name ?? "someone";
  const rowFor = (entry: ShoppingEntry) => (
    <ShoppingRow key={entry.id} entry={entry} addedBy={nameOf(entry.added_by)} aisleName={aisleNameOf(entry, aisles)} isAisleShown={order === "as_added"} onChangeAisle={onChangeAisle} onBought={onBought} />
  );
  if (entries.length === 0) return <EmptyNote>{emptyText}</EmptyNote>;
  if (order === "as_added") return <ul aria-label={label} className="shopping-rows">{entries.map(rowFor)}</ul>;
  return (
    <ul aria-label={label} className="shopping-rows aisle-groups">
      {groupedByAisle(entries, aisles).map((group) => (
        <li key={group.aisle} className="aisle-group">
          <h3 className="aisle-heading">
            <span className={`aisle-dot ${aisleToneClass(group.aisle)}`} aria-hidden="true" />
            {group.name} <span className="aisle-count">{group.entries.length}</span>
          </h3>
          {group.aisle === "other" && <p className="muted aisle-hint">{NOT_SURE_HINT}</p>}
          <ul aria-label={group.name} className="aisle-rows">{group.entries.map(rowFor)}</ul>
        </li>
      ))}
    </ul>
  );
}
