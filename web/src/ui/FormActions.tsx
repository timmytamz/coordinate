import { Button } from "./Button";

export function FormActions({ submitLabel, onCancel, isBusy = false }: { submitLabel: string; onCancel: () => void; isBusy?: boolean }) {
  return (
    <div className="form-actions">
      <Button type="submit" isStrong disabled={isBusy}>{submitLabel}</Button>
      <Button onClick={onCancel} disabled={isBusy}>Cancel</Button>
    </div>
  );
}
