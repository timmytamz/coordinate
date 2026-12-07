export const hasNewBuild = (startedWith: string | null, latest: string | null): boolean =>
  startedWith !== null && latest !== null && startedWith !== latest;

export const shouldSayUpToDate = (lastSeen: string | null, current: string): boolean => lastSeen !== null && lastSeen !== current;
