import { useState } from "react";
import { agentSeats } from "../api/agentSeats";
import type { ModelChoice, SeatChange, SeatView } from "../api/agentSeats.types";
import { Button } from "../ui/Button";
import { problemText } from "../ui/problemText";
import { LimitField } from "./LimitField";
import { choiceFor, ModelPicker } from "./ModelPicker";
import { paysWithText, seatState } from "./seatWording";
import { SpendMeter } from "./SpendMeter";

interface SeatCardProps {
  seat: SeatView;
  choices: ModelChoice[];
  onChanged: () => void;
}

export function SeatCard({ seat, choices, onChanged }: SeatCardProps) {
  const [isEditing, setIsEditing] = useState(false);
  const [model, setModel] = useState(seat.model);
  const [limit, setLimit] = useState(seat.daily_limit_us_dollars.toFixed(2));
  const [problem, setProblem] = useState<string | null>(null);
  const change = async (wanted: SeatChange) => {
    try {
      setProblem(null);
      await agentSeats.change(seat.name, wanted);
      setIsEditing(false);
      onChanged();
    } catch (failure) {
      setProblem(problemText(failure));
    }
  };
  const remove = async () => {
    await agentSeats.remove(seat.name);
    onChanged();
  };
  return (
    <li aria-label={seat.agent} className={`seat-card seat-${seat.name}`}>
      <div className="seat-head">
        <span className="seat-avatar" aria-hidden="true">{seat.agent[0]}</span>
        <span className="seat-who"><b>{seat.agent}</b><span className="muted">{paysWithText(seat)}</span></span>
        <span className="seat-state">{seatState(seat)}</span>
      </div>
      <SpendMeter seat={seat} />
      {isEditing && (
        <div className="seat-edit">
          <ModelPicker choices={choices} chosen={model} isOpenRouter={seat.pays_with === "openrouter"} onChoose={setModel} />
          <LimitField agent={seat.agent} limit={limit} onChange={setLimit} choice={choiceFor(choices, model)} />
          <Button isStrong onClick={() => change({ model, daily_limit_us_dollars: Number(limit) })}>Save</Button>
        </div>
      )}
      {problem && <p role="alert" className="problem">{problem}</p>}
      <div className="seat-actions">
        {!isEditing && <Button onClick={() => setIsEditing(true)}>Change model or limit</Button>}
        <Button onClick={() => change({ is_paused: !seat.is_paused })}>{seat.is_paused ? "Turn back on" : "Pause"}</Button>
        <Button isDanger onClick={remove}>Remove</Button>
      </div>
    </li>
  );
}
