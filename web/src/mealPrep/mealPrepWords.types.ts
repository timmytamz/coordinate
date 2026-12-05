export interface BudgetWords {
  spend: string;
  budget: string | null;
  standing: string | null;
  isOver: boolean;
}

export interface Folded<Thing> {
  shown: Thing[];
  hiddenCount: number;
}
