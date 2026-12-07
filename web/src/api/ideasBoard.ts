import type { BoardSort, IdeasBoard, VoteCount } from "../ideasBoard/ideasBoard.types";
import { ideasBoardQuery } from "../ideasBoard/ideasBoardWording";
import { request } from "./client";

const IDEAS_BOARD = "/api/ideas-board";
const votePath = (ideaId: string) => `${IDEAS_BOARD}/${encodeURIComponent(ideaId)}/vote`;

export const ideasBoardApi = {
  read: (sort: BoardSort) => request<IdeasBoard>("GET", `${IDEAS_BOARD}${ideasBoardQuery(sort)}`),
  vote: (ideaId: string) => request<VoteCount>("POST", votePath(ideaId)),
  takeBackVote: (ideaId: string) => request<VoteCount>("DELETE", votePath(ideaId)),
};
