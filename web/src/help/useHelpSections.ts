import { useExtensions } from "../extensions/extensionsContext";
import { helpSections } from "./helpGuide";
import type { HelpSection } from "./helpGuide.types";

export function useHelpSections(): HelpSection[] {
  const { helpSections: extraSections } = useExtensions();
  return helpSections(extraSections);
}
