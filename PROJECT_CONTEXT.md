# PROJECT_CONTEXT.md

> Persistent, evidence-based technical context for AI agents working in this repository.
> This file describes the project as it actually exists. It is not a substitute for `AGENTS.md`,
> `PRD.md`, `DESIGN.md`, or source code.

## 1. Agent Operating Rules

### Source-of-truth order
1. **Actual implementation** (`backend/`, `frontend/`, `deploy/`, migrations, tests).
2. **Explicit project decisions** (`PRD.md` for functionality, `DESIGN.md` for UI/UX, `AGENTS.md` for behavior).
3. **Project documentation** (`PROJECT_CONTEXT.md`, `deploy/README.md`, `BASE.md` for legacy Laravel history).

### Uncertainty labels
- **Verified** — confirmed directly in code, build, or test output.
- **Documented** — specified in project docs or runbooks.
- **Blocked** — could not be executed in the current environment (documented explicitly).

---

## 2. Project Identity

- **Project name:** SCH Care
- **One-line purpose:** School facility issue, complaint, and environment reporting system with anonymity, 24/7 SLA tracking, two-way limited communication, immutable audit trails, and role-based dashboards.
- **Primary users / actors:** `student`, `admin`, `superadmin` (`PRD.md`).
- **Target production environment:** Debian 13, Intel Celeron N2840, 8 GB RAM (native Rust binary + static SvelteKit frontend + Caddy + systemd + PostgreSQL).
- **Project status:** Rebuilt application implemented in `backend/`, `frontend/`, and `deploy/`. Legacy Laravel/PHP directories and configs were removed from the working tree after cross-reference verification; `BASE.md` and git history (`4b76077`) preserve the historical reference.
- **Build & unit/contract verification:** Verified on Windows host (`rustc 1.100.1`, `node v26.15.0`). Live PostgreSQL runtime/migration tests are **Blocked** locally (no PostgreSQL binary/service installed on this host).

---

## 3. Technology Stack

| Area | Technology / version | Role | Evidence |
|---|---|---|---|
| Backend | Rust 2021, Axum `0.8`, Tokio `1` | Modular monolith REST API & CLI | `backend/Cargo.toml` |
| Database driver | SQLx `0.8` (runtime queries, `postgres`, `migrate`, `tls-rustls`) | PostgreSQL pooling, migrations, transactions | `backend/Cargo.toml`, `backend/src/db.rs` |
| Auth & Crypto | Argon2id (`argon2 0.5`), SHA-256 (`sha2`), CSPRNG opaque cookies | Sessions, CSRF double-submit, password hashing | `backend/src/security/` |
| OpenAPI | `utoipa 5` | Spec generated at `GET /api/openapi.json` | `backend/src/openapi.rs` |
| Images | `image 0.25` (pure-Rust JPEG/PNG/WebP) | Magic-byte check, EXIF stripping via decode/re-encode, resize <=1920px & 300px thumb | `backend/src/storage/images.rs` |
| Frontend | Svelte `5.63`, SvelteKit `3.7` (`@sveltejs/adapter-static 4`) | SPA static frontend served directly by Caddy (0 Node RAM overhead in prod) | `frontend/vite.config.ts` |
| Styling / UI | Tailwind CSS `4.3`, Bits UI `2.24`, `@fontsource/inter`, `chart.js 4.6` | DESIGN.md semantic tokens (student/admin x light/dark), lazy-loaded charts | `frontend/src/app.css`, `frontend/src/lib/components/` |
| Testing | `cargo test` + `vitest 5.1` | Rust unit + Axum contract tests, frontend helper/API client tests | `backend/tests/api_contract.rs`, `frontend/src/lib/*.test.ts` |
| Deployment | Caddy + systemd + PostgreSQL + `deploy/backup.sh` | Reverse proxy, memory-capped service, scheduled SHA-256/age/gpg backup | `deploy/` |

---

## 4. Repository Map

| Path | Responsibility | Notes |
|---|---|---|
| `backend/` | Rust/Axum/SQLx modular monolith API + CLI (`serve`, `migrate`, `create-superadmin`, `record-backup`, `dump-openapi`) | Default: `HOST=127.0.0.1`, `PORT=8080`, `TOKIO_WORKER_THREADS=2`, `DB_MAX_CONNECTIONS=8`, `IMAGE_MAX_CONCURRENCY=1` |
| `backend/migrations/` | PostgreSQL schema (`0001_initial_schema`) and default catalog/settings/FAQ (`0002_seed_defaults`) | Append-only DB triggers on `audit_logs`, `report_change_history`, `report_status_history` |
| `frontend/` | Svelte 5 + SvelteKit 3 static SPA | Vite config holds SvelteKit `adapter` + `$lib` alias (`svelte.config.js` removed for SvelteKit 3) |
| `deploy/` | `Caddyfile`, `sch-care.service`, `sch-care-backup.{service,timer}`, `backup.sh`, `README.md` | Includes Debian 13 runbook, rollback steps, and legacy Laravel migration notes |
| `BASE.md` | Historical reverse-engineering audit of the retired Laravel 12 app | Legacy dirs removed from working tree; preserved in git history (`4b76077`) |

