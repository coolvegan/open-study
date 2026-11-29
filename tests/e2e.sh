#!/usr/bin/env bash
# End-to-End: Server starten, signierte PWA-Flows (Node/WebCrypto), Export, Verifier.
set -euo pipefail
cd "$(dirname "$0")/.."

WORK=$(mktemp -d)
PORT=${PORT:-8099}
trap 'kill "${SRV:-}" 2>/dev/null || true; rm -rf "$WORK"' EXIT

cargo build -q -p studytech-server -p studytech-cli
STUDY_DIR="$WORK/data" ADMIN_TOKEN=test BIND="127.0.0.1:$PORT" \
  ./target/debug/studytech-server >"$WORK/server.log" 2>&1 &
SRV=$!
for _ in $(seq 1 100); do
  curl -fsS "http://127.0.0.1:$PORT/health" >/dev/null 2>&1 && break
  sleep 0.1
done

BASE="http://127.0.0.1:$PORT" ADMIN=test node tests/pwa-e2e.mjs

curl -fsS -o "$WORK/archive.tar" "http://127.0.0.1:$PORT/api/v1/export" -H 'x-admin-token: test'
(cd verifier && go build -o "$WORK/verifier" .)
"$WORK/verifier" "$WORK/archive.tar"

echo "E2E OK"
