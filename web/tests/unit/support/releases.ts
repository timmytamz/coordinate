import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import { SCRIPTS } from "./your-copy";

export interface PublishedRelease {
  tag_name: string;
  published_at: string;
  body: string;
  draft?: boolean;
}

export const TRIPS_RELEASE: PublishedRelease = {
  tag_name: "v1.6.0",
  published_at: "2026-12-06T23:32:36Z",
  body: "## What's Changed\n* Plan trips and events together, with guests and their own AIs by @timmytamz in https://github.com/timmytamz/coordinate/pull/13\n",
};

export const IDEAS_RELEASE: PublishedRelease = {
  tag_name: "v1.5.0",
  published_at: "2026-12-06T23:23:22Z",
  body: "## What's Changed\n* Public ideas board with upvotes by @timmytamz in https://github.com/timmytamz/coordinate/pull/12\n",
};

export const VERSION_RELEASE: PublishedRelease = {
  tag_name: "v1.7.0",
  published_at: "2026-12-07T01:00:00Z",
  body: "## What's Changed\n* Show the version, updates and what's new by @timmytamz in https://github.com/timmytamz/coordinate/pull/14\n",
};

export function releasesOnGitHub(releases: PublishedRelease[]): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "releases-"));
  const file = path.join(folder, "releases.json");
  fs.writeFileSync(file, JSON.stringify(releases));
  return file;
}

export function releaseDownloads(tag: string, tarball: string): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "downloads-"));
  fs.copyFileSync(tarball.replace("file://", ""), path.join(folder, tag));
  return `file://${folder}`;
}

export function releaseNotesAfterUpdating(): string {
  const releases = fs.readFileSync(releasesOnGitHub([TRIPS_RELEASE, IDEAS_RELEASE]));
  return execFileSync("sh", [path.join(SCRIPTS, "release-notes.sh"), TRIPS_RELEASE.tag_name, "Coordinate"], { input: releases }).toString();
}
