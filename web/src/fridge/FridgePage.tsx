import { useState } from "react";
import { localToday } from "../time/formatting";
import { Button } from "../ui/Button";
import { HouseDoodle } from "../ui/Icons";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { AddButton } from "../ui/AddButton";
import { AddItemForm } from "./AddItemForm";
import { FridgeTiles } from "./FridgeTiles";
import { ItemRows } from "./ItemRows";
import { ItemsTable } from "./ItemsTable";
import { SavingSheet } from "./SavingSheet";
import { PLACE_NAMES, PLACES } from "./places";
import { useFridge } from "./useFridge";
import { useItemEditing } from "./useItemEditing";
import { ClearPlace } from "./ClearPlace";

export function FridgePage() {
  const today = localToday();
  const [isAdding, setIsAdding] = useState(false);
  const shown = useFridge();
  const { fridge, everything, members, place } = shown;
  const here = everything.filter((item) => item.place === place);
  const editing = useItemEditing(fridge.reload, () => shown.openSavings(null));
  return (
    <>
      <PageHeader kicker="What we have" title="Inventory" art={<HouseDoodle />} />
      {fridge.value && <FridgeTiles everything={everything} toBuy={shown.shopping.length} />}
      <div className="toolbar">
        <div role="tablist" aria-label="Where it lives" className="toolbar place-tabs">
          {PLACES.map((option) => (
            <Button key={option} role="tab" isPill isStrong={option === place} aria-selected={option === place} onClick={() => shown.showPlace(option)}>
              {PLACE_NAMES[option]} · {everything.filter((item) => item.place === option).length}
            </Button>
          ))}
        </div>
        <span className="spacer" />
        <AddButton label="Add item" onClick={() => setIsAdding(!isAdding)} />
        <ClearPlace place={place} items={here} onCleared={fridge.reload} />
      </div>
      {isAdding && <AddItemForm place={place} onAdded={() => { setIsAdding(false); fridge.reload(); }} onCancel={() => setIsAdding(false)} />}
      {fridge.isLoading && <LoadingPlaceholder label="Loading inventory" rows={5} />}
      {fridge.value && here.length === 0 && (
        <EmptyNote>Nothing in the {PLACE_NAMES[place].toLowerCase()} yet. Add items, or tell your agent: “We just bought eggs, milk and spinach.”</EmptyNote>
      )}
      {here.length > 0 && <ItemsTable items={here} members={members} today={today} onChangeAmount={shown.changeAmount} onOpen={(item) => shown.openSavings(item.id)} />}
      {here.length > 0 && <ItemRows placeName={PLACE_NAMES[place]} items={here} members={members} today={today} onChangeAmount={shown.changeAmount} onOpen={(item) => shown.openSavings(item.id)} />}
      {shown.openItem && (
        <SavingSheet item={shown.openItem} members={members} myId={shown.myId} onClose={() => shown.openSavings(null)} onUsed={shown.markUsed} onFreed={shown.free} onSaved={() => fridge.reload()} onAddToShopping={shown.addToShopping} onChange={editing.change} onRemove={editing.remove} />
      )}
    </>
  );
}
