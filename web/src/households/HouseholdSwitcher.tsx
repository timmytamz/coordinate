import { useState } from "react";
import type { HouseholdSummary } from "../api/account.types";
import { HouseIcon, RobotIcon } from "../ui/Icons";

interface HouseholdSwitcherProps {
  households: HouseholdSummary[];
  current: HouseholdSummary;
  onSwitch: (householdId: string) => void;
  onChooseAnother: () => void;
}

export function HouseholdSwitcher({ households, current, onSwitch, onChooseAnother }: HouseholdSwitcherProps) {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <div className="switcher">
      <button type="button" className="sidebar-home" aria-label="Switch household" aria-expanded={isOpen} onClick={() => setIsOpen(!isOpen)}>
        <span className={current.is_agentic_household ? "chip tone-sky" : "chip tone-salmon"}>{current.is_agentic_household ? <RobotIcon /> : <HouseIcon />}</span>
        <span className="switcher-label">
          <span className="switcher-name" title={current.name}>{current.name}</span>
          {current.is_agentic_household && <span className="switcher-kind">Agentic household</span>}
        </span>
        <span aria-hidden="true">▾</span>
      </button>
      {isOpen && (
        <div role="menu" className="card switcher-menu">
          {households.map((summary) => (
            <button key={summary.id} type="button" role="menuitem" className="sidebar-link" onClick={() => onSwitch(summary.id)}>
              {summary.id === current.id ? "✓ " : ""}{summary.name} <span className="muted">{summary.role}</span>{summary.is_agentic_household && <span className="agentic-tag">Agentic</span>}
            </button>
          ))}
          <button type="button" className="sidebar-link" onClick={onChooseAnother}>+ Start or join another</button>
        </div>
      )}
    </div>
  );
}
