import type { ShortcutPress } from "./search.types";

const APPLE_PLATFORM = /mac|iphone|ipad/i;

export function shortcutLabel(platform: string): string {
  return APPLE_PLATFORM.test(platform) ? "⌘K" : "Ctrl K";
}

export function isSearchShortcut(press: ShortcutPress): boolean {
  const isK = press.key.toLowerCase() === "k";
  if (isK && (press.metaKey || press.ctrlKey)) return true;
  return press.key === "/" && !press.isTyping && !press.metaKey && !press.ctrlKey;
}
