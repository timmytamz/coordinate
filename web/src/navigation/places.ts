import { BagIcon, BellIcon, ChoresIcon, HelpIcon, FridgeIcon, HouseIcon, LockIcon, MicIcon, PeopleIcon, RobotIcon, SparkIcon, SuitcaseIcon } from "../ui/Icons";
import type { MainPlace } from "./places.types";

export const MAIN_PLACES: MainPlace[] = [
  { path: "/", label: "Today", shortLabel: "Today", icon: HouseIcon },
  { path: "/chores", label: "Chores", shortLabel: "Chores", icon: ChoresIcon },
  { path: "/fridge", label: "Inventory", shortLabel: "Inventory", icon: FridgeIcon },
  { path: "/shopping", label: "Shopping", shortLabel: "Shopping", icon: BagIcon },
  { path: "/trips", label: "Trips & events", shortLabel: "Trips", icon: SuitcaseIcon, isOnPhoneBar: false },
  { path: "/people", label: "People & agents", shortLabel: "People", icon: PeopleIcon },
];

export const MESSAGING_PLACE: MainPlace = { path: "/messages", label: "Agentic Messaging", shortLabel: "Messaging", icon: RobotIcon };

export function placesFor(isAgenticHousehold: boolean): MainPlace[] {
  if (!isAgenticHousehold) return MAIN_PLACES;
  const [today, ...rest] = MAIN_PLACES;
  return [today, MESSAGING_PLACE, ...rest.map((place) => (place.path === "/shopping" ? { ...place, isOnPhoneBar: false } : place))];
}

export function phoneBarPlacesFor(isAgenticHousehold: boolean): MainPlace[] {
  return placesFor(isAgenticHousehold).filter((place) => place.isOnPhoneBar !== false);
}

export const FEEDBACK_PLACE: MainPlace = { path: "/feedback", label: "Send feedback", shortLabel: "Feedback", icon: SparkIcon };

export const NOTIFICATIONS_PLACE: MainPlace = { path: "/notifications", label: "Notifications", shortLabel: "Notifications", icon: BellIcon };

export const INBOX_PLACE: MainPlace = { path: "/inbox", label: "Inbox", shortLabel: "Inbox", icon: BellIcon };

export const PRIVACY_PLACE: MainPlace = { path: "/privacy", label: "Privacy & security", shortLabel: "Privacy", icon: LockIcon };

export const TEAM_FEEDBACK_PLACE: MainPlace = { path: "/team-feedback", label: "Feedback from everyone", shortLabel: "Team feedback", icon: SparkIcon };

export const TALK_PLACE: MainPlace = { path: "/talk", label: "Talk to your AI", shortLabel: "Talk", icon: MicIcon };

export const IDEAS_BOARD_PLACE: MainPlace = { path: "/ideas", label: "Ideas board", shortLabel: "Ideas", icon: SparkIcon };

export const WHATS_NEW_PLACE: MainPlace = { path: "/whats-new", label: "What’s new", shortLabel: "What’s new", icon: SparkIcon };

export const HELP_PLACE: MainPlace = { path: "/help", label: "Help", shortLabel: "Help", icon: HelpIcon };

export const TOUR_LINK = "/help#tour";

export const YOUR_ACCOUNT_SECTION = "your-account";

export function placeForPath(path: string, extraPlaces: MainPlace[] = []): MainPlace {
  return [...MAIN_PLACES, MESSAGING_PLACE, FEEDBACK_PLACE, NOTIFICATIONS_PLACE, INBOX_PLACE, PRIVACY_PLACE, TEAM_FEEDBACK_PLACE, IDEAS_BOARD_PLACE, WHATS_NEW_PLACE, TALK_PLACE, HELP_PLACE, ...extraPlaces].find((place) => place.path === path) ?? MAIN_PLACES[0];
}
