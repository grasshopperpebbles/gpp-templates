
---

## Session: Expo phone recipes (2026-12-20)

gpp-cli's desktop wizard needed phone apps a non-developer can pick without knowing what a server is. Moved `mobile/expo` to SDK 58 with on-phone storage, added `mobile/expo-api-client` for sign-in against the Express API, and added three recipes. The whole-branch review found the packs could not start under pnpm (the desktop app's installer): NativeWind's `react-native-css-interop` was not resolvable with pnpm's default layout, and there was no `metro.config.js`. Fixed with a hoisted `.npmrc` and the metro config; `check-pack.sh` gained a pnpm pass so this can't return unseen. Both packs pass check-pack with npm and with pnpm. The recipes were first edited in gpp-cli by mistake; they live here and gpp-cli copies them. Branch `feat/expo-sdk58` (f826169..57be146) merged to `main` with a merge commit. Not yet run on a real phone.

## Session: nextjs-webapp desktop prerequisites (2026-12-12)

Thoth's console (Plan D2, task 1) is a `web/nextjs-webapp` app hosted by `desktop/electron-next-host`. The host runs the web app with `NEXT_DIST_DIR=.next-desktop`, and its README says the web app's `next.config` must read it; no web pack did (nteljince patched its own copy). Added that, the matching lint ignore, and vitest, which the pack lacked. Done on branch `feat/thoth-console` in the worktree `~/projects/gpp-templates-thoth-console`; gpp-cli syncs from it in its own `feat/thoth-console` worktree. Checked on a scratch copy of `files/`: before the change `npx vitest run` failed (no tests found); after it, 1 test passes and `tsc --noEmit` is clean. `gpp template validate` VALID (the two `variant.json` warnings were there before). `next build` with `NEXT_DIST_DIR` and `npm run lint` move to the end of the Thoth D2 plan (Les's rule: per task, only the task's own tests). The pack stays in `scripts/packs-known-failing.txt` until that lint run says otherwise.

## Session: gp-youtube on main (2026-12-08)

`main` fast-forwarded from `f6f322d` to `bd7a16c` and pushed. `52e4260` is on `main`, so gpp-cli can open a pull request into its `main` with that pin.

## Session: gp-youtube (2026-12-07)

A route on expatmusings will carry one YouTube film and, later, an interactive map of the same route. The film link is a shared need, so it is a plugin rather than a field on a map post type that does not exist yet. `gp_youtube_from_url()` has no WordPress calls. `gp_youtube_attach()` (or the `gp_youtube_post_types` filter) adds the meta box, post meta, a read-only REST object, and a GraphQL field when WPGraphQL is active. An unrecognized URL is stored and reported `valid: false`. Copied by hand into the four WordPress packs (nothing checks those copies stay identical). `php -l` clean; `php tests/parse.test.php` prints `ok`. Committed as `52e4260` and pushed to `origin/feat/gp-youtube`. `main` received it on 2026-12-08 (`bd7a16c`).

## Session: sanity-dev pack (2026-12-04)

First of the 26 known-failing packs. `sanity@^3` (3.99.0) and `@sanity/vision` declare react/react-dom `^18 || ^19` and styled-components `^6.1.15` as peers; npm 10 installs peers but `sanity build` still could not resolve `react/jsx-runtime` from the studio, so they're now direct dependencies (as Sanity's own starter has them). `scripts/check-pack.sh cms/sanity-dev`: install ok, build ok. gpp-cli doesn't bundle this pack, so no re-sync.

## Session: CI for Node packs (2026-12-04)

Measured first: all 38 Node packs through `check-pack.sh` locally (~5 min, 6 at a time). 11 passed; tauri passed once placeholders were filled. The other 26 fail for pack reasons, not the harness (rerun 3 at a time, same result): npm `edgesOut` crash on install (electron, electron-next-host, chrome-mv3), ERESOLVE peer conflicts (strapi-dev, 3 sveltekit-headless-wp), lint errors (`no-require-imports` in `scripts/ensure-port.cjs`, unused vars, a `.eslintrc` under ESLint 9 in sveltekit), and build errors (missing `tailwindcss-animate`, `@/store/cart` in the WordPress Next packs, sveltekit prerender, sanity `react/jsx-runtime`). Some build errors may come from what gpp adds at scaffold time rather than the pack; check each while fixing it. First CI run: 11 of 12 gated passed; `desktop/tauri` failed only on Linux (`cargo test` needs GTK/WebKit: `glib-2.0` not found), so the workflow installs Tauri's Linux system libraries for that pack. Workflow: a `list` job splits packs into gated and tracked (`comm` against the known-failing list); tracked jobs use job-level `continue-on-error` and post a notice when one passes.

## Session: Express packs without `any` (2026-12-04)

