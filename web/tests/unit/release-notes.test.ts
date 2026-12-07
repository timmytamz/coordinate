import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

import { IDEAS_RELEASE, TRIPS_RELEASE, VERSION_RELEASE, releasesOnGitHub, type PublishedRelease } from "./support/releases";
import { SCRIPTS } from "./support/your-copy";

const RELEASE_NOTES = path.join(SCRIPTS, "release-notes.sh");
const RELEASE_WORKFLOW = path.resolve(import.meta.dirname, "../../../.github/workflows/release.yml");

function releaseNotesFor(tag: string, releases: PublishedRelease[], product = "Coordinate") {
  const releasesFile = fs.readFileSync(releasesOnGitHub(releases));
  return JSON.parse(execFileSync("sh", [RELEASE_NOTES, tag, product], { input: releasesFile }).toString());
}

describe("writing the release notes a build carries", () => {
  it("names the product and the version this build is", () => {
    const notes = releaseNotesFor("v1.6.0", [TRIPS_RELEASE, IDEAS_RELEASE]);

    expect([notes.product, notes.version]).toEqual(["Coordinate", "v1.6.0"]);
  });

  it("lists this version and the ones before it, newest first, with their notes and dates", () => {
    const notes = releaseNotesFor("v1.6.0", [TRIPS_RELEASE, IDEAS_RELEASE]);

    expect(notes.releases).toEqual([
      { version: "v1.6.0", released_at: TRIPS_RELEASE.published_at, notes: TRIPS_RELEASE.body },
      { version: "v1.5.0", released_at: IDEAS_RELEASE.published_at, notes: IDEAS_RELEASE.body },
    ]);
  });

  it("leaves out versions that came after this build", () => {
    const notes = releaseNotesFor("v1.6.0", [VERSION_RELEASE, TRIPS_RELEASE, IDEAS_RELEASE]);

    expect(notes.releases.map((release: { version: string }) => release.version)).toEqual(["v1.6.0", "v1.5.0"]);
  });

  it("leaves out unpublished drafts", () => {
    const notes = releaseNotesFor("v1.6.0", [{ ...VERSION_RELEASE, tag_name: "v1.6.1", draft: true }, TRIPS_RELEASE]);

    expect(notes.releases).toHaveLength(1);
  });

  it("keeps the 20 newest versions so the app stays small", () => {
    const many = Array.from({ length: 25 }, (_unused, index) => ({ ...IDEAS_RELEASE, tag_name: `v1.${25 - index}.0` }));

    const notes = releaseNotesFor("v1.25.0", many);

    expect(notes.releases).toHaveLength(20);
  });

  it("works for an add-on's own releases too", () => {
    const notes = releaseNotesFor("v1.6.0", [TRIPS_RELEASE], "Plus");

    expect(notes.product).toBe("Plus");
  });

  it("refuses a version that was never released, rather than guess", () => {
    const writing = () => releaseNotesFor("v9.9.9", [TRIPS_RELEASE]);

    expect(writing).toThrow();
  });
});

describe("the release job's downloads", () => {
  it("carry the release notes, so a home copy shows its version and what's new", () => {
    const workflow = fs.readFileSync(RELEASE_WORKFLOW, "utf8");

    expect(workflow).toMatch(/scripts\/release-notes\.sh "\$\{\{ needs\.number\.outputs\.tag \}\}" Coordinate > release-notes\.json/);
  });
});
