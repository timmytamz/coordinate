export const TEAM_ADMIN_NAME = "Tim";

export function teamFeedbackSettings(ownAddress: string): Record<string, string> {
  return {
    COORDINATE_TEAM_FEEDBACK_ADDRESS: ownAddress,
    COORDINATE_TEAM_FEEDBACK_ADMINS: `${TEAM_ADMIN_NAME.toLowerCase()}@example.com`,
  };
}
