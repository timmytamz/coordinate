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
  const [isBusy, setIsBusy] = useState(false);
  const startEditing = () => {
    setModel(seat.model);
    setLimit(seat.daily_limit_us_dollars.toFixed(2));
    setProblem(null);
    setIsEditing(true);
  };
  const change = async (wanted: SeatChange) => {
    setIsBusy(true);
    try {
      setProblem(null);
      await agentSeats.change(seat.name, wanted);
      setIsEditing(false);
      onChanged();
    } catch (failure) {
      setProblem(problemText(failure));
    } finally {
      setIsBusy(false);
    }
  };
  const remove = async () => {
    setIsBusy(true);
    try {
      setProblem(null);
      await agentSeats.remove(seat.name);
      onChanged();
    } catch (failure) {
      setProblem(problemText(failure));
    } finally {
      setIsBusy(false);
    }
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
          <ModelPicker choices={choices} chosen={model} isOpenRouter={seat.pays_with === "openrouter"} groupName={`model-${seat.name}`} onChoose={setModel} />
          <LimitField agent={seat.agent} limit={limit} onChange={setLimit} choice={choiceFor(choices, model)} />
          <div className="toolbar">
            <Button isStrong disabled={isBusy} onClick={() => change({ model, daily_limit_us_dollars: Number(limit) })}>{isBusy ? "Saving…" : "Save"}</Button>
            <Button disabled={isBusy} onClick={() => setIsEditing(false)}>Cancel</Button>
          </div>
        </div>
      )}
      {problem && <p role="alert" className="note note-problem">{problem}</p>}
      <div className="seat-actions">
        {!isEditing && <Button disabled={isBusy} onClick={startEditing}>Change model or limit</Button>}
        <Button disabled={isBusy} onClick={() => change({ is_paused: !seat.is_paused })}>{seat.is_paused ? "Turn back on" : "Pause"}</Button>
        <Button isDanger disabled={isBusy} onClick={remove}>Remove</Button>
      </div>
    </li>
  );
}
