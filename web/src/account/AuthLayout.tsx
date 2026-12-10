import type { ReactNode } from "react";
import { ExtraSignedOutFooter } from "../extensions/ExtraSignedOutFooter";
import { CoordinateLogo } from "../ui/CoordinateLogo";
import { PageHeader } from "../ui/PageHeader";

export function AuthLayout({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="setup">
      <PageHeader kicker="Coordinate" title={title} art={<CoordinateLogo isLarge />} />
      {children}
      <ExtraSignedOutFooter />
    </main>
  );
}
