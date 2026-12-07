import { RobotIcon } from "../ui/Icons";

export function AgenticBadge({ householdName }: { householdName: string }) {
  return (
    <div className="agentic-badge">
      <RobotIcon />
      Agentic household · {householdName}
    </div>
  );
}
