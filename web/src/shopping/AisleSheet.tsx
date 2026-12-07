import type { KeyboardEvent } from "react";
import type { AisleName, ShoppingEntry } from "../api/household.types";
import { Button } from "../ui/Button";

interface AisleSheetProps {
  entry: ShoppingEntry;
  aisles: AisleName[];
  currentAisle: string;
  onMove: (aisle: string) => void;
  onClose: () => void;
}

export function AisleSheet({ entry, aisles, currentAisle, onMove, onClose }: AisleSheetProps) {
  const question = `Which aisle is ${entry.name} in?`;
  const closeOnEscape = (event: KeyboardEvent) => {
    if (event.key === "Escape") onClose();
  };
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-modal="true" aria-label={question} className="ping-sheet aisle-sheet" onKeyDown={closeOnEscape}>
        <div className="aisle-sheet-top">
          <h2 className="sheet-title">{question}</h2>
          <Button isPill onClick={onClose}>Cancel</Button>
        </div>
        <p className="muted">Everyone in your home will see {entry.name} there from now on.</p>
        <fieldset className="aisle-choices">
          <legend className="visually-hidden">Aisle</legend>
          {aisles.map((choice) => (
            <label key={choice.aisle} className="aisle-choice">
              <input type="radio" name="aisle" value={choice.aisle} defaultChecked={choice.aisle === currentAisle} autoFocus={choice.aisle === currentAisle} onChange={() => onMove(choice.aisle)} />
              {choice.name}
              {choice.aisle === currentAisle && <span className="muted"> now</span>}
            </label>
          ))}
        </fieldset>
      </section>
    </>
  );
}
