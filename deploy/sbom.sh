#!/usr/bin/env bash
# SBOM als Inventarliste (CycloneDX-ähnlich, ohne externe Werkzeuge).
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=${1:-sbom.json}
cargo metadata --format-version 1 --all-features \
  | jq '{bomFormat:"CycloneDX", specVersion:"1.5",
         metadata:{component:{type:"application", name:"studytech"}},
         components: [.packages[] | {type:"library", name:.name, version:.version,
                                     purl:("pkg:cargo/\(.name)@\(.version)")}]}' > "$OUT"
echo "SBOM: $OUT ($(jq '.components | length' "$OUT") Komponenten)"
