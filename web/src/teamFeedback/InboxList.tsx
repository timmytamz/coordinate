import { Button } from "../ui/Button";
import { EmptyNote } from "../ui/Note";
import { SharedFeedbackCard } from "./SharedFeedbackCard";
import type { InboxListProps, StatusCounts } from "./teamFeedback.types";

function total(counts: StatusCounts): number {
  return Object.values(counts).reduce((sum, count) => sum + count, 0);
}

export function InboxList({ inbox, filter, onClear, onChanged }: InboxListProps) {
  if (total(inbox.counts) === 0) {
    return <EmptyNote>No shared feedback yet. When someone ticks “Also send to the Coordinate team”, it shows up here.</EmptyNote>;
  }
  if (inbox.items.length === 0) {
    return (
      <EmptyNote>
        Nothing matches{filter.search ? ` “${filter.search}”` : " these filters"}. <Button isPill onClick={onClear}>Clear search and filters</Button>
      </EmptyNote>
    );
  }
  return (
    <div className="shared-feedback-list">
      {inbox.items.map((feedback) => <SharedFeedbackCard key={`${feedback.id}-${feedback.tags.join()}`} feedback={feedback} onChanged={onChanged} />)}
    </div>
  );
}
