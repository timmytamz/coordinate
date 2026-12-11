import type { Member } from "../api/household.types";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { EmptyNote, StatusNote } from "../ui/Note";
import { useQuickAdd } from "./QuickAddProvider";

interface PingSomeoneChoiceProps {
  others: Member[];
  isLoading?: boolean;
  onPick: (person: Member) => void;
}

export function PingSomeoneChoice({ others, isLoading = false, onPick }: PingSomeoneChoiceProps) {
  const quickAdd = useQuickAdd();
  const pick = (personId: string) => {
    const person = others.find((other) => other.id === personId);
    if (person) onPick(person);
  };
  return (
    <div className="quick-add-form">
      {isLoading ? (
        <StatusNote>Loading household…</StatusNote>
      ) : others.length === 0 ? (
        <EmptyNote>Nobody else to ping yet. Invite people from People & agents.</EmptyNote>
      ) : (
        <>
          <ChoiceGroup label="Who to ping" choices={others.map((person) => ({ value: person.id, label: person.name }))} chosen={null} onChoose={pick} />
          <span className="muted">Pick someone to write a ping.</span>
        </>
      )}
      <div className="form-actions">
        <Button onClick={quickAdd.close}>Close</Button>
      </div>
    </div>
  );
}
