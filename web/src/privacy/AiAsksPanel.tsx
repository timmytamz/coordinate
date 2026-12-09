import { asksApi } from "../api/asks";
import { useResource } from "../api/useResource";
import { HISTORY_WORDS, NO_ASKS_WORDS, askedLine, stateLabel, stateTone } from "../asks/asksWording";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote } from "../ui/Note";
import { Panel } from "../ui/Panel";

export function AiAsksPanel() {
  const history = useResource(asksApi.load);
  const asks = history.value?.asks ?? [];
  return (
    <Panel title="What your AIs asked to do" tone="plain">
      <p className="muted">{HISTORY_WORDS}</p>
      {history.isLoading && <LoadingPlaceholder label="Reading what your AIs asked" rows={2} />}
      {history.value && asks.length === 0 && <EmptyNote>{NO_ASKS_WORDS}</EmptyNote>}
      <ul className="rows" aria-label="Asks from your AIs">
        {asks.map((ask) => (
          <li className="row" key={ask.id}>
            <span><strong>{ask.wants}</strong> <span className="muted">{askedLine(ask)}</span></span>
            <span className="row-end"><span className={`chip tone-${stateTone(ask.state)}`}>{stateLabel(ask.state)}</span></span>
          </li>
        ))}
      </ul>
    </Panel>
  );
}
