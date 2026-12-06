import type { ItemView, Member, SavedFor } from "../api/household.types";

export interface SavingSheetProps {
  item: ItemView;
  members: Member[];
  myId: string;
  onClose: () => void;
  onUsed: (item: ItemView, saving: SavedFor) => void;
  onFreed: (item: ItemView, saving: SavedFor) => void;
  onSaved: () => void;
  onAddToShopping: (item: ItemView) => void;
}

export interface SaveSomeFormProps {
  item: ItemView;
  members: Member[];
  myId: string;
  onSaved: (shortBy: string | null) => void;
  onCancel: () => void;
}
