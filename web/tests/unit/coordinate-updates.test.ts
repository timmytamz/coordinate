import { execFileSync } from "node:child_process";
import path from "node:path";

import { IDEAS_RELEASE, TRIPS_RELEASE, VERSION_RELEASE, releaseDownloads, releaseNotesAfterUpdating, releasesOnGitHub } from "./support/releases";
import { SCRIPTS, exists, latestCoordinate, read, yourCopy } from "./support/your-copy";

const UPDATE_SCRIPT = path.join(SCRIPTS, "get-coordinate-updates.sh");

interface Releases {
  releases?: string;
  downloads?: string;
}

function getUpdates(copy: string, source: string | null, authorEmail = "updates@example.com", releases: Releases = {}): string {
  const env = {
    ...process.env,
    GIT_AUTHOR_NAME: "Coordinate updates",
    GIT_AUTHOR_EMAIL: authorEmail,
    GIT_COMMITTER_NAME: "Coordinate updates",
    GIT_COMMITTER_EMAIL: authorEmail,
    COORDINATE_RELEASES: `file://${releases.releases ?? releasesOnGitHub([TRIPS_RELEASE, IDEAS_RELEASE])}`,
    COORDINATE_RELEASE_DOWNLOADS: releases.downloads ?? "",
  };
  return execFileSync("sh", [UPDATE_SCRIPT, ...(source ? [source] : [])], { cwd: copy, env }).toString();
}

const releaseNotesIn = (copy: string) => JSON.parse(read(copy, "release-notes.json"));

describe("getting the latest Coordinate into your own deployed copy", () => {
  it("brings in changed and new files and drops ones Coordinate no longer has", () => {
    const copy = yourCopy({ "README.md": "old", "old-file.txt": "gone soon" });

    getUpdates(copy, latestCoordinate({ "README.md": "new", "new-file.txt": "hello" }));

    expect([read(copy, "README.md"), exists(copy, "old-file.txt"), read(copy, "new-file.txt")]).toEqual(["new", false, "hello"]);
  });

  it("saves the update as one change, so Vercel deploys it", () => {
    const copy = yourCopy({ "README.md": "old" });

    getUpdates(copy, latestCoordinate({ "README.md": "new" }));

    expect(execFileSync("git", ["log", "-1", "--format=%s"], { cwd: copy }).toString().trim()).toBe("Get the latest Coordinate");
  });

  it("leaves your copy's own automatic jobs alone, because GitHub won't let them change themselves", () => {
    const copy = yourCopy({ ".github/workflows/get-coordinate-updates.yml": "yours" });

    getUpdates(copy, latestCoordinate({ ".github/workflows/get-coordinate-updates.yml": "newer", ".github/workflows/other.yml": "other" }));

    expect([read(copy, ".github/workflows/get-coordinate-updates.yml"), exists(copy, ".github/workflows/other.yml")]).toEqual(["yours", false]);
  });

  it("does nothing when your copy is already up to date", () => {
    const copy = yourCopy({ "README.md": "same", "release-notes.json": releaseNotesAfterUpdating() });

    const said = getUpdates(copy, latestCoordinate({ "README.md": "same" }));

    expect(said).toContain("Already up to date");
  });

  it.each([
    ["an error message instead of an address", '{"message":"This GitHub API path is not available"}+tim@users.noreply.github.com'],
    ["a blank address", "+tim@users.noreply.github.com"],
    ["no @ at all", "tim.example.com"],
  ])("refuses to sign an update with %s, because Vercel blocks deploys it can't match to a person", (_case, badEmail) => {
    const copy = yourCopy({ "README.md": "old" });

    const update = () => getUpdates(copy, latestCoordinate({ "README.md": "new" }), badEmail);

    expect(update).toThrow();
    expect(read(copy, "README.md")).toBe("old");
  });

  it("brings in the release notes, so the app can show its version and what's new", () => {
    const copy = yourCopy({ "README.md": "old" });

    getUpdates(copy, latestCoordinate({ "README.md": "new" }));

    expect([releaseNotesIn(copy).version, releaseNotesIn(copy).releases.length]).toEqual(["v1.6.0", 2]);
  });

  it("saves the release notes even though Coordinate's own folder ignores them", () => {
    const copy = yourCopy({ "README.md": "old" });

    getUpdates(copy, latestCoordinate({ "README.md": "new", ".gitignore": "release-notes.json\n" }));

    expect(execFileSync("git", ["ls-files", "release-notes.json"], { cwd: copy }).toString().trim()).toBe("release-notes.json");
  });

  it("downloads the latest released version, not unreleased work", () => {
    const copy = yourCopy({ "README.md": "old" });
    const downloads = releaseDownloads("v1.7.0", latestCoordinate({ "README.md": "released" }));

    getUpdates(copy, null, "updates@example.com", { releases: releasesOnGitHub([VERSION_RELEASE, TRIPS_RELEASE]), downloads });

    expect([read(copy, "README.md"), releaseNotesIn(copy).version]).toEqual(["released", "v1.7.0"]);
  });

  it("leaves your copy as it is when GitHub can't say which version is latest", () => {
    const copy = yourCopy({ "README.md": "old" });

    const update = () => getUpdates(copy, null, "updates@example.com", { releases: "/no/such/releases.json" });

    expect(update).toThrow();
    expect(read(copy, "README.md")).toBe("old");
  });
});
