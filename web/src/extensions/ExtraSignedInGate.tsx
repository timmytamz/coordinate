import type { SignedInGateProps } from "./extension.types";
import { useExtensions } from "./extensionsContext";

export function ExtraSignedInGate({ children, ...who }: SignedInGateProps) {
  const Gate = useExtensions().signedInGate;
  return Gate ? <Gate {...who}>{children}</Gate> : <>{children}</>;
}
