import type { ItemView, Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { amountLabel, dueLabel, freshnessTone } from "./fridgeLabels";
import type { ItemRowsProps } from "./itemRows.types";
import { ItemName, SavedChip } from "./SavedChip";
import { savedSummary } from "./savingWords";

function ItemRow({ item, addedBy, today, onChangeAmount, onOpen }: { item: ItemView; addedBy: string; today: string; onChangeAmount: ItemRowsProps["onChangeAmount"]; onOpen: ItemRowsProps["onOpen"] }) {
  return (
    <li className="item-row" data-used-up={item.quantity <= 0 ? "" : undefined}>
      <div className="item-row-text">
        <strong><ItemName item={item} onOpen={onOpen} /> <SavedChip item={item} /></strong>
        <span className="muted">
          <span key={amountLabel(item)} className="amount-jiggle">{amountLabel(item)}</span>{savedSummary(item) && ` · ${savedSummary(item)}`}{item.is_running_low && " · running low"} · <Chip text={dueLabel(item, today)} tone={freshnessTone(item)} /> · {addedBy}
        </span>
      </div>
      <div className="amount-pair">
        <Button aria-label={`One less ${item.name}`} className="round-button" onClick={() => onChangeAmount(item, -1)}>−</Button>
        <Button aria-label={`One more ${item.name}`} className="round-button" onClick={() => onChangeAmount(item, 1)}>+</Button>
      </div>
    </li>
  );
}

export function ItemRows({ placeName, items, members, today, onChangeAmount, onOpen }: ItemRowsProps) {
  const nameOf = (memberId: string) => members.find((member: Member) => member.id === memberId)?.name ?? "";
  return (
<<<<<<< HEAD
    <ul aria-label={placeName} className="item-rows only-narrow">
      {items.map((item) => <ItemRow key={item.id} item={item} addedBy={nameOf(item.added_by)} today={today} onChangeAmount={onChangeAmount} />)}
=======
    <ul aria-label={placeName} className="item-rows only-phone">
      {items.map((item) => <ItemRow key={item.id} item={item} addedBy={nameOf(item.added_by)} today={today} onChangeAmount={onChangeAmount} onOpen={onOpen} />)}
>>>>>>> origin/main
    </ul>
  );
}
