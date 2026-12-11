import type { SearchResult } from "../api/search.types";
import { KIND_LABELS } from "./searchDestinations";

interface SearchResultRowProps {
  result: SearchResult;
  position: number;
  isPicked: boolean;
  onPoint: () => void;
  onOpen: () => void;
}

export function searchResultId(position: number): string {
  return `search-result-${position}`;
}

export function SearchResultRow({ result, position, isPicked, onPoint, onOpen }: SearchResultRowProps) {
  return (
    <li role="option" id={searchResultId(position)} aria-selected={isPicked} className="search-result" onClick={onOpen} onMouseEnter={onPoint}>
      <span className={`search-kind search-kind-${result.kind}`}>{KIND_LABELS[result.kind]}</span>
      <span className="search-result-text">
        <strong>{result.title}</strong>
        <span className="muted">{result.detail}</span>
      </span>
    </li>
  );
}
