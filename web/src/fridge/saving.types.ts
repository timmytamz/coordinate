import type { ItemChanges } from "../api/clearing.types";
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
  onChange: (item: ItemView, changes: ItemChanges) => Promise<void>;
  onRemove: (item: ItemView) => void;
}

export interface SaveSomeFormProps {
  item: ItemView;
  members: Member[];
  myId: string;
  onSaved: (shortBy: string | null) => void;
  onCancel: () => void;
}
