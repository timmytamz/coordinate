import { clearing } from "../api/clearing";
import type { ChangeReceipt } from "../api/clearing.types";
import { useToast } from "../ui/Toast";
import { notAllBackWords } from "./undoWords";
import type { UndoableChange } from "./useUndoableChange.types";

export function useUndoableChange(reload: () => void) {
  const toast = useToast();
  const undo = async (receipt: ChangeReceipt) => {
    const report = await clearing.undoAll(receipt);
    reload();
    const problem = notAllBackWords(report);
    if (problem) toast.show({ text: problem });
  };
  const run = async (change: UndoableChange): Promise<void> => {
    try {
      const receipt = await change.act();
      reload();
      toast.show({ text: change.doneWords, undo: () => undo(receipt) });
    } catch {
      toast.show({ text: change.failedWords, tryAgain: () => run(change) });
    }
  };
  return run;
}
