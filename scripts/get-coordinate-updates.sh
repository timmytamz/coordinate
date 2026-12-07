#!/bin/sh
set -eu

SCRIPTS=$(cd "$(dirname "$0")" && pwd)
SOURCE="${1:-}"
RELEASES_ADDRESS="${COORDINATE_RELEASES:-https://api.github.com/repos/timmytamz/coordinate/releases?per_page=30}"
DOWNLOADS="${COORDINATE_RELEASE_DOWNLOADS:-https://codeload.github.com/timmytamz/coordinate/tar.gz/refs/tags}"
OWN_JOBS=".github/workflows"
RELEASE_NOTES="release-notes.json"
LATEST=$(mktemp -d)
trap 'rm -rf "$LATEST"' EXIT

AUTHOR_EMAIL=$(git var GIT_AUTHOR_IDENT | sed 's/.*<\(.*\)>.*/\1/')
if ! printf '%s' "$AUTHOR_EMAIL" | grep -Eq '^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]+$' || [ "${AUTHOR_EMAIL#+}" != "$AUTHOR_EMAIL" ]; then
  echo "Refusing to update: the author email '$AUTHOR_EMAIL' is not a real address, and Vercel blocks deploys it can't match to a person" >&2
  exit 1
fi

if ! curl -fsSL ${GH_TOKEN:+-H "Authorization: Bearer $GH_TOKEN"} "$RELEASES_ADDRESS" -o "$LATEST/releases.json"; then
  echo "Couldn't ask GitHub for the latest Coordinate release, so your copy stays as it is until next time" >&2
  exit 1
fi
TAG=$(jq -r '[ .[] | select(.draft | not) | select(.prerelease | not) ][0].tag_name // empty' "$LATEST/releases.json")
if [ -z "$TAG" ]; then
  echo "GitHub lists no Coordinate release yet, so your copy stays as it is" >&2
  exit 1
fi
sh "$SCRIPTS/release-notes.sh" "$TAG" Coordinate < "$LATEST/releases.json" > "$LATEST/$RELEASE_NOTES"
[ -n "$SOURCE" ] || SOURCE="$DOWNLOADS/$TAG"

mkdir "$LATEST/code"
curl -fsSL "$SOURCE" | tar -xz -C "$LATEST/code" --strip-components=1
git ls-files -z | grep -zv "^$OWN_JOBS/" | xargs -0 -r rm -f
(cd "$LATEST/code" && tar --exclude="./$OWN_JOBS" -cf - .) | tar -xf -
cp "$LATEST/$RELEASE_NOTES" "$RELEASE_NOTES"
git add -A
git add -f "$RELEASE_NOTES"
if git diff --cached --quiet; then
  echo "Already up to date"
  exit 0
fi
git commit -q -m "Get the latest Coordinate"
echo "Updated to Coordinate $TAG"
