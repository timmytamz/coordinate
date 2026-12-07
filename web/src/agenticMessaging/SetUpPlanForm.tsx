import { agentSeats } from "../api/agentSeats";
import type { PlanDraft, SeatName } from "../api/agentSeats.types";
import { Button } from "../ui/Button";
import { Field } from "../ui/Field";
import { useSubmit } from "../ui/useSubmit";
import { CopyableInstructions } from "./CopyableInstructions";
import { CLAUDE_ROUTINE_PROMPT, GROK_AUTOMATION_PROMPT, PLAN_STEPS } from "./planWording";

const PLAN_FIELDS: Record<SeatName, { name: keyof PlanDraft; label: string; placeholder: string }[]> = {
  claude: [
    { name: "fire_address", label: "Scheduled task API link", placeholder: "https://api.anthropic.com/v1/claude_code/routines/trig_…/fire" },
    { name: "fire_token", label: "Scheduled task token", placeholder: "Shown once when you add the API trigger" },
  ],
  grok: [
    { name: "email_to", label: "Email Grok's automation watches", placeholder: "you@example.com" },
    { name: "resend_key", label: "Resend API key", placeholder: "re_…" },
  ],
};

export function SetUpPlanForm({ seat, agent, onSetUp }: { seat: SeatName; agent: string; onSetUp: () => void }) {
  const { submit, problem, isBusy } = useSubmit(async (form) => {
    const draft: PlanDraft = {};
    for (const field of PLAN_FIELDS[seat]) draft[field.name] = String(form.get(field.name) ?? "");
    await agentSeats.setUpPlan(seat, draft);
    onSetUp();
  });
  return (
    <form aria-label={`Wake ${agent} on your plan`} className="seat-card seat-add" onSubmit={submit}>
      <b>Wake {agent} on your {seat === "claude" ? "Claude Pro or Max" : "SuperGrok"} plan</b>
      <ol className="plan-steps">{PLAN_STEPS[seat].map((step) => <li key={step}>{step}</li>)}</ol>
      <CopyableInstructions text={seat === "claude" ? CLAUDE_ROUTINE_PROMPT : GROK_AUTOMATION_PROMPT} />
      {PLAN_FIELDS[seat].map((field) => <Field key={field.name} label={field.label} name={field.name} placeholder={field.placeholder} autoComplete="off" />)}
      <p className="muted">The token or key is locked away and never shown again. Coordinate sends one test wake now.</p>
      {problem && <p role="alert" className="problem">{problem}</p>}
      <div><Button isStrong type="submit" disabled={isBusy}>{isBusy ? "Sending a test wake…" : `Test and save`}</Button></div>
    </form>
  );
}
