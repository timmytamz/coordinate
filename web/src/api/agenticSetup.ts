import { request } from "./client";
import type { SetupProgress, SetupStepName } from "./agenticSetup.types";

export const agenticSetup = {
  progress: () => request<SetupProgress>("GET", "/api/agentic-setup"),
  skip: (step: SetupStepName) => request<SetupProgress>("POST", "/api/agentic-setup/skip", { step }),
  hide: () => request<SetupProgress>("POST", "/api/agentic-setup/hide"),
  show: () => request<SetupProgress>("POST", "/api/agentic-setup/show"),
};
