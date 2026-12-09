import { request } from "./client";
import type { Ask, AskAnswer, Asks } from "./asks.types";

export const asksApi = {
  load: () => request<Asks>("GET", "/api/asks"),
  answer: (askId: string, answer: AskAnswer) => request<Ask>("POST", `/api/asks/${askId}/${answer}`),
};
