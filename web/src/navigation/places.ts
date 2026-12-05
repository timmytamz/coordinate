import { BagIcon, BellIcon, ChoresIcon, FridgeIcon, HouseIcon, PeopleIcon, SparkIcon } from "../ui/Icons";
import type { MainPlace } from "./places.types";

export const MAIN_PLACES: MainPlace[] = [
  { path: "/", label: "Today", shortLabel: "Today", icon: HouseIcon },
  { path: "/chores", label: "Chores", shortLabel: "Chores", icon: ChoresIcon },
  { path: "/fridge", label: "Inventory", shortLabel: "Inventory", icon: FridgeIcon },
  { path: "/shopping", label: "Shopping", shortLabel: "Shopping", icon: BagIcon },
  { path: "/people", label: "People & agents", shortLabel: "People", icon: PeopleIcon },
];

export const FEEDBACK_PLACE: MainPlace = { path: "/feedback", label: "Send feedback", shortLabel: "Feedback", icon: SparkIcon };

export const NOTIFICATIONS_PLACE: MainPlace = { path: "/notifications", label: "Notifications", shortLabel: "Notifications", icon: BellIcon };

export const INBOX_PLACE: MainPlace = { path: "/inbox", label: "Inbox", shortLabel: "Inbox", icon: BellIcon };

export const YOUR_ACCOUNT_SECTION = "your-account";

export function placeForPath(path: string, extraPlaces: MainPlace[] = []): MainPlace {
  return [...MAIN_PLACES, FEEDBACK_PLACE, NOTIFICATIONS_PLACE, INBOX_PLACE, ...extraPlaces].find((place) => place.path === path) ?? MAIN_PLACES[0];
}