### Entry points
- **Backend dev/run:** `cd backend && cargo run -- serve` (requires PostgreSQL via `DATABASE_URL`)
- **Backend tests:** `cd backend && cargo test --no-fail-fast`
- **Backend lint:** `cd backend && cargo clippy --all-targets -- -D warnings`
- **Frontend check:** `cd frontend && npm run check`
- **Frontend tests:** `cd frontend && npm test`
- **Frontend build:** `cd frontend && npm run build`

---

## 5. Key Architectural Decisions

1. **SvelteKit 3 `@sveltejs/adapter-static` with `fallback: 'index.html'`:** Chosen instead of Node SSR adapter so the Intel Celeron N2840 / 8 GB RAM host runs only PostgreSQL, Caddy, and one native Rust binary (no extra Node.js runtime memory). All auth/RBAC lives on the Rust API. Anti-FOUC script in `frontend/src/app.html` applies saved theme and role before hydration.
2. **SvelteKit 3 Vite config:** SvelteKit `3.7.0` deprecated `svelte.config.js` and removed implicit `$lib`. Both live in `frontend/vite.config.ts` (`sveltekit({ alias: { $lib: 'src/lib' }, adapter: adapter(...) })`). `tsconfig.json` extends `"$app/tsconfig"`.
3. **Runtime SQLx queries instead of compile-time macros:** This build host has no PostgreSQL server installed, so offline `.sqlx` query metadata cannot be generated here. Runtime-bound `sqlx::query` / `sqlx::query_as` with typed `FromRow` structs keeps builds reproducible; `cargo sqlx prepare` can be adopted once a PostgreSQL instance is running.
4. **Opaque DB-backed sessions + double-submit CSRF:** `sch_session` (`HttpOnly`, `SameSite=Lax`, `Secure` in prod) holds a 64-hex CSPRNG token; PostgreSQL stores only its SHA-256 hash. Mutating requests (except `/api/v1/auth/login`) require constant-time `X-CSRF-Token` matching `sch_csrf` plus `Origin` validation.
5. **Single-concurrency image pipeline (`pure-Rust` WebP):** Magic-byte validation (`JPEG`/`PNG`/`WEBP`), pixel decoding (strips EXIF/GPS), resize `<=1920px` + `300px` thumb, WebP re-encode, atomic temp-write + rename, guarded by a `Semaphore(IMAGE_MAX_CONCURRENCY=1)` to avoid CPU/RAM spikes on Celeron N2840.
6. **Argon2id tuned to OWASP baseline (`19 MiB, t=2, p=1`) inside `spawn_blocking`:** Protects passwords without starving a dual-core CPU or 8 GB RAM.
7. **WCAG AA contrast adjustment over `DESIGN.md`:** `#FFFFFF` on `#16A34A` (3.30:1) and `#D97706` (3.19:1) fail AA for normal text; `frontend/src/app.css` uses `#15803D` / `#B45309` (5.02:1) for solid badges/buttons and tinted soft surfaces with dark inks (`#166534` / `#92400E`).
8. **PRD precedence over `BASE.md`:** Replaced email login, separate `/admin` portal, public registration, FCM mobile API, and admin hard-delete with single username portal, no self-registration, 3 roles (`student`, `admin`, `superadmin`), `must_change_password`, 5 statuses, 4 priorities + 24/7 SLA, sensitive auto-private categories, public anonymous feed, two-way limited messaging, resolution/rejection objections, 3x24h auto-confirm scheduler (advisory-locked), append-only audit/change history, FAQ CMS, settings, and backup tracking.
9. **No admin/superadmin report deletion:** Strictly omitted from both backend routes (verified by `api_contract.rs`) and frontend UI per `PRD.md` §§4.2, 4.3, 6.5.
10. **Strict privacy redaction:** Public feed SQL queries never select reporter identity or internal notes. `GET /api/v1/reports/{id}` redacts reporter fields, messages, resolutions, objections, and internal history for non-owner students, and returns `404` for unauthorized private/sensitive IDs. `GET /api/v1/attachments/{id}` restricts `resolution`/`response` attachments strictly to owner and staff.

