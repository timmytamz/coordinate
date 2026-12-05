import { useEffect, useState } from "react";
import { NAVIGATED } from "../navigation/useCurrentPath";
import { placeForPath } from "../navigation/places";
import { FOUND_PARAMETER } from "./searchDestinations";
import { foundAnnouncement } from "./searchWording";

const SHOWN_FOR_MILLISECONDS = 4000;
const GIVE_UP_AFTER_MILLISECONDS = 5000;

function visibleRowFor(foundId: string): HTMLElement | undefined {
  const rows = document.querySelectorAll<HTMLElement>(`[data-found-id="${CSS.escape(foundId)}"]`);
  return Array.from(rows).find((row) => row.getClientRects().length > 0);
}

function showRow(row: HTMLElement): void {
  row.setAttribute("data-found", "");
  row.tabIndex = -1;
  row.scrollIntoView({ block: "center" });
  row.focus({ preventScroll: true });
  window.setTimeout(() => row.removeAttribute("data-found"), SHOWN_FOR_MILLISECONDS);
}

function whenRowAppears(foundId: string, show: (row: HTMLElement) => void): () => void {
  const tryNow = () => {
    const row = visibleRowFor(foundId);
    if (!row) return false;
    stop();
    show(row);
    return true;
  };
  const watcher = new MutationObserver(tryNow);
  const giveUp = window.setTimeout(() => stop(), GIVE_UP_AFTER_MILLISECONDS);
  function stop() {
    watcher.disconnect();
    window.clearTimeout(giveUp);
  }
  if (!tryNow()) watcher.observe(document.body, { childList: true, subtree: true });
  return stop;
}

export function useShowFound(): string {
  const [announcement, setAnnouncement] = useState("");
  useEffect(() => {
    let stopWatching = () => undefined as void;
    const showFoundRow = () => {
      stopWatching();
      const foundId = new URLSearchParams(window.location.search).get(FOUND_PARAMETER);
      if (!foundId) return;
      window.history.replaceState(window.history.state, "", window.location.pathname);
      stopWatching = whenRowAppears(foundId, (row) => {
        showRow(row);
        setAnnouncement(foundAnnouncement(row.dataset.foundName ?? "", placeForPath(window.location.pathname).label));
      });
    };
    showFoundRow();
    window.addEventListener(NAVIGATED, showFoundRow);
    return () => {
      stopWatching();
      window.removeEventListener(NAVIGATED, showFoundRow);
    };
  }, []);
  return announcement;
}
