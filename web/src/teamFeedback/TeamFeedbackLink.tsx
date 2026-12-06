import { teamFeedbackApi } from "../api/teamFeedback";
import { useResource } from "../api/useResource";
import { TEAM_FEEDBACK_PLACE } from "../navigation/places";
import { PlaceLink } from "../navigation/PlaceLink";

export function TeamFeedbackLink({ onFollow }: { onFollow: () => void }) {
  const access = useResource(teamFeedbackApi.access);
  if (!access.value?.can_read_team_feedback) return null;
  return (
    <PlaceLink path={TEAM_FEEDBACK_PLACE.path} className="sheet-link" onFollow={onFollow}>
      {TEAM_FEEDBACK_PLACE.label} <span className="muted">Shared by every copy</span>
    </PlaceLink>
  );
}
