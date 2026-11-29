#!/usr/bin/env bash
# End-to-End: Server starten, enrollen, erfassen, validieren, exportieren, verifizieren.
set -euo pipefail
cd "$(dirname "$0")/.."

WORK=$(mktemp -d)
PORT=${PORT:-8099}
trap 'kill "${SRV:-}" 2>/dev/null || true; rm -rf "$WORK"' EXIT

cargo build -q -p studytech-server -p studytech-cli
STUDY_DIR="$WORK/data" ADMIN_TOKEN=test BIND="127.0.0.1:$PORT" \
  ./target/debug/studytech-server >"$WORK/server.log" 2>&1 &
SRV=$!
for _ in $(seq 1 50); do
  curl -fsS "http://127.0.0.1:$PORT/health" >/dev/null 2>&1 && break
  sleep 0.1
done

SUBJECT=$(curl -fsS -X POST "http://127.0.0.1:$PORT/api/v1/subjects" \
  -H 'x-admin-token: test' -H 'content-type: application/json' \
  -d '{"site":"Z01"}' | sed 's/.*"\(S-[0-9a-f]*\)".*/\1/')

curl -fsS -X POST "http://127.0.0.1:$PORT/api/v1/events" \
  -H "x-subject-token: $SUBJECT" -H 'content-type: application/json' \
  -d '{"visit":"V1","items":{"VITAL.SYS":"118","VITAL.DIA":"76","VITAL.HR":"62","SYMP.DYSPNEA":"false"}}' >/dev/null

CODE=$(curl -s -o /dev/null -w '%{http_code}' -X POST "http://127.0.0.1:$PORT/api/v1/events" \
  -H "x-subject-token: $SUBJECT" -H 'content-type: application/json' \
  -d '{"visit":"V1","items":{"VITAL.SYS":"999","VITAL.DIA":"76","VITAL.HR":"62","SYMP.DYSPNEA":"false"}}')
[ "$CODE" = "422" ] || { echo "Validierung erwartet 422, war $CODE"; exit 1; }

curl -fsS -o "$WORK/archive.tar" "http://127.0.0.1:$PORT/api/v1/export" -H 'x-admin-token: test'
(cd verifier && go build -o "$WORK/verifier" .)
"$WORK/verifier" "$WORK/archive.tar"

echo "E2E OK"
