import type { Page, Route } from "@playwright/test";
import type { AiLinkDraft, ChatLine, ChatSummary, LinkedAi, TalkReply } from "../../src/api/talk.types";

const SAID_AT = "2026-12-06T09:41:00";
const WRONG_KEY = "sk-ant-wrong";

export function aiSays(text: string, extras: Partial<ChatLine> = {}): ChatLine {
  return { speaker: "ai", text, said_at: SAID_AT, changes: [], waiting_change: null, ...extras };
}

export class TalkFake {
  linked: LinkedAi | null = null;
  readonly replies: { line: ChatLine; alsoDo?: () => Promise<unknown> }[] = [];
  readonly chats: ChatSummary[] = [];
  readonly answeredYes: string[] = [];
  readonly undone: string[] = [];

  private constructor() {}

  static async on(page: Page): Promise<TalkFake> {
    const fake = new TalkFake();
    await page.route("**/api/talk/**", (route) => fake.answer(route));
    await page.route("**/api/activity/*/undo", (route) => fake.undo(route));
    return fake;
  }

  willReply(line: ChatLine, alsoDo?: () => Promise<unknown>): void {
    this.replies.push({ line, alsoDo });
  }

  private status() {
    return { linked: this.linked, home_ai_allowed: true };
  }

  private async answer(route: Route): Promise<void> {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    if (path === "/api/talk/ai" && request.method() === "PUT") return this.link(route, request.postDataJSON() as AiLinkDraft);
    if (path === "/api/talk/ai") return route.fulfill({ json: this.status() });
    if (path === "/api/talk/said") return this.say(route, (request.postDataJSON() as { text: string }).text);
    if (path === "/api/talk/chats") return route.fulfill({ json: this.chats });
    if (path.endsWith("/yes")) {
      this.answeredYes.push(path);
      return route.fulfill({ json: [{ activity_id: "activity-remove", summary: "Removed 14 things" }] });
    }
    if (path === "/api/talk/speech") return route.fulfill({ status: 409, json: { error: "Your AI can't read aloud.", code: "ai_has_no_voice" } });
    return route.fulfill({ status: 204 });
  }

  private async link(route: Route, draft: AiLinkDraft): Promise<void> {
    if (draft.key === WRONG_KEY) {
      return route.fulfill({ status: 422, json: { error: "Claude said this key isn't valid. Check you copied all of it." } });
    }
    this.linked = { provider: draft.provider, name: "Claude", model: "claude-opus-5-5", can_speak: false, linked_at: SAID_AT };
    return route.fulfill({ json: this.status() });
  }

  private async say(route: Route, text: string): Promise<void> {
    const next = this.replies.shift();
    await next?.alsoDo?.();
    const reply = next?.line ?? aiSays("Done.");
    if (this.chats.length === 0) this.chats.push({ id: "chat-1", title: text, last_said_at: SAID_AT });
    const answer: TalkReply = { chat_id: "chat-1", reply };
    return route.fulfill({ json: answer });
  }

  private async undo(route: Route): Promise<void> {
    this.undone.push(new URL(route.request().url()).pathname);
    return route.fulfill({ json: {} });
  }
}
