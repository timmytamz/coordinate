import { useState, type FormEvent } from "react";
import type { FeedbackKind } from "../feedback/feedback.types";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import type { BoardFilter, InboxFiltersProps, StatusFilter } from "./teamFeedback.types";
import { BOARD_FILTER_CHOICES, KIND_FILTER_CHOICES, STATUS_FILTER_CHOICES } from "./teamFeedbackWording";

export function InboxFilters({ filter, onChange }: InboxFiltersProps) {
  const [search, setSearch] = useState(filter.search);
  const searchNow = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    onChange({ ...filter, search });
  };
  return (
    <div className="inbox-filters">
      <form role="search" className="inline-form" onSubmit={searchNow}>
        <label className="field">
          Search
          <input className="input" type="search" value={search} onChange={(event) => setSearch(event.target.value)} />
        </label>
        <Button type="submit" isPill>Search</Button>
      </form>
      <ChoiceGroup label="Kind" choices={KIND_FILTER_CHOICES} chosen={filter.kind ?? ""} onChoose={(kind) => onChange({ ...filter, kind: (kind || null) as FeedbackKind | null })} />
      <ChoiceGroup label="Status" choices={STATUS_FILTER_CHOICES} chosen={filter.status} onChoose={(status) => onChange({ ...filter, status: status as StatusFilter })} />
      <ChoiceGroup label="Ideas board" choices={BOARD_FILTER_CHOICES} chosen={filter.board ?? ""} onChoose={(board) => onChange({ ...filter, board: (board || null) as BoardFilter | null })} />
      {filter.tag && <Button isPill className="self-start" onClick={() => onChange({ ...filter, tag: "" })}>Tag: {filter.tag} ✕</Button>}
    </div>
  );
}
