import { useExtensions } from "./extensionsContext";

export function BrandBadge() {
  const Badge = useExtensions().brandBadge;
  return Badge ? <Badge /> : null;
}
