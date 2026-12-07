import { useCallback, useState } from "react";
import { agenticMessaging } from "../../api/agenticMessaging";
import type { MessageReply } from "../../api/agenticMessaging.types";

export function useTestReply(postId: string | null) {
  const [reply, setReply] = useState<MessageReply | null>(null);
  const check = useCallback(async () => {
    if (!postId) return;
    const thread = await agenticMessaging.thread(postId).catch(() => null);
    const agentReply = thread?.post.replies.find((each) => each.agent !== null);
    if (agentReply) setReply(agentReply);
  }, [postId]);
  return { reply, check };
}
