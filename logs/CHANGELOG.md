
---

## [Unreleased] - 2026-12-20 - Expo SDK 58, phone sign-in pack, three phone recipes

- **Changed:** `mobile/expo` is on Expo SDK 58 (expo ~58.1.4, React Native 0.88, React 19.3), keeps its data on the phone (expo-sqlite), and its `dev` script is `expo start --port 8081`. `app.json` takes its name and slug from `{{PROJECT_SLUG}}` and its Android package id from `{{PROJECT_DB_SNAKE}}`. The template's Explore and Settings tabs are gone.
- **Added:** `mobile/expo-api-client`: an Expo app that signs in against the Express API (bearer access token, rotating refresh token in expo-secure-store, `Stack.Protected` routes). It reads the API address from `EXPO_PUBLIC_API_URL`, which gpp sets to the Mac's Wi-Fi address so a real phone can reach it. Shows the API's validation messages, "At least 8 characters", and "Please sign in again." once; a refresh clears tokens only on 401/403.
- **Fixed:** both Expo packs run under pnpm: they ship `_npmrc` (`node-linker=hoisted`, written as `.npmrc`) and `metro.config.js` (`withNativeWind`). `scripts/check-pack.sh` now also installs with pnpm.
- **Added:** recipes `mobile/expo-sqlite` (phone app, no server), `mobile/expo-express-mysql` (phone app + sign-in API) and `saas/nextjs-expo-express-mysql` (website + phone app + one API). gpp-cli syncs recipes from here as well as packs.
- **Merged:** `feat/expo-sdk58` into `main` (merge commit) on 2026-12-20.

## [Unreleased] - 2026-12-12 - Loopback-only dev servers, .cjs lint

- **Security:** `desktop/electron-next-host` starts the web app with `next dev -H 127.0.0.1` and polls `http://127.0.0.1:<port>/` for readiness, so the hosted web app (and any service keys its server holds) is not reachable from the LAN. The window still loads `http://localhost:<port>`. Test: `webServer.test.ts`.
- **Security:** `web/nextjs-webapp` `dev` script binds `127.0.0.1` (`next dev --turbopack -H 127.0.0.1 -p 3000`). `start` is unchanged (deployments need all interfaces).
- **Fixed:** `web/nextjs-webapp` `eslint.config.mjs` turns off `@typescript-eslint/no-require-imports` for `**/*.cjs`, so `scripts/ensure-port.cjs` lints clean.

## [Unreleased] - 2026-12-12 - nextjs-webapp: NEXT_DIST_DIR, desktop lint ignore, vitest

- **Added:** `web/nextjs-webapp` reads its build folder from `NEXT_DIST_DIR` (default `.next`), so the `desktop/electron-next-host` pack can build it into `.next-desktop` beside the website's `.next`. `eslint.config.mjs` ignores `.next-desktop/**`.
- **Added:** vitest in `web/nextjs-webapp`: `npm test` (`vitest run`), `vitest.config.ts` (jsdom, globals, `@` alias, `src/**/*.test.{ts,tsx}`), `vitest.setup.ts` (jest-dom), Testing Library and user-event, and one example test of `cn` in `src/lib/__tests__/utils.test.ts`. Versions match nteljince's web app.
- **Added:** `web/nextjs-webapp/files/README.md` (the pack had none): getting started, Tests, and the `NEXT_DIST_DIR` note.

## [Unreleased] - 2026-12-07 - gp-youtube

- **Added:** `gp-youtube` in all four WordPress packs (`cms-only`, `cms-ecommerce`, `ecommerce-cms`, `ecommerce-only`). Paste a YouTube URL on a post type another plugin opts in. REST and WPGraphQL return `videoId`, `embedUrl`, `watchUrl`, `thumbnailUrl`, and `valid`. Parser checks: `php tests/parse.test.php` prints `ok`.
- **Merged:** `main` fast-forwarded to `bd7a16c` (includes `52e4260`) and pushed on 2026-12-08.

## [Unreleased] - 2026-12-04 - sanity-dev builds

- **Fixed:** `cms/sanity-dev` lists Sanity Studio's peer dependencies (`react`, `react-dom` ^19, `styled-components` ^6.1.15); `sanity build` failed with "Cannot find module 'react/jsx-runtime'". Removed from `scripts/packs-known-failing.txt`, so CI gates it (13 gated, 25 tracked).

## [Unreleased] - 2026-12-04 - CI checks every Node pack on a fresh copy

- **Added:** `scripts/check-pack.sh <pack>` copies a pack's `files/` to a fresh folder, fills `{{PROJECT_SLUG}}`, `{{GPP_APP_KEY_PREFIX}}` and `{{PROJECT_DB_SNAKE}}`, installs, then runs whichever of lint, type-check, build and test it defines.
- **Added:** `.github/workflows/packs.yml` runs it for every Node pack (38). 12 packs that pass today gate the workflow; the 26 in `scripts/packs-known-failing.txt` run without blocking and say when they start passing.

## [Unreleased] - 2026-12-04 - Express packs: no `any`

- **Changed:** `express`, `express-mysql`, `express-sqlite` middleware is typed: the error handler reads a `HandledError` and builds an `ErrorResponse`, `ApiError.details` is `unknown`, auth uses `jwt.JwtPayload` and narrows caught errors, validation casts to `Request['query']`/`Request['params']`. `@typescript-eslint/no-explicit-any` is now an error. `npm run lint` reports nothing.

## [Unreleased] - 2026-11-24 - Express packs: ESLint config, sqlite listen port

- **Fixed:** `express`, `express-mysql`, `express-sqlite` ship `.eslintrc.cjs`. `npm run lint` used to stop with "ESLint couldn't find a configuration file". It now passes with 0 errors (15 `no-explicit-any` warnings).
- **Fixed:** braces around the `P2002` case in `error-handler.middleware.ts` (`no-case-declarations`), all three packs.
- **Fixed:** `express-sqlite` `npm run build` failed (TS2769): `listen(PORT, HOST, cb)` got `API_PORT` as a string. It is now a number; `API_PORT=0` still means any free port.

