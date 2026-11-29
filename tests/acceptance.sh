#!/usr/bin/env bash
# P1-Abnahme: alles, was ohne Menschen prüfbar ist.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== Format, Lint, Unit =="
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

echo "== Go-Verifier =="
(cd verifier && go vet ./... && go build -o /tmp/st-verifier .)

echo "== E2E mit Signatur =="
./tests/e2e.sh

echo "== Restore und Tamper =="
./deploy/restore-drill.sh

echo "== Rotation =="
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
cargo run -q -p studytech-cli -- seed "$WORK/study" >/dev/null
cargo run -q -p studytech-cli -- rotate "$WORK/study"
cargo run -q -p studytech-cli -- export "$WORK/study" "$WORK/a.tar"
/tmp/st-verifier "$WORK/a.tar"

echo "== Anker =="
cargo run -q -p studytech-cli -- anchor "$WORK/a.tar" "$WORK/anchor.log"
cargo run -q -p studytech-cli -- verify-anchor "$WORK/a.tar" "$WORK/anchor.log"

echo "== Last (10.000 Ereignisse) =="
cargo run -q -p studytech-cli -- bench "$WORK/bench" 10000

echo "== SBOM =="
./deploy/sbom.sh "$WORK/sbom.json" >/dev/null && echo "SBOM ok"

echo "ACCEPTANCE OK"
