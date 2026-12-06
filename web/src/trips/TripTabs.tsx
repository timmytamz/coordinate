import { Button } from "../ui/Button";

export const TRIP_TABS = ["Plan", "Costs", "Packing", "Ideas"] as const;
export type TripTab = (typeof TRIP_TABS)[number];

export function TripTabs({ current, onChoose }: { current: TripTab; onChoose: (tab: TripTab) => void }) {
  return (
    <div role="tablist" aria-label="Trip" className="segmented trip-tabs">
      {TRIP_TABS.map((tab) => (
        <Button key={tab} role="tab" aria-selected={tab === current} aria-pressed={tab === current} onClick={() => onChoose(tab)}>
          {tab}
        </Button>
      ))}
    </div>
  );
}
