import type { Cadence, Chore, ChoreDraft, Member } from "../api/household.types";
import { Field } from "../ui/Field";

const CADENCES: { value: Cadence; label: string }[] = [
  { value: "once", label: "Just once" },
  { value: "daily", label: "Every day" },
  { value: "weekly", label: "Every week" },
  { value: "fortnightly", label: "Every 2 weeks" },
  { value: "monthly", label: "Every month" },
];
const DATE_AND_MINUTES = 16;

export function choreDraftFrom(form: FormData): ChoreDraft {
  const when = String(form.get("when") ?? "");
  return {
    title: String(form.get("title") ?? ""),
    assignee_id: String(form.get("who") ?? "") || null,
    cadence: form.get("cadence") as Cadence,
    minutes: Number(form.get("minutes")) || undefined,
    starts_at: when ? `${when}:00` : null,
  };
}

export function ChoreFields({ members, chore }: { members: Member[]; chore?: Chore }) {
  return (
    <>
      <Field label="Chore" name="title" placeholder="Vacuum the lounge" defaultValue={chore?.title} />
      <label className="field">Who<select className="input" name="who" defaultValue={chore?.assignee_id ?? ""}><option value="">Anyone</option>{members.map((member) => <option key={member.id} value={member.id}>{member.name}</option>)}</select></label>
      <Field label="When" name="when" type="datetime-local" defaultValue={chore?.starts_at?.slice(0, DATE_AND_MINUTES)} />
      <label className="field">Repeats<select className="input" name="cadence" defaultValue={chore?.cadence}>{CADENCES.map((cadence) => <option key={cadence.value} value={cadence.value}>{cadence.label}</option>)}</select></label>
      <Field label="Minutes" name="minutes" type="number" min={1} placeholder="30" defaultValue={chore?.minutes} />
    </>
  );
}
