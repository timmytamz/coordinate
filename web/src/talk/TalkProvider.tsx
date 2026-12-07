import { createContext, useCallback, useContext, useMemo, useState } from "react";
import type { AiLinkStatus } from "../api/talk.types";
import { talkApi } from "../api/talk";
import { useResource } from "../api/useResource";
import { useQuickAdd } from "../quickAdd/QuickAddProvider";
import type { ChildrenProps } from "../ui/ui.types";
import type { DockState, TalkControls } from "./talkViews.types";
import { useListening } from "./useListening";
import { useSpeaking } from "./useSpeaking";
import { useTalking } from "./useTalking";

const TalkContext = createContext<TalkControls | null>(null);

export function useTalk(): TalkControls {
  const controls = useContext(TalkContext);
  if (!controls) throw new Error("useTalk needs the TalkProvider around it");
  return controls;
}

export function TalkProvider({ children }: ChildrenProps) {
  const loaded = useResource(talkApi.status);
  const [justLinked, setJustLinked] = useState<AiLinkStatus | null>(null);
  const [dock, setDock] = useState<DockState>("closed");
  const status = justLinked ?? loaded.value;
  const quickAdd = useQuickAdd();
  const talking = useTalking(useSpeaking(status?.linked?.can_speak ?? false), quickAdd.noteChange);
  const listening = useListening((heard) => heard && talking.say(heard, true));
  const { reload } = loaded;
  const isLinked = Boolean(status?.linked);
  const showDock = useCallback((next: DockState) => {
    if (next === "open" && !isLinked) reload();
    setDock(next);
  }, [isLinked, reload]);
  const onLinked = useCallback((linkedStatus: AiLinkStatus) => {
    setJustLinked(linkedStatus);
    setDock("open");
  }, []);
  const onUnlinked = useCallback(() => {
    setJustLinked(null);
    setDock("closed");
    reload();
  }, [reload]);
  const controls = useMemo(
    () => ({ status, talking, listening, dock, showDock, onLinked, onUnlinked }),
    [status, talking, listening, dock, showDock, onLinked, onUnlinked],
  );
  return <TalkContext.Provider value={controls}>{children}</TalkContext.Provider>;
}
