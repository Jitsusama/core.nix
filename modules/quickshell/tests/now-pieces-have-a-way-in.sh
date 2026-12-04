# shellcheck shell=bash
# Fails on any piece of Now that can show a line with no way into more:
# no action Return runs, no drawer of its own or borrowed, no place it
# opens and no rows it holds. Joel found the Work Network saying a bare
# "degraded" he could do nothing with (2026-11-15: "if we are going to put
# something in now, it has to give me more information, someway to engage,
# link into more details"), so a line that says a state and stops fails.
# And on any piece's act that takes Joel to a place of the launcher's own
# without saying which: an act is given the shell to go to one, and says
# `into`, the place's name, so the launcher steps into it with the card up
# rather than shut it and open the place whole (Piece.qml's actions), and
# never `stays`, which reads as a setting. Where its run names the place
# itself, it's the one `into` says.
# usage: now-pieces-have-a-way-in.sh <pieces folder>
set -euo pipefail

# The pieces excused, each with why a way in would add nothing.
declare -A excused=(
  # Caps Lock's own key is the way out, and there's nothing more to say.
  [CapsLock.qml]=1
)

failed=0
for file in "$1"/[A-Z]*.qml; do
  name=$(basename "$file")
  # Piece.qml is the type every piece is, not a piece of its own.
  [ "$name" = Piece.qml ] && continue
  # A piece that never says active shows no line in Now.
  grep -qE '^\s*active\s*:' "$file" || continue
  # An empty list of actions offers nothing, so it isn't a way in.
  if grep -E '^\s*(actions|every|drawer|drawnBy|opens|rows|place|heldNames)\s*:|function (drawer|rows)\(' \
    "$file" | grep -qvE '^\s*actions\s*:\s*\[\s*\]'; then
    continue
  fi
  [ -n "${excused[$name]:-}" ] && continue
  echo "$name shows a line in Now with no way in: give it actions, a drawer or a place it opens" >&2
  failed=1
done

# An act's fields are read from the brace that opens it to its `run`, past
# comments, so a `stays` of the act before it isn't taken for its own.
for file in "$1"/[A-Z]*.qml; do
  awk -v name="$(basename "$file")" '
    /^[[:space:]]*\/\// { next }
    /run:[[:space:]]*\(?shell\)?[[:space:]]*=>/ {
      went = match($0, /launcher\.into\("[^"]*"\)/) ? substr($0, RSTART + 15, RLENGTH - 17) : into
      if (into == "" || stays || went != into) {
        printf "%s line %d: an act given the shell goes to a place of the launcher\047s own, " \
          "so it says into, that place\047s name, and never stays (Piece.qml\047s actions)\n", \
          name, NR
        failed = 1
      }
      next
    }
    /\{/ { into = ""; stays = 0 }
    match($0, /into:[[:space:]]*"[^"]*"/) {
      into = substr($0, RSTART, RLENGTH)
      gsub(/^into:[[:space:]]*"|"$/, "", into)
    }
    /stays:[[:space:]]*true/ { stays = 1 }
    END { exit failed }
  ' "$file" >&2 || failed=1
done
exit "$failed"
