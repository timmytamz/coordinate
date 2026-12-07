import { createContext, useContext } from "react";
import type { Chore } from "../api/household.types";

export const ChoreOpening = createContext<(chore: Chore) => void>(() => undefined);

export function useChoreOpening(): (chore: Chore) => void {
  return useContext(ChoreOpening);
}
