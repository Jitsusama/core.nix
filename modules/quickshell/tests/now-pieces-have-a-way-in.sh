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
# itself, it's the one `into` says. An act is whatever braces hold a `run`
# that takes anything, its fields read in any order and past the braces of
# a chord or a name between them; a run that goes there by a function of
# the piece's own is held only to saying some place. What the rule can't
# read it fails rather than passes: a run is taken to be given the shell
# unless it's written to take nothing, a `stays` to be set unless it says
# false, and a place a run names any other way than in quotes to be
# another than `into` says.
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

# Each brace opens a frame holding what's said inside it and closes it,
# judged then if a run in it took anything; the place a run goes into is
# its act's wherever in the run's own braces it's named.
for file in "$1"/[A-Z]*.qml; do
  awk -v name="$(basename "$file")" '
    BEGIN {
      said = "\\{|\\}|into:[ \t]*\"[^\"]*\"|stays:[ \t]*[^ \t,}]+"
      said = said "|run:[ \t]*(function[ \t]*[A-Za-z0-9_]*[ \t]*)?\\(\\)|run\\(\\)|run[ \t]*[:(]"
      said = said "|launcher\\??\\.into\\([^)]*\\)"
    }
    /^[[:space:]]*\/\// { next }
    {
      line = $0
      while (match(line, said)) {
        token = substr(line, RSTART, RLENGTH)
        line = substr(line, RSTART + RLENGTH)
        if (token == "{") {
          depth++
          into[depth] = ""; stays[depth] = 0; given[depth] = 0; went[depth] = ""
        } else if (token == "}") {
          wrong = into[depth] == "" || stays[depth]
          wrong = wrong || (went[depth] != "" && went[depth] != into[depth])
          if (depth > 0 && given[depth] && wrong) {
            printf "%s line %d: an act given the shell goes to a place of the launcher\047s own, " \
              "so it says into, that place\047s name, and never stays (Piece.qml\047s actions)\n", \
              name, given[depth]
            failed = 1
          }
          if (depth > 0) depth--
        } else if (token ~ /^into:/) {
          gsub(/^into:[ \t]*"|"$/, "", token)
          into[depth] = token
        } else if (token ~ /^stays:/) {
          if (token !~ /^stays:[ \t]*false$/) stays[depth] = 1
        } else if (token ~ /^run/) {
          # The longest reading wins, so one ending in () takes nothing.
          if (token !~ /\(\)$/) given[depth] = NR
        } else {
          gsub(/^launcher\??\.into\(|\)$/, "", token)
          gsub(/^["\047]|["\047]$/, "", token)
          for (act = depth; act > 0 && !given[act]; act--) { }
          if (act > 0 && went[act] == "") went[act] = token
        }
      }
    }
    END { exit failed }
  ' "$file" >&2 || failed=1
done
exit "$failed"
