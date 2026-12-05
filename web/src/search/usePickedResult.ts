import { useState, type KeyboardEvent } from "react";
import type { SearchResult } from "../api/search.types";

const STEPS: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };

export function usePickedResult(results: SearchResult[], open: (result: SearchResult) => void) {
  const [pick, setPick] = useState({ among: results, at: 0 });
  const picked = pick.among === results ? pick.at : 0;
  const setPicked = (at: number) => setPick({ among: results, at });
  const moveOrOpen = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key in STEPS && results.length > 0) {
      event.preventDefault();
      setPicked(Math.min(results.length - 1, Math.max(0, picked + STEPS[event.key])));
    }
    if (event.key === "Enter" && results[picked]) open(results[picked]);
  };
  return { picked, setPicked, moveOrOpen };
}
