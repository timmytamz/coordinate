import { privacy } from "../api/privacy";
import { useResource } from "../api/useResource";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";
import { eventWords, isWorthALook, whenText } from "./privacyWording";

export function SecurityActivityPanel() {
  const activity = useResource(privacy.securityActivity);
  const entries = activity.value ?? [];
  return (
    <Panel title="Recent security activity" tone="plain">
      <p className="muted">The last 30 days. Only you see this list. It shows what changed, never passwords or codes.</p>
      {activity.isLoading && <LoadingPlaceholder label="Reading your security activity" rows={3} />}
      {activity.value && entries.length === 0 && <EmptyNote>Nothing in the last 30 days.</EmptyNote>}
      <ul className="rows" aria-label="Security activity">
        {entries.map((entry, index) => (
          <li className="row" key={`${entry.at}-${index}`}>
            <span><strong>{eventWords(entry.what)}</strong> <span className="muted">{entry.device} · {whenText(entry.at)}</span></span>
            {isWorthALook(entry.what) && <span className="row-end"><span className="chip tone-salmon">Check this</span></span>}
          </li>
        ))}
      </ul>
    </Panel>
  );
}
