interface SwitchProps {
  id?: string;
  label: string;
  isOn: boolean;
  disabled?: boolean;
  onChange: (isOn: boolean) => void;
}

export function Switch({ id, label, isOn, disabled, onChange }: SwitchProps) {
  return (
    <button id={id} type="button" role="switch" aria-checked={isOn} aria-label={label} disabled={disabled} className="switch" onClick={() => onChange(!isOn)}>
      <span className="switch-knob" />
    </button>
  );
}
