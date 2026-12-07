import type { Role, UnclaimedPerson } from "./account.types";

export type Cadence = "once" | "daily" | "weekly" | "fortnightly" | "monthly";
export type Place = "fridge" | "freezer" | "pantry" | "house";
export type Freshness = "expired" | "use_soon" | "fine" | "no_date";

export interface Member {
  id: string;
  name: string;
  colour: string;
  avatar: string;
  role: Role;
}


export interface MemberProfile extends Member {
  calendar_path: string;
}

export interface NewAgentKey {
  key: string;
}

export type Hosting = "home" | "cloud";

export interface HomeFromBeforeAccounts {
  name: string;
  people: UnclaimedPerson[];
}

export interface ServerStatus {
  hosting: Hosting;
  tunnel: TunnelStatus;
  home_from_before_accounts: HomeFromBeforeAccounts | null;
}

export type TunnelStatus =
  | { state: "off" }
  | { state: "opening" }
  | { state: "ready"; address: string }
  | { state: "stopped" };

export interface Chore {
  id: string;
  title: string;
  assignee_id: string | null;
  cadence: Cadence;
  minutes: number;
  starts_at: string | null;
  done_at: string | null;
  created_by: string;
}

export interface ChoreDraft {
  title: string;
  assignee_id?: string | null;
  cadence?: Cadence;
  minutes?: number;
  starts_at?: string | null;
}

export interface ItemView {
  id: string;
  name: string;
  place: Place;
  quantity: number;
  unit: string;
  use_by: string | null;
  low_at: number | null;
  added_by: string;
  freshness: Freshness;
  is_running_low: boolean;
  free: number;
  is_over_saved: boolean;
  saved_for?: SavedFor[];
}

export interface SavedFor {
  by: string;
  by_member_id: string;
  purpose: string;
  day: string | null;
  amount: string | null;
  reservation_id?: string;
  meal_plan_id?: string;
}

export interface SavingDraft {
  name: string;
  quantity: number | null;
  unit: string;
  purpose: string;
  needed_by: string | null;
  for_person: string | null;
}

export interface SavingOutcome {
  saving: { id: string; name: string; by: string; purpose: string; amount: string };
  short_by: string | null;
}

export interface ItemDraft {
  name: string;
  place: Place;
  quantity: number;
  unit?: string;
  use_by?: string | null;
  low_at?: number | null;
}

export type ShoppingSection = "everyday" | "meal_prep";

export interface ShoppingDraft {
  name: string;
  section: ShoppingSection;
  quantity: number;
  unit: string;
}

export interface ShoppingEntry {
  id: string;
  name: string;
  added_by: string;
  bought_at: string | null;
  section: ShoppingSection;
  quantity: number;
  unit: string;
  meal_plan_id?: string;
  aisle?: string | null;
  aisle_chosen?: boolean;
}

export interface AisleName {
  aisle: string;
  name: string;
}

export interface ActivityEntry {
  id: string;
  member_id: string;
  member_name: string;
  agent: string | null;
  summary: string;
  record_kind: "chore" | "item" | "shopping_entry" | "meal_plan" | "trip" | "agent_note";
  record_id: string;
  happened_at: string;
  undone_at: string | null;
}

export interface ConversationNote {
  id: string;
  member_id: string;
  member_name: string;
  agent: string;
  transcript: string;
  summary: string;
  posted_at: string;
}

export interface TodayOverview {
  members: Member[];
  chores: Chore[];
  attention: ItemView[];
  shopping: ShoppingEntry[];
  notes: ConversationNote[];
  activity: ActivityEntry[];
}
