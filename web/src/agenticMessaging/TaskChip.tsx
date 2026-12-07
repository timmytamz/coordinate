import type { TaskView } from "../api/agenticMessaging.types";
import { Chip } from "../ui/Chip";
import { taskStateLabel } from "./messageWording";

const TONE_FOR_STATE = { waiting_for_ok: "salmon", open: "butter", picked_up: "sky", done: "mint" } as const;

export function TaskChip({ task }: { task: TaskView | null }) {
  if (!task) return null;
  return <Chip text={taskStateLabel(task)} tone={TONE_FOR_STATE[task.state]} />;
}
