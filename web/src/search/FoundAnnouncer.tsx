import { useShowFound } from "./useShowFound";

export function FoundAnnouncer() {
  return <p aria-live="polite" className="visually-hidden">{useShowFound()}</p>;
}