The 14 `no-explicit-any` warnings per pack were all in middleware (error handler 6, auth 4, validation 4); error-handler and validation are identical across the three packs, auth differs only in the sqlite `role: string`. `errorHandler(error: HandledError, …)` keeps the old property reads (all optional fields); the body-parser check guards `type` before `Set.has`. `optionalAuthenticate` reads the token as `JwtPayload` (a string payload becomes `{}`, so no user, same as before). Rule raised to error. Checked on fresh copies in a scratch folder: `npm install`, lint (0 problems), build, `npm test` (90 tests) for all three; `gpp template validate` VALID.

## Session: Express packs ESLint config and sqlite port (2026-11-24)

Found in imajin (express-sqlite). All three Express packs had a `lint` script and ESLint 8 + @typescript-eslint 7 but no config. gpp-cli's generated CI runs `pnpm -r lint || true`, which hid it. `eslint:recommended` + `@typescript-eslint/recommended` gave 19 errors per pack: 15 `no-explicit-any` (now warn), 2 `no-namespace` on `declare global` (allowDeclarations), `_next` on the error handler (argsIgnorePattern `^_`), and one real `no-case-declarations` (braced). The sqlite pack is the only one that passes a host to `listen`, so only it hit the string-port overload error.

Checked by copying each pack's `files/` to a scratch folder: `npm install`, then `npm run lint` (exit 0), `npm run build` (exit 0) and `npm test` (5 files, 90 tests) in all three. `gpp template validate` VALID for each.

## Session: headless WordPress address (2026-11-30)

The two Next.js WordPress packs hardcoded port 8080. The CMS packs publish WordPress on 8081. `next_to_wordpress` already writes `NEXT_PUBLIC_WORDPRESS_URL` and the GraphQL URL at the real CMS port, and does not write `NEXT_PUBLIC_WP_API_URL` (that write is in gpp-cli). `wp-origin.ts` prefers those env vars and falls back to 8081. A subdirectory prefix on `NEXT_PUBLIC_WP_API_URL` is kept. The Strapi pack's leftover WooCommerce config lines were left alone. The template middleware CSP was left alone; it does not list a WordPress origin.

## Session: saas-dashboard GraphQL README (2026-11-22)

Found while bringing nteljince's older GraphQL client up to the recipe: the README example still set a browser token. Removed those lines. `nextjs-marketing` keeps its own client with `setAuthToken`, so its README is right.

## Session: electron-next-host theme colours (2026-11-22)

Branch `fix/desktop-host-theme`. nteljince's desktop startup page and the window behind it stayed charcoal after its web app moved to a charcoal-blue palette, because startup.css, `main.ts` `backgroundColor` and `pages.test.ts` hard-coded the console colours. Now `host.config.json` takes an optional `theme` block (validated `#rrggbb`, unknown keys rejected, defaults in `electron/host/theme.ts`). The startup page gets the colours in its `loadFile` query and sets CSS variables through CSSOM, which its `default-src 'self'` CSP allows (an inline `style` would not be). Checked in a scratch copy with nteljince's node_modules: vitest 131, type-check and lint clean. Prettier `--check` reports the same pre-existing style warnings as before (39 files on HEAD); not touched here.

## Session: app display name (2026-11-22)

