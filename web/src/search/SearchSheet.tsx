import { useEffect, useState, type KeyboardEvent } from "react";
import type { SearchResult } from "../api/search.types";
import { goTo } from "../navigation/useCurrentPath";
import { useQuickAdd } from "../quickAdd/QuickAddProvider";
import { CloseIcon } from "../ui/Icons";
import { RESULTS_LIST_ID, SearchFindings } from "./SearchFindings";
import { useSearch } from "./SearchProvider";
import { searchResultId } from "./SearchResultRow";
import { destinationFor } from "./searchDestinations";
import { keepFocusInside } from "./keepFocusInside";
import { KEYBOARD_HELP, SEARCH_PLACEHOLDER } from "./searchWording";
import { usePickedResult } from "./usePickedResult";
import { useSearchResults } from "./useSearchResults";

const SEARCH_BOX_ID = "search-box";
const NO_RESULTS: SearchResult[] = [];

export function SearchSheet() {
  const search = useSearch();
  const quickAdd = useQuickAdd();
  const [query, setQuery] = useState("");
  const { state, retry } = useSearchResults(query);
  const results = state.phase === "found" && state.forQuery === query ? state.results : NO_RESULTS;
  const open = (result: SearchResult) => {
    search.close();
    goTo(destinationFor(result));
  };
  const addToShopping = () => {
    search.close();
    quickAdd.chooseKind("shopping");
    quickAdd.setTyped(query.trim());
    quickAdd.open();
  };
  const { picked, setPicked, moveOrOpen } = usePickedResult(results, open);
  useEffect(() => {
    if (results.length === 0) return;
    document.getElementById(searchResultId(picked))?.scrollIntoView?.({ block: "nearest" });
  }, [picked, results.length]);
  const closeOnEscape = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") search.close();
    keepFocusInside(event);
  };
  return (
    <>
      <button type="button" className="sheet-backdrop sheet-dim" aria-hidden="true" tabIndex={-1} onClick={search.close} />
      <section role="dialog" aria-modal="true" aria-label="Search" className="search-sheet" onKeyDown={closeOnEscape}>
        <div className="search-head">
          <label htmlFor={SEARCH_BOX_ID} className="field-strong">Search everything</label>
          <button type="button" className="search-close" aria-label="Close search" onClick={search.close}><CloseIcon /></button>
        </div>
        <input
          id={SEARCH_BOX_ID} className="input search-input" role="combobox" type="search" autoFocus autoComplete="off" autoCapitalize="off" spellCheck={false} enterKeyHint="search"
          aria-expanded={results.length > 0} aria-controls={results.length > 0 ? RESULTS_LIST_ID : undefined} aria-autocomplete="list" aria-activedescendant={results.length > 0 ? searchResultId(picked) : undefined}
          placeholder={SEARCH_PLACEHOLDER} value={query} onChange={(event) => setQuery(event.target.value)} onKeyDown={moveOrOpen}
        />
        <SearchFindings state={state} query={query} picked={picked} onPoint={setPicked} onOpen={open} onRetry={retry} onAddToShopping={addToShopping} />
        <p className="search-keys muted only-wide">{KEYBOARD_HELP}</p>
      </section>
    </>
  );
}
