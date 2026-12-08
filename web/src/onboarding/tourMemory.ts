const TOUR_FINISHED = "coordinate.tour.finished";
const TOUR_CARD_HIDDEN = "coordinate.tour.card-hidden";

export function finishTour(): void {
  localStorage.setItem(TOUR_FINISHED, "yes");
}

export function hideTourCard(): void {
  localStorage.setItem(TOUR_CARD_HIDDEN, "yes");
}

export function isTourOffered(): boolean {
  return localStorage.getItem(TOUR_FINISHED) === null && localStorage.getItem(TOUR_CARD_HIDDEN) === null;
}
