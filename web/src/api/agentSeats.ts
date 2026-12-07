import { request } from "./client";
import type { SeatChange, SeatDraft, SeatName, SeatsOverview } from "./agentSeats.types";

const seatPath = (seat: SeatName) => `/api/agent-seats/${seat}`;

export const agentSeats = {
  overview: () => request<SeatsOverview>("GET", "/api/agent-seats"),
  add: (seat: SeatName, draft: SeatDraft) => request<SeatsOverview>("PUT", seatPath(seat), draft),
  change: (seat: SeatName, change: SeatChange) => request<SeatsOverview>("PATCH", seatPath(seat), change),
  remove: (seat: SeatName) => request<void>("DELETE", seatPath(seat)),
};
