#!/usr/bin/env bash
# Checks a Node pack the way a new project gets it: copies <pack>/files to a fresh folder,
# installs, then runs whichever of lint, type-check, build and test the pack defines.
# A pack with an `_npmrc` (gpp writes it as `.npmrc`) is checked twice: with npm, and with pnpm,
# which is how gpp's desktop app installs a project's apps.
# Usage: scripts/check-pack.sh <pack dir, e.g. api/express> [work dir]
set -uo pipefail
pack="${1:?usage: check-pack.sh <pack dir> [work dir]}"
src="$(cd "$pack/files" 2>/dev/null && pwd)" || { echo "$pack: no files/ folder"; exit 2; }
[ -f "$src/package.json" ] || { echo "$pack: no files/package.json (not a Node pack)"; exit 2; }
base="${2:-$(mktemp -d)}"
export CI=true

if command -v pnpm >/dev/null 2>&1; then PNPM=(pnpm); else PNPM=(npx -y pnpm@10); fi

status=0
step() {
  local name="$1"; shift
  if "$@" >"$work/.check-$name.log" 2>&1; then
    echo "  ok      $name"
  else
    echo "  FAILED  $name (log: $work/.check-$name.log)"
    tail -n 30 "$work/.check-$name.log" | sed 's/^/    | /'
    status=1
  fi
}

# check <npm|pnpm>: one pass in its own folder.
check() {
  local pm="$1"
  work="$base/$(echo "$pack" | tr '/' '_')$([ "$pm" = pnpm ] && echo _pnpm)"
  rm -rf "$work"; mkdir -p "$work"
  cp -R "$src/." "$work/"
  cd "$work" || exit 1
  [ -f _npmrc ] && mv _npmrc .npmrc
  # Fill the placeholders gpp fills when it scaffolds, so names like {{PROJECT_SLUG}}-desktop are valid.
  grep -rlE '\{\{(PROJECT_SLUG|GPP_APP_KEY_PREFIX|PROJECT_DB_SNAKE)\}\}' . 2>/dev/null | while read -r f; do
    sed -i.bak -e 's/{{PROJECT_SLUG}}/pack-check/g' -e 's/{{GPP_APP_KEY_PREFIX}}/PACK_CHECK/g' -e 's/{{PROJECT_DB_SNAKE}}/pack_check/g' "$f" && rm -f "$f.bak"
  done

  echo "$pack ($pm)"
  local before=$status
  if [ "$pm" = pnpm ]; then
    step install "${PNPM[@]}" install --no-frozen-lockfile --reporter=silent
  else
    step install npm install --no-audit --no-fund --loglevel=error
  fi
  [ $status -ne $before ] && return
  [ -f prisma/schema.prisma ] && step prisma-generate npx prisma generate
  has() { node -e "process.exit(require('./package.json').scripts?.['$1'] ? 0 : 1)"; }
  for s in lint type-check typecheck build test; do
    if has "$s"; then
      if [ "$pm" = pnpm ]; then step "$s" "${PNPM[@]}" run -s "$s"; else step "$s" npm run -s "$s"; fi
    fi
  done
  # An Expo pack: bundle it for the web, which resolves every import the way the dev server does,
  # and confirm the Tailwind classes became real styles.
  if [ -f metro.config.js ] && [ -f app.json ]; then
    step export npx expo export --platform web --output-dir .check-export
    step styles sh -c 'grep -rqs "bg-blue-500" .check-export --include=*.css'
  fi
}

check npm
[ -f "$src/_npmrc" ] && check pnpm
exit $status
