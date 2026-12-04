#!/usr/bin/env bash
# Checks a Node pack the way a new project gets it: copies <pack>/files to a fresh folder,
# installs, then runs whichever of lint, type-check, build and test the pack defines.
# Usage: scripts/check-pack.sh <pack dir, e.g. api/express> [work dir]
set -uo pipefail
pack="${1:?usage: check-pack.sh <pack dir> [work dir]}"
src="$pack/files"
[ -f "$src/package.json" ] || { echo "$pack: no files/package.json (not a Node pack)"; exit 2; }
work="${2:-$(mktemp -d)}/$(echo "$pack" | tr '/' '_')"
rm -rf "$work"; mkdir -p "$work"
cp -R "$src/." "$work/"
cd "$work" || exit 1
# Fill the placeholders gpp fills when it scaffolds, so names like {{PROJECT_SLUG}}-desktop are valid.
grep -rlE '\{\{(PROJECT_SLUG|GPP_APP_KEY_PREFIX|PROJECT_DB_SNAKE)\}\}' . 2>/dev/null | while read -r f; do
  sed -i.bak -e 's/{{PROJECT_SLUG}}/pack-check/g' -e 's/{{GPP_APP_KEY_PREFIX}}/PACK_CHECK/g' -e 's/{{PROJECT_DB_SNAKE}}/pack_check/g' "$f" && rm -f "$f.bak"
done
export CI=true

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

echo "$pack"
step install npm install --no-audit --no-fund --loglevel=error
if [ $status -ne 0 ]; then exit 1; fi
[ -f prisma/schema.prisma ] && step prisma-generate npx prisma generate
has() { node -e "process.exit(require('./package.json').scripts?.['$1'] ? 0 : 1)"; }
for s in lint type-check typecheck build test; do
  has "$s" && step "$s" npm run -s "$s"
done
exit $status
