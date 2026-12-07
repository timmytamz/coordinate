export interface BeginnerTourProps {
  householdName: string;
  canInvite: boolean;
  onDone: () => void;
}

export interface TourWords {
  kicker: string;
  title: string;
  line: string;
}

export interface TourFooterProps {
  isFirst: boolean;
  isLast: boolean;
  householdName: string;
  onNext: () => void;
  onBack: () => void;
  onSkip: () => void;
  onFinish: () => void;
}

export interface TourStepBodyProps {
  householdName: string;
  onNext: () => void;
}

export interface TourProgressProps {
  step: number;
  total: number;
}

export interface TourHeaderProps extends TourProgressProps {
  words: TourWords;
}
