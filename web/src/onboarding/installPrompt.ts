import type { InstallPromptEvent } from "./installPrompt.types";

let waitingPrompt: InstallPromptEvent | null = null;

export function listenForInstallPrompt(): void {
  window.addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    waitingPrompt = event as InstallPromptEvent;
  });
}

export function canOfferInstall(): boolean {
  return waitingPrompt !== null;
}

export async function offerInstall(): Promise<void> {
  const prompt = waitingPrompt;
  waitingPrompt = null;
  await prompt?.prompt();
}
