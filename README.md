# ALLG Trainer

## Local frontend development

For live frontend editing against the Docker backend (PostgreSQL + Rocket API):

```bash
./dev.sh
```

This ensures the Docker backend is running on `http://127.0.0.1:8000` (with
`style/` bind-mounted via `docker-compose.dev.yml` so CSS edits apply
immediately), waits for `/api/trainers` to respond, and launches `trunk serve`
on `http://127.0.0.1:8080` with `/api`, `/catalog`, `/style`, and icon/manifest
requests proxied to the backend.

- Pass `--build` to rebuild the Docker backend image first (`./dev.sh --build`).
- Pass `--open` to open the browser automatically (`./dev.sh --open`).
- If the Docker backend is already running on port `8000`, `trunk serve` from
  the repository root also uses the proxy settings in `Trunk.toml` directly.

## Docker deployment

1. Copy `.env.example` to `.env` and set the WCA OAuth application credentials.
2. Register `http://localhost:8000/api/auth/wca/callback` (or the public equivalent) as the WCA OAuth redirect URI.
3. Run `docker compose up --build -d`.
4. Open `http://localhost:8000`.

The stack starts PostgreSQL, a one-shot database bootstrap service, and then the
Rocket server. SeaORM migrations and trainer catalog imports finish successfully
before the server starts accepting connections. Follow progress with
`docker compose logs -f alg-trainers-migrate`. Set
`FORCE_CATALOG_SEED=1` when intentionally rebuilding catalog content from the
checked-in trainer JSON files.

Docker dependency layers are split for the native backend and WASM frontend and
reuse BuildKit cache mounts. Keep `Cargo.lock` committed when changing Rust
dependencies so the toolchain and resolved crate graph remain reproducible.

## Backend security configuration

The production backend requires explicit `POSTGRES_PASSWORD` and
`ROCKET_SECRET_KEY` values. Generate a Rocket-compatible high-entropy secret
with `openssl rand -base64 32` and keep it stable across deployments.
`COOKIE_SECURE` defaults automatically from the callback URL; set it to `false`
for local HTTP development and to `true` behind production HTTPS. An explicit
`true` is ignored for an HTTP callback because browsers do not return `Secure`
OAuth state cookies over localhost HTTP.

The application applies per-IP API rate limits and a 1 MiB JSON request limit.
Deployments should additionally configure proxy-level connection, request, and
IP-aware rate limits.

## Architecture

- Rocket serves the Yew WASM application and all authenticated APIs.
- SeaORM migrations create and update the PostgreSQL schema.
- WCA OAuth uses the public profile scope; the app stores WCA user IDs and WCA
  IDs, not email addresses. The settings screen shows the internal user ID.
- Docker Compose runs migrations and catalog initialization in a dedicated
  one-shot service so multiple web replicas do not perform startup DDL.
- Trainer cases, groups, algsets, algorithms, scrambles, and SVG diagrams are
  imported into PostgreSQL from the checked-in `static/` catalog on initial startup.
- Browser state remains in IndexedDB under the existing trainer storage keys.
  A debounced, rate-limited sync engine sends dirty settings, selections,
  presets, recap progress, custom algorithms, and times to `/api/sync`.
  Recap progress is stored in a dedicated per-user and per-trainer database
  table and becomes resumable after at least three completed algorithms from a
  selection of more than ten.
  Hold down delay and base, timer, and scramble sizes stay on each device
  instead of syncing; they are still included in backups.
- On a trainer's first visit, every algset is active and the first two cases in
  catalog display order form a demonstration selection. Later visits retain
  the user's saved case and algset choices.
- Trainers and algorithm sheets can save named text and diagram search queries in synced settings.
  A per-trainer default query activates automatically when the trainer opens;
  the built-in "No filter" option represents the unfiltered state.
- Trainer case groups are grouped beneath their algset headers and can be
  switched to a compact, wrapping row layout in Styling settings on selection
  views and algorithm sheets. Algorithm sheets expose algset summary buttons
  above the active algset's details, with only one algset shown at a time.
- Case names and images have catalog-defined visibility defaults that can be
  overridden per trainer. At least one representation always remains visible.
- Practice result summaries follow the trainer selection display order. The
  stats dialog presents per-case count, mean, standard deviation, and range,
  plus switchable graph and time-table views. Times are localized, searchable,
  date-filterable, sortable, paginated, and individually deletable. Results
  record hint access before, during, or after a solve and can be marked
  invalid; the stats dialog exposes these flags as columns and summary counts.
  The hint and stats dialogs can switch directly for the current case.
- The selection screen's "Trainer stats" and "Algs lookup" controls are links
  that support opening their destinations in another tab. Trainer stats opens a
  view (`?stats`) with tabs. The Cases tab is a sortable, filterable table of per-case stats
  with selectable columns; the preset manager there filters the table, and
  Set/Add save the currently filtered cases as a preset. The Graphs tab is
  reserved for future charts.
- Titillium Web fonts and outlined Material icon SVGs are bundled with the
  frontend, so the interface does not request Google-hosted assets at runtime.
- Styling settings include read-only Dark and Light themes plus editable named
  custom themes. Themes are synced and included in backups; legacy color
  overrides migrate to a custom theme named "Custom".
- The home page can be edited to reorder or hide puzzle sections and trainers.
  Its personalized layout is stored with synced settings, and the edit control
  indicates newly added trainers until editing is opened.
- Browser history stays shallow: dialogs close first, then timer views return
  to selection, selections return home, and algorithm lookup returns to the
  current selection. Direct links are normalized to the same back path.
- The runtime image does not expose the previous JavaScript trainer routes.

## Cube colors

Trainer settings provide built-in default and color-blind palettes. Copy a
palette to create an editable named scheme, then assign it globally or override
it for a puzzle or individual trainer. Trainer assignments take precedence over
puzzle assignments, which take precedence over the global scheme. Deleting a
custom scheme clears its assignments. Schemes are included in settings sync
and trainer backups; previous custom cube colors are retained during migration.

## WCA OAuth environment variables

- `WCA_BASE_URL`
- `WCA_CLIENT_ID`
- `WCA_CLIENT_SECRET`
- `WCA_REDIRECT_URL`

## Database environment variables

`DATABASE_URL` selects PostgreSQL. Pool behavior is configurable per process:

- `DATABASE_MAX_CONNECTIONS` (default `20`)
- `DATABASE_MIN_CONNECTIONS` (default `2`)
- `DATABASE_CONNECT_TIMEOUT_SECS` (default `5`)
- `DATABASE_ACQUIRE_TIMEOUT_SECS` (default `5`)
- `DATABASE_IDLE_TIMEOUT_SECS` (default `300`)
- `DATABASE_MAX_LIFETIME_SECS` (default `1800`)

Set the connection maximum low enough to leave PostgreSQL capacity for every
replica plus operational headroom. Standalone server runs migrate by default;
set `DATABASE_RUN_MIGRATIONS=false` when bootstrap is managed separately.
`DATABASE_MIGRATE_ONLY=true` runs migrations and catalog initialization and exits.
