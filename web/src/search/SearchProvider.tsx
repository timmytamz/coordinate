import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import type { ChildrenProps } from "../ui/ui.types";
import type { SearchControls } from "./search.types";
import { isSearchShortcut } from "./searchShortcut";

const SearchContext = createContext<SearchControls | null>(null);

export function useSearch(): SearchControls {
  const controls = useContext(SearchContext);
  if (!controls) throw new Error("useSearch needs the SearchProvider around it");
  return controls;
}

function isTypingIn(target: EventTarget | null): boolean {
  return target instanceof HTMLElement && (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName));
}

export function SearchProvider({ children }: ChildrenProps) {
  const [isOpen, setIsOpen] = useState(false);
  const opener = useRef<HTMLElement | null>(null);
  const open = useCallback(() => {
    opener.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    setIsOpen(true);
  }, []);
  const close = useCallback(() => {
    setIsOpen(false);
    opener.current?.focus();
  }, []);
  useEffect(() => {
    const openOnShortcut = (event: KeyboardEvent) => {
      const press = { key: event.key, metaKey: event.metaKey, ctrlKey: event.ctrlKey, isTyping: isTypingIn(event.target) };
      if (!isSearchShortcut(press)) return;
      event.preventDefault();
      open();
    };
    window.addEventListener("keydown", openOnShortcut);
    return () => window.removeEventListener("keydown", openOnShortcut);
  }, [open]);
  const controls = useMemo(() => ({ isOpen, open, close }), [isOpen, open, close]);
  return <SearchContext.Provider value={controls}>{children}</SearchContext.Provider>;
}
