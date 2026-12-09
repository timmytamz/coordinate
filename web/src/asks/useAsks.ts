import { useCallback, useEffect, useState } from "react";
import { asksApi } from "../api/asks";
import type { Ask, AskAnswer } from "../api/asks.types";
import { useEvery } from "../agenticMessaging/setup/useEvery";
import type { AskAnswering } from "./asks.types";

const CHECK_EVERY_MILLISECONDS = 15_000;

export function useAsks(): AskAnswering {
  const [asks, setAsks] = useState<Ask[]>([]);
  const [hasLoaded, setHasLoaded] = useState(false);
  const reload = useCallback(() => {
    asksApi
      .load()
      .then((loaded) => {
        setAsks(loaded.asks);
        setHasLoaded(true);
      })
      .catch(() => undefined);
  }, []);
  useEffect(() => {
    reload();
    window.addEventListener("focus", reload);
    return () => window.removeEventListener("focus", reload);
  }, [reload]);
  useEvery(CHECK_EVERY_MILLISECONDS, reload);
  const answer = useCallback(
    async (ask: Ask, chosen: AskAnswer) => {
      try {
        await asksApi.answer(ask.id, chosen);
      } finally {
        reload();
      }
    },
    [reload],
  );
  return { asks, hasLoaded, answer };
}
