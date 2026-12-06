export type TripColour = "salmon" | "butter" | "pink" | "sky";
export type TripListName = "plans" | "costs" | "payments" | "packing" | "ideas";

export interface Author {
  person_id: string;
  name: string;
  agent: string | null;
}

export interface TripSummary {
  id: string;
  name: string;
  place: string | null;
  starts_on: string;
  ends_on: string | null;
  colour: TripColour;
  days_to_go: number;
  is_over: boolean;
  people_count: number;
  plan_count: number;
  idea_count: number;
  spent_cents: number;
}

export interface TripPerson {
  id: string;
  name: string;
  colour: string;
  is_guest: boolean;
  has_left: boolean;
}

export interface TripPlan {
  id: string;
  day: string;
  time: string | null;
  title: string;
  detail: string | null;
  is_booked: boolean;
  added_by: Author;
}

export interface Share {
  person_id: string;
  cents: number;
}

export interface TripCost {
  id: string;
  what: string;
  cents: number;
  paid_by: string;
  shares: Share[];
  added_by: Author;
}

export interface Transfer {
  from: string;
  to: string;
  cents: number;
}

export interface PackingItem {
  id: string;
  name: string;
  bringer: string | null;
  is_packed: boolean;
}

export interface TripIdea {
  id: string;
  title: string;
  detail: string | null;
  votes: number;
  has_my_vote: boolean;
  added_by: Author;
}

export interface Trip extends TripSummary {
  currency: string;
  you: { person_id: string; is_guest: boolean };
  people: TripPerson[];
  days: { day: string; plans: TripPlan[] }[];
  costs: TripCost[];
  settle_up: Transfer[];
  packing: PackingItem[];
  packed_count: number;
  ideas: TripIdea[];
  invite: { is_on: boolean; link_path: string | null } | null;
  agent_path: string | null;
}

export interface NewTrip {
  name: string;
  place?: string;
  starts_on: string;
  ends_on?: string;
  colour: TripColour;
}

export interface NewPlan {
  day: string;
  title: string;
  time?: string;
  detail?: string;
  is_booked?: boolean;
  cost?: number;
}

export interface NewCost {
  what: string;
  amount: number;
  paid_by: string;
  shared_by: string[];
}

export interface InvitePreview {
  trip_name: string;
  place: string | null;
  starts_on: string;
  ends_on: string | null;
  colour: TripColour;
  invited_by: string;
  first_names: string[];
}

export interface JoinedTrip {
  trip_id: string;
  agent_path: string;
}

export type RemovedEntry = { removed: Record<string, unknown> & { list: TripListName } };