Branch `fix/app-display-name`. In the nteljince desktop app the window title read "SaaS Dashboard" (web recipe fallback for `NEXT_PUBLIC_SITE_NAME`) and the macOS menu bar read "Electron" (the dev Electron.app's CFBundleName; app.name does not change it). `web/nextjs-saas-dashboard`: the fallback and env.example.txt now use `{{PROJECT_SLUG}}`. `desktop/electron-next-host`: `productName: "{{PROJECT_SLUG}}"`; `pnpm dev` / `start` run `dist-electron/dev-app-name.js` before `electron .`, which writes productName into the project's own dev Electron.app with plutil (macOS only, idempotent, never blocks launch). New `electron/host/devAppName.test.ts` (7 tests). Verified in nteljince's workspace: vitest 125, lint and type-check clean; live launch from the original "Electron" plist renamed it and the menu bar and title read nteljince. Note: productName moves Electron's userData folder (`<slug>-desktop` → `<slug>`), so an existing install signs in once more.

## Session: electron-next-host api port at runtime (2026-11-22)

Branch `feature/electron-next-host`. `api` block is `{ port, portEnv? }`, resolved in `loadHostConfig` (process env, then root `.env`, then default). Scratch scaffold `host-demo`: 18 files / 118 tests pass, type-check, lint and `build:electron` clean; `template validate` valid.

## Session: electron-next-host vitest scope (2026-11-22)

Branch `feature/electron-next-host`. Scratch scaffold with `logs/log_archive.test.mjs` present: without the config 1 file failed ("No test suite found"); with it 18 files / 116 tests pass, type-check and lint clean, `template validate` valid.

## Session: electron-next-host final-review fixes (2026-11-22)

Branch `feature/electron-next-host`. Scratch scaffold `host-demo`: `pnpm vitest run` 116 pass in 18 files, `pnpm type-check`, `pnpm lint` and `pnpm build:electron` clean; `template validate` valid for both packs. Port probes on macOS: a listener on the default host, `::`, `0.0.0.0` and `::1` all make `isPortFree` false now (tests skip an address the machine doesn't have). Decisions in `main.ts` moved into tested modules (`navigationAction`, `createQuitHandler`, `guarded`).

## Session: electron-next-host CORS check (2026-11-22)

Branch `feature/electron-next-host`. Scratch scaffold: `pnpm vitest run` 35 pass (5 new), type-check and lint clean, `template validate` valid.

## Session: electron-next-host docker, port and web server (2026-11-22)

Branch `feature/electron-next-host`. Scratch scaffold `host-demo`: `pnpm vitest run` 30 pass (11 new), `pnpm type-check` and `pnpm lint` clean; `template validate desktop/electron-next-host` valid (22 files). `killGroup` receives the positive pid and the production `killProcessGroup` negates it. `stop()` resolves after the SIGKILL so quitting never hangs. A lint-found `prefer-const` and a missing `.js` extension on a type import (NodeNext) were fixed.

## Session: desktop/electron-next-host skeleton (2026-11-22)

Branch `feature/electron-next-host`. Scaffolded `files/` into a scratch dir (slug `demo`), `pnpm install`; `pnpm vitest run`: 18 pass (8 new config tests, written first and seen failing on the missing module), `pnpm type-check` and `pnpm lint` clean. `gpp template validate desktop/electron-next-host`: valid (16 files). The preload's `ElectronAPI` type moved to `electron/electron-api.d.ts` (the old `src/types` is gone); `tsconfig.json` now type-checks `electron/**` with Bundler resolution so tests can import without `.js`.

## Session: SaaS dashboard second dev server (2026-11-22)

Branch `feature/electron-next-host`. `node ~/projects/gpp-cli/dist/cli.js template validate web/nextjs-saas-dashboard`: valid (76 files).

## Session: Thank-you page final-review fixes (2026-11-22)

Broadkast's final review (M6): the survey API answered 200 `{saved: 0}` when every answer was for a question no longer asked, and the page showed "saved". The API now answers 409 `SURVEY_QUESTIONS_CHANGED`; `postAction` maps it to `SURVEY_CHANGED` ("Reload the page to see them"), which the survey proxy route and `SurveyForm` already show as an error. `node --test --experimental-strip-types src/lib/broadkast-gifts.test.ts`: 32 pass.

## Session: Broadkast thank-you page (2026-11-22)

Branch `feature/gift-offer-funnel`. The page is a server component; the four client components stay thin and the testable logic (answer cleaning, unanswered questions) is in the lib, since the pack has no React test runner. `node --test` on the lib: 31 pass. Components and routes are type-checked in Task 17, where a real app hosts them.

## Session: Broadkast thank-you page client (2026-11-22)

Branch `feature/gift-offer-funnel`. Added to `broadkast-gifts.ts` (not a new file: `node --test --experimental-strip-types` cannot resolve an extensionless sibling import). The four POSTs share one status mapping: 2xx ok, 404 expired, 429 too many, 409 `CHECKOUT_ALREADY_BOUGHT` already bought, else a generic error. `node --test` on the file: 29 pass.

## Session: Source of truth for the packs gpp-cli bundles (2026-11-20)

Branch `chore/one-source-template-packs`. Spec and plan are in gpp-cli (`docs/superpowers/specs/2026-11-20-one-source-template-packs-design.md`). `gpp/` and `templates/baas/` compared with gpp-cli's copies and removed (the operator chose, file by file, what to keep). `cms/headless-site-options.php` copied from gpp-cli; `gpp template install --all` into a temp HOME does not list it as a pack. gpp-cli's first sync from this branch (`d9a7c59`) changed no pack file, and `--verify` found nothing else shared.

## Session: Packs on zod 4 (2026-11-20)

Mirrors gpp-cli v0.9.127 (`check:packs` passes). Each pack was installed in a scratch copy on zod 4.6.7: express and express-mysql `tsc` clean and 90/90 tests, express with the auth-flows add-on `tsc` clean, nextjs-webapp `tsc` clean.

## Session: Pack dot-files survive npm (2026-11-15)

`git mv` of the 31 pack-content `.gitignore` files under `*/*/files/` and the npm-package add-on's `.npmignore`. The repo's own `.gitignore` and `.specstory/.gitignore` keep their names. gpp-cli's bundled packs got the same renames; `npm run check:packs` in gpp-cli passes against this branch.

## Session: Express refresh reuse grace window (2026-11-13)

`rotateRefreshToken` (`src/lib/tokens.ts`): when the claim finds the token already revoked, it checks under the family lock that the token has `replacedById`, `revokedAt` is within the window, and the replacement is unrevoked. If all three hold, it issues another token in the same family; otherwise it revokes the family as before. `tokens.ts` and `tests/auth.test.ts` are identical to gpp-cli's bundled copies and to cultural-intelligence-platform's API.

Evidence: this repo has no test runner. The same files passed in cultural-intelligence-platform (26 files, 170 tests) and in gpp-cli (1233 passed, 7 skipped). Live against the project API: two refreshes at once with one token returned 200 and 200, and both new tokens worked. The old token replayed after the login moved on returned 401, and that login then returned 401.

## Session: Admin dashboard token renewal (2026-11-13)

**Status:** COMPLETED

Found in cultural-intelligence-platform: after an hour the Users page showed "Error loading users"; the forwarder returned the API's 401 "Token has expired" while the NextAuth session was still valid. `forward.ts` reads the cookie with `getToken()`, which does not run the jwt callback, so renewal is in both places through a shared helper. A refresh exchange is de-duplicated per refresh token, and its result is reused for 60 seconds by requests still carrying the old cookie. This holds within one server process.

Evidence (API started with `JWT_EXPIRES_IN=75s`): signed in at 18:50:55; three parallel `/api/v1/users` calls at 18:51:34 all 200; `refresh_tokens` showed one rotation at 18:51:20 in the same family. A call at 18:53:37, past the 60-second reuse window, returned 200 and rotated again from the newer token, so the renewed cookie was stored. Admin `npm run build` passed.

## Session: Admin dashboard login and the session port (2026-11-13)

**Status:** COMPLETED

The generated admin app signed out a successful admin login, and the session cookie was written for port 3000 while the server was on another port. `AuthContext` no longer uses `update()` on the first sign-in. `scripts/dev.cjs` checks the port, writes `NEXTAUTH_SECRET`, and sets `NEXTAUTH_URL` to the port Next binds. User pages call `/api/v1/users`. The other Next packs that pin `-p 3000` check the port first. Command behavior and tests are in gpp-cli.

## Session: Rank Math setup script and guide (2026-11-13)

**Status:** COMPLETED

`add-ons/seo/rank-math` matches gpp-cli. The setup script sets `rank_math_registration_skip` and breadcrumbs. The README points at the query the post page fetches. Command behavior, tests, and the gitignore negation are in gpp-cli. `npm run check:packs` there is 1/1.

## Session: SaaS dashboard and webapp packs fixed (2026-10-30)

**Status:** COMPLETED

Evidence is in gpp-cli's DEVELOPMENT note for v0.9.106: clean installs typecheck, lint with 0 errors and build; `next start` against a mock API for all three NextAuth packs (no token in the session, `Bearer` upstream without browser cookies, foreign-origin writes 403, `%2e%2e` never reaches the API); the auth-flows banner rendered in saas-dashboard with the token read on the server.

## Session: Admin dashboard pack fixed (2026-10-29)

**Status:** COMPLETED

Found while building realitydiversion's admin app from this pack. Fresh copy in a scratch folder, `npm install`: before, `tsc` 14 errors and eslint 7 errors; after, `tsc --noEmit` 0, `eslint` 0 errors (1 warning), `next build` passes (routes `/api/admin/[...path]`, `/api/graphql` dynamic). Runtime, `next start` against a mock API on 127.0.0.1: wrong password 401; sign-in 200; `/api/auth/session` has no token; `GET /api/admin/stats?x=1` → upstream `/api/v1/admin/stats?x=1` with `Bearer`, no cookie, upstream `set-cookie` dropped; POST with no `Origin` or a foreign one 403, same-origin POST forwarded with its body; signed-out GET 401; `/admin` signed out 307 to `/login`; `/api/graphql` 501 without `GRAPHQL_ENDPOINT`. gpp-cli doesn't bundle this pack, so `check:packs` is unaffected; its BaaS cleanup and crud generator don't use the removed functions.

## SESSION NOTE - 2026-10-26 (open TODO items, with gpp-cli v0.9.104)

Branches merged into `fix/open-issues`: `fix/leftovers-sveltekit`, `fix/electron-app-scheme`, `fix/stripe-desktop-api`, `feat/go-http-postgres`, `fix/express-auth`, `fix/tauri-chrome-mv3`, `fix/auth-flows-addon`, plus the Express race fix and the web sign-in fix on the branch. Bundled copies synced to gpp-cli; drift check passes. Verification details are in gpp-cli's DEVELOPMENT note for v0.9.104.

## Session: Tauri and Chrome MV3 packs verified (2026-10-26)

**Status:** COMPLETED

Tauri (slug `tauri-smoke`, fresh copy from `git archive`): pnpm install, `pnpm type-check`, `pnpm test` (3 Rust tests), `pnpm lint:rust` (clippy `-D warnings`) clean, `pnpm tauri build --debug` → `.app` + `.dmg`; the built app starts. A scratch-only hook in the built app confirmed under the production CSP: React renders, Tailwind CSS applies, write/read/list in the app data folder work, `../` and absolute paths and `sh` are refused, no CSP violations; same in `pnpm tauri:dev` on 1420. Gotcha: a build with an `AppManifest` command list leaves `src-tauri/permissions/autogenerated/*.toml`, which keeps the ACL on after the list is removed.

chrome-mv3 (slug `mv3-smoke`): pnpm install, `pnpm typecheck`, `pnpm test` (5), `pnpm build`; manifest check (MV3, `storage` only, no host permissions, CSP, every referenced file in `dist/`) and a headless Chrome for Testing 143 run with puppeteer-core: service worker registers, `onInstalled` writes storage, the content script answers CAPTURE on an http page, the popup renders and toggles, no console errors. The `pnpm dev` (5190) output passed the same run.

## Session: Go pack Postgres data layer (2026-10-26)

**Status:** COMPLETED

`go vet` clean; `go test -race ./...` passes with and without `TEST_DATABASE_URL` (postgres:16-alpine). Docker image run against Postgres on a user network with gpp's URL format (`postgresql://postgres:postgres@<slug>-db:5432/<slug>_db`): create/list/get/update/delete over HTTP, data survives restarts of the API and DB containers, `/ready` 503 while the DB is stopped, container healthy, unreachable DB exits 1 after 30 s.

## Session: FastAPI Redis optional (2026-10-26)

**Status:** COMPLETED

pytest 62/62 `-W error` (python:3.12), incl. the package-missing case; a real opt-out scaffold came up healthy without redis installed. Companion to gpp-cli 0.9.103.

## Session: FastAPI pack current and .env-independent (2026-10-26)

**Status:** COMPLETED

Companion to gpp-cli 0.9.102. Versions checked with `pip index versions` in python:3.12. pytest 58/58 with `-W error` with no `.env`, with gpp's generated `.env`, and with a hostile `.env` + env vars; compose (postgres, redis, api) healthy; `alembic upgrade head` + `alembic check` clean; register/login/`/auth/me` OK, refresh token on `/auth/me` 401, tokens without `exp`/`sub` 401; production with the default secret refuses to start.

## Session: Drift with gpp-cli's bundled packs resolved (2026-10-26)

**Status:** COMPLETED

| Pack | Direction | Why |
|---|---|---|
| add-ons/firebase, supabase | gpp-cli → here | Next 16 `proxy.ts`; all web packs are on next 16.4.2 |
| add-ons/stripe | gpp-cli → here | 2026-10-25 no-secrets-in-desktop fix |
| add-ons/rate-limit | gpp-cli → here | `rateLimit.ts` used by `rate-limit.ts` |
| add-ons/auth-flows | both | reset-password fix → here; `addon.json` + desktop-tauri → gpp-cli |
| video/remotion, web/nextjs-devtool-site | gpp-cli → here | newer fixes there |
| cms/strapi-dev, strapi-only | here → gpp-cli (README) | session-note files deleted; strapi-only README rewritten |

Smoke: a `nextjs-supabase` scaffold lints (0 errors) and builds on Next 16.4.2 with `src/proxy.ts`.

## Session: Express and Go packs (2026-10-26)

**Status:** COMPLETED

Companion to gpp-cli 0.9.100. Evidence: Express 58/58 per pack (host and node:22); images against Postgres and MySQL with migrate deploy, A→B 403, placeholder secret exits 1; the arm64 openssl-3.0.x Prisma engine is in the image; Go gofmt/vet/`go test -race` clean in golang:1.26, images healthy on :8080 and :9090, unknown JSON field 400, 2 MiB body 413. Real recipe applies (nextjs-express-mysql, nextjs-go-postgres) healthy.

## Session: FastAPI pack and API + desktop recipe (2026-10-25)

**Status:** COMPLETED

Companion to gpp-cli 0.9.99 (see its DEVELOPMENT.md). Evidence, all in Docker with python:3.12 (local python is 3.14): pytest 44/44; `docker compose up --build --wait` with postgres + redis + api healthy; `/health` `{"status":"ok","redis":"ok"}`; `alembic upgrade head` creates `users` and `alembic check` is clean; curl register 201 / duplicate 409 / login + `/auth/me` 200 / wrong password 401; refresh token on `/auth/me` 401; Redis stopped → `/health` 200 `redis: unavailable`; production mode with the default secret exits 3. Electron: vitest 13, builds with/without `VITE_API_BASE_URL` (CSP checked in `dist/index.html`), build:electron, type-check, lint.

## Session: Dev ports for desktop and extension packs (2026-10-25)

**Status:** COMPLETED

Every Vite-based pack used 5173. Checked every port in gpp-cli `variantMetadata` and the packs (3000, 3001, 5432, 6379, 8000, 3307, 3308, 9091, 9092, 1337, 1338, 8081, 5173) before choosing 5180 / 1420 / 5190. Evidence: Electron scratch copy install, build, build:electron, type-check, lint, vitest 7/7; Vite answered on 5180 and `wait-on` resolved. Tauri configs agree (Rust not built). gpp-cli review of the branch found the ports consistent everywhere.

## Session: Electron desktop pack made robust (2026-10-25)

**Status:** COMPLETED

Trigger: operator asked for a robustness evaluation of Electron in gpp. Baseline in a scratch copy with pnpm 10: `build`, `build:electron`, `type-check`, `lint` and `vitest run` all failed, and `electron` had no binary (pnpm 10 blocks build scripts). By inspection the built app could not have started either (CommonJS-loaded ESM main, ESM sandboxed preload, `/assets` paths under `file://`). Compared against broadkast's `apps/broadkast-main-electron-desktop` (sender-checked IPC, channel constants with a preload test, safe URL parsing) and adopted those patterns; picturechronicles has no Electron app.

Evidence after the fix, on the copy `gpp add desktop electron` writes (temp HOME, project `zorbly`): install ✔ (Electron binary present), build ✔, build:electron ✔, type-check ✔, lint ✔, vitest 7/7 ✔. A harness that loads `dist-electron/main.js` in real Electron confirmed, in production and dev (Vite server) modes: preload loads, `window.electronAPI` works, `ipcRenderer` not exposed, React renders, settings round-trip, `getPath('userData')` and the `__proto__` key are refused, CSP present in production. `electron-builder --dir` packages `zorbly.app` (ad-hoc signed locally), and the packaged app starts ("Production mode: loading from dist") with no errors once the updater is skipped without `app-update.yml`.

## Session: Next packs refresh for Next 16 (2026-10-19)

**Status:** COMPLETED

Trigger: `gpp init --recipe nextjs-static` (pimpmyoptions) produced an app whose `npm install` failed (eslint 8 vs eslint-config-next 16) and whose lint script was `next lint`. Companion gpp-cli branch `fix/init-next16-refresh` syncs the bundled copies.

Evidence (clean `npm install`, `npm run lint`, `npm run build` per pack, in a scratch dir):
- nextjs-landing: install ✔, lint ✔, build ✔, `npm audit --omit=dev` 0 vulnerabilities. Also end to end through `gpp init` after `gpp template install --force`.
- Other 12: install ✔ everywhere. Builds: devtool-site ✔; the other 11 fail identically at the unchanged baseline (HEAD archived and run the same way); 16.4.2 just prints every error instead of the first. Lint at baseline crashed (`Converting circular structure to JSON` from FlatCompat, `Invalid project directory` from `next lint`, or no config); now it runs and reports real code errors (no-explicit-any, no-unescaped-entities, react-hooks set-state-in-effect, ...). Listed in TODO as a follow-up.

## Session: Log verification and push (2026-04-08)

**Date:** 2026-04-08  
**Focus:** Confirm **CHANGELOG**, **DEVELOPMENT**, **TODO**, and **STRATEGY_NOTES** match the template changes; commit and **`git push`** **`origin/main`**.

**Status:** COMPLETED

## Session: Project slug naming — Strapi compose and strapi-dev setup (2026-04-08)

**Date:** 2026-04-08  
**Focus:** Require **`PROJECT_SLUG`** in Strapi **`docker-compose.yml`** (no `:-strapi` defaults); **`strapi-dev`** env template and **`setup.sh`** aligned with GPP slug rules; logs updated.

### Context
WordPress CMS variants already used **`${PROJECT_SLUG}`** without compose defaults. Strapi still used **`${PROJECT_SLUG:-strapi}`**, which hid missing slugs and encouraged tutorial-style identities.

### What changed
- **`cms/strapi-only`** and **`cms/strapi-dev`** compose: **`name`**, container names, Strapi image — **`${PROJECT_SLUG}`** only.
- **`cms/strapi-dev/files/env/.env.example`**: **`PROJECT_SLUG={{PROJECT_SLUG}}`** plus comment (no hardcoded `strapi-dev`).
- **`cms/strapi-dev/files/setup.sh`**: fail fast if **`PROJECT_SLUG`** not in environment or `.env`.

### Result
**`gpp-templates`** matches **`gpp-cli`** bundled Strapi templates for Docker naming; **CHANGELOG**, **DEVELOPMENT**, **TODO**, **STRATEGY_NOTES** record the decision.

## Session: Express + MySQL API template and Next.js SaaS recipe (2026-04-08)

**Date:** 2026-04-08  
**Focus:** Mirror **`gpp-cli`** additions: **`api/express-mysql`** bundled template and **`recipes/saas/nextjs-express-mysql.yaml`**.

### Context

`gpp-cli` gained a first-class **`express-mysql`** API variant (Prisma MySQL), recipe apply logic for a root **MySQL** docker service, and the **`next_to_express`** adapter. The sibling **`gpp-templates`** repo must expose the same **`api/express-mysql`** tree and recipe file so `crossRepoContract` and recipe fetch paths do not drift.

### What changed

- Added **`api/express-mysql/`** (copied from `gpp-cli` bundled template: `variant.json`, `files/`).
- Added **`recipes/saas/nextjs-express-mysql.yaml`** (Next.js SaaS dashboard + `api/express-mysql`, `next_to_express`).

### Result

Bundled and remote template sources agree on **`express-mysql`** and the **Next.js + Express + MySQL** SaaS recipe.

## Session: Align FastAPI recipes with patched gpp-cli init flow (2026-04-06)

**Date:** 2026-04-06
**Focus:** Sync `gpp-templates` recipe references with the fixed `gpp-cli` recipe/apply behavior after `meme-battles` exposed mismatches.

### Context

The SaaS FastAPI recipe still referenced `python/fastapi` and the hyphenated adapter name `nextjs-to-fastapi`. After reviewing the regenerated `meme-battles` failure and the working `tubekast` project, it was clear the recipe pack IDs and adapter IDs had to be aligned with the CLI's current naming and adapter registry.

### What changed

- `recipes/saas/nextjs-fastapi-postgres.yaml`
  - switched FastAPI workspace pack from `python/fastapi` to `api/fastapi`
  - switched adapter ID from `nextjs-to-fastapi` to `next_to_fastapi`
- `recipes/mobile/flutter-fastapi.yaml`
  - switched FastAPI workspace pack from `python/fastapi` to `api/fastapi`

### Result

`gpp-templates` recipes now match the patched `gpp-cli` behavior, so future recipe installs and recipe-based project scaffolds stay aligned instead of reproducing the same init mismatch.

## Session: Docker container naming conventions (2026-04-04)

**Date:** 2026-04-04
**Focus:** Add `container_name` to backend docker-compose templates that were missing it.

### Context

Five backend templates had no `container_name` set in their docker-compose.yml files. This caused Docker Desktop to show bare generic names (`redis`, `db`) that are indistinguishable across projects. CMS/Strapi templates already prefixed services with **`PROJECT_SLUG`** (Strapi later tightened to **required** `${PROJECT_SLUG}` with no compose default — see 2026-04-08 session).

### What changed

- Added `container_name: ${PROJECT_SLUG}-<service>` (or equivalent with required slug) to all active and commented-out services in:
  - `python/fastapi` (db, api, redis)
  - `api/go-http` (api, db)
  - `api/rust-axum` (api, db)
  - `worker/celery-python` (redis, worker, beat, flower)
  - `worker/rust-tokio` (worker, redis)

### Result

All backend templates now produce project-prefixed container names in Docker Desktop (e.g. `myproject-db`, `myproject-api` instead of bare `db`, `api`).

---

## Session: SaaS dashboard feature flags and route group layout (2026-04-04)

**Date:** 2026-04-04
**Focus:** Make team management and billing opt-in via feature flags in the `nextjs-saas-dashboard` template.

### Context

The `nextjs-saas-dashboard` template baked in multi-tenant features (team management, billing, RBAC) that are unnecessary for single-creator use cases. These features added ~30% code weight to the default experience.

### What changed

- Added `teams` and `billing` feature flags to `config.ts` (pattern matches existing `auth`, `api`, etc. flags)
- Added `NEXT_PUBLIC_ENABLE_TEAMS=false` and `NEXT_PUBLIC_ENABLE_BILLING=false` to `env.example.txt`
- Created `(dashboard)` route group with shared layout that handles auth guards and sidebar navigation
- Admin pages (team, billing) gate on their respective feature flags — redirect to `/dashboard` when off
- Sidebar conditionally shows admin group items based on feature flags
- Auth boilerplate removed from individual pages (layout handles it)
- Updated `variant.json` with `optIn` features and routes sections

### Result

Template is lighter by default. `gpp add web nextjs-saas-dashboard` scaffolds a dashboard with auth, data tables, settings — no team/billing unless opted in. Bundled into gpp-cli.

---

## Session: Added video platform with remotion variant (2026-04-02)

**Date:** 2026-04-02
**Focus:** Create a new `video` platform template for programmatic video generation using Remotion.

### Context

GPP CLI added a new `video` platform type (8th platform) to support Remotion-based video generation projects. The gpp-templates repo needed a corresponding `video/remotion` template with the full project structure.

### What was created

- **`video/remotion/`** — New platform template directory with `variant.json` and complete `files/` tree
- **Remotion project structure** — `Root.tsx` entry point, `CountryComparison` starter composition with spring animations, shared types
- **Multi-channel support** — `channels/` directory with example config (branding, fonts, tags, description templates)
- **YouTube channel analyzer** — Claude Code skill that fetches top videos from any YouTube channel via yt-dlp, analyzes transcripts/metadata, and produces an analysis report + reusable SOP
- **`gpp/gpp-ai.json`** — Updated to register the `video` platform with `remotion` variant

### First use case

TubeKast (tubekast.com) — a multi-channel faceless YouTube video factory. Scaffolded via `gpp add video remotion` in the tubekast project. Produces data visualization videos (country comparisons, rankings) at scale using Remotion + Claude Code.

---

## Session: Sync hero slider from gpp-cli (2026-03-04)

**Date:** 2026-03-04
**Focus:** Sync new hero slider files from gpp-cli to gpp-templates web and CMS variants.

### Context

gpp-cli added a rotating hero images feature for blog site homepages: a WordPress plugin (`gp-hero-slider`), Strapi content model, dual data fetchers (WP GraphQL + Strapi REST), and a shared `hero-carousel.tsx` component. The gpp-templates repo needed the frontend and Strapi schema files synced to the appropriate variant directories.

### What was synced

- **`hero-slides.ts` + `hero-carousel.tsx`** → 4 web variants: nextjs-headless-wp-cms, wp-ecommerce, wp-full, and nextjs-headless-strapi
- **`hero-slides-strapi.ts`** → nextjs-headless-strapi only (Strapi REST API fetcher)
- **Strapi schemas** (`hero/slide.json` component + `homepage/schema.json` single type) → cms/strapi-dev

### Additional sync (same session)

- **WP plugin (`gp-hero-slider`)** — Copied to all 4 CMS variants (cms-only, cms-ecommerce, ecommerce-cms, ecommerce-only) under `files/wp-content/plugins/gp-hero-slider/`.
- **SvelteKit variants** — Created `hero-slides.ts` (WP data fetcher using `graphqlClient`) and `HeroCarousel.svelte` (Svelte 5 component with `$state`/`$effect` runes) for all 4 SvelteKit headless-wp variants. Created `hero-slides-strapi.ts` for sveltekit-headless-strapi using `config.strapiUrl`. Svelte component uses inline SVG chevrons instead of lucide-react, and native `<img>` instead of Next.js `Image`.

---

## Session: gpp-cli GitHub repo rename (2026-02-27)

**Date:** 2026-02-27
**Focus:** Rename gpp-cli GitHub repo from `gpp` to `gpp-cli`

### Problem

The gpp-cli GitHub repository was named `grasshopperpebbles/gpp` instead of `grasshopperpebbles/gpp-cli`. This didn't match the package name or local folder, and caused the repo to not appear on GitHub.

### Fix

Renamed the repo to `grasshopperpebbles/gpp-cli` via GitHub settings and updated the local git remote URL.

### Future

Rename `gpp-templates` to `gpp-cli-templates` for consistency.

---

## Session: Fix useSearchParams Suspense boundaries (2026-02-26)

**Date:** 2026-02-26
**Focus:** Wrap `useSearchParams()` in Suspense boundaries in all verify-email templates

### Problem

Next.js requires `useSearchParams()` to be wrapped in a `<Suspense>` boundary when used in client components that are page exports. All 5 verify-email templates (auth-flows add-on + 4 platform variants) called `useSearchParams()` directly without Suspense, causing build failures.

### Fix

Split each verify-email page into an inner `VerifyEmailContent` component (which calls `useSearchParams()`) and an outer `VerifyEmailPage` export that wraps it in `<Suspense>` with a loading spinner fallback.

### Files changed
- `add-ons/auth-flows/web/src/app/(auth)/verify-email/page.tsx`
- `web/nextjs-headless-wp-full/files/src/app/verify-email/page.tsx`
- `web/nextjs-headless-wp-ecommerce/files/src/app/verify-email/page.tsx`
- `web/nextjs-headless-wp-cms/files/src/app/verify-email/page.tsx`
- `web/nextjs-headless-strapi/files/src/app/verify-email/page.tsx`

---

## Session: Full template sync from gpp-cli (2026-02-25)

**Date:** 2026-02-25
**Focus:** Sync all templates from gpp-cli into gpp-templates so both repos have a complete, consistent set

### Overview

gpp-templates is the extended template repository for GPP (used by `gpp template install` and recipes). It already had many platform variants (web, cms, desktop, worker, etc.) and add-ons/auth-flows, but was missing the rest of the add-ons and several platform templates that exist in gpp-cli. This session copied everything from gpp-cli into gpp-templates so the two repositories are aligned.

### What was added (gpp-cli → gpp-templates)

| Category | Added |
|----------|--------|
| **Add-ons** | app-landing, appstore-content, firebase, npm-package, rate-limit, redis-cache, search, strapi-plugin, supabase |
| **auth-flows** | web, api-express, api-fastapi overwritten from gpp-cli; desktop-tauri kept (gpp-templates-only) |
| **API** | api/express, api/fastapi |
| **Web** | web/nextjs-webapp, web/nextjs-devtool-site |
| **Mobile** | mobile/expo |
| **Shared** | gpp/ (gpp-ai.md, gpp-ai.json, CONVENTIONS.md), logs/ (logging system template) |

### Design decisions

- **auth-flows:** Only web, api-express, api-fastapi were replaced from gpp-cli; desktop-tauri in gpp-templates was preserved.
- **Pre-existing edits:** api/go-http, api/rust-axum, and python/fastapi had local cache-related changes; they were not overwritten.
- **logs/ in gpp-templates:** Contains both the logging system template (for projects) and this repo’s project logs (CHANGELOG, DEVELOPMENT, TODO, STRATEGY_NOTES).

### Outcome

gpp-templates now has the full add-on set and all platform variants. Commit and push these changes to complete the sync. GPP logs in gpp-cli were updated to document the sync; this file and the other gpp-templates logs document it from the templates repo side.

---
