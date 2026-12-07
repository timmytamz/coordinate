import type { ShoppingSection } from "../api/household.types";
import { SECTION_NAMES } from "../shopping/sections";
import type { ClearingQuestion, ShoppingCounts } from "./clearingWords.types";

const UNDO_LATER = "You can undo it straight after, or later from What changed on Today.";
const UNDO_NOW = "You can undo it straight after.";
const OTHER_SECTION: Record<ShoppingSection, ShoppingSection> = { everyday: "meal_prep", meal_prep: "everyday" };

export function things(count: number): string {
  return `${count} ${count === 1 ? "thing" : "things"}`;
}

export function clearPlaceQuestion(placeName: string, count: number, keptCount: number): ClearingQuestion {
  const place = placeName.toLowerCase();
  const howMany = count === 1 ? "the 1 thing" : `all ${things(count)}`;
  const kept = keptCount > 0 ? `, including ${keptCount} being kept for a meal or a person` : "";
  return {
    title: `Clear the ${place}?`,
    words: `This takes ${howMany} out of the ${place}${kept}. ${UNDO_LATER}`,
    confirmLabel: `Clear ${things(count)}`,
  };
}

export function clearShoppingQuestion(section: ShoppingSection | null, counts: ShoppingCounts): ClearingQuestion {
  const title = "Clear the shopping list?";
  if (section === null) {
    const total = counts.everyday + counts.meal_prep;
    return { title, words: `This takes all ${things(total)} off both lists. Nothing is counted as bought, and ${UNDO_NOW.toLowerCase()}`, confirmLabel: `Clear all ${things(total)}` };
  }
  const name = SECTION_NAMES[section];
  const stays = SECTION_NAMES[OTHER_SECTION[section]];
  return {
    title,
    words: `This takes ${things(counts[section])} off ${name}. ${stays} stays. Nothing is counted as bought, and ${UNDO_NOW.toLowerCase()}`,
    confirmLabel: `Clear ${counts[section]} ${name} ${counts[section] === 1 ? "thing" : "things"}`,
  };
}

export function deleteTripQuestion(tripName: string, guestCount: number): ClearingQuestion {
  const lists = "Its plans, costs, packing list and ideas are deleted for everyone.";
  const words = guestCount === 0
    ? `${lists} Undo brings the trip back with everything in it.`
    : `${lists} Your ${guestCount === 1 ? "guest loses" : `${guestCount} guests lose`} access now. Undo brings the trip back with everything in it, but guests stay out until you send a new invite link.`;
  return { title: `Delete ${tripName}?`, words, confirmLabel: "Delete trip" };
}

export function cancelPlanQuestion(mealCount: number): ClearingQuestion {
  return {
    title: "Cancel this plan?",
    words: `Its ${mealCount} ${mealCount === 1 ? "meal goes" : "meals go"}, including any already cooked. Food kept for these meals can be used for anything again. Things it added to shopping that are still to buy come off the list. ${UNDO_NOW}`,
    confirmLabel: "Cancel the plan",
  };
}

export function clearNotesQuestion(count: number): ClearingQuestion {
  const notes = `${count} ${count === 1 ? "note" : "notes"}`;
  return {
    title: `Clear ${notes} from your agents?`,
    words: `They go for everyone in the household. The chores and food your agents added stay. ${UNDO_NOW}`,
    confirmLabel: `Clear ${notes}`,
  };
}
