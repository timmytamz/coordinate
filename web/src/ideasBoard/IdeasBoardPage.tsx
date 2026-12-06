import { useState } from "react";
import { ideasBoardApi } from "../api/ideasBoard";
import { useResource } from "../api/useResource";
import type { FeedbackKind } from "../feedback/feedback.types";
import { BackButton } from "../navigation/BackButton";
import { Button } from "../ui/Button";
import { ChoiceGroup } from "../ui/ChoiceGroup";
import { LoadingPlaceholder } from "../ui/LoadingPlaceholder";
import { EmptyNote, ProblemNote } from "../ui/Note";
import { PageHeader } from "../ui/PageHeader";
import { IdeaCard } from "./IdeaCard";
import type { BoardSort } from "./ideasBoard.types";
import { BOARD_EXPLAINER, BOARD_KIND_CHOICES, BOARD_SORT_CHOICES, ideasOfKind } from "./ideasBoardWording";

const NOTHING_YET = "Nothing on the board yet. Send an idea and tick “Also show it on the public ideas board”.";
const UNREACHABLE = "Couldn’t reach the ideas board. Check your connection, then try again.";

export function IdeasBoardPage() {
  const [sort, setSort] = useState<BoardSort>("votes");
  const [kind, setKind] = useState<FeedbackKind | null>(null);
  const board = useResource(() => ideasBoardApi.read(sort), sort);
  const ideas = ideasOfKind(board.value?.ideas ?? [], kind);
  return (
    <>
      <BackButton />
      <PageHeader kicker="Feedback" title="Ideas board" />
      <p className="muted">{BOARD_EXPLAINER}</p>
      <div className="ideas-board">
        <div className="ideas-filters">
          <ChoiceGroup label="Sort" choices={BOARD_SORT_CHOICES} chosen={sort} onChoose={(chosen) => setSort(chosen as BoardSort)} />
          <ChoiceGroup label="Kind" choices={BOARD_KIND_CHOICES} chosen={kind ?? ""} onChoose={(chosen) => setKind((chosen || null) as FeedbackKind | null)} />
        </div>
        <div className="ideas-list">
          {board.isLoading && !board.value && <LoadingPlaceholder label="Loading the ideas board…" rows={3} />}
          {!board.isLoading && !board.value && (
            <ProblemNote>{UNREACHABLE} <Button isPill onClick={board.reload}>Try again</Button></ProblemNote>
          )}
          {board.value && ideas.length === 0 && <EmptyNote>{NOTHING_YET}</EmptyNote>}
          {ideas.map((idea) => <IdeaCard key={`${sort}-${idea.id}`} idea={idea} />)}
        </div>
      </div>
    </>
  );
}
