import { useState } from "react";
import { TOUR_LINK } from "../navigation/places";
import { goTo } from "../navigation/useCurrentPath";
import { hideTourCard, isTourOffered } from "./tourMemory";
import { TourCard } from "./TourCard";

export function TodayTourCard() {
  const [isOffered, setIsOffered] = useState(isTourOffered);
  if (!isOffered) return null;
  const hide = () => {
    hideTourCard();
    setIsOffered(false);
  };
  return <TourCard onStart={() => goTo(TOUR_LINK)} onHide={hide} />;
}
