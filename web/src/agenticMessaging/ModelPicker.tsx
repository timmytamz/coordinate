import type { ModelChoice } from "../api/agentSeats.types";
import { pricePerMillion, usDollars } from "./seatWording";

interface ModelPickerProps {
  choices: ModelChoice[];
  chosen: string;
  isOpenRouter: boolean;
  groupName?: string;
  onChoose: (model: string) => void;
}

export function modelFor(choice: ModelChoice, isOpenRouter: boolean): string {
  return isOpenRouter ? choice.openrouter_model : choice.model;
}

export function choiceFor(choices: ModelChoice[], model: string): ModelChoice | undefined {
  return choices.find((choice) => choice.model === model || choice.openrouter_model === model);
}

export function ModelPicker({ choices, chosen, isOpenRouter, groupName = "model", onChoose }: ModelPickerProps) {
  return (
    <fieldset className="model-picker">
      <legend className="field-legend">Model</legend>
      {choices.map((choice) => {
        const isChosen = choiceFor([choice], chosen) !== undefined;
        return (
        <label key={choice.model} className={`model-choice${isChosen ? " model-choice-chosen" : ""}`}>
          <input type="radio" name={groupName} value={choice.model} checked={isChosen} onChange={() => onChoose(modelFor(choice, isOpenRouter))} />
          <span className="model-choice-words"><b>{choice.label}</b><span className="muted">{choice.blurb} · {pricePerMillion(choice)}</span></span>
          <span className="mono">~{usDollars(choice.us_dollars_per_reply)}<span className="muted model-choice-each">a reply</span></span>
        </label>
        );
      })}
    </fieldset>
  );
}
