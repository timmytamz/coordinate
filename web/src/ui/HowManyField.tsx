import { Button } from "./Button";
import { canTakeOneAway, oneLess, oneMore } from "./howMany";
import type { HowMany } from "./ui.types";

interface HowManyFieldProps {
  howMany: HowMany;
  onChange: (howMany: HowMany) => void;
  isRefused: boolean;
}

export function HowManyField({ howMany, onChange, isRefused }: HowManyFieldProps) {
  const setTyped = (typed: string) => onChange({ ...howMany, typed });
  return (
    <div className="how-many">
      <div className="field field-strong">
        How many
        <div role="group" aria-label="How many" className="how-many-stepper">
          <Button aria-label="One less" disabled={!canTakeOneAway(howMany.typed)} onClick={() => setTyped(oneLess(howMany.typed))}>−</Button>
          <input className="input how-many-number" inputMode="decimal" aria-label="Amount" value={howMany.typed} aria-invalid={isRefused ? "true" : "false"} onChange={(event) => setTyped(event.target.value)} />
          <Button aria-label="One more" onClick={() => setTyped(oneMore(howMany.typed))}>+</Button>
        </div>
      </div>
      <label className="field field-strong how-many-unit">
        Unit (optional)
        <input className="input" value={howMany.unit} placeholder="g, kg, L, pack" onChange={(event) => onChange({ ...howMany, unit: event.target.value })} />
      </label>
    </div>
  );
}
