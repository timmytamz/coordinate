import type { SearchResult } from "../api/search.types";
import { Button } from "../ui/Button";
import type { SearchState } from "./search.types";
import { SearchResultRow } from "./SearchResultRow";
import { nothingFoundText, resultsAnnouncement, SEARCH_FAILED, SEARCH_INTRO } from "./searchWording";

export const RESULTS_LIST_ID = "search-results";
const LOADING_ROWS = 3;

interface SearchFindingsProps {
  state: SearchState;
  query: string;
  picked: number;
  onPoint: (position: number) => void;
  onOpen: (result: SearchResult) => void;
  onRetry: () => void;
  onAddToShopping: () => void;
}

function LoadingRows() {
  return (
    <ul className="search-results" aria-busy="true" aria-label="Searching">
      {Array.from({ length: LOADING_ROWS }, (_, position) => <li key={position} className="search-result search-result-loading" />)}
    </ul>
  );
}

export function SearchFindings({ state, query, picked, onPoint, onOpen, onRetry, onAddToShopping }: SearchFindingsProps) {
  if (state.phase === "waiting") return <p className="muted">{SEARCH_INTRO}</p>;
  if (state.phase === "loading" || (state.phase === "found" && state.forQuery !== query)) return <LoadingRows />;
  if (state.phase === "failed") {
    return (
      <div role="alert" className="search-empty">
        <p>{SEARCH_FAILED}</p>
        <Button onClick={onRetry}>Try again</Button>
      </div>
    );
  }
  if (state.results.length === 0) {
    return (
      <div className="search-empty">
        <p role="status">{nothingFoundText(query)}</p>
        <Button isStrong onClick={onAddToShopping}>Add “{query.trim()}” to shopping</Button>
      </div>
    );
  }
  return (
    <>
      <p role="status" className="search-hint muted">{resultsAnnouncement(state.results)}</p>
      <ul role="listbox" id={RESULTS_LIST_ID} aria-label="Results" className="search-results">
        {state.results.map((result, position) => (
          <SearchResultRow key={`${result.kind}-${result.id}`} result={result} position={position} isPicked={position === picked} onPoint={() => onPoint(position)} onOpen={() => onOpen(result)} />
        ))}
      </ul>
    </>
  );
}
