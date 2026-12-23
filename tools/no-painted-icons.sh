#!/usr/bin/env bash
# Fails when a shared crate paints an icon itself instead of drawing one from waraq-icons: a function named
# for an icon glyph (paint_gear, draw_arrow, ...) or an `impl Glyph for` outside the allowlist. One reference
# for every icon in every program: a drawing that is missing goes into waraq-icons, never into code.
#
#   bash tools/no-painted-icons.sh              check the tracked Rust files of this git repository
#
# Spinners, badges, focus rings, avatars, scroll thumbs and shapes that are the document's own content are not
# icons. Exceptions go into tools/painted-icons-allow.txt, one path prefix per line, with the reason after a #.
# App repositories can copy this script and the allowlist unchanged and keep their own allowlist short.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
allow=tools/painted-icons-allow.txt
names='gear|cog|sun|moon|arrow|chevron|caret|check|tick|cross|close|plus|minus|bell|magnif|search|star|heart|lock|eye|trash|folder|home|menu|burger|dots|kebab|pin|bookmark|icon'
pattern="fn +(paint|draw)_(${names})[a-z_]*[(<]|impl( *<[^>]*>)? +([A-Za-z_:]*::)?Glyph +for"
files=$(git ls-files '*.rs' | grep -v -E '^vendor/|(^|/)(tests?|benches|examples)/|_tests?\.rs$|/tests\.rs$|/trials?(\.rs|/)|/testing/' || true)
bad=0
hits=$(printf '%s\n' "$files" | xargs -r grep -n -E "$pattern" 2>/dev/null || true)
while IFS= read -r line; do
  [ -z "$line" ] && continue
  path=${line%%:*}
  ok=0
  if [ -f "$allow" ]; then
    while IFS= read -r entry; do
      entry=${entry%%#*}; entry=$(echo "$entry" | sed 's/[[:space:]]*$//')
      [ -z "$entry" ] && continue
      case "$path" in "$entry"*) ok=1; break;; esac
    done <"$allow"
  fi
  if [ $ok = 0 ]; then echo "$line" | cut -c1-200; bad=1; fi
done <<<"$hits"
if [ $bad = 1 ]; then echo "A shared crate paints an icon itself: use waraq-icons, or ask for the drawing (id and purpose)."; else echo "no painted icons outside the allowlist"; fi
exit $bad