---

## 6. Feature-to-Code Map

| Capability (`PRD.md`) | Backend | Frontend |
|---|---|---|
| Single login, lockout, forced password change | `src/http/auth.rs`, `src/middleware/auth.rs` | `src/routes/+page.svelte`, `src/routes/ganti-password/+page.svelte` |
| Public anonymous feed & search/filter | `src/http/reports.rs::public_feed` | `src/routes/app/feed/+page.svelte` |
| Student report CRUD (24h edit, closed soft-delete, camera) | `src/http/reports.rs`, `src/domain/workflow.rs` | `src/routes/app/laporan/`, `src/lib/components/ReportForm.svelte` |
| Two-way limited messaging & attachments | `src/http/reports.rs::send_message`, `get_attachment` | `src/routes/app/laporan/[id]/+page.svelte`, `Lightbox.svelte` |
| Resolution evidence, manual/auto confirm, objections | `src/http/admin.rs::resolve_report`, `src/http/reports.rs`, `src/jobs/scheduler.rs` | `src/routes/app/laporan/[id]/+page.svelte` |
| Admin queue, status, priority/SLA, reject, duplicate | `src/http/admin.rs`, `src/domain/sla.rs` | `src/routes/app/admin/laporan/+page.svelte`, `laporan/[id]/+page.svelte` |
| Admin dashboard & charts | `src/repo/stats.rs` | `src/routes/app/admin/+page.svelte`, `TrendChart.svelte` |
| Notifications Center | `src/http/common.rs`, `src/repo/audit.rs` | `src/routes/app/notifikasi/+page.svelte` |
| FAQ & Guides (role-filtered + CMS) | `src/http/common.rs::list_faqs`, `src/http/superadmin.rs` | `src/routes/app/panduan/+page.svelte`, `superadmin/panduan/+page.svelte` |
| Superadmin users, categories, locations, settings | `src/http/superadmin.rs` | `src/routes/app/superadmin/{pengguna,master,pengaturan}/+page.svelte` |
| Audit log, change history, backup records | `src/http/superadmin.rs`, `src/main.rs::record-backup`, `deploy/backup.sh` | `src/routes/app/superadmin/{audit,backup}/+page.svelte` |

---

## 7. Known Limitations & Unverified Items

| Item | Status | Impact / Next step |
|---|---|---|
| Live PostgreSQL migration & end-to-end DB CRUD tests | **Blocked** (no PostgreSQL installed on local Windows host) | Run `sch-care-backend migrate`, `create-superadmin`, and smoke tests against PostgreSQL 15+ (Debian 13 ships PG 17). |
| Real browser click-through (desktop/mobile, light/dark, camera capture, Chart.js rendering) | **Not run** against live backend (no DB running locally) | Run full UI verification once backend + PostgreSQL are running locally or on staging. |
| `Caddyfile` & `systemd` unit validation | **Not run** (`caddy` / `systemd-analyze` unavailable on Windows) | Execute `caddy validate --config /etc/caddy/Caddyfile` and `systemd-analyze verify deploy/sch-care.service` on Debian 13. |
| Linux x86_64 release binary | **Not built** (built/tested on Windows MSVC host) | Run `cargo build --release --locked` on Debian 13 target or Linux CI. |
| Vitest `CI=1` quirk | **Documented** | `vitest 5.1.2` with `environment: 'node'` passes cleanly (`8/8`) via `$env:CI=''; npm test`, whereas `CI=1` triggered an internal runner error (`reading 'config'`) in this Windows shell. Re-verify on Debian/Linux CI. |
| Pure-Rust WebP compression size | **Unmeasured on real photos** | `image 0.25` encodes lossless WebP natively; real camera photos may exceed the 200-500 KB target. Monitor disk usage and switch to lossy `libwebp` if storage grows faster than expected. |
| Legacy Laravel DB data migration | **Documented only** (`deploy/README.md` §8) | No live legacy DB exists in workspace. Execute read-only export/mapping before cutover. |
| Superadmin `audit-logs` / `users` pagination | **Note** | `list_users` returns up to 500 accounts; upgrade to server-side pagination if school headcount exceeds 500. |

### Last verified
- **Date:** 2026-12-23
- **Areas verified:** Rust `cargo test` (`18/18` passed), `cargo clippy --all-targets`, SvelteKit `svelte-check` (`0 errors`), `vite build` (`508.2 KB` JS total / `37.9 KB` CSS / `377.8 KB` self-hosted fonts), Vitest (`8/8` passed without `CI=1`).
- **Known gaps:** Live PostgreSQL integration, browser click-through against live API, Linux release build, `caddy`/`systemd` validation.
