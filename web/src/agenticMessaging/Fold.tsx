import type { ReactNode } from "react";
import type { PanelTone } from "../ui/ui.types";

export function Fold({ label, summary, tone, children }: { label: string; summary: string; tone: PanelTone; children: ReactNode }) {
  return (
    <section aria-label={label} className={`fold panel-${tone}`}>
      <details>
        <summary className="fold-summary">{summary}</summary>
        {children}
      </details>
    </section>
  );
}
