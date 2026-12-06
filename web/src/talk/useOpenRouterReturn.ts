import { useEffect, useRef, useState } from "react";
import type { AiLinkStatus } from "../api/talk.types";
import { talkApi } from "../api/talk";
import { problemText } from "../ui/problemText";
import { openRouterCodeIn, withoutOpenRouterCode } from "./openRouterReturn";

export function useOpenRouterReturn(onLinked: (status: AiLinkStatus) => void) {
  const [problem, setProblem] = useState<string | null>(null);
  const hasFinished = useRef(false);
  useEffect(() => {
    const code = openRouterCodeIn(window.location.search);
    if (!code || hasFinished.current) return;
    hasFinished.current = true;
    window.history.replaceState(window.history.state, "", withoutOpenRouterCode(`${window.location.pathname}${window.location.search}`));
    talkApi.finishOpenRouter(code).then(onLinked, (failure) => setProblem(problemText(failure)));
  }, [onLinked]);
  return problem;
}
