export interface ShortcutPress {
  key: string;
  metaKey: boolean;
  ctrlKey: boolean;
  isTyping: boolean;
}

export interface SearchControls {
  isOpen: boolean;
  open: () => void;
  close: () => void;
}

export type SearchState =
  | { phase: "waiting" }
  | { phase: "loading" }
  | { phase: "found"; forQuery: string; results: import("../api/search.types").SearchResult[] }
  | { phase: "failed" };
