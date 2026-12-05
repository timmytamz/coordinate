import { createContext, useContext } from "react";
import { EXTENSIONS } from "coordinate-extensions";
import type { Extensions } from "./extension.types";

export const ExtensionsContext = createContext<Extensions>(EXTENSIONS);

export function useExtensions(): Extensions {
  return useContext(ExtensionsContext);
}
