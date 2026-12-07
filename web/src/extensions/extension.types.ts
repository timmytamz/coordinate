import type { ComponentType } from "react";
import type { MainPlace } from "../navigation/places.types";

export interface ExtraPage {
  place: MainPlace;
  page: ComponentType;
}

export interface AccountMenuItemProps {
  onFollow: () => void;
}

export interface Extensions {
  pages: ExtraPage[];
  accountMenuItems: ComponentType<AccountMenuItemProps>[];
  todayNotices: ComponentType[];
  panelsOn: Record<string, ComponentType[]>;
  brandBadge?: ComponentType;
  frame?: ComponentType;
}
