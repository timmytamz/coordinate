#!/usr/bin/env bash
# why: fails when a dependency gains a published security advisory that is not on the short accepted list below.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo-audit > /dev/null; then
  echo "cargo-audit is not installed (cargo install cargo-audit --locked); skipping"
  exit 0
fi
# why: these sit inside the Turso driver (libsql 0.10) and the push library, which pin old TLS and curve crates; drop each line when those libraries move on.
ACCEPTED=(
  RUSTSEC-2026-0387
  RUSTSEC-2026-0258
  RUSTSEC-2026-0346
  RUSTSEC-2026-0349
  RUSTSEC-2026-0099
  RUSTSEC-2026-0382
  RUSTSEC-2026-0104
  RUSTSEC-2026-0098
  RUSTSEC-2026-0049
)
cargo audit --quiet "${ACCEPTED[@]/#/--ignore=}"
(cd web && npm audit --audit-level=high --omit=dev)
