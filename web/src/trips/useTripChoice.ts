import { useEffect, useState } from "react";
import { NAVIGATED, goTo } from "../navigation/useCurrentPath";

const TRIP_PARAMETER = "trip";

function chosenTrip(): string | null {
  return new URLSearchParams(window.location.search).get(TRIP_PARAMETER);
}

export function openTrip(tripId: string | null): void {
  goTo(tripId ? `/trips?${TRIP_PARAMETER}=${encodeURIComponent(tripId)}` : "/trips");
}

export function useTripChoice(): string | null {
  const [tripId, setTripId] = useState(chosenTrip);
  useEffect(() => {
    const update = () => setTripId(chosenTrip());
    window.addEventListener(NAVIGATED, update);
    window.addEventListener("popstate", update);
    return () => {
      window.removeEventListener(NAVIGATED, update);
      window.removeEventListener("popstate", update);
    };
  }, []);
  return tripId;
}
