import type { ChangeReceipt } from "../api/clearing.types";

export interface UndoableChange {
  act: () => Promise<ChangeReceipt>;
  doneWords: string;
  failedWords: string;
}
