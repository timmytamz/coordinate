#!/bin/sh
set -eu

TAG="$1"
PRODUCT="${2:-Coordinate}"
KEPT=20

jq --arg tag "$TAG" --arg product "$PRODUCT" --argjson kept "$KEPT" '
  [ .[] | select(.draft | not) ] as $published
  | ($published | map(.tag_name) | index($tag)) as $at
  | if $at == null then error("No published release called \($tag)") else . end
  | {
      product: $product,
      version: $tag,
      releases: [ $published[$at:][:$kept][] | { version: .tag_name, released_at: .published_at, notes: (.body // "") } ]
    }'
