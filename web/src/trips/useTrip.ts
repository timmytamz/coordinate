import { useCallback, useEffect, useState } from "react";
import { trips } from "../api/trips";
import type { Trip, TripListName } from "../api/trips.types";
import { useToast } from "../ui/Toast";
import { problemText } from "../ui/problemText";

export function useTrip(tripId: string) {
  const [trip, setTrip] = useState<Trip | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const [version, setVersion] = useState(0);
  const toast = useToast();
  useEffect(() => {
    let isCurrent = true;
    trips.open(tripId).then(
      (opened) => isCurrent && (setTrip(opened), setProblem(null)),
      (failure) => isCurrent && setProblem(problemText(failure)),
    );
    return () => {
      isCurrent = false;
    };
  }, [tripId, version]);
  const reload = useCallback(() => setVersion((current) => current + 1), []);
  useEffect(() => {
    const reloadWhenBack = () => document.visibilityState === "visible" && reload();
    document.addEventListener("visibilitychange", reloadWhenBack);
    return () => document.removeEventListener("visibilitychange", reloadWhenBack);
  }, [reload]);
  const change = useCallback(async (send: () => Promise<Trip>) => setTrip(await send()), []);
  const removeWithUndo = async (list: TripListName, entryId: string, label: string) => {
    const { removed } = await trips.remove(tripId, list, entryId);
    reload();
    toast.show({ text: `Removed “${label}”`, undo: async () => setTrip(await trips.putBack(tripId, removed)) });
  };
  return { trip, problem, reload, change, removeWithUndo };
}

export type TripControls = ReturnType<typeof useTrip>;
