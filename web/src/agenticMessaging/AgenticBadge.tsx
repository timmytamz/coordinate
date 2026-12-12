import { RobotIcon } from "../ui/Icons";

export function AgenticBadge({ householdName }: { householdName: string }) {
  return (
    <div className="agentic-badge">
      <span className="agentic-badge-icon" aria-hidden="true"><RobotIcon /></span>
      <span>Agentic household · {householdName}</span>
      <span className="agentic-badge-status">agents at work</span>
    </div>
  );
}
