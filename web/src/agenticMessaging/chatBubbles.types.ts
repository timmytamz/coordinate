import type { MessageReply } from "../api/agenticMessaging.types";

export type BubbleSide = "mine" | "theirs";

export type ChatMessage = Pick<MessageReply, "from" | "member_id" | "agent" | "text" | "posted_at">;
