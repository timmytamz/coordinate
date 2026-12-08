import type { TourWords } from "./beginnerTour.types";
import type { TourStepName } from "./tourSteps.types";

export const TOUR_WORDS: Record<TourStepName, TourWords> = {
  welcome: { kicker: "Welcome", title: "Your home, all in one place", line: "Chores, food in the house, shopping and trips, shared with everyone you live with." },
  phone: { kicker: "Your phone", title: "Put Coordinate on your phone", line: "No app store needed. It opens from your home screen like any other app." },
  invite: { kicker: "Your people", title: "Invite the people you live with", line: "Send them a link. They make an account and land in your home." },
  "your-ai": { kicker: "Optional", title: "Let your AI do the typing", line: "Connect the AI app you already use, once. It lets your AI see and change your home’s lists." },
  photos: { kicker: "Try it now", title: "Snap your fridge", line: "The fastest way to fill Coordinate: send your AI a photo and it adds everything." },
};
