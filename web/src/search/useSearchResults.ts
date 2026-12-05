import { useCallback, useEffect, useState } from "react";
import { searchApi } from "../api/search";
import type { SearchState } from "./search.types";

const PAUSE_AFTER_TYPING_MILLISECONDS = 150;

export function useSearchResults(query: string): { state: SearchState; retry: () => void } {
  const [state, setState] = useState<SearchState>({ phase: "waiting" });
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (query.trim() === "") return;
    let isCurrent = true;
    const timer = window.setTimeout(() => {
      setState((current) => (current.phase === "found" ? current : { phase: "loading" }));
      searchApi
        .find(query)
        .then((results) => isCurrent && setState({ phase: "found", forQuery: query, results }))
        .catch(() => isCurrent && setState({ phase: "failed" }));
    }, PAUSE_AFTER_TYPING_MILLISECONDS);
    return () => {
      isCurrent = false;
      window.clearTimeout(timer);
    };
  }, [query, attempt]);
  const retry = useCallback(() => setAttempt((current) => current + 1), []);
  return { state: query.trim() === "" ? { phase: "waiting" } : state, retry };
}
