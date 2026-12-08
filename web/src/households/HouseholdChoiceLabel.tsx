import type { HouseholdSummary } from "../api/account.types";

export function HouseholdChoiceLabel({ household, isCurrent }: { household: HouseholdSummary; isCurrent: boolean }) {
  return (
    <span className="household-choice">
      <span className="household-choice-name" title={household.name}>{household.name}</span>
      <span className="household-choice-details">
        <span className="muted">{household.role}{isCurrent ? " · here now" : ""}</span>
        {household.is_agentic_household && <span className="agentic-tag">Agentic</span>}
      </span>
    </span>
  );
}
