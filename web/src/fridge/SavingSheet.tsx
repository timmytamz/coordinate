import { useEffect, useState } from "react";
import type { SavedFor } from "../api/household.types";
import { Button } from "../ui/Button";
import { StatusNote } from "../ui/Note";
import { EditItemForm } from "./EditItemForm";
import { amountLabel } from "./fridgeLabels";
import { SaveSomeForm } from "./SaveSomeForm";
import type { SavingSheetProps } from "./saving.types";
import { savedSummary, savingDetails, savingTitle, shortfallNote } from "./savingWords";

function SavingCard({ saving, onUsed, onFreed }: { saving: SavedFor; onUsed: () => void; onFreed: () => void }) {
  const title = savingTitle(saving);
  return (
    <li className="saving-card">
      <strong>{title}</strong>
      <span className="muted mono">{savingDetails(saving)}</span>
      {saving.reservation_id && (
        <span className="saving-actions">
          <Button isPill aria-label={`Used it: ${title}`} onClick={onUsed}>Used it</Button>
          <Button isPill aria-label={`Free it: ${title}`} onClick={onFreed}>Free it</Button>
        </span>
      )}
    </li>
  );
}

function formatList(items: string[]): string {
  if (items.length <= 2) return items.join(" and ");
  return `${items.slice(0, -1).join(", ")} and ${items[items.length - 1]}`;
}

function NoneFree({ props }: { props: SavingSheetProps }) {
  const uniqueHolders = [...new Set((props.item.saved_for ?? []).map((saving) => saving.by))];
  const names = formatList(uniqueHolders);
  const words = props.item.is_over_saved
    ? `Not enough ${props.item.name} left for everyone who saved it. Check in, free a share, or add more to shopping.`
    : `None free: ${names} ${uniqueHolders.length === 1 ? "has" : "have"} it saved. Ask first, or add more to shopping.`;
  return (
    <>
      <p className="muted">{words}</p>
      <Button isStrong isPill onClick={() => props.onAddToShopping(props.item)}>Add {props.item.name} to shopping</Button>
    </>
  );
}

function ItemSheetActions({ props, isSaving, onSaveSome, onEdit }: { props: SavingSheetProps; isSaving: boolean; onSaveSome: () => void; onEdit: () => void }) {
  const { item } = props;
  return (
    <>
      <div className="sheet-actions">
        {!isSaving && item.free > 0 && <Button isStrong isPill onClick={onSaveSome}>Save some</Button>}
        <Button isPill onClick={onEdit}>Edit</Button>
        <Button isPill onClick={props.onClose}>Close</Button>
      </div>
      <div className="sheet-actions sheet-actions-apart">
        <Button isPill isDanger onClick={() => props.onRemove(item)}>Remove {item.name}</Button>
      </div>
    </>
  );
}

export function SavingSheet(props: SavingSheetProps) {
  const { item, onClose } = props;
  const [isSaving, setIsSaving] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const [shortBy, setShortBy] = useState<string | null>(null);
  const saved = item.saved_for ?? [];
  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  const afterSaving = (short: string | null) => { setIsSaving(false); setShortBy(short); props.onSaved(); };
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-modal="true" aria-label={item.name} className="ping-sheet saving-sheet">
        <h2 className="sheet-title">{item.name}</h2>
        <span className="muted mono">{amountLabel(item)} here{savedSummary(item) && ` · ${savedSummary(item)}`}</span>
        {shortBy && <StatusNote>{shortfallNote(item.name, shortBy)}</StatusNote>}
        {saved.length === 0 && <p className="muted">Nobody has saved any yet.</p>}
        {saved.length > 0 && (
          <ul aria-label={`Saved ${item.name}`} className="saving-list">
            {saved.map((saving) => <SavingCard key={saving.reservation_id ?? saving.meal_plan_id ?? saving.purpose} saving={saving} onUsed={() => props.onUsed(item, saving)} onFreed={() => props.onFreed(item, saving)} />)}
          </ul>
        )}
        {item.free <= 0 && saved.length > 0 && <NoneFree props={props} />}
        {isSaving && <SaveSomeForm item={item} members={props.members} myId={props.myId} onSaved={afterSaving} onCancel={() => setIsSaving(false)} />}
        {isEditing && <EditItemForm item={item} onSave={async (changes) => { await props.onChange(item, changes); setIsEditing(false); }} onCancel={() => setIsEditing(false)} />}
        {!isEditing && <ItemSheetActions props={props} isSaving={isSaving} onSaveSome={() => setIsSaving(true)} onEdit={() => setIsEditing(true)} />}
      </section>
    </>
  );
}
