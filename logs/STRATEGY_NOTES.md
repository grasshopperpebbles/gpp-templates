
---

## A pack must pass under the installer the desktop app uses (2026-12-20)

- npm hoists everything, so a pack can pass check-pack with npm and still fail when the desktop app installs it with pnpm. check-pack now installs with both. Packs that need hoisting ship `_npmrc` rather than relying on the user's pnpm settings.
- Recipes are source here, like packs. gpp-cli copies them with `templates:sync`; editing gpp-cli's copy is lost on the next sync.

## A web pack that a desktop host can run carries the host's hooks (2026-12-12)

- The `electron-next-host` pack needs the web app to build into a folder of its own and lint to ignore it. Putting `NEXT_DIST_DIR` and the ignore in the web pack means every new project gets them, instead of each project patching its copy as nteljince did. Started with `web/nextjs-webapp`; the other Next packs get the same when a project hosts one.

## A YouTube URL is a field, not a post type (2026-12-07)

- The reusable piece is parsing a pasted URL into id, embed, watch, and thumbnail, then hanging that on whatever post type asks for it. The map (film plus interactive route) stays in the site. One featured video in site settings does not cover a video per route.
- The branch was merged when asked: `main` is `bd7a16c` as of 2026-12-08, so `52e4260` is on this repo's `main` and gpp-cli's pin check can accept it.

## List a framework's peers as dependencies (2026-12-04)

- A pack should install and build on its own; relying on npm's peer auto-install left sanity-dev unable to resolve React. Packs list the peers their framework needs directly, as the framework's own starter does.

## Gate what passes, track the rest (2026-12-04)

- Turning on a check that 26 of 38 packs fail would leave CI red and ignored. The 12 passing packs gate now, so they can't regress; the 26 run in the open as known failures and move to gated one at a time as they're fixed. The list is the backlog.

## `unknown` and narrow, not `any`, in pack code (2026-12-04)

- Pack code is what new projects copy, so a lint rule the pack only warns about teaches projects to ignore it. The Express packs now type their middleware and make `no-explicit-any` an error.

## Pack scripts must run on a fresh copy (2026-11-24)

- A pack's `lint`, `build` and `test` scripts are part of what it ships. The Express packs shipped a `lint` with no config and a sqlite build that failed, and nobody noticed: CI swallows lint, and nothing built a fresh copy. Check a changed pack by installing its `files/` in a scratch folder and running every script.

## Headless WordPress address comes from env (2026-11-30)

- One helper in the two WordPress web packs. Fallback port is 8081 because that is the CMS compose default. 8080 was the old template guess and misses a default shop.
- Prefer `NEXT_PUBLIC_WORDPRESS_URL`, which the adapter already writes, ahead of inventing a second origin. `NEXT_PUBLIC_WP_API_URL` still wins when it is set, because it carries a subdirectory path.
- Do not copy a site's CSP port list into the pack. expatmusings added 8080–8084 locally. The pack middleware allows `https:` images and proxies the rest through `next/image`.

## Packs scope their own test runner (2026-11-22)

- gpp scaffolds files into every project (e.g. `logs/log_archive.test.mjs`) that a pack's default test glob can pick up. A pack that runs vitest pins `include` to its own source.

## gpp-cli bundles a pinned copy of this repo (2026-11-20)

- The packs gpp-cli ships are edited here only; gpp-cli copies them from a pinned commit and rejects hand edits, so the two repos can't drift. Adding a template here never needs a gpp-cli change.

## Packs share one zod major (2026-11-20)

- All packs that use zod are on zod 4 with the same floor, so add-ons and generated code (`gpp admin generate-crud`) target one API.

## Pack dot-files are stored as `_gitignore` / `_npmignore` (2026-11-15)

**Decision:** Packs store `.gitignore` as `_gitignore` and `.npmignore` as `_npmignore`; gpp-cli renames them when it writes a project (the create-vite convention).

**Rationale:** npm always drops nested `.gitignore` and `.npmignore` from a published package, even when `files` names them, and a nested `.npmignore` hides its siblings. Both repos must hold identical trees for the drift check. Cost: gpp-cli older than v0.9.110 installing packs from this repo writes a literal `_gitignore`.

## Refresh reuse grace window instead of a shared store (2026-11-13)

**Decision:** The Express API templates handle simultaneous refreshes with a 30-second grace window. The admin dashboard needs no shared store to run on several servers.

**Rationale:** One place, the API, covers every client and server count. Requiring the replacement to be unused keeps replay detection for an old token once the login has moved on. Cost: a racing server's extra token stays valid until it expires or the login is revoked.

## Admin dashboard renews the API token on the server (2026-11-13)

**Decision:** The refresh token stays in the encrypted session cookie next to the access token. The server renews it shortly before expiry; the browser never sees either token.

**Rationale:** The session lasts 30 days and the API token 1 hour. The Express template's refresh tokens are single-use with reuse detection, so concurrent renewals must share one exchange. Several server instances would need a shared store for that; a single instance does not.

