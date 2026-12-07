import { useState } from "react";
import { agentSeats } from "../../api/agentSeats";
import type { SeatName } from "../../api/agentSeats.types";
import { useResource } from "../../api/useResource";
import { ChoiceGroup } from "../../ui/ChoiceGroup";
import { StatusNote } from "../../ui/Note";
import { AddSeatForm } from "../AddSeatForm";
import { SetUpPlanForm } from "../SetUpPlanForm";
import { DoneNote } from "./DoneNote";
import { PAY_WAYS } from "./payWays";
import type { PayWay } from "./payWays.types";
import type { SetupStepProps } from "./setupGuide.types";
import { StepFooter } from "./StepFooter";

const AGENTS = [{ value: "claude", label: "Claude" }, { value: "grok", label: "Grok" }];
const NEXT = "Next: send a test message";

function agentLabel(seat: SeatName): string {
  return AGENTS.find((agent) => agent.value === seat)?.label ?? seat;
}

function PayWayPicker({ chosen, onChoose }: { chosen: PayWay | null; onChoose: (way: PayWay) => void }) {
  return (
    <fieldset className="pay-choices">
      <legend className="field-legend">Pay with</legend>
      {PAY_WAYS.map((way) => (
        <label key={way.value} className={way.value === chosen ? "model-choice model-choice-chosen" : "model-choice"}>
          <input type="radio" name="pay_way" checked={way.value === chosen} onChange={() => onChoose(way.value)} />
          <span className="model-choice-words"><b>{way.label}</b><span className="muted">{way.detail}</span></span>
          <span className="mono model-choice-each">{way.cost}</span>
        </label>
      ))}
    </fieldset>
  );
}

function SetUpOne({ way, onSetUp }: { way: PayWay; onSetUp: (seat: SeatName) => void }) {
  const [seat, setSeat] = useState<SeatName>("claude");
  const overview = useResource(agentSeats.overview);
  if (!overview.value) return <StatusNote>Loading…</StatusNote>;
  const agent = agentLabel(seat);
  return (
    <>
      <ChoiceGroup label="Which agent" choices={AGENTS} chosen={seat} onChoose={(chosen) => setSeat(chosen as SeatName)} />
      {way === "api_key"
        ? <AddSeatForm key={seat} seat={seat} agent={agent} overview={overview.value} onAdded={() => onSetUp(seat)} />
        : <SetUpPlanForm key={seat} seat={seat} agent={agent} onSetUp={() => onSetUp(seat)} />}
    </>
  );
}

export function RepliesStep({ view, onNext, onSkip }: SetupStepProps) {
  const [way, setWay] = useState<PayWay | null>(null);
  const [setUpNow, setSetUpNow] = useState<SeatName | null>(null);
  const isSetUp = view.is_done || setUpNow !== null;
  return (
    <>
      <PayWayPicker chosen={way} onChoose={setWay} />
      {(way === "api_key" || way === "plan") && !setUpNow && <SetUpOne way={way} onSetUp={setSetUpNow} />}
      <p className="muted">You can change this for each thread later, and pause any agent at any time.</p>
      {isSetUp && <DoneNote>{view.detail ?? `${agentLabel(setUpNow ?? "claude")} is set up to reply.`}</DoneNote>}
      {isSetUp && <StepFooter nextLabel={NEXT} onNext={onNext} />}
      {!isSetUp && way === "not_now" && <StepFooter nextLabel={NEXT} onNext={onSkip} />}
      {!isSetUp && way !== "not_now" && <div><button type="button" className="text-button" onClick={onSkip}>Skip this step</button></div>}
    </>
  );
}
