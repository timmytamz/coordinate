export interface InstallPromptEvent extends Event {
  prompt: () => Promise<void>;
}