## Admin dashboard session matches the port Next binds (2026-11-13)

**Decision:** The admin pack does not call NextAuth `update()` to judge the first sign-in. The dev script writes `NEXTAUTH_SECRET` into `.env.local` and sets `NEXTAUTH_URL` to the port Next binds. The default stays 3000. Account users are fetched at `/api/v1/users`.

**Rationale:** `update()` is empty until a session already exists, so a successful login was signed out. NextAuth assumes `http://localhost:3000` when `NEXTAUTH_URL` is unset, and the cookie cannot be read from another port. The gpp-cli command that registers `platforms.admin` is recorded there.

## Rank Math add-on: two settings and the live query (2026-11-13)

**Decision:** The bundled SEO add-on sets `rank_math_registration_skip` and `general.breadcrumbs` in `seo-rank-math-setup.sh`, and the guide names the query the post page's `generateMetadata` calls. These two files stay identical to gpp-cli. Tracking `rest-meta-for-rank-math` in git is a gpp-cli command behavior, not a pack file.

**Rationale:** The GP run showed the `seo` field errors without the registration skip, and `breadcrumbs` is absent from the schema until that module is on. GP's article pages do not fetch through `lib/graphql.ts`.

## Web packs keep API tokens on the server (2026-10-29)

**Decision:** a Next pack that signs in with NextAuth keeps the API token in the JWT cookie only. The session callback never exposes it, and browser code calls same-origin routes that add it on the server and refuse cross-origin writes. Applied to `nextjs-admin-dashboard` (2026-10-29), `nextjs-saas-dashboard` and `nextjs-webapp` (2026-10-30), with one shared `src/lib/forward.ts`.

**Rationale:** any script injected into a page (an XSS, a compromised dependency) could read `session.accessToken` and call the API directly, for as long as the token lives. An admin app is the worst place for that. The same-origin forwarder also matches what `gpp admin generate-crud` pages already call (`/api/admin/<model>`).

## Tauri pack: no AppManifest command list while add-ons register commands (2026-10-26)

**Decision:** `desktop/tauri` keeps `tauri_build::build()` and a `core:default` capability; its IPC commands enforce their own limits (app data folder only, program allowlist, app-scoped keychain). No `AppManifest::commands` list.

**Rationale:** with that list Tauri refuses every app command the capability doesn't grant, and gpp-cli's auth-flows add-on registers `auth::*` commands without editing `build.rs` or the capability, so they would fail at runtime. Revisit if the add-on learns to add its commands there.

## Go pack: a set DATABASE_URL must work; /health stays liveness (2026-10-26)

**Decision:** with `DATABASE_URL` set the Go API fails startup if Postgres stays unreachable, instead of falling back to memory; readiness is a separate `/ready`, and the compose healthcheck keeps probing `/health`. Migrations are embedded SQL files with a small runner, not a framework.

**Rationale:** a silent memory fallback loses writes. The server listens only after connecting and migrating, so compose's healthy state already means the data layer came up, while a later DB blip doesn't mark the API unhealthy. One table doesn't justify goose/golang-migrate; the README points to them.

## Change a bundled pack in both repos (2026-10-26)

**Decision:** packs that gpp-cli also bundles are changed in both repos in the same session; gpp-cli's `npm run check:packs` fails on any difference.

**Rationale:** 11 shared packs had drifted, including a security fix only in gpp-cli's copy.

## Server packs: Docker, tests and Redis included; bundled copies stay identical (2026-10-25)

**Decision (operator):** server packs ship a Dockerfile, a test setup and Redis wired in (operator uses Redis in most projects; recipes opt out). A pack also bundled in gpp-cli must be byte-identical to this repo's copy.

**Rationale:** gpp's rule is backends in Docker and test-first work; the bundled FastAPI copy had auth and this one didn't, so results depended on the machine.

## Each dev server gets its own default port (2026-10-25)

**Decision:** packs that run a dev server get a default port no other pack or gpp-cli `variantMetadata` entry uses, and gpp-cli records it in `variantMetadata` so the generated port table shows it. Electron 5180, Tauri 1420, chrome-mv3 5190.

**Rationale:** Vite's default 5173 everywhere meant two apps in one project couldn't run together, and Electron's `strictPort` made it a hard failure.

## Electron pack: ESM main, CommonJS preload, verified by running it (2026-10-25)

**Decision:** The Electron pack keeps an ESM main process (`"type": "module"`, NodeNext) with the preload as `.cts` → `preload.cjs`, since Electron requires CommonJS for sandboxed preloads. Renderer access goes only through named preload calls whose handlers check the sender and validate arguments. App identity comes from `{{PROJECT_SLUG}}`. A desktop pack counts as working only after install, build, type-check, lint, tests, an in-Electron run and an `electron-builder` package.

**Rationale:** the pack had never been run: every script failed and the app couldn't start, yet its README and variant.json claimed security best practices. ESM main matches electron-store 10 (ESM-only). broadkast's shell shows the IPC pattern holds up in a real app.

