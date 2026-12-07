# Versions and releases

Every merge to `main` becomes a release on its own. `.github/workflows/release.yml` picks the next number, tags the merge commit, publishes a GitHub Release with notes written from the merged pull requests, and attaches the home app for Linux, macOS and Windows.

## How the number goes up

Versions look like `vMAJOR.MINOR.BUG` ([semver](https://semver.org)).

| The merged pull request | Number |
| --- | --- |
| has the `major` label (something people or agents rely on stops working) | `v1.4.2` → `v2.0.0` |
| has the `bug` label, or its title starts with "Fix" | `v1.4.2` → `v1.4.3` |
| anything else (a new feature or change) | `v1.4.2` → `v1.5.0` |

`scripts/next-version.sh` holds the rule and has its own tests (`web/tests/unit/release-version.test.ts`).

## Changelog

The [Releases page](https://github.com/timmytamz/coordinate/releases) is the changelog: one entry per version, listing the pull requests it brought in. `CHANGELOG.md` points there. Write pull request titles for people, because each one becomes a line in the app's What's new.

## Version and What's new in the app

Every build carries `release-notes.json` (made by `scripts/release-notes.sh` from the Releases page, newest 20 versions): the release job writes it before building the home app, and copies on Vercel get it with each update. The server bakes it in (`server/build.rs`), shows it on What's new and in the account menu, and agents read it with `read_version` and `read_whats_new`. A copy built by hand has no file and says "No version info in this copy".

Copies update to the latest published release, never to unreleased work on `main`. The first time a newer version runs, each person gets one "Updating to the latest version" notice in their inbox, plus a banner unless they had one in the last 20 hours or it's their quiet night. Open pages notice the new version, say "Updating to the latest version" and reload themselves. Add-ons add their own version and notes through `AddOn::releases`.

## Making a release by hand

Releases need no hand work. If the workflow ever fails, run it again from the Actions tab ("Release" › "Run workflow"), or make the tag in the GitHub UI under Releases › "Draft a new release" with the next number. Tags can't be pushed from Claude's cloud sessions, so they always come from GitHub itself.

## Extensions

Other builds can extend Coordinate through the server's add-on hooks (`server/src/add_ons/`) and the web app's extension slots (`web/src/extensions/`). Changing either in a way that breaks an existing extension is a `major` change.
