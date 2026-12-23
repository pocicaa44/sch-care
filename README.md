# SCH Care

Sistem manajemen pelaporan masalah dan fasilitas sekolah berbasis modular monolith, dibangun untuk berjalan ringan pada perangkat keras terbatas (**Intel Celeron N2840, 8 GB RAM, Debian 13**).

## Arsitektur & Stack

- **Backend (`backend/`)**: Rust + Axum `0.8` + SQLx `0.8` + PostgreSQL + OpenAPI (`utoipa 5`) + Argon2id + image pipeline WebP.
- **Frontend (`frontend/`)**: Svelte `5` (runes) + SvelteKit `3` (`@sveltejs/adapter-static`) + Tailwind CSS `4` + Bits UI + Chart.js + Vitest.
- **Deployment (`deploy/`)**: Binary native Rust + aset statis SvelteKit + Caddy + systemd + PostgreSQL + backup otomatis terverifikasi SHA-256 (`age`/`gpg` opsional).

## Struktur Repositori

- `backend/`: REST API `/api/v1/*`, OpenAPI `/api/openapi.json`, migrasi SQLx (`backend/migrations/`), dan CLI (`serve`, `migrate`, `create-superadmin`, `record-backup`, `dump-openapi`).
- `frontend/`: SPA SvelteKit dengan dua tema role (Student `#2563EB`, Admin/Superadmin `#0F766E`) dan dua mode tampilan (Light & Dark).
- `deploy/`: `Caddyfile`, unit `systemd`, skrip `backup.sh`, dan panduan produksi Debian 13 (`deploy/README.md`).
- Dokumentasi acuan: `PRD.md`, `DESIGN.md`, `PROJECT_CONTEXT.md`, `AGENTS.md`, dan `BASE.md` (arsip audit implementasi Laravel sebelumnya).

## Prasyarat Pengembangan

- Rust (`cargo`, `rustc` 1.82+)
- Node.js 22+ & `npm`
- PostgreSQL 15+ (Debian 13 menyediakan PostgreSQL 17)

## Menjalankan Secara Lokal

### 1. Backend
```bash
cd backend
cp .env.example .env
# Atur DATABASE_URL dan COOKIE_SECURE=false untuk HTTP lokal
cargo run -- migrate

# Provisioning akun superadmin awal (tidak ada registrasi publik)
export SCH_CARE_BOOTSTRAP_PASSWORD='ganti-password-kuat'
cargo run -- create-superadmin --username superadmin --name "Superadmin Sekolah"
unset SCH_CARE_BOOTSTRAP_PASSWORD

cargo run -- serve
```

### 2. Frontend
```bash
cd frontend
npm ci
npm run dev
```
Dev server (`http://localhost:5173`) mem-proxy `/api` ke `http://127.0.0.1:8080`.

## Pengujian & Build

```bash
# Backend
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --no-fail-fast
cargo build --release --locked

# Frontend
cd frontend
npm run check
npm test
npm run build
```

## Deployment Produksi

Lihat panduan lengkap instalasi, konfigurasi environment, PostgreSQL, Caddy, systemd, backup otomatis, dan rollback di `deploy/README.md`.
