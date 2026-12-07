export function SetupMeter({ done, count, label }: { done: number; count: number; label: string }) {
  return (
    <div className="setup-progress">
      <span>{label}</span>
      <meter className="spend-bar" aria-label="Setup progress" min={0} max={count} value={done} />
    </div>
  );
}
