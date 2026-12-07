import { useState } from "react";
import { agentSeats } from "../api/agentSeats";
import type { PaysWith, SeatName, SeatsOverview } from "../api/agentSeats.types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { useSubmit } from "../ui/useSubmit";
import { LimitField } from "./LimitField";
import { choiceFor, modelFor, ModelPicker } from "./ModelPicker";
import { MostItCanCostBox } from "./setup/MostItCanCost";

const COMPANY_KEY: Record<SeatName, { paysWith: PaysWith; label: string; hint: string }> = {
  claude: { paysWith: "anthropic", label: "An Anthropic API key", hint: "From console.anthropic.com › API keys" },
  grok: { paysWith: "xai", label: "An xAI API key", hint: "From console.x.ai › API keys" },
};

interface AddSeatFormProps {
  seat: SeatName;
  agent: string;
  overview: SeatsOverview;
  onAdded: () => void;
}

export function AddSeatForm({ seat, agent, overview, onAdded }: AddSeatFormProps) {
  const company = COMPANY_KEY[seat];
  const choices = overview.model_choices[seat];
  const [paysWith, setPaysWith] = useState<PaysWith>(company.paysWith);
  const [chosenModel, setModel] = useState(choices[seat === "claude" ? 1 : 0]?.model ?? "");
  const [limit, setLimit] = useState("1.00");
  const payOptions: { value: PaysWith; label: string }[] = [
    { value: company.paysWith, label: company.label },
    { value: "openrouter", label: "My OpenRouter key (one key for any model)" },
    ...(overview.can_use_talk_openrouter ? [{ value: "talk_openrouter" as PaysWith, label: "The OpenRouter link I use for Talk" }] : []),
  ];
  const isOpenRouter = paysWith !== company.paysWith;
  const chosenChoice = choiceFor(choices, chosenModel);
  const model = chosenChoice ? modelFor(chosenChoice, isOpenRouter) : chosenModel;
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const key = String(form.get("key") ?? "");
    await agentSeats.add(seat, { pays_with: paysWith, key: key || undefined, model, daily_limit_us_dollars: Number(limit) });
    onAdded();
  });
  return (
    <form aria-label={`Add ${agent}`} className="seat-card seat-add" onSubmit={submit}>
      <div className="seat-head">
        <span className="seat-avatar" aria-hidden="true">{agent[0]}</span>
        <span className="seat-who"><b>Add {agent}</b><span className="muted">Your key is locked away and never shown again.</span></span>
      </div>
      <fieldset className="pay-choices">
        <legend className="field-legend">Pay with</legend>
        {payOptions.map((option) => (
          <label key={option.value} className="radio-row">
            <input type="radio" name="pays_with" value={option.value} checked={paysWith === option.value} onChange={() => setPaysWith(option.value)} />
            {option.label}
          </label>
        ))}
      </fieldset>
      {paysWith !== "talk_openrouter" && <Field label={paysWith === "openrouter" ? "OpenRouter key" : company.label.replace("An ", "")} name="key" autoComplete="off" placeholder={paysWith === "openrouter" ? "sk-or-…" : company.hint} />}
      <ModelPicker choices={choices} chosen={model} isOpenRouter={isOpenRouter} onChoose={setModel} />
      <LimitField agent={agent} limit={limit} onChange={setLimit} choice={chosenChoice} />
      <MostItCanCostBox agent={agent} seat={seat} limit={limit} overview={overview} />
      {problem && <p role="alert" className="problem">{problem}</p>}
      <div><Button isStrong type="submit" disabled={isBusy}>{isBusy ? "Checking the key…" : `Check the key and add ${agent}`}</Button></div>
    </form>
  );
}
