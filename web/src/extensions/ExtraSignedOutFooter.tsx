import { useExtensions } from "./extensionsContext";

export function ExtraSignedOutFooter() {
  const Footer = useExtensions().signedOutFooter;
  return Footer ? <footer className="signed-out-footer muted"><Footer /></footer> : null;
}
