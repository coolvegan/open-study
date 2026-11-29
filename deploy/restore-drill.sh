#!/usr/bin/env bash
# Restore-Übung: Backup zurückspielen, exportieren, mit dem Go-Verifier prüfen.
set -euo pipefail
cd "$(dirname "$0")/.."

CARGO="${CARGO:-cargo}"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

echo "1. Studie anlegen und befüllen"
$CARGO run -q -p studytech-cli -- seed "$WORK/src" >/dev/null

echo "2. Verschlüsseltes Backup"
$CARGO run -q -p studytech-cli -- backup "$WORK/src" "$WORK/backup.stb" >/dev/null

echo "3. Restore in frisches Verzeichnis"
mkdir -p "$WORK/dst"
cp "$WORK/src/backup.key" "$WORK/dst/backup.key"
$CARGO run -q -p studytech-cli -- restore "$WORK/backup.stb" "$WORK/dst" >/dev/null

echo "4. Export aus dem Restore"
$CARGO run -q -p studytech-cli -- export "$WORK/dst" "$WORK/archive.tar" >/dev/null

echo "5. Verifier (Go, stdlib-only)"
(cd verifier && go build -o "$WORK/verifier" .)
"$WORK/verifier" "$WORK/archive.tar"

echo "6. Manipulation muss erkannt werden"
cp "$WORK/archive.tar" "$WORK/tampered.tar"
# gezielt einen Ciphertext-Wert verändern, nicht tar-Padding
OFF=$(grep -abo '"ciphertext"' "$WORK/tampered.tar" | head -1 | cut -d: -f1)
POS=$((OFF + 20))
printf 'Z' | dd of="$WORK/tampered.tar" bs=1 seek="$POS" conv=notrunc status=none
if "$WORK/verifier" "$WORK/tampered.tar" >/dev/null 2>&1; then
  echo "FEHLER: Manipulation nicht erkannt"; exit 1
else
  echo "   Manipulation erkannt (erwartet)"
fi

echo "RESTORE-DRILL OK"