## Next packs: native eslint flat config, Node 22 (2026-10-19)

**Decision:** Next packs use `eslint-config-next`'s native flat exports and the script `eslint`; no `FlatCompat`, no `next lint`. `.nvmrc` follows the active LTS (22), the same as gpp-cli `DEFAULT_NODE_VERSION`.

**Rationale:** FlatCompat crashes under eslint-config-next 16, and Next 16 removed `next lint`, so lint was silently broken in every pack. Pack verification must include a clean install, lint and build; most packs don't build today, and nobody noticed because nothing checks them.

## Docker `PROJECT_SLUG` must not use tutorial defaults on CMS/Strapi project identity (2026-04-08)

**Decision:** For **WordPress CMS** and **Strapi** templates, compose **`name`**, **`container_name`** (and Strapi **image** tags derived from the slug) use **`${PROJECT_SLUG}`** with **no** default such as **`:-strapi`** or **`:-headless`**. **`PROJECT_SLUG`** is set by **`gpp init` / recipe apply** or must be provided manually.

**Rationale:** Shell defaults produce duplicate container/volume names across unrelated checkouts and invite tutorial copy-paste. Strapi is now consistent with the WordPress CMS variants.

## Docker container naming convention (2026-04-04)

**Decision:** All backend docker-compose templates must set `container_name: ${PROJECT_SLUG}-<service>` (or the same pattern with a **required** `PROJECT_SLUG`) on every service. Optional **`${PROJECT_SLUG:-<default>}`** is **not** used for CMS/Strapi project identity (see 2026-04-08 note above). For other backends where a tiny default is still acceptable, prefer explicit `container_name` with `${PROJECT_SLUG}` once the project defines it.

**Rationale:** Without explicit container names, Docker uses bare service names (`redis`, `db`) which collide across projects and are unidentifiable in Docker Desktop. Commented-out optional services should also include the pattern so it is correct when uncommented.

---

## Feature flags for opt-in template features (2026-04-04)

**Decision:** Multi-tenant features (team management, billing) in the `nextjs-saas-dashboard` template are controlled by runtime env vars (`NEXT_PUBLIC_ENABLE_TEAMS`, `NEXT_PUBLIC_ENABLE_BILLING`), defaulting to `false`. All code is scaffolded but dormant until the user sets the flag to `true`.

**Rationale:** Runtime flags (vs build-time scaffolder exclusion) mean users can enable features by flipping an env var without re-scaffolding. The code cost of including dormant features is minimal (two page files + sidebar conditionals). This pattern extends the existing `features` object in `config.ts` that already gates auth and API integration.

---

## Hero slider sync scope (2026-03-04)

**Decision:** Full sync of hero slider to gpp-templates: Next.js web variants, SvelteKit web variants (with Svelte 5 component port), Strapi schemas, and WP plugin to all CMS variants.

**Rationale:** gpp-templates should have feature parity across all variant families. The WP plugin was added to CMS variants under `files/wp-content/plugins/` so it's available when templates are installed. The Svelte carousel uses `$state`/`$effect` runes (Svelte 5), inline SVG chevrons (no lucide dependency), and native `<img>` (no Next.js `Image`), matching the existing SvelteKit template patterns.

---

## Template build resilience (2026-02-26)

**Decision:** All page templates using `useSearchParams()` must wrap the call in a `<Suspense>` boundary.

**Rationale:** Next.js static generation fails if `useSearchParams()` is called without Suspense. This was discovered in expatmusings and traced to GPP templates. The fix was applied across gpp-cli, gpp-templates, and the downstream project.

**Pattern:** Split client pages into an inner content component (calls `useSearchParams()`) and an outer page export that wraps it in `<Suspense fallback={...}>`.

---

## Template sync with gpp-cli (2026-02-25)

**Status:** DONE (one-way sync gpp-cli → gpp-templates)

### Roles of the two repos

- **gpp-cli** bundles a minimal template set in `templates/`; add-on and platform commands read from that bundle.
- **gpp-templates** is the extended template repo for `gpp template install` and for recipes (fetched from GitHub). It should contain the full set so installs and recipe resolution have everything they need.

### Sync performed

All add-ons and missing platform/shared templates were copied from gpp-cli to gpp-templates so both repos are aligned. Add-ons: app-landing, appstore-content, firebase, npm-package, rate-limit, redis-cache, search, strapi-plugin, supabase; auth-flows (web, api-express, api-fastapi) synced while preserving desktop-tauri. Platform: api/express, api/fastapi, web/nextjs-webapp, web/nextjs-devtool-site, mobile/expo. Shared: gpp/, logs/.

### Going forward

- When changing add-ons or shared templates, update both gpp-cli and gpp-templates, or treat gpp-cli as source and periodically sync here.
- If gpp-cli later removes templates from its bundle (per roadmap), gpp-templates will already have the full set for installs.

---
