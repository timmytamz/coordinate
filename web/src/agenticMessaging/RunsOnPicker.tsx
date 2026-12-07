import type { AgentsRunOn } from "../api/agentSeats.types";
import { RUNS_ON_CHOICES } from "./planWording";

export function RunsOnPicker({ chosen, onChoose }: { chosen: AgentsRunOn; onChoose: (wanted: AgentsRunOn) => void }) {
  return (
    <fieldset className="pay-choices runs-on">
      <legend className="field-legend">Agents in this thread answer</legend>
      {RUNS_ON_CHOICES.map((choice) => (
        <label key={choice.value} className="radio-row">
          <input type="radio" name="agents_run_on" value={choice.value} checked={chosen === choice.value} onChange={() => onChoose(choice.value)} />
          <span><b>{choice.label}</b> <span className="muted">{choice.detail}</span></span>
        </label>
      ))}
    </fieldset>
  );
}
