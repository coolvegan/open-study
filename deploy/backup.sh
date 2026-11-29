#!/usr/bin/env bash
# Verschlüsseltes Backup aus dem laufenden Container.
# Aufruf: ADMIN nicht nötig; arbeitet auf dem Daten-Volume.
set -euo pipefail
cd "$(dirname "$0")/.."

STAMP=$(date -u +%Y%m%dT%H%M%SZ)
OUT_DIR="${BACKUP_DIR:-./backups}"
mkdir -p "$OUT_DIR"

echo "Backup $STAMP ..."
docker compose -f deploy/compose.yml run --rm --no-deps \
  -v "$(pwd)/$OUT_DIR:/backup" \
  app studytech-cli backup /srv/studytech/data "/backup/study-$STAMP.stb"

# Wichtig: Der Backup-Schlüssel gehört NICHT auf dasselbe Medium.
docker compose -f deploy/compose.yml run --rm --no-deps \
  -v "$(pwd)/$OUT_DIR:/backup" \
  app sh -c 'cp /srv/studytech/data/backup.key /backup/backup.key'

echo "Fertig: $OUT_DIR/study-$STAMP.stb"
echo "Backup-Schlüssel separat verwahren: $OUT_DIR/backup.key"
