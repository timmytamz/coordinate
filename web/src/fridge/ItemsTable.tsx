import { Button } from "../ui/Button";
import { Chip } from "../ui/Chip";
import { amountLabel, dueLabel, freshnessTone } from "./fridgeLabels";
import type { ItemRowsProps } from "./itemRows.types";
import { ItemName, SavedChip } from "./SavedChip";
import { savedSummary } from "./savingWords";

export function ItemsTable({ items, members, today, onChangeAmount, onOpen }: Omit<ItemRowsProps, "placeName">) {
  const nameOf = (memberId: string) => members.find((member) => member.id === memberId)?.name ?? "";
  return (
    <div className="table-box only-roomy">
      <table className="table">
        <thead>
          <tr className="label"><th>Item</th><th>How much</th><th>Saved</th><th>Use by</th><th>Added by</th><th className="amount-buttons">Amount</th></tr>
        </thead>
        <tbody>
          {items.map((item) => (
            <tr key={item.id} data-found-id={item.id} data-found-name={item.name}>
              <td><ItemName item={item} onOpen={onOpen} /></td>
              <td className="mono"><span key={amountLabel(item)} className="amount-jiggle">{amountLabel(item)}</span>{item.is_running_low && " · running low"}</td>
              <td><SavedChip item={item} /> <span className="muted">{savedSummary(item)}</span></td>
              <td><Chip text={dueLabel(item, today)} tone={freshnessTone(item)} /></td>
              <td className="muted">{nameOf(item.added_by)}</td>
              <td className="amount-buttons">
                <Button aria-label={`One less ${item.name}`} disabled={item.quantity <= 0} onClick={() => onChangeAmount(item, -1)}>−</Button>{" "}
                <Button aria-label={`One more ${item.name}`} onClick={() => onChangeAmount(item, 1)}>+</Button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
