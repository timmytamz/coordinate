import { BeginnerTour } from "./BeginnerTour";
import type { Welcome } from "./welcome.types";

interface WelcomeStepsProps {
  welcome: Welcome;
  onDone: () => void;
}

export function WelcomeSteps({ welcome, onDone }: WelcomeStepsProps) {
  return (
    <main className="setup">
      <BeginnerTour householdName={welcome.householdName} canInvite={welcome.joinCode !== null} onDone={onDone} />
    </main>
  );
}
