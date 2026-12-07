import { useState } from "react";
import type { ChangeLine, ChatLine } from "../api/talk.types";
import { ApiProblem } from "../api/problems";
import { talkApi } from "../api/talk";
import { linesAfterReply } from "./talkLines";
import type { Talking } from "./talkViews.types";

const SOMETHING_WENT_WRONG = new ApiProblem("refused", "That didn't work. Try again.");

function withAnsweredChange(lines: ChatLine[], waitingId: string, done: ChangeLine[]): ChatLine[] {
  return lines.map((line) =>
    line.waiting_change?.id === waitingId ? { ...line, waiting_change: null, changes: [...line.changes, ...done] } : line,
  );
}

export function useTalking(speak: (text: string) => Promise<void>, onHouseholdChanged: () => void): Talking {
  const [lines, setLines] = useState<ChatLine[]>([]);
  const [chatId, setChatId] = useState<string | null>(null);
  const [isWorking, setIsWorking] = useState(false);
  const [problem, setProblem] = useState<ApiProblem | null>(null);
  const [undone, setUndone] = useState<ReadonlySet<string>>(new Set());
  const working = async (work: () => Promise<void>) => {
    setIsWorking(true);
    setProblem(null);
    try {
      await work();
      onHouseholdChanged();
    } catch (failure) {
      setProblem(failure instanceof ApiProblem ? failure : SOMETHING_WENT_WRONG);
    } finally {
      setIsWorking(false);
    }
  };
  const say = (text: string, wasSpoken: boolean) =>
    working(async () => {
      const answer = await talkApi.say(text, chatId);
      setChatId(answer.chat_id);
      setLines((current) => linesAfterReply(current, text, answer.reply, new Date().toISOString()));
      if (wasSpoken) await speak(answer.reply.text);
    });
  const answer = (waitingId: string, isYes: boolean) =>
    working(async () => {
      const done = isYes ? await talkApi.yes(waitingId) : (await talkApi.no(waitingId), []);
      setLines((current) => withAnsweredChange(current, waitingId, done));
    });
  const undo = (change: ChangeLine) =>
    working(async () => {
      await talkApi.undo(change.activity_id);
      setUndone((current) => new Set([...current, change.activity_id]));
    });
  const startNew = () => {
    setLines([]);
    setChatId(null);
    setProblem(null);
  };
  const open = (id: string) =>
    working(async () => {
      const chat = await talkApi.chat(id);
      setChatId(chat.id);
      setLines(chat.lines);
    });
  return { lines, isWorking, problem, undone, say, answer, undo, startNew, open };
}
