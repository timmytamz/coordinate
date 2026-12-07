import type { ChangeReceipt, TripChanges } from "./clearing.types";
import { request } from "./client";
import type { InvitePreview, JoinedTrip, NewCost, NewPlan, NewTrip, RemovedEntry, Trip, TripListName, TripSummary } from "./trips.types";

const tripPath = (tripId: string, rest = "") => `/api/trips/${tripId}${rest}`;

export const trips = {
  list: () => request<TripSummary[]>("GET", "/api/trips"),
  start: (trip: NewTrip) => request<Trip>("POST", "/api/trips", trip),
  open: (tripId: string) => request<Trip>("GET", tripPath(tripId)),
  forget: (tripId: string) => request<ChangeReceipt>("DELETE", tripPath(tripId)),
  change: (tripId: string, changes: TripChanges) => request<Trip>("PATCH", tripPath(tripId), changes),
  addPlan: (tripId: string, plan: NewPlan) => request<Trip>("POST", tripPath(tripId, "/plans"), plan),
  book: (tripId: string, planId: string, isBooked: boolean) => request<Trip>("PUT", tripPath(tripId, `/plans/${planId}/booked`), { is_booked: isBooked }),
  addCost: (tripId: string, cost: NewCost) => request<Trip>("POST", tripPath(tripId, "/costs"), cost),
  markPaid: (tripId: string, from: string, to: string, cents: number) => request<Trip>("POST", tripPath(tripId, "/payments"), { from, to, amount: cents / 100 }),
  addPacking: (tripId: string, name: string, bringer: string | null) => request<Trip>("POST", tripPath(tripId, "/packing"), { name, ...(bringer ? { bringer } : {}) }),
  pack: (tripId: string, itemId: string, isPacked: boolean) => request<Trip>("PUT", tripPath(tripId, `/packing/${itemId}`), { is_packed: isPacked }),
  addIdea: (tripId: string, title: string) => request<Trip>("POST", tripPath(tripId, "/ideas"), { title }),
  vote: (tripId: string, ideaId: string, isVoting: boolean) => request<Trip>("PUT", tripPath(tripId, `/ideas/${ideaId}/vote`), { is_voting: isVoting }),
  ideaOntoDay: (tripId: string, ideaId: string, day: string) => request<Trip>("POST", tripPath(tripId, `/ideas/${ideaId}/plan`), { day }),
  remove: (tripId: string, list: TripListName, entryId: string) => request<RemovedEntry>("DELETE", tripPath(tripId, `/${list}/${entryId}`)),
  putBack: (tripId: string, removed: RemovedEntry["removed"]) => request<Trip>("POST", tripPath(tripId, "/put-back"), { entry: removed }),
  inviteOn: (tripId: string) => request<{ is_on: boolean; link_path: string | null }>("POST", tripPath(tripId, "/invite")),
  inviteOff: (tripId: string) => request<void>("DELETE", tripPath(tripId, "/invite")),
  removeGuest: (tripId: string, guestId: string) => request<void>("DELETE", tripPath(tripId, `/guests/${guestId}`)),
  leave: (tripId: string) => request<void>("DELETE", tripPath(tripId, "/guest")),
  newAgentAddress: (tripId: string) => request<{ agent_path: string }>("POST", tripPath(tripId, "/guest/new-address")),
  preview: (token: string) => request<InvitePreview>("GET", `/api/trip-invites/${token}`),
  join: (token: string, name: string) => request<JoinedTrip>("POST", `/api/trip-invites/${token}/join`, { name }),
};
