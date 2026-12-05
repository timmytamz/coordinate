import { useShowFound } from "./useShowFound";

export function FoundAnnouncer() {
  return <p role="status" className="visually-hidden">{useShowFound()}</p>;
}
