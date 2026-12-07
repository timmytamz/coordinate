import type { FeedbackDraft, SentFeedback } from "../feedback/feedback.types";
import { request } from "./client";

const feedbackPath = (feedbackId: string) => `/api/feedback/${encodeURIComponent(feedbackId)}`;

export const feedbackApi = {
  mine: () => request<SentFeedback[]>("GET", "/api/feedback"),
  send: (draft: FeedbackDraft) => request<SentFeedback>("POST", "/api/feedback", draft),
  shareWithTeam: (feedbackId: string) => request<SentFeedback>("POST", `${feedbackPath(feedbackId)}/share`, {}),
  takeOffBoard: (feedbackId: string) => request<SentFeedback>("DELETE", `${feedbackPath(feedbackId)}/board`),
  remove: (feedbackId: string) => request<void>("DELETE", feedbackPath(feedbackId)),
};
