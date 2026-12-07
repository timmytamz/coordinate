const SEEN_BUILD_KEY = "coordinate.seen-build";

export const lastSeenBuild = (): string | null => window.localStorage.getItem(SEEN_BUILD_KEY);

export const rememberSeenBuild = (build: string): void => window.localStorage.setItem(SEEN_BUILD_KEY, build);

export function rememberFirstBuild(build: string): void {
  if (lastSeenBuild() === null) rememberSeenBuild(build);
}
