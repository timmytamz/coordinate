import { useEffect, type ReactNode } from "react";
import { Button } from "./Button";
import { CloseIcon } from "./Icons";

interface SheetProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
}

export function Sheet({ title, onClose, children }: SheetProps) {
  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") onClose(); };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-modal="true" aria-label={title} className="ping-sheet trip-sheet">
        <div className="sheet-head">
          <h2 className="sheet-title">{title}</h2>
          <Button aria-label="Close" className="round-button" onClick={onClose}><CloseIcon /></Button>
        </div>
        {children}
      </section>
    </>
  );
}
