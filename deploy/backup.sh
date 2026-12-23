#!/usr/bin/env bash
# Automated SCH Care backup (PRD 22): PostgreSQL dump + attachments archive + SHA-256 + optional GPG encryption + retention + DB status record.
# Configure /etc/sch-care/backup.env with:
#   BACKUP_DEST=/mnt/offsite-backup/sch-care   (separate disk/mount recommended)
#   BACKUP_RETENTION_DAYS=30
#   BACKUP_GPG_RECIPIENT=""                    (set GPG key ID/email or BACKUP_AGE_RECIPIENT for encryption)
#   BACKUP_AGE_RECIPIENT=""
set -euo pipefail

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
DEST="${BACKUP_DEST:-/var/backups/sch-care}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-30}"
WORK="$(mktemp -d)"
ARCHIVE="${DEST}/sch-care-${STAMP}.tar.gz"
BIN="/srv/sch-care/bin/sch-care-backend"

cleanup() { rm -rf "$WORK"; }
trap cleanup EXIT

record_failure() {
  local msg="$1"
  "$BIN" record-backup --type full --result failed --integrity failed --notes "$msg" || true
}
trap 'record_failure "backup script error at line $LINENO"' ERR

mkdir -p "$DEST"
pg_dump --format=custom --no-owner --no-privileges "$DATABASE_URL" > "${WORK}/db.dump"
pg_restore --list "${WORK}/db.dump" > /dev/null

tar -C "${STORAGE_DIR:-/srv/sch-care/storage}" -cf "${WORK}/attachments.tar" .
tar -C "$WORK" -czf "$ARCHIVE" db.dump attachments.tar

FINAL_FILE="$ARCHIVE"
if [[ -n "${BACKUP_AGE_RECIPIENT:-}" ]] && command -v age >/dev/null 2>&1; then
  age -r "$BACKUP_AGE_RECIPIENT" -o "${ARCHIVE}.age" "$ARCHIVE"
  rm -f "$ARCHIVE"
  FINAL_FILE="${ARCHIVE}.age"
elif [[ -n "${BACKUP_GPG_RECIPIENT:-}" ]] && command -v gpg >/dev/null 2>&1; then
  gpg --batch --yes --encrypt -r "$BACKUP_GPG_RECIPIENT" -o "${ARCHIVE}.gpg" "$ARCHIVE"
  rm -f "$ARCHIVE"
  FINAL_FILE="${ARCHIVE}.gpg"
fi

SHA256="$(sha256sum "$FINAL_FILE" | awk '{print $1}')"
echo "${SHA256}  $(basename "$FINAL_FILE")" > "${FINAL_FILE}.sha256"
(cd "$DEST" && sha256sum -c "$(basename "$FINAL_FILE").sha256" > /dev/null)

SIZE_BYTES="$(stat -c%s "$FINAL_FILE")"
"$BIN" record-backup \
  --type full \
  --result success \
  --integrity verified \
  --ref "$FINAL_FILE" \
  --size "$SIZE_BYTES" \
  --sha256 "$SHA256" \
  --notes "Automated backup verified"

find "$DEST" -maxdepth 1 -type f -name 'sch-care-*' -mtime +"$RETENTION_DAYS" -delete