## [Unreleased] - 2026-11-30 - headless WordPress address

- **Changed:** `web/nextjs-headless-wp-full` and `web/nextjs-headless-wp-ecommerce` read the WordPress address from `src/lib/wp-origin.ts`. It uses `NEXT_PUBLIC_WP_API_URL`, then `NEXT_PUBLIC_WORDPRESS_URL`, then the GraphQL endpoint's origin. The fallback is `http://localhost:8081`, the CMS pack's `WP_PORT` default, instead of 8080. `API_CONFIG`, WooCommerce, reviews, GraphQL callers, `warm-cache.mjs`, and `images.remotePatterns` use it. The Strapi pack is unchanged.

## [Unreleased] - 2026-11-22 - nextjs-saas-dashboard: GraphQL README

- **Fixed:** the README's GraphQL example no longer calls `graphqlClient.setAuthToken(...)`; the client has had no such method since 0deadb5 (the `/api/graphql` route adds the token on the server).

## [Unreleased] - 2026-11-22 - electron-next-host: theme colours from host.config.json

- **Changed:** the window background and the startup page colours come from an optional `theme` block in `host.config.json` (`background`, `panel`, `text`, `muted`, `accent`, `accentText`, `error`, each `#rrggbb`; keys left out keep the old console defaults in `electron/host/theme.ts`). `main.ts` sets `backgroundColor` from it and passes the colours to the startup page in its query; `startup.js` sets the CSS variables (the page's CSP allows no inline style). A project whose web app has its own palette no longer shows a charcoal startup page. Tests in `config.test.ts`, `theme.test.ts`, `pages.test.ts`; README documents the block.

## [Unreleased] - 2026-11-22 - App display name (web title + desktop menu bar)

- **Fixed:** `web/nextjs-saas-dashboard` site name falls back to `{{PROJECT_SLUG}}` instead of "SaaS Dashboard" (layout.tsx, env.example.txt).
- **Fixed:** `desktop/electron-next-host` sets `productName` to the slug and names the dev Electron.app after it before launch, so the macOS menu bar shows the app's name instead of "Electron". Existing installs sign in once more (userData folder follows productName).

## [Unreleased] - 2026-11-22 - electron-next-host: api port resolved at runtime

- **Changed:** `host.config.json` `api` is now `{ "port", "portEnv"? }` instead of `{ "url" }`. `loadHostConfig` builds `http://localhost:<port>`, with `portEnv` overriding `port` from the process env, then the project root `.env`, same order as `web.portEnv`. An adapter no longer needs to bake a machine's `.env` override into a committed file. Tests added in `config.test.ts`; README updated.

## [Unreleased] - 2026-11-22 - electron-next-host: vitest scope

- **Fixed:** `desktop/electron-next-host` gains `vitest.config.ts` with `include: ['electron/**/*.test.ts']`. gpp scaffolds `logs/log_archive.test.mjs` (a node:test file) into every project, and vitest picked it up and failed with "No test suite found".

## [Unreleased] - 2026-11-22 - electron-next-host: re-review note

- **Changed:** README notes that `up --wait` can fail on a one-shot compose service and to narrow `compose.services`.

## [Unreleased] - 2026-11-22 - electron-next-host: final-review fixes

- **Fixed:** `ports.ts` `isPortFree` now probes the default (dual-stack) host, `0.0.0.0`, `127.0.0.1` and `::1`; on macOS a 127.0.0.1 bind succeeded beside a `next dev` on `::`, so a leftover server went unnoticed. The CORS warning stays on the startup page with **Continue anyway** / **Retry** (new channel `host:continue`; `boot` returns `{ server, corsWarning }` and sends no `ready`). `web.portEnv` is read from the process env, then the project root `.env` (`projectRoot`, else the compose file's folder; tiny parser in `host/dotenv.ts`). `api.corsOrigin` is no longer a config field: it follows the effective web port. Docker runs `up -d --wait --wait-timeout` (`compose.waitTimeoutMs`, default 120000) and names an unhealthy service. `will-redirect` is guarded like `will-navigate` through `navigationAction()`. The website server restarts when it has exited. A second instance now exits before anything starts. Next output is forwarded to the log (`onLine`). Timeouts must be at least 1. Startup page notes the "Open website in browser" rule. `web/nextjs-saas-dashboard` lints ignore `.next-desktop/**`.
- **Removed:** `dist*` scripts, the electron-builder block and the packaging feature line; the README says packaged builds aren't supported in V1.
- **Added:** `host/quit.ts`, `host/ipcGuard.ts` (every IPC handler goes through `guarded`), tests for each, a real-process group-kill test, and a startup page script test. 116 tests.

## [Unreleased] - 2026-11-22 - electron-next-host: window, startup sequence, website menu

- **Added:** `desktop/electron-next-host` `electron/main.ts` (thin wiring) and tested modules: `host/boot.ts` (docker, port, web, cors, ready events; Docker, busy-port, web-exit and timeout messages; CORS is a warning), `host/navigation.ts` (`isPageUrl`), `host/session.ts` (one boot at a time, event replay, reopen only boots when the server stopped), `host/website.ts` ("Open website in browser" starts once, a busy port means already up), `host/servers.ts` (stops every server on quit, including one still starting), `menu.ts` (standard roles plus Open website in browser, Reload page, Show logs). Startup page in `electron/pages/` (CSP `default-src 'self'`, no inline script) with a step list, error text, a monospace output tail and a Sapphire Retry button. New channels `host:startup` and `host:retry`; `host:retry` answers only the startup page, app info and settings only the hosted origin.
- **Changed:** `web.corsTimeoutMs` (default 5000) replaces the CORS module constant. `startWebServer` gains `onStarting` and `WebServer.isRunning()`. `compose.ts` gains `execRun`. `ipc/validate.ts` drops the `app://` helpers and gains `isStartupUrl`. README updated.

## [Unreleased] - 2026-11-22 - electron-next-host: CORS check

- **Added:** `desktop/electron-next-host` `electron/host/corsCheck.ts` (`checkCors`): an OPTIONS preflight with `Origin` and `Access-Control-Request-Method: GET`, ok when `access-control-allow-origin` is the origin or `*`; otherwise a message naming `CORS_ORIGINS`, or "isn't answering" when unreachable (5 s abort). 4 tests.

## [Unreleased] - 2026-11-22 - electron-next-host: docker, port and web server

- **Added:** `desktop/electron-next-host` `electron/host/ports.ts` (`isPortFree`), `compose.ts` (`composeUp`, `DockerNotRunningError`, `Run`) and `webServer.ts` (`startWebServer`, `webServerEnv`, `killProcessGroup`, `WebServerExitedError` with the last 20 output lines, `WebServerTimeoutError`). The server runs `next dev` in its own process group; `stop()` sends SIGTERM then SIGKILL after `stopGraceMs`. Spawn, fetch and kill are injected. 11 new tests.

## [Unreleased] - 2026-11-22 - desktop/electron-next-host pack

- **Added:** `desktop/electron-next-host` (requires `web`): the `desktop/electron` shell without the Vite renderer, to host a sibling Next.js app. Keeps the sandbox, context isolation, single-instance and IPC-validation pieces (`preload.cts`, `electron/ipc/*` and tests, settings handlers). New `host.config.json` and `electron/host/config.ts` (`loadHostConfig`, `HostConfigError`): paths resolve against the config folder, `env[web.portEnv]` overrides the port, timeouts default to 120000 / 5000 ms. 8 tests. No `main.ts` yet and no auto-update. Listed in README.

## [Unreleased] - 2026-11-22 - SaaS dashboard: a second dev server

- **Changed:** `web/nextjs-saas-dashboard` `next.config.ts` reads `distDir` from `NEXT_DIST_DIR` (default `.next`), so a desktop app can run its own dev server beside the website. `/.next-desktop/` is in `_gitignore` and its type folders are in `tsconfig.json` `include`.

## 2026-11-22 — Gift offer funnel merged to main

- `feature/gift-offer-funnel` fast-forwarded to `main` and pushed (deploy order: gpp-templates → gpp-cli → grasshopperpebbles-com → quantacular → broadkast); branch deleted.

## [Unreleased] - 2026-11-22 - Thank-you page final-review fixes

- **Changed:** `broadkast-gifts.ts` maps the API's new 409 `SURVEY_QUESTIONS_CHANGED` (questions edited after the page loaded) to `SURVEY_CHANGED`, so the survey no longer says "Your answers are saved" when nothing was saved. 1 new test.

## [Unreleased] - 2026-11-22 - Broadkast thank-you page

- **Added:** `web/nextjs-headless-wp-full` page `gift/[keyword]/thanks` (offer card, survey, kit waitlist, fresh-link button; `referrer: no-referrer`), its four same-origin proxy routes (`api/gift/thanks/{survey,waitlist,checkout}`, `api/gift/download-resend`), and `cleanAnswers` / `unansweredQuestions` in `broadkast-gifts.ts` (2 new tests).
- **Changed:** the parsed POST body in `broadkast-gifts.ts` is typed, no `any`.

## [Unreleased] - 2026-11-22 - Broadkast thank-you page client

- **Added:** `web/nextjs-headless-wp-full` `src/lib/broadkast-gifts.ts`: `fetchThanks`, `sendSurvey`, `joinKitWaitlist`, `startGuideCheckout` (accepts only an `https://` URL), `resendGuideLink`, `readThanksParams`, `formatPrice` and the thank-you copy constants. 15 new tests.

## [Unreleased] - 2026-11-20 - Source of truth for the packs gpp-cli bundles

- **Changed:** this repo is now the only place the packs, `recipes/` and WordPress plugin files that gpp-cli bundles are edited; gpp-cli copies them from a pinned commit (`npm run templates:sync`, gpp-cli v0.9.131). CLAUDE.md (the rule, flipped from "gpp-cli is the source of truth") and a README section.
- **Added:** `cms/headless-site-options.php` (was only in gpp-cli).
- **Removed:** `gpp/` (AI-instruction files) and `templates/baas/` (Firebase and Supabase Docker files): gpp-cli's internals, which only gpp-cli reads; its copies were newer except `gpp-ai.json`'s `video` entry, now in gpp-cli.

## [Unreleased] - 2026-11-20 - Packs on zod 4

- **Changed:** `api/express`, `api/express-mysql` and `web/nextjs-webapp` use zod `^4.6.7` (were zod 3); the headless WordPress, Strapi and SaaS dashboard packs go from `^4.1.8` to `^4.6.7` (GHSA-mrhx-c7xc-m3w5). `web/nextjs-webapp` `@hookform/resolvers` is `^5.2.2`.
- **Fixed:** the express validation middlewares read `ZodError.errors` (gone in zod 4, so bad input was a 500); they read `.issues` and type schemas as `ZodType`. Same change in gpp-cli v0.9.127.

## [Unreleased] - 2026-11-15 - Pack dot-files stored as `_gitignore` / `_npmignore`

- **Changed:** Every pack `files/.gitignore` (31 packs) is now `files/_gitignore`, and `add-ons/npm-package/api/express/.npmignore` is now `_npmignore`. npm strips nested `.gitignore` and `.npmignore` files from the published gpp-cli package, so the bundled copies were lost. gpp-cli v0.9.110 writes them into projects as `.gitignore` and `.npmignore`. The README's Template Structure section documents the convention. Same renames in gpp-cli's bundled `templates/`.

## [Unreleased] - 2026-11-13 - Express refresh reuse grace window

- **Added:** `api/express` and `api/express-mysql`: a refresh token replaced within `REFRESH_TOKEN_REUSE_GRACE_SECONDS` (default 30, `0` turns it off), whose replacement has not been used, gets another new pair in the same login instead of ending it. Reuse after the window, or after the replacement was used, still ends the login. Logged-out tokens get no grace. Documented in each README, `.env.example`, and `env.example.txt`.
- **Changed:** The admin dashboard's `api-token.ts` comment says that renewals across several servers rely on that window.

## [Unreleased] - 2026-11-13 - Admin dashboard renews the API token

**Status:** COMPLETED

- `web/nextjs-admin-dashboard`: the session kept the API access token for 30 days but dropped the refresh token, so every API call failed once the access token expired (1 hour on the Express template). Sign-in now keeps `refresh_token`. The jwt callback and `src/lib/forward.ts` renew the token at `<API_URL>/auth/refresh` in its last minute, and the forwarder writes the renewed session cookie. New `src/lib/api-token.ts` makes requests that carry the same expired session share one refresh, because the Express template revokes the whole login when a refresh token is presented twice.

## [Unreleased] - 2026-11-13 - Admin dashboard login, user route, and dev port

**Status:** COMPLETED

- `web/nextjs-admin-dashboard`: the first sign-in no longer calls NextAuth `update()` and signs the user out when that call is empty. `authorize()` still rejects a non-admin. The stock user page calls `/api/v1/users`, and `src/app/api/v1/[...path]` forwards that to `<API_URL>/<path>`.
- `npm run dev` (`scripts/dev.cjs`) checks the listen port, writes a real `NEXTAUTH_SECRET` into `.env.local` when the value is missing or a placeholder, and sets `NEXTAUTH_URL` to the port Next binds. Default port stays 3000. `PORT=3013` uses 3013 for the server and the cookie.
- `nextjs-webapp`, `nextjs-saas-dashboard`, and `nextjs-app-landing` check that port 3000 is free before `next dev` (`scripts/ensure-port.cjs`). Same copies of webapp and saas-dashboard are in gpp-cli.

## [Unreleased] - 2026-11-13 - Rank Math setup skips registration and turns breadcrumbs on

**Status:** COMPLETED

- `add-ons/seo/rank-math`: `seo-rank-math-setup.sh` sets `rank_math_registration_skip=1` and `general.breadcrumbs=on`. Without them the WPGraphQL `seo` field errors, or a query that selects `breadcrumbs` fails. The guide tells you to edit the query the post page's `generateMetadata` calls (`lib/graphql.ts`, or a content source such as `src/content/sources/wordpress.ts`). Same files in gpp-cli. The gitignore negation that commits REST Meta for Rank Math lives in the gpp-cli command.

## [Unreleased] - 2026-10-30 - SaaS dashboard and webapp packs keep the API token on the server

**Status:** COMPLETED

- `web/nextjs-saas-dashboard`, `web/nextjs-webapp` security: the session callback no longer copies the API token into `session.accessToken`. New `src/app/api/backend/[...path]` forwards same-origin calls to `API_URL` with the token read on the server (signed-out calls such as register go without one); `apiClient` (and saas-dashboard's `graphqlClient`, via `/api/graphql`) call this origin. The shared `src/lib/forward.ts` (identical in all three NextAuth packs) refuses cross-origin writes and `.`/`..` path segments; the admin pack's forwarder now uses it with `requireAdmin`.
- Both packs typecheck, lint (0 errors) and build on a clean install: saas-dashboard had 9 type errors and 3 lint errors, webapp 3 type errors, a lint error and a missing `tailwindcss-animate`.
- `add-ons/auth-flows`: `VerifyEmailBanner` reads the token from the session cookie on the server and takes only `email`.
- Same changes in gpp-cli's bundled copies (0.9.106).

## [Unreleased] - 2026-10-29 - Admin dashboard pack: token kept on the server, builds clean

**Status:** COMPLETED

- `web/nextjs-admin-dashboard` security: the NextAuth session callback copied the API token into `session.accessToken`, which every script on the page can read (`/api/auth/session`, `useSession`), and `AuthContext` handed it to the browser API and GraphQL clients. The token now stays in the encrypted, HTTP-only session cookie. New `src/app/api/admin/[...path]` forwards same-origin calls to `API_URL/admin/...` with the token, read on the server (`src/lib/forward.ts`); writes need the app's own `Origin`; browser cookies are not sent upstream and only safe response headers come back. `src/app/api/graphql` does the same for `GRAPHQL_ENDPOINT`. `apiClient` and `graphqlClient` call this origin; `setApiAccessToken` and `setAuthToken` are gone. Template pages call `/api/admin/stats` and `/api/admin/users` (the paths `gpp admin generate-crud` pages already use).
- `web/nextjs-admin-dashboard` build: 14 type errors fixed (`CardDescription`, button size `icon`, missing `debounce` → `useDebouncedCallback`, `@radix-ui/react-switch` dependency, React 19 `useRef`, `HeadersInit`, untyped stats); 7 lint errors fixed (`any`, empty interfaces, setState in an effect in `usePagination`). One lint warning left (`use-toast` `actionTypes`).
- `env.example.txt`, README: `API_URL` is server-only; `NEXT_PUBLIC_API_BASE_URL` and `NEXT_PUBLIC_GRAPHQL_ENDPOINT` are still read as fallbacks.

## [Unreleased] - 2026-10-26 - Electron app://, Express auth, Stripe and auth-flows add-ons, web sign-in

**Status:** COMPLETED

- `desktop/electron`: the built renderer loads from `app://bundle` (privileged scheme, `protocol.handle`, path traversal refused), so API requests carry `Origin: app://bundle`; `isAppUrl` and the navigation guard follow it. APIs allow `app://bundle`, never `null` (FastAPI comments updated).
- `api/express`, `api/express-mysql`: `role` (user/admin) with admin-only user list, view of others and `POST /users`; `set-role` script for the first admin; refresh tokens stored hashed, rotated, revocable (`POST /auth/logout`), reuse revokes the login's family under a row lock (`refresh_token_families`), retried on deadlock. Migrations for Postgres and MySQL; tests 84 per pack.
- `add-ons/stripe`: `POST /stripe/checkout-session` for FastAPI and Express (price and redirect-origin allowlists), Electron main gets the build-time `VITE_API_BASE_URL`, env vars keyed by platform (no secrets for desktop apps), Express client moved under `src/`.
- `add-ons/auth-flows`: rebuilt on the API packs' own register/login (verify-email, resend, forgot/reset, verification-status; hashed single-use tokens; Alembic and Prisma migrations; console email in development); the Tauri client reads both packs' responses.
- `web/nextjs-saas-dashboard`, `nextjs-admin-dashboard`, `nextjs-webapp`: NextAuth sign-in loads the user from `/auth/me` (it read a `user` neither API returns). `web/sveltekit-*-dashboard`: `VITE_API_URL` is used (API status badge).

## [Unreleased] - 2026-10-26 - Tauri and Chrome MV3 packs install, build and run

**Status:** COMPLETED

- `desktop/tauri`: `cargo check` failed (keyring 2 has no `delete_credential`; the icons `tauri.conf.json` lists were missing) and type-check failed (`process.env.HOME`). Now Tauri 2.12, keyring 3 with the OS-store features (same line as gpp-cli's auth-flows add-on), placeholder icons, Tauri 2 `TAURI_ENV_*` in `vite.config.ts`, Vite 6, React 18.3, `pnpm.onlyBuiltDependencies`, `type-check` / `test` (cargo test) / `lint:rust` (clippy) scripts. Security: a CSP (was `null`) and devCsp, a `core:default`-only capability, unused shell/fs/dialog plugins (configured with Tauri 1 keys) removed, file commands confined to the app data folder, `run_command` limited to an allowlist (`gpp`), keychain entries scoped to the app identifier. Names from `{{PROJECT_SLUG}}`.
- `extension/chrome-mv3`: type-check failed (3 unused symbols) and the manifest's icons were missing. Now CRXJS 3.0, Vite 6, vitest, `.nvmrc` 22, pnpm. Permissions cut to `storage` (dropped `tabs`, `scripting`, all-site `host_permissions`), explicit `extension_pages` CSP, service worker checks message type and sender (`src/shared/messages.ts`, 5 tests), tab-URL logger removed. Names from `{{PROJECT_SLUG}}`.

## [Unreleased] - 2026-10-26 - Go pack: Postgres data layer

**Status:** COMPLETED

- `api/go-http` (not bundled in gpp-cli): `item.PostgresStore` on pgx v5 (`pgxpool`) when `DATABASE_URL` is set, in-memory store (with a warning) when not. Embedded SQL migrations (`internal/db/migrations`) applied on startup, recorded in `schema_migrations`, under an advisory lock. Startup retries the connection for 30 s, then exits instead of falling back to memory; the pool closes after HTTP shutdown.
- `item.Store` methods take a context and return errors (`item.ErrNotFound` → 404, timeout → 503, other → 500 with a fixed message); `DATABASE_QUERY_TIMEOUT` (5s). New `GET /ready` (and `/api/v1/ready`) pings Postgres (503 when down); `/health` and `server -healthcheck` stay liveness-only.
- Tests: one store contract for both stores; Postgres, migration and connect tests skip unless `TEST_DATABASE_URL` is set, each in its own schema; `make test-db` runs them on a throwaway `postgres:16-alpine`.

## [Unreleased] - 2026-10-26 - FastAPI pack: Redis is optional at the package level

**Status:** COMPLETED

- `api/fastapi`: `app/core/redis.py` imports `redis.asyncio` only when first used, so the app runs without the package (gpp-cli 0.9.103 removes it from `requirements.txt` when a recipe opts out of Redis); `/health` reports `disabled`. 4 new tests. Identical to gpp-cli's bundled copy.

## [Unreleased] - 2026-10-26 - FastAPI pack: tests isolated from .env, current dependencies

**Status:** COMPLETED

- `api/fastapi` (identical to gpp-cli's bundled copy): tests build their own settings and ignore any `.env` (a fresh `electron-fastapi-postgres` scaffold failed 1 test because the recipe writes the desktop's CORS origins there); all dependencies at current releases (fastapi 0.162, starlette 1.10, pydantic 2.14, pydantic-settings 2.16, SQLAlchemy 2.1.6, uvicorn 0.54, alembic 1.20, asyncpg 0.32, psycopg 3.3); python-jose → PyJWT 2.15, passlib → bcrypt 5 directly (existing `$2a$/$2b$/$2y$` hashes verify); JWTs require `exp`, `sub` and `type`; README/Dockerfile note on adding system packages (ffmpeg example).

## [Unreleased] - 2026-10-26 - Packs synced with gpp-cli's bundled copies

**Status:** COMPLETED

- gpp-cli 0.9.101 checks that every pack it bundles equals this repo's copy (`npm run check:packs`). Synced from gpp-cli: add-ons firebase and supabase (Next 16 `proxy.ts` replaces `middleware.ts`), stripe (no secrets in desktop apps; `desktop-electron/lib/stripe.ts` removed), rate-limit (`api-express/rateLimit.ts`), auth-flows reset-password Suspense fix, video/remotion type fix, web/nextjs-devtool-site's API-in-Docker note.
- cms/strapi-dev: removed leftover `TEST_*.md` and `USAGE.md`; cms/strapi-only: removed `PLUGINS.md`/`PLUGINS_SUMMARY.md` and rewrote the README, which advertised about 10 plugins while the pack ships GraphQL and users-permissions.

## [Unreleased] - 2026-10-26 - Express and Go packs: Docker, tests, security fixes

**Status:** COMPLETED

- `api/express` (now Postgres, was SQLite) and `api/express-mysql`: node:22-slim multi-stage non-root Dockerfile, Prisma migration shipped, CommonJS build, Vitest + Supertest (58 tests each), optional Redis in `/health`. Security: owner-only user PATCH/DELETE, refresh tokens can't authenticate, startup refuses placeholder/short `JWT_SECRET` in production, constant-time login, no 5xx detail outside development, lowercased emails (max 191), passwords 8–72, deleted users lose access, 100 KB body limit. Identical to gpp-cli's bundled copies.
- `api/go-http`: builds again (`go.sum` shipped), Go 1.26 / Alpine 3.22, static non-root binary with a `-healthcheck` flag, httptest tests with `-race`, Start/Shutdown and store races fixed, strict JSON decoding, Redis cache with memory fallback, pack-level `docker-compose.yml` removed (gpp's root compose runs it).

## [Unreleased] - 2026-10-25 - FastAPI pack with Docker, tests, Redis and auth; API + desktop recipe

**Status:** COMPLETED

- `api/fastapi`: merged with gpp-cli's bundled copy (which had auth) into one pack, identical in both repos: auth (register, login, refresh, `/auth/me`, `PATCH /users/me`), non-root Dockerfile + `.dockerignore`, Redis client (`/health` reports `redis: ok | unavailable | disabled`, never fails on it), users migration, pytest (44 tests; SQLite for auth; `requirements-dev.txt`, `pytest.ini`).
- `api/fastapi` fixes: online alembic migrations never ran; comma-separated `CORS_ORIGINS` didn't parse; missing `bcrypt==4.0.1` / `email-validator` pins. Security: refresh tokens no longer authenticate, inactive users are refused, `allow_credentials=False`, startup fails in production with the default `JWT_SECRET`, constant-time login for unknown emails, passwords 8–72.
- `recipes/desktop/electron-fastapi-postgres.yaml` (same as gpp-cli's bundled copy).
- `desktop/electron`: production CSP adds `connect-src` for `VITE_API_BASE_URL` (`config/csp.ts`, tested), warns for plain `http` to a remote host; `src/lib/api.ts`; README "Calling an API".
- Repo: root `.gitignore` for `.env` and `.DS_Store`; `python/fastapi`'s committed `.env` (admin credentials) and three `.DS_Store` files untracked. The `.env` values remain in git history.

## [Unreleased] - 2026-10-25 - Desktop and extension dev servers get their own ports

**Status:** COMPLETED

- `desktop/electron` 5180 (vite.config, `wait-on`, `VITE_DEV_SERVER_URL`, README), `desktop/tauri` 1420 (vite.config and `tauri.conf.json` devUrl; Tauri's own default), `extension/chrome-mv3` 5190 (dev server and HMR). They all used 5173, which SvelteKit and Strapi's admin keep, so a project with web + desktop couldn't run both. Each README names its port and the files to change together. gpp-cli 0.9.98 lists the ports in its port table.

## [Unreleased] - 2026-10-25 - Electron desktop pack builds, runs and packages

**Status:** COMPLETED

- `desktop/electron`: every script works on a clean install. Before, `build` (no root `index.html`), `build:electron` (TS5096), `type-check`, `lint` (ESLint 9 with `.eslintrc.cjs`, no TS parser) and `vitest` (v4 needs Vite 6) failed, pnpm 10 skipped Electron's binary download, and the built app could not start (ESM main without `"type": "module"`, ESM preload in a sandboxed window, absolute asset paths under `file://`).
- Main + preload build to `dist-electron/` (`main.js` ESM, `preload.cjs` from `preload.cts`); `index.html` at the root; Vite `base: './'`, production CSP injected at build; `pnpm.onlyBuiltDependencies` for electron/esbuild; Vite 6; ESLint 9 flat config with typescript-eslint; `electron-rebuild` → `@electron/rebuild`; unused `electron-debug` and `tsx` dropped.
- Hardening: IPC handlers check the sender frame and validate arguments (`getPath` allow-list, settings keys without `__proto__`/`constructor`), channel names in `electron/ipc/channels.ts` with a test against the preload, external links open in the system browser, in-app navigation blocked, single-instance lock, window shown on `ready-to-show`, dev mode only when not packaged, auto-update only when packaged with a `publish` config, startup errors logged.
- Identity from the project: `name` `{{PROJECT_SLUG}}-desktop`, `appId` `com.{{PROJECT_SLUG}}.desktop`, `productName` `{{PROJECT_SLUG}}` (was `desktop_app` / `com.example.desktop-app` for every app).
- README rewritten to match (its examples called a `window.electronAPI.invoke` that never existed).

## [Unreleased] - 2026-10-19 - Next packs refresh for Next 16

**Status:** COMPLETED (merged 2026-10-19)

- All 13 `web/nextjs-*` packs: `eslint.config.mjs` uses `eslint-config-next/core-web-vitals` + `/typescript` natively (`defineConfig`, `globalIgnores`); lint script `eslint`; `@eslint/eslintrc` dropped; eslint ^9 (landing had ^8, which broke `npm install`; devtool-site had none).
- next, eslint-config-next, @next/mdx 16.1.0 → 16.4.2; exact react/react-dom 19.1.0 → 19.3.1.
- Every `.nvmrc` 20 → 22 (Node 20 EOL 2026-04-30); Strapi Dockerfiles `node:22-alpine` (Strapi 5 allows <=22).

## [Unreleased] - 2026-04-08 - Log verification and push

**Status:** COMPLETED

Reviewed **CHANGELOG**, **DEVELOPMENT**, **TODO**, and **STRATEGY_NOTES** for the Strapi/CMS/API template parity slice; committed and pushed to **`origin/main`**.

## [Unreleased] - 2026-04-08 - Project slug naming (Strapi compose + env)

**Status:** COMPLETED

Aligned **Strapi** Docker templates with **WordPress CMS**: **`docker-compose.yml`** uses **`${PROJECT_SLUG}`** only for compose project **`name`**, **`container_name`**, and image tags (removed **`:-strapi`** / **`:-strapi-dev`**). **`cms/strapi-dev`** `env/.env.example` uses **`{{PROJECT_SLUG}}`** with guidance to avoid tutorial slugs; **`setup.sh`** requires **`PROJECT_SLUG`** (export or `.env`) instead of defaulting to `strapi-dev`. Sibling **`gpp-cli`** bundles the same files.

### Files modified
- `cms/strapi-only/files/docker-compose.yml`
- `cms/strapi-dev/files/docker-compose.yml`
- `cms/strapi-dev/files/env/.env.example`
- `cms/strapi-dev/files/setup.sh`

### Rationale
- No generic Docker identity when **`PROJECT_SLUG`** is unset; slug comes from **`gpp init` / recipe apply**, matching the WordPress CMS variants.

## [Unreleased] - 2026-04-08 - Express + MySQL API template and Next.js SaaS recipe

**Status:** COMPLETED

Added **`api/express-mysql`** (Express, TypeScript, Prisma with **MySQL**) and SaaS recipe **`recipes/saas/nextjs-express-mysql.yaml`** (Next.js dashboard + Express API, **`next_to_express`** adapter). Kept in lockstep with **`gpp-cli`** bundled fallbacks and `crossRepoContract` expectations.

### Files added
- `api/express-mysql/` — template tree (`variant.json`, `files/` with Prisma schema, env examples, README)
- `recipes/saas/nextjs-express-mysql.yaml`

### Rationale
- Same recipe and pack IDs as `gpp-cli` so offline bundle, init flows, and sibling-repo contract tests stay aligned.

## [Unreleased] - 2026-04-06 - Align FastAPI recipes with current GPP init behavior

**Status:** COMPLETED

Updated the FastAPI-backed recipes so they match the current GPP adapter and template naming:

### Files modified
- `recipes/saas/nextjs-fastapi-postgres.yaml`
  - changed `pack: python/fastapi` to `pack: api/fastapi`
  - changed adapter ID from `nextjs-to-fastapi` to `next_to_fastapi`
- `recipes/mobile/flutter-fastapi.yaml`
  - changed `pack: python/fastapi` to `pack: api/fastapi`

### Rationale
- recipe IDs and pack references must match the active adapter registry and bundled template namespace
- keeping `gpp-templates` aligned with `gpp-cli` prevents recipe-init drift between the two repos

## [Unreleased] - 2026-04-04 - Add container_name to backend docker-compose templates

**Status:** COMPLETED

Added `container_name` using `${PROJECT_SLUG}` prefix to all backend templates that were missing it. Without explicit container names, Docker Desktop shows bare generic names like `redis`, `db`, `phpmyadmin` — impossible to distinguish across projects.

### Files modified
- `python/fastapi/files/docker-compose.yml` — Added container_name to db, api, redis services
- `api/go-http/files/docker-compose.yml` — Added container_name to api, db services
- `api/rust-axum/files/docker-compose.yml` — Added container_name to api, db services
- `worker/celery-python/files/docker-compose.yml` — Added container_name to redis, worker, beat, flower services
- `worker/rust-tokio/files/docker-compose.yml` — Added container_name to worker, redis services

---

## [Unreleased] - 2026-04-04 - SaaS dashboard: feature-flagged team/billing

**Status:** COMPLETED

Added feature flags to the `nextjs-saas-dashboard` template so team management and billing are opt-in (off by default). Restructured authenticated pages into a `(dashboard)` route group with a shared layout that handles auth guards and sidebar navigation.

### Files modified
- `web/nextjs-saas-dashboard/files/src/lib/config.ts` — Added `teams` and `billing` feature flags
- `web/nextjs-saas-dashboard/files/env.example.txt` — Added `NEXT_PUBLIC_ENABLE_TEAMS=false` and `NEXT_PUBLIC_ENABLE_BILLING=false`
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/layout.tsx` — New route group layout with auth guard and conditional sidebar nav
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/admin/team/page.tsx` — Feature-gated behind `NEXT_PUBLIC_ENABLE_TEAMS`
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/admin/billing/page.tsx` — Feature-gated behind `NEXT_PUBLIC_ENABLE_BILLING`
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/dashboard/page.tsx` — Simplified (auth handled by layout)
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/settings/page.tsx` — Simplified (auth handled by layout)
- `web/nextjs-saas-dashboard/files/src/app/(dashboard)/settings/profile/page.tsx` — Simplified (auth handled by layout)
- `web/nextjs-saas-dashboard/variant.json` — Added `optIn` features/routes sections

---

## [Unreleased] - 2026-04-02 - Added video platform with remotion variant

**Status:** COMPLETED

Added a new `video` platform type to gpp-templates for programmatic video generation using Remotion (React/TypeScript).

### Files added
- `video/remotion/variant.json` — Template metadata (platform: video, runtime: react)
- `video/remotion/files/package.json` — Remotion 4 + React 19 dependencies
- `video/remotion/files/tsconfig.json` — TypeScript config with path aliases
- `video/remotion/files/remotion.config.ts` — Remotion CLI configuration
- `video/remotion/files/src/index.ts` — Remotion root registration
- `video/remotion/files/src/Root.tsx` — Remotion entry point with CountryComparison composition
- `video/remotion/files/src/compositions/CountryComparison.tsx` — Starter composition: title card + country reveal sequence with spring animations
- `video/remotion/files/src/lib/types.ts` — Shared types (ChannelConfig, VideoData, CountryItem)
- `video/remotion/files/channels/example/config.json` — Example channel configuration (branding, fonts, tags, description template)
- `video/remotion/files/.claude/skills/youtube-channel-analyzer/SKILL.md` — Claude skill for reverse-engineering YouTube channel formulas
- `video/remotion/files/.claude/skills/youtube-channel-analyzer/fetch_channel.py` — Python script to fetch top videos + transcripts via yt-dlp
- `video/remotion/files/.claude/skills/youtube-channel-analyzer/requirements.txt` — yt-dlp + youtube-transcript-api
- `video/remotion/files/.claude/commands/youtube-channel-analyzer.md` — Slash command wiring
- `video/remotion/files/data/.gitkeep` — Video data directory
- `video/remotion/files/output/.gitkeep` — Rendered output directory
- `video/remotion/files/.gitignore` — Ignores node_modules, output MP4s, venv, .env

### Updated
- `gpp/gpp-ai.json` — Registered `video: ["remotion"]` in platforms object

---

## [Unreleased] - 2026-03-04 - Sync hero slider from gpp-cli

**Status:** COMPLETED

Synced hero slider files from gpp-cli for rotating hero images on blog site homepages.

### Files added
- `web/nextjs-headless-wp-cms/files/src/lib/hero-slides.ts` — WP GraphQL data fetcher
- `web/nextjs-headless-wp-cms/files/src/components/hero-carousel.tsx` — carousel component
- `web/nextjs-headless-wp-ecommerce/files/src/lib/hero-slides.ts`
- `web/nextjs-headless-wp-ecommerce/files/src/components/hero-carousel.tsx`
- `web/nextjs-headless-wp-full/files/src/lib/hero-slides.ts`
- `web/nextjs-headless-wp-full/files/src/components/hero-carousel.tsx`
- `web/nextjs-headless-strapi/files/src/lib/hero-slides.ts`
- `web/nextjs-headless-strapi/files/src/lib/hero-slides-strapi.ts` — Strapi REST data fetcher
- `web/nextjs-headless-strapi/files/src/components/hero-carousel.tsx`
- `cms/strapi-dev/files/src/components/hero/slide.json` — Strapi repeatable component
- `cms/strapi-dev/files/src/api/homepage/content-types/homepage/schema.json` — Strapi single type
- `cms/{cms-only,cms-ecommerce,ecommerce-cms,ecommerce-only}/files/wp-content/plugins/gp-hero-slider/` — WP plugin (CPT + ACF + WPGraphQL)
- `cms/{cms-only,cms-ecommerce,ecommerce-cms,ecommerce-only}/files/wp-content/plugins/gp-featured-items/` — synced from gpp-cli
- `cms/{cms-only,cms-ecommerce,ecommerce-cms,ecommerce-only}/files/wp-content/plugins/gp-headless-config/` — synced from gpp-cli
- `cms/{cms-only,cms-ecommerce,ecommerce-cms,ecommerce-only}/files/wp-content/plugins/gp-most-popular/` — synced from gpp-cli
- `cms/{cms-only,cms-ecommerce,ecommerce-cms,ecommerce-only}/files/wp-content/plugins/gp-social-poster/` — synced from gpp-cli
- `web/sveltekit-headless-wp-{cms,ecommerce,full}/files/src/lib/hero-slides.ts` — SvelteKit WP data fetcher
- `web/sveltekit-headless-strapi/files/src/lib/hero-slides.ts` — SvelteKit WP data fetcher
- `web/sveltekit-headless-strapi/files/src/lib/hero-slides-strapi.ts` — SvelteKit Strapi data fetcher
- `web/sveltekit-headless-wp-{cms,ecommerce,full,strapi}/files/src/lib/components/hero/HeroCarousel.svelte` — Svelte 5 carousel component

---

## [Unreleased] - 2026-02-27 - gpp-cli GitHub repo rename

**Status:** COMPLETED

Renamed the gpp-cli GitHub repository from `grasshopperpebbles/gpp` to `grasshopperpebbles/gpp-cli` to match the package name and local folder. Updated local remote URL.

### Notes
- The repo name `gpp` was incorrect and caused the repo to not appear on GitHub
- Future TODO: rename `gpp-templates` to `gpp-cli-templates` for consistency

---

## [Unreleased] - 2026-02-26 - Fix useSearchParams Suspense boundaries

**Status:** COMPLETED

Wrapped `useSearchParams()` in Suspense boundaries across all verify-email page templates to fix Next.js build failures.

### Files changed
- `add-ons/auth-flows/web/src/app/(auth)/verify-email/page.tsx` — split into inner component + Suspense wrapper
- `web/nextjs-headless-wp-full/files/src/app/verify-email/page.tsx` — same pattern (Card/shadcn variant)
- `web/nextjs-headless-wp-ecommerce/files/src/app/verify-email/page.tsx` — same
- `web/nextjs-headless-wp-cms/files/src/app/verify-email/page.tsx` — same
- `web/nextjs-headless-strapi/files/src/app/verify-email/page.tsx` — same

### Notes
- Reset-password pages already had Suspense boundaries; no changes needed
- CMS page templates already had proper null-checking; no changes needed
- Synced from same fix applied in gpp-cli and expatmusings

---

## [Unreleased] - 2026-02-25 - Full template sync from gpp-cli

**Status:** COMPLETED

Brought gpp-templates in sync with gpp-cli so both repositories have a complete, consistent set of templates. Add-ons and missing platform/shared templates were copied from gpp-cli.

### Add-ons added
- app-landing, appstore-content, firebase, npm-package, rate-limit, redis-cache, search, strapi-plugin, supabase
- auth-flows: web, api-express, api-fastapi synced from gpp-cli; desktop-tauri preserved (gpp-templates-only)

### Platform templates added
- **api:** express, fastapi (gpp-templates already had go-http, rust-axum)
- **web:** nextjs-webapp, nextjs-devtool-site
- **mobile:** expo (gpp-templates already had flutter-api-client, flutter-standalone)

### Shared assets added
- **gpp:** gpp-ai.md, gpp-ai.json, CONVENTIONS.md
- **logs:** Logging system template (archive_logs.mjs, ensure_log_capacity.mjs, PROJECT_LOGGING_SYSTEM.md, etc.)

### Notes
- Pre-existing changes in api/go-http, api/rust-axum, python/fastapi (cache-related) were left as-is.
- This repo is the extended template source for `gpp template install` and recipes; gpp-cli bundles a minimal set.

---
