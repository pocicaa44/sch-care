# SCH Care — Deployment Runbook (Debian 13)

Target hardware: Intel Celeron N2840, 8 GB RAM, Debian 13, native binary + static frontend + Caddy + systemd + PostgreSQL (no Docker required).

## 1. Prerequisites

```bash
sudo apt update
sudo apt install -y postgresql postgresql-client caddy curl ca-certificates tar gzip age
sudo useradd --system --home /srv/sch-care --shell /usr/sbin/nologin schcare
sudo mkdir -p /srv/sch-care/{bin,web,storage} /etc/sch-care /var/backups/sch-care /var/log/caddy
sudo chown -R schcare:schcare /srv/sch-care/storage /var/backups/sch-care
sudo chmod 750 /srv/sch-care/storage /etc/sch-care
```

## 2. Configure PostgreSQL

```bash
sudo -u postgres psql <<'SQL'
CREATE ROLE sch_care WITH LOGIN PASSWORD 'REPLACE_WITH_STRONG_PASSWORD';
CREATE DATABASE sch_care OWNER sch_care ENCODING 'UTF8';
\c sch_care
CREATE EXTENSION IF NOT EXISTS pgcrypto;
GRANT ALL PRIVILEGES ON DATABASE sch_care TO sch_care;
SQL
```

Low-memory tuning tips for `/etc/postgresql/*/main/postgresql.conf` on 8 GB RAM shared host:
- `shared_buffers = 512MB`
- `work_mem = 4MB`
- `max_connections = 30`

## 3. Build Artifacts (CI or build host)

```bash
# Backend native binary (Debian 13 x86_64)
cd backend
cargo build --release --locked
cp target/release/sch-care-backend /srv/sch-care/bin/

# Frontend static bundle
cd ../frontend
npm ci
npm run check
npm test
npm run build
cp -r build/* /srv/sch-care/web/
```

## 4. Environment Configuration

Copy `backend/.env.example` to `/etc/sch-care/backend.env` (`chmod 640`, `chown root:schcare`) and set:
- `DATABASE_URL=postgres://sch_care:REPLACE_WITH_STRONG_PASSWORD@127.0.0.1:5432/sch_care`
- `STORAGE_DIR=/srv/sch-care/storage`
- `COOKIE_SECURE=true`
- `ALLOWED_ORIGINS=https://sch-care.example.sch.id`
- `TOKIO_WORKER_THREADS=2`
- `DB_MAX_CONNECTIONS=8`
- `IMAGE_MAX_CONCURRENCY=1`

Create `/etc/sch-care/backup.env` (`chmod 640`, `chown root:schcare`):
```env
BACKUP_DEST=/mnt/offsite-backup/sch-care
BACKUP_RETENTION_DAYS=30
BACKUP_AGE_RECIPIENT=age1YOUR_OFFSITE_PUBLIC_KEY
```

## 5. Run Migrations & Provision Initial Superadmin

```bash
set -a; source /etc/sch-care/backend.env; set +a
/srv/sch-care/bin/sch-care-backend migrate

read -r -s -p "Password superadmin awal: " SCH_CARE_BOOTSTRAP_PASSWORD
echo
export SCH_CARE_BOOTSTRAP_PASSWORD
/srv/sch-care/bin/sch-care-backend create-superadmin --username superadmin --name "Superadmin Sekolah"
unset SCH_CARE_BOOTSTRAP_PASSWORD
```

## 6. Start Services & Reverse Proxy

```bash
sudo cp deploy/backup.sh /srv/sch-care/bin/backup.sh
sudo chmod 750 /srv/sch-care/bin/backup.sh
sudo cp deploy/sch-care.service deploy/sch-care-backup.service deploy/sch-care-backup.timer /etc/systemd/system/
sudo cp deploy/Caddyfile /etc/caddy/Caddyfile

sudo caddy validate --config /etc/caddy/Caddyfile
sudo systemctl daemon-reload
sudo systemctl enable --now sch-care.service sch-care-backup.timer
sudo systemctl reload caddy

curl -fsS https://sch-care.example.sch.id/api/v1/health
```

Verify graceful shutdown and logs:
```bash
sudo journalctl -u sch-care.service -n 50 --no-pager
sudo systemctl status sch-care-backup.timer
```

## 7. Upgrade & Rollback

1. Take an immediate backup: `sudo systemctl start sch-care-backup.service`.
2. Keep the previous binary as `/srv/sch-care/bin/sch-care-backend.prev` and previous frontend as `/srv/sch-care/web.prev`.
3. Install new binary + `web/` assets, then `sudo systemctl restart sch-care.service`.
4. Verify `/api/v1/health` and login smoke test.
5. Rollback: restore `.prev` binary + `web.prev`, restart `sch-care.service`. Only restore PostgreSQL dump if a migration altered data irreversibly.

## 8. Migrating Data from Legacy Laravel Schema

Legacy Laravel (`BASE.md`) used `email` login, `siswa` role, 4 report statuses (`pending`, `diproses`, `ditolak`, `selesai`), free-text `location`, and no `categories` table. Before importing legacy rows into PostgreSQL:
1. Export legacy tables read-only to CSV/JSON (never alter the live Laravel database).
2. Map `users`: generate unique lowercase `username` from email prefix (resolving collisions), map `siswa` -> `student`, set `must_change_password = TRUE` (legacy bcrypt hashes cannot verify against Argon2id; users receive reset passwords from superadmin).
3. Insert default `'Migrasi Umum'` category (or map per school review) and distinct `locations` from `reports.location`.
4. Map `reports.status`: `pending` -> `menunggu`, `diproses` -> `diproses`, `selesai` -> `selesai`, `ditolak` -> `ditolak`; map `is_anonymous = true` to `visibility = 'private'` unless reviewed.
5. Copy legacy photos through a one-time conversion into WebP (`storage/full/{uuid}.webp` and `storage/thumb/{uuid}.webp`) and insert `report_attachments` rows inside a single verification pass, comparing row counts before and after.
