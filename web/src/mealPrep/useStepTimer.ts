import { useEffect, useState } from "react";

const ONE_SECOND = 1000;
const SECONDS_IN_A_MINUTE = 60;

export function useStepTimer(minutes: number | null) {
  const [secondsLeft, setSecondsLeft] = useState((minutes ?? 0) * SECONDS_IN_A_MINUTE);
  const [isStarted, setStarted] = useState(false);
  const isRunning = isStarted && secondsLeft > 0;
  useEffect(() => {
    if (!isRunning) return;
    const ticking = setInterval(() => setSecondsLeft((left) => Math.max(0, left - 1)), ONE_SECOND);
    return () => clearInterval(ticking);
  }, [isRunning]);
  return { secondsLeft, isRunning, toggle: () => setStarted(!isRunning) };
}
