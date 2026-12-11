import { useState } from "react";
import { teamFeedbackApi } from "../api/teamFeedback";
import { useResource } from "../api/useResource";
import { BackButton } from "../navigation/BackButton";
import { Button } from "../ui/Button";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { ProblemNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { InboxFilters } from "./InboxFilters";
import { InboxList } from "./InboxList";
import { StatusCounts } from "./StatusCounts";
import type { InboxFilter } from "./teamFeedback.types";
import { EMPTY_FILTER, inboxQuery, spreadsheetButtonLabel } from "./teamFeedbackWording";

export function TeamFeedbackPage() {
  const [filter, setFilter] = useState<InboxFilter>(EMPTY_FILTER);
  const inbox = useResource(() => teamFeedbackApi.inbox(filter), inboxQuery(filter));
  return (
    <>
      <BackButton />
      <PageHeader kicker="Admin" title="Feedback from everyone" />
      <p className="muted">Feedback shared from any Coordinate household.</p>
      {inbox.isLoading && !inbox.value && <LoadingPlaceholder label="Loading feedback" rows={3} />}
      {!inbox.isLoading && !inbox.value && (
        <ProblemNote>
          Couldn’t load the feedback. Check your connection, then try again. <Button isPill onClick={inbox.reload}>Try again</Button>
        </ProblemNote>
      )}
      {inbox.value && (
        <div className="team-inbox">
          <StatusCounts counts={inbox.value.counts} />
          <InboxFilters key={inboxQuery(filter)} filter={filter} onChange={setFilter} />
          <InboxList inbox={inbox.value} filter={filter} onClear={() => setFilter(EMPTY_FILTER)} onChanged={inbox.reload} />
          {inbox.value.items.length > 0 && (
            <Button isPill className="self-start" onClick={() => teamFeedbackApi.downloadSpreadsheet(filter).catch(() => undefined)}>{spreadsheetButtonLabel(inbox.value.items.length)}</Button>
          )}
        </div>
      )}
    </>
  );
}
