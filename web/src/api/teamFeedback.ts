import type { InboxAccess, InboxFilter, SharedFeedback, TeamInbox, TriageChanges } from "../teamFeedback/teamFeedback.types";
import { inboxQuery } from "../teamFeedback/teamFeedbackWording";
import { downloadFile, request } from "./client";

const TEAM_FEEDBACK = "/api/team-feedback";

export const teamFeedbackApi = {
  access: () => request<InboxAccess>("GET", `${TEAM_FEEDBACK}/access`),
  inbox: (filter: InboxFilter) => request<TeamInbox>("GET", `${TEAM_FEEDBACK}${inboxQuery(filter)}`),
  triage: (feedbackId: string, changes: TriageChanges) => request<SharedFeedback>("PATCH", `${TEAM_FEEDBACK}/${encodeURIComponent(feedbackId)}`, changes),
  downloadSpreadsheet: (filter: InboxFilter) => downloadFile(`${TEAM_FEEDBACK}/spreadsheet${inboxQuery(filter)}`),
};
