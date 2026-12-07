import type { UndoReport } from "../api/clearing.types";

export function notAllBackWords(report: UndoReport): string | null {
  const left = report.not_undone.length;
  if (left === 0) return null;
  const putBack = report.undone.length;
  const reason = report.not_undone[0].reason;
  if (putBack === 0) return `Couldn’t put it back: ${reason}.`;
  return `Put ${putBack} back. ${left} couldn’t go back: ${reason}.`;
}
