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
# never `stays`, which reads as a setting. One act is given the shell and
# goes nowhere: an act that stays, in a piece that asks whose Return it
# was (launcher/Sprouting.js's fromJoel), is handed the launcher for that
# asking alone, as the press that says him back is, and is held to
# naming no place in its run. Where its run names the place
# itself, it's the one `into` says. An act is whatever braces hold a `run`
# that takes anything, its fields read in any order and past the braces of
# a chord or a name between them; a run that goes there by a function of
# the piece's own is held only to saying some place. Where it can it
# fails what it can't read rather than pass it: a run is taken to be
# given the shell unless it's written to take nothing, a `stays` to be
# set unless all it says up to the next comma or brace is false, a place
# a run names any other way than in quotes to be another than `into`
# says, and a run naming two places to go to one `into` doesn't say. It
# reads the text by pattern, so it can't read everything: a brace or a
# field in a comment after code or in a string, a key in quotes, a spread
# and a run that reads `arguments` are past it, and none is written in a
# piece today. Each failure says which miss it found.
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
  asks=0
  if grep -qF 'Sprouting.fromJoel(' "$file"; then
    asks=1
  fi
  awk -v name="$(basename "$file")" -v asks="$asks" '
    BEGIN {
      said = "\\{|\\}|into:[ \t]*\"[^\"]*\"|stays[ \t]*:[^,{}]*|stays[ \t]*([,}]|$)"
      said = said "|run:[ \t]*(function[ \t]*[A-Za-z0-9_]*[ \t]*)?\\(\\)|run\\(\\)|run[ \t]*[:(]"
      said = said "|launcher\\??\\.into\\([^)]*\\)"
    }
    /^[[:space:]]*\/\// { next }
    {
      line = $0
      # What stands before a token, so a field is read only as a word of
      # its own: neither HeldTimers.run(then) nor overrun: is the run of
      # an act.
      before = ""
      while (match(line, said)) {
        token = substr(line, RSTART, RLENGTH)
        if (RSTART > 1) before = substr(line, RSTART - 1, 1)
        line = substr(line, RSTART + RLENGTH)
        inWord = before ~ /[A-Za-z0-9_.]/
        before = substr(token, length(token), 1)
        if (token == "{") {
          depth++
          into[depth] = ""; stays[depth] = 0; given[depth] = 0; went[depth] = ""
          other[depth] = ""
        } else if (token == "}") {
          miss = ""
          nowhere = stays[depth] && asks == 1 && went[depth] == "" && other[depth] == ""
          if (into[depth] == "" && nowhere) {
            miss = ""
          } else if (into[depth] == "") {
            miss = "says no into, the name of the place it goes to"
          } else if (stays[depth]) {
            miss = "says stays, which reads as a setting, where it goes into " into[depth]
          } else if (went[depth] != "" && went[depth] != into[depth]) {
            miss = "says into " into[depth] " where its run goes into " went[depth]
          } else if (other[depth] != "") {
            miss = "says into " into[depth] " where its run goes into " other[depth] " too"
          }
          if (depth > 0 && given[depth] && miss != "") {
            printf "%s line %d: an act given the shell goes to a place of the launcher\047s own, " \
              "and this one %s (Piece.qml\047s actions); if the rule misread it, " \
              "its header says what it can\047t read\n", name, given[depth], miss
            failed = 1
          }
          if (depth > 0) depth--
        } else if (token ~ /^(into|stays|run)/ && inWord) {
          # Part of a longer name or a call on something else. A brace
          # it took with it is still a brace.
          if (token ~ /\}$/) { line = "}" line; before = "" }
        } else if (token ~ /^into:/) {
          gsub(/^into:[ \t]*"|"$/, "", token)
          into[depth] = token
        } else if (token ~ /^stays/) {
          # Said short, as { stays }, it is set too, and the brace that
          # ended it still closes its frame.
          if (token ~ /\}$/) { line = "}" line; before = "" }
          gsub(/[ \t]+$/, "", token)
          if (token !~ /^stays[ \t]*:[ \t]*false$/) stays[depth] = 1
        } else if (token ~ /^run/) {
          # The longest reading wins, so one ending in () takes nothing.
          if (token !~ /\(\)$/) given[depth] = NR
        } else {
          gsub(/^launcher\??\.into\(|\)$/, "", token)
          gsub(/^["\047]|["\047]$/, "", token)
          for (act = depth; act > 0 && !given[act]; act--) { }
          if (act > 0 && went[act] == "") went[act] = token
          else if (act > 0 && went[act] != token) other[act] = token
        }
      }
    }
    END { exit failed }
  ' "$file" >&2 || failed=1
done
exit "$failed"
