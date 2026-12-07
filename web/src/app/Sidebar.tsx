import type { ReactNode } from "react";
import { HELP_PLACE, placesFor } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";
import { QuickAddButton } from "../quickAdd/QuickAddButton";
import { SearchPill } from "../search/SearchButtons";
import { BrandBadge } from "../extensions/BrandBadge";
import { CoordinateLogo } from "../ui/CoordinateLogo";

interface SidebarProps {
  currentPath: string;
  children: ReactNode;
  footer: ReactNode;
  isAgenticHousehold?: boolean;
}

export function Sidebar({ currentPath, children, footer, isAgenticHousehold = false }: SidebarProps) {
  return (
    <nav aria-label="Main" className="sidebar only-wide">
      <div className="sidebar-brand">
        <CoordinateLogo />
        <span aria-hidden="true">Coordinate</span>
        <BrandBadge />
      </div>
      {children}
      <QuickAddButton className="button button-strong button-pill sidebar-add" />
      <SearchPill />
      {placesFor(isAgenticHousehold).map((place) => (
        <PlaceLink key={place.path} path={place.path} isCurrent={place.path === currentPath} className="sidebar-link">
          <place.icon />
          {place.label}
        </PlaceLink>
      ))}
      <PlaceLink path={HELP_PLACE.path} isCurrent={HELP_PLACE.path === currentPath} className="sidebar-link sidebar-help">
        <HELP_PLACE.icon />
        {HELP_PLACE.label}
      </PlaceLink>
      <div className="sidebar-foot">{footer}</div>
    </nav>
  );
}
