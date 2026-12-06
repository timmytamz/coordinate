import { request } from "./client";
import type { SavingDraft, SavingOutcome } from "./household.types";

export const savings = {
  save: (draft: SavingDraft) => request<SavingOutcome>("POST", "/api/reservations", draft),
  markUsed: (reservationId: string) => request<void>("POST", `/api/reservations/${reservationId}/used`, {}),
  free: (reservationId: string) => request<void>("DELETE", `/api/reservations/${reservationId}`),
};
