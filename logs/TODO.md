
---

### Expo phone recipes (2026-12-20)

- [x] `mobile/expo` on SDK 58, new `mobile/expo-api-client`, three recipes, pnpm pass in check-pack. Merged to `main`.
- [ ] Live check on a real phone (Expo Go): see gpp-cli TODO "QR code phone test".
- [ ] Add app icon and splash images to both Expo packs (`app.json` names files that aren't there).
- [ ] Single-flight refresh in `expo-api-client` (two calls that both get 401 each refresh; the second refresh fails because the token rotated).

### Thoth console final-review fixes (2026-12-12)

- [x] I3: `electron-next-host` web server and `nextjs-webapp` dev script bind `127.0.0.1` only.
- [x] M13: `nextjs-webapp` ESLint allows `require()` in `*.cjs`.
- [ ] Re-apply both to Thoth's generated desktop and web apps (GPP-first, done in Thoth).

### nextjs-webapp desktop prerequisites (2026-12-12)

- [x] `NEXT_DIST_DIR` in `next.config.js`, `.next-desktop/**` lint ignore, vitest + example test, pack README (`feat/thoth-console`).
- [ ] At the end of Thoth's D2 plan: `NEXT_DIST_DIR=.next-desktop next build` and `npm run lint` on a fresh copy; if lint passes, remove `web/nextjs-webapp` from `scripts/packs-known-failing.txt`.
- [ ] Push `feat/thoth-console` and merge to `main` before gpp-cli merges its sync (pin check).

### gp-youtube (2026-12-07)

- [x] Plugin in all four WordPress packs. Opt-in per post type. Parser test passes.
- [x] Commit this branch (`52e4260`). gpp-cli syncs from it (`templates:sync --verify` there).
- [x] Pushed `feat/gp-youtube` to origin, then fast-forwarded `main` to `bd7a16c` (includes `52e4260`) and pushed on 2026-12-08. A gpp-cli pull request into `main` can use this pin.

### Express packs lint and build on a fresh copy (2026-11-24)

- [x] `.eslintrc.cjs` in express, express-mysql, express-sqlite; `npm run lint` passes (0 errors). express-sqlite build fixed (numeric `API_PORT`).
- [x] The `no-explicit-any` warnings per pack (error handler, validation middleware, auth): typed, rule is an error (2026-12-04).
- [x] CI builds a fresh copy of each Node pack (`.github/workflows/packs.yml`, 2026-12-04).
- [ ] Fix the 26 packs in `scripts/packs-known-failing.txt`, removing each from the list as it passes: install (electron, electron-next-host, chrome-mv3 npm crash; strapi-dev and sveltekit-headless-wp-* peer conflicts), lint (nextjs packs, sveltekit-landing/marketing/webapp), build (nextjs headless + app-landing + marketing, sveltekit devtool/headless-sanity/storyblok/landing/marketing; ~~sanity-dev~~ fixed 2026-12-04).
- [ ] Non-Node packs (fastapi, go-http, rust-axum, python, wordpress cms) have no fresh-copy check yet.

### Headless WordPress address (2026-11-30)

- [x] `wp-origin.ts` in `nextjs-headless-wp-full` and `nextjs-headless-wp-ecommerce`. Fallback 8081. Callers no longer hardcode 8080.

### electron-next-host final-review fixes (2026-11-22)

- [x] Port check on every local address, visible CORS warning, `.env` port override, origin from the effective port, `--wait` for health, `will-redirect`, lint ignore for `.next-desktop`, and the Minor findings.

### Thank-you page final-review fixes (2026-11-22)

- [x] Survey: show "questions changed, reload" on the API's 409 `SURVEY_QUESTIONS_CHANGED` instead of "saved".

### Broadkast thank-you page client (2026-11-22)

- [x] Client functions for Broadkast's thank-you API (view, survey, kit waitlist, guide checkout, resend link).
- [x] The thank-you page and its proxy routes (Task 16).
- [x] Type-check and lint them in a real app (Task 17, in grasshopperpebbles-com).

## gpp-templates repository

### This repo is the source of truth for the packs gpp-cli bundles (2026-11-20)

- [x] gpp-cli bundles 35 packs, `recipes/` and the `gp-*` plugin files from a pinned commit of this repo (`npm run templates:sync` there; gpp-cli v0.9.131). `cms/headless-site-options.php` moved here. `gpp/` and `templates/baas/` removed (gpp-cli internals; gpp-cli owns them). CLAUDE.md and README say so.
- [ ] The `gp-*` plugins are copied in four WordPress packs here (`cms-ecommerce`, `cms-only`, `ecommerce-cms`, `ecommerce-only`); nothing checks they stay identical. A check, or one shared folder.

### Packs on zod 4 (2026-11-20)

- [x] express, express-mysql, nextjs-webapp moved to zod 4; all zod packs on `^4.6.7`; express validation middleware reads `.issues` (gpp-cli v0.9.127).

### Pack dot-files survive npm (2026-11-15)

- [x] Pack `.gitignore` / `.npmignore` stored as `_gitignore` / `_npmignore`; gpp-cli v0.9.110 writes the dot names.

### Admin dashboard beside a studio (2026-11-13)

- [x] First sign-in no longer signs out when NextAuth `update()` is empty.
- [x] User page calls `/api/v1/users`. The dev script writes `NEXTAUTH_SECRET` and sets `NEXTAUTH_URL` to the bound port.
- [x] Next packs that pin port 3000 check that the port is free before `next dev`.
- [x] Session keeps the API refresh token and renews the access token before it expires (jwt callback and forwarder).
- [x] Token renewal de-duplicates within one server process only; several instances need a shared store. Solved in the API instead: the Express templates' refresh reuse grace window (`REFRESH_TOKEN_REUSE_GRACE_SECONDS`, default 30).

### Rank Math SEO add-on (2026-11-13)

- [x] `add-ons/seo/rank-math`: setup script sets `rank_math_registration_skip=1` and `general.breadcrumbs=on`. The guide points at the query the post page fetches. Identical to gpp-cli. The gitignore negation is in the gpp-cli command.

**Repository:** [grasshopperpebbles/gpp-templates](https://github.com/grasshopperpebbles/gpp-templates)

This repo holds extended templates for GPP CLI. Install with:
```bash
gpp template install /path/to/gpp-templates --all
```

---

### Admin dashboard pack (2026-10-29)

- [x] `web/nextjs-admin-dashboard`: type-check, lint (0 errors) and build pass on a clean install; the API token no longer reaches page scripts (see CHANGELOG 2026-10-29).
- [x] (2026-10-30, gpp-cli 0.9.106) Same token exposure in `web/nextjs-saas-dashboard` (`session.accessToken`, `setApiAccessToken`) and `web/nextjs-webapp` (`auth-config.ts`). gpp-cli bundles saas-dashboard and webapp, and its auth-flows add-on passes `session.accessToken` to `VerifyEmailBanner`, so the fix spans both repos.
- [x] (2026-10-30, gpp-cli 0.9.106) gpp-cli `admin generate-crud`: the per-model `src/app/api/admin/<model>` routes call the browser `apiClient` on the server, with no token (401 before this change; now a relative-URL error). They shadow the pack's `/api/admin/[...path]` forwarder, which already serves the generated pages. Stop generating them, or generate them on `forwardToApi`.

### FastAPI pack (2026-10-26)

- [x] Tests independent of the project's `.env`; dependencies current; PyJWT and bcrypt.
- [x] Redis client loads the package lazily, so a Redis opt-out can drop it.

### Server packs (2026-10-25)

- [x] `api/fastapi`: Docker, tests, Redis, auth, security fixes; identical to gpp-cli's bundled copy.
- [x] `api/express`, `api/express-mysql`, `api/go-http`: Dockerfile, tests, security fixes; Express copies equal gpp-cli's bundled ones.
- [ ] Express: user list/view and `POST /users` are open to any logged-in user; no refresh-token rotation.
- [x] Go: Postgres data layer (pgx v5, embedded migrations, `/ready`) (2026-10-26).
- [ ] Go: a recipe or `gpp add api` run with go-http has not been scaffolded end to end with the new data layer (only the pack, rendered by hand).

### Tauri and Chrome MV3 packs (2026-10-26)

- [x] `desktop/tauri` and `extension/chrome-mv3` install, type-check, test, build and run (see CHANGELOG 2026-10-26).
- [ ] gpp-cli: `runner.ts` uses `npm run tauri dev/build` and `variantMetadata` npm commands for chrome-mv3 while both packs document pnpm.
- [ ] gpp-cli auth-flows: if it ever adds its commands to `build.rs` + the capability, the Tauri pack can switch to a per-command ACL.

### Electron desktop pack (2026-10-25)

- [x] Make `desktop/electron` install, build, lint, test, run and package (see CHANGELOG 2026-10-25).
- [ ] Ship default icons in `build/` and document a `publish` example for auto-updates.
- [ ] Dev restarts Electron by hand after main-process edits; consider `tsc --watch` + a restart helper (or electron-vite) if that gets in the way.

**Tasks:**
- [ ] Next packs refresh for Next 16 — COMPLETED (owner approved, merged 2026-10-19)
  - [x] Native eslint flat config + `eslint` lint script in all 13 Next packs (FlatCompat crashed; `next lint` is gone in Next 16; landing had eslint 8)
  - [x] next / eslint-config-next / @next/mdx 16.4.2, exact react pins 19.1.0 → 19.3.1
  - [x] `.nvmrc` 20 → 22 everywhere; Strapi Dockerfiles `node:22-alpine`
- [ ] Pre-existing broken Next packs (same failures before the refresh; lint now runs and shows real errors): ~~admin-dashboard (`CardDescription` export)~~ fixed 2026-10-29, app-landing + ~~webapp~~ (`tailwindcss-animate` missing; webapp fixed 2026-10-30), headless-storyblok (`StoryblokClient`/`StoryblokComponent` exports), headless-strapi + headless-wp-cms (missing cart/product modules), headless-wp-ecommerce (missing `@/lib/admin-settings`, email modules), headless-wp-full + ~~saas-dashboard~~ (type errors; saas-dashboard fixed 2026-10-30), headless-sanity (build needs `projectId`), marketing (`/pagefind/pagefind.js` type before postbuild). Only nextjs-landing is fully green; devtool-site builds.
- [x] Strapi docker-compose: require `${PROJECT_SLUG}` (remove `:-strapi` / `:-strapi-dev`); strapi-dev `setup.sh` + `env/.env.example`; sync with gpp-cli; update logs — COMPLETED (2026-04-08)
- [x] Add container_name with ${PROJECT_SLUG} prefix to all backend docker-compose templates (python/fastapi, api/go-http, api/rust-axum, worker/celery-python, worker/rust-tokio) - COMPLETED (2026-04-04)
- [x] SaaS dashboard: add feature flags for team/billing (off by default), create dashboard route group layout, bundle into gpp-cli - COMPLETED (2026-04-04)
- [x] Sync hero slider from gpp-cli: hero-slides.ts, hero-slides-strapi.ts, hero-carousel.tsx to 4 web variants + Strapi schemas to strapi-dev - COMPLETED (2026-03-04)
- [x] Fix useSearchParams Suspense boundaries in all verify-email templates (5 files) - COMPLETED (2026-02-26)
- [x] Sync all templates from gpp-cli (add-ons, api/express, api/fastapi, web/nextjs-webapp, nextjs-devtool-site, mobile/expo, gpp/, logs/) - COMPLETED (2026-02-25)
- [ ] Keep add-ons and shared templates in sync with gpp-cli when making changes (or treat gpp-cli as source and periodically sync here)
- [ ] Rename `gpp-templates` repo to `gpp-cli-templates` for consistency with gpp-cli repo rename

---
