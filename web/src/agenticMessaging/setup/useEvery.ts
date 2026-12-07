import { useEffect, useState } from "react";

export function useEvery(milliseconds: number, action: () => void, isOn = true): void {
  useEffect(() => {
    if (!isOn) return;
    const timer = window.setInterval(action, milliseconds);
    return () => window.clearInterval(timer);
  }, [milliseconds, action, isOn]);
}

export function useHasWaited(milliseconds: number, isWaiting: boolean): boolean {
  const [hasWaited, setHasWaited] = useState(false);
  useEffect(() => {
    if (!isWaiting) return;
    const timer = window.setTimeout(() => setHasWaited(true), milliseconds);
    return () => window.clearTimeout(timer);
  }, [milliseconds, isWaiting]);
  return hasWaited;
}
