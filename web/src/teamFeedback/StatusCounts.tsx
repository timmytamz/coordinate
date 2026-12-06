import { toneClass } from "../ui/tones";
import type { StatusCounts as Counts, TriageStatus } from "./teamFeedback.types";
import { triageStatusLabel } from "./teamFeedbackWording";

const COUNTED: [TriageStatus, string][] = [["new", "salmon"], ["looking", "butter"], ["planned", "sky"], ["done", "pink"]];

export function StatusCounts({ counts }: { counts: Counts }) {
  return (
    <ul className="inbox-counts" aria-label="Shared feedback by status">
      {COUNTED.map(([status, tone]) => (
        <li key={status} className={`inbox-count ${toneClass(tone)}`}>
          <span className="mono inbox-count-number">{counts[status]}</span>
          {triageStatusLabel(status)}
        </li>
      ))}
    </ul>
  );
}
