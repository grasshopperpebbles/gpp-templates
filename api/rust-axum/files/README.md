# Rust Axum API

Rust REST API on [Axum](https://github.com/tokio-rs/axum) and Tokio, a Postgres
data layer on sqlx, structured logging (`tracing`), graceful shutdown, a
cargo-chef Dockerfile and in-process HTTP tests.

## Features

- **Rust 1.95**, Axum 0.8, Tokio
- **Item CRUD** example (`/api/v1/items`) behind an `ItemStore` trait
- **Postgres** item store on [sqlx](https://github.com/launchbadge/sqlx)
  (`PgPool`) when `DATABASE_URL` is set, with embedded SQL migrations applied
  on startup; in-memory store otherwise
- **Health check** at `/health` (liveness) and **readiness** at `/ready`
  (pings Postgres), each also under `/api/v1/`
- **CORS** (`CORS_ORIGINS`, comma-separated) and request tracing middleware
- **Redis** cache (`src/cache.rs`) when `REDIS_URL` is set, in-memory otherwise
- **Dockerfile**: cargo-chef cached build on `rust:1.95`, runtime on
  `debian:bookworm-slim`, non-root (UID 10001), healthcheck via
  `server --healthcheck` (probes `/health` on the `SERVER_ADDR` port)
- **Tests**: `cargo test` over the HTTP layer, both stores and config; the
  Postgres tests run when `TEST_DATABASE_URL` is set

## Quick Start (GPP: run the API in Docker)

In GPP monorepos **backend processes run in containers**. Source lives here for
editing and Git; execution is via Docker Compose from the **repository root**
(see the root `docker-compose.yml` and `gpp start api`).

```bash
cd /path/to/project-root
docker compose up -d
```

The API runs as the `{{PROJECT_SLUG}}-api` service, built from this folder's
`Dockerfile`, next to `{{PROJECT_SLUG}}-db` (and `{{PROJECT_SLUG}}-redis` when
the project uses Redis). The root compose file owns all of these services; this
folder deliberately has **no** `docker-compose.yml`, since a second
`{{PROJECT_SLUG}}-api` container would collide with the root one.

Verify: `curl http://localhost:8080/health` returns
`{"service":"{{PLATFORM_SLUG}}","status":"ok"}`, and
`curl http://localhost:8080/ready` returns `{"database":"ok","status":"ready"}`.
The log line `using Postgres item store` confirms the database connection and
that the migrations have run.

### Running the image on its own

Outside a GPP project (or to debug the image alone):

```bash
make docker-build   # docker build -t {{PLATFORM_SLUG}}:latest .
make docker-run     # port 8080, uses .env when present; no database or Redis,
                    # so leave DATABASE_URL unset there (items in memory)
```

The first build compiles all dependencies; later builds reuse that layer until
`Cargo.toml` or `Cargo.lock` changes.

## Environment variables

Read once at startup in `src/config.rs`. In Docker, the root compose file
loads this folder's `.env` and then sets `DATABASE_URL` and `REDIS_URL` with the
Docker network hostnames (`{{PROJECT_SLUG}}-db`, `{{PROJECT_SLUG}}-redis`); in
`.env` gpp writes the `localhost` versions for host tools.

| Variable | Default | Purpose |
| --- | --- | --- |
| `SERVER_ADDR` | `:8080` | Listen address (`:port` binds all interfaces). The image healthcheck follows it; under compose keep `:8080` or change the port mapping and compose healthcheck with it |
| `SERVER_READ_TIMEOUT` / `SERVER_WRITE_TIMEOUT` | `10s` / `30s` | Go-style durations (`500ms`, `1.5s`, `1m30s`, `1h`). The read timeout bounds receiving the request body, the write timeout the whole request. A body that arrives too slowly gets 400 `{"error":"invalid JSON body"}`; a request that runs past the write timeout gets 408 `{"error":"request timeout"}`. Header-read and idle-connection timeouts (go-http: 5 s / 60 s) are not enforced, because `axum::serve` does not expose them; put a reverse proxy in front for slowloris protection |
| `LOG_LEVEL` | `info` | `debug`, `info`, `warn`, `error` |
| `LOG_FORMAT` | `json` | `json` or `text` |
| `CORS_ORIGINS` | empty | Comma-separated allowed origins; empty or `*` allows any |
| `DATABASE_URL` | empty | Postgres URL (`postgresql://user:pass@host:5432/db`, e.g. `?sslmode=require`). Set: items live in Postgres. Empty: in memory, lost on restart |
| `DATABASE_QUERY_TIMEOUT` | `5s` | Upper bound for each database call |
| `REDIS_URL` | empty | `redis://host:6379/0`. Empty, or Redis unreachable at startup, falls back to the in-memory cache |

### Database (Postgres)

`src/main.rs` picks the item store at startup:

- **`DATABASE_URL` set**: it connects with sqlx (giving up after 30 s), applies
  the embedded migrations, then serves items from `PostgresStore`. If the
  database is unreachable or a migration fails, the process exits 1 rather than
  quietly using memory. The pool closes after the HTTP server has drained on
  shutdown.
- **`DATABASE_URL` empty**: items stay in memory (`MemoryStore`) and a
  warning is logged. Handy for a quick `cargo run`; the data is gone on restart.

Under gpp's root compose the URL is
`postgresql://postgres:postgres@{{PROJECT_SLUG}}-db:5432/<db>` (the Postgres
service's hostname); `.env` holds the `localhost` version for host tools.

The HTTP layer depends only on the `ItemStore` trait (`src/item/mod.rs`):
`list`, `get`, `create`, `update` and `delete`, all async. A client that
disconnects drops the request future and cancels its query, and
`PostgresStore` adds `DATABASE_QUERY_TIMEOUT` on top. Handlers map a missing
item to 404 (an ID that is not a UUID is simply not found), a timeout to 503
and other store errors to 500, always with a fixed message; the details go to
the log.

**Migrations.** `migrations/*.sql` is embedded in the binary (`sqlx::migrate!`)
and applied in file-name order on every start. Each file runs once and is
recorded in sqlx's `_sqlx_migrations` table; sqlx takes an advisory lock so two
instances do not migrate at the same time. To change the schema, add the next
file (`0002_add_owner.sql`, ...) and never edit one that has shipped. There are
no down migrations.

**Your own tables.** Add a migration, then a store like `src/item/postgres.rs`
(runtime `sqlx::query` / `query_as`, no compile-time `query!` macros, so
`cargo build` needs no database), and pass it to the router in `main.rs`.

### Redis

`main.rs` calls `Cache::init(cfg.redis_url)`. With a reachable Redis the
`get`/`set`/`delete` methods use it; otherwise they use memory and log a
warning.

### Health and readiness

- `GET /health` is liveness: 200 whenever the process serves HTTP. It never
  touches the database, so `server --healthcheck` (the image `HEALTHCHECK` and
  gpp's compose healthcheck) does not flap when Postgres blips. Because the
  server only starts listening after the database is connected and migrated,
  the container still turns healthy only once the data layer is up.
- `GET /ready` is readiness: 200 `{"status":"ready","database":"ok"}` when
  Postgres answers a ping within 2 s, 503 `{"status":"unavailable","database":"unavailable"}`
  when it does not, and 200 with `"database":"memory"` for the in-memory
  store. Point a load balancer or Kubernetes `readinessProbe` at it.

## Tests (test-first)

```bash
make test          # cargo clippy --all-targets -- -D warnings && cargo test
make test-db       # the same plus the Postgres tests, on a throwaway postgres:16-alpine
make test-docker   # make test inside rust:1.95, no local Rust needed
```

The Postgres tests skip unless `TEST_DATABASE_URL` is set. `make test-db`
starts a container on port 55432 and removes it afterwards; by hand:

```bash
docker run -d --rm --name pg-test -e POSTGRES_PASSWORD=postgres -p 55432:5432 postgres:16-alpine
TEST_DATABASE_URL=postgresql://postgres:postgres@localhost:55432/postgres cargo test
docker stop pg-test
```

- `src/api/tests.rs`: health, item routes (status codes, validation, JSON
  shape), routing 404/405, CORS and preflight, and error mapping, driven
  through the router in-process (no socket)
- `src/item/`: the store contract (defaults, partial update, ordering,
  not-found), run on the in-memory store and, with `TEST_DATABASE_URL`, on
  `PostgresStore` (non-UUID IDs, timeouts, idempotent migrations)
- `src/config.rs`: env parsing and defaults
- `src/healthcheck.rs`: `SERVER_ADDR` to probe-target mapping and the probe
  against a live router

Write the failing handler test first, then the code. The HTTP tests use the
in-memory store; a new store proves itself by passing the same contract
against Postgres.

## API

| Method | Path | Success | Errors |
| --- | --- | --- | --- |
| GET | `/health`, `/api/v1/health` | 200 `{"status":"ok","service":"..."}` | |
| GET | `/ready`, `/api/v1/ready` | 200 `{"status":"ready","database":"ok"\|"memory"}` | 503 database unreachable |
| GET | `/api/v1/items` | 200 `{"items":[...],"count":n}` (oldest first) | 500/503 database error |
| POST | `/api/v1/items` | 201 item | 400 missing/blank `name` or bad JSON, 413 body over 1 MiB |
| GET | `/api/v1/items/{id}` | 200 item | 404 |
| PUT | `/api/v1/items/{id}` | 200 item (partial update) | 400 blank `name` or bad JSON, 404 |
| DELETE | `/api/v1/items/{id}` | 204 | 404 |

An item is `{"id","name","description?","status","metadata?","created_at","updated_at"}`;
`status` defaults to `"active"`. Errors are `{"error":"message"}`. A wrong
method on a known path is 405; `OPTIONS` on any path is a 204 CORS preflight.
Any item route can also answer 503 (database timeout) or 500 (other database
error).

## Project structure

```
src/main.rs         # config, cache, store choice (Postgres or memory), graceful shutdown
src/healthcheck.rs  # the --healthcheck flag
src/lib.rs          # library crate `api` (the binary and the tests share it)
src/api/            # router, middleware (CORS, tracing), handlers, JSON errors
src/item/           # Item, ItemStore trait, MemoryStore, PostgresStore
src/config.rs       # env configuration
src/cache.rs        # Redis / in-memory cache
migrations/         # 0001_create_items.sql, ...
Dockerfile, .dockerignore
Makefile            # make targets; hot reload on the host (optional)
```

## Host-only Rust (explicit exception only)

If your team has explicitly opted out of the Docker-only rule: `make run`, or
`make dev` with [cargo-watch](https://github.com/watchexec/cargo-watch) for hot
reload (`make setup` installs it).
