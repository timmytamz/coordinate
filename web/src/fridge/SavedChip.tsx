import type { ItemView } from "../api/household.types";
import { Chip } from "../ui/Chip";
import { savedChip } from "./savingWords";

export function SavedChip({ item }: { item: ItemView }) {
  const text = savedChip(item);
  if (!text) return null;
  return <Chip text={text} tone={item.is_over_saved ? "butter" : "stone"} />;
}

export function ItemName({ item, onOpen }: { item: ItemView; onOpen: (item: ItemView) => void }) {
  return <button type="button" className="item-name-button" aria-label={`Who’s using ${item.name}`} onClick={() => onOpen(item)}>{item.name}</button>;
}
