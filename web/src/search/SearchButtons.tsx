import { SearchIcon } from "../ui/Icons";
import { useSearch } from "./SearchProvider";
import { shortcutLabel } from "./searchShortcut";

const SHORTCUT_KEYS = "Control+K Meta+K /";

export function SearchButton() {
  const search = useSearch();
  return (
    <button type="button" className="search-button only-phone" aria-label="Search" aria-haspopup="dialog" onClick={search.open}>
      <SearchIcon />
    </button>
  );
}

export function SearchPill() {
  const search = useSearch();
  return (
    <button type="button" className="search-pill" aria-haspopup="dialog" aria-keyshortcuts={SHORTCUT_KEYS} onClick={search.open}>
      <SearchIcon />
      Search
      <kbd className="mono search-shortcut">{shortcutLabel(navigator.platform)}</kbd>
    </button>
  );
}

export function SearchSheetWhenOpen({ children }: { children: React.ReactNode }) {
  return useSearch().isOpen ? <>{children}</> : null;
}
