import type { ShoppingEntry } from "../api/household.types";
import { Button } from "../ui/Button";
import { shoppingAmount } from "./shoppingAmount";

interface ShoppingRowProps {
  entry: ShoppingEntry;
  addedBy: string;
  aisleName: string;
  isAisleShown: boolean;
  onChangeAisle: (entry: ShoppingEntry) => void;
  onBought: (entry: ShoppingEntry) => void;
}

export function ShoppingRow({ entry, addedBy, aisleName, isAisleShown, onChangeAisle, onBought }: ShoppingRowProps) {
  return (
    <li className="shopping-row" data-found-id={entry.id} data-found-name={entry.name}>
      <span className="shopping-amount" aria-label={`${shoppingAmount(entry)} to buy`}>{shoppingAmount(entry)}</span>
      <div className="shopping-row-text">
        <strong>{entry.name}</strong>
        <span className="muted">Added by {addedBy}{isAisleShown && ` · ${aisleName}`}</span>
      </div>
      <Button isPill className="aisle-button" aria-label={`Change aisle for ${entry.name}, now ${aisleName}`} onClick={() => onChangeAisle(entry)}>Aisle</Button>
      <Button isPill aria-label={`Bought ${entry.name}`} onClick={() => onBought(entry)}>Bought</Button>
    </li>
  );
}
