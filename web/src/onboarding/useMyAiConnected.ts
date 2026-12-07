import { useCallback, useEffect, useState } from "react";
import { agents } from "../api/agents";
import { useEvery } from "../agenticMessaging/setup/useEvery";

const CHECK_EVERY = 5000;

export function useMyAiConnected(): boolean {
  const [isConnected, setIsConnected] = useState(false);
  const check = useCallback(() => {
    agents.list().then((household) => setIsConnected(household.some((agent) => agent.is_mine)), () => undefined);
  }, []);
  useEffect(check, [check]);
  useEvery(CHECK_EVERY, check, !isConnected);
  return isConnected;
}
