import type { KeyboardEvent, ReactNode } from "react";

interface SheetProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
}

export function Sheet({ title, onClose, children }: SheetProps) {
  const closeOnEscape = (event: KeyboardEvent) => {
    if (event.key === "Escape") onClose();
  };
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={onClose} />
      <section role="dialog" aria-label={title} className="ping-sheet trip-sheet" onKeyDown={closeOnEscape}>
        <h2 className="sheet-title">{title}</h2>
        {children}
      </section>
    </>
  );
}
