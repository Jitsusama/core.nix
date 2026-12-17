# shellcheck shell=bash
# Reads the lines a landing gives Joel to try, on standard input, and refuses
# (exit 1, saying why) any that sends him to a key he doesn't press:
#
#   - an arrow, which his vi-keyed launcher never asks for (P9R1KI 86e31a48);
#   - a key the launcher's table doesn't bind, or a Super chord niri doesn't;
#   - a key that only ever stands behind his vi key in the table, as Down
#     does behind j, so the line names the one he uses instead.
#
# The keys are those after press, and after pressing, hit, tap or hold when
# what follows is short, a chord or bound, with each key a line joins on
# with a comma, or, and or then. Each line of input is one line for Joel,
# read on its own, so a caller gives each unwrapped. A key named after any
# other verb (use Down, type pi) goes unread, but an arrow by glyph or word
# is refused wherever it stands. Takes the core's modules/quickshell/QueryKeys.js and
# modules/niri/binds.nix, from the core going onto the machine:
#
#   try-lines QueryKeys.js binds.nix < lines
#
# Exit 70 says it couldn't read the keys from those files, so it judged no
# line: a caller holds the lines back rather than sending them unchecked.
# Asked wrongly, it exits 64; --help says all this, as core's command
# convention asks, before it reads anything.
set -o errexit -o nounset -o pipefail

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
  cat <<'HELP'
try-lines checks the lines a landing gives Joel to try.

Usage: try-lines QueryKeys.js binds.nix < lines

It reads each line of input as one line for Joel, and
refuses any that sends him to a key he doesn't press: an
arrow, a key the launcher's table or niri doesn't bind, or
a key that only stands behind his vi key. QueryKeys.js and
binds.nix come from the core going onto the machine.

Exits:
  0   every line passed
  1   a line was refused, saying why on stderr
  64  asked wrongly
  70  it couldn't read the keys from those files, so it
      judged no line: fix try-lines or the file
HELP
  exit 0
fi

if (($# != 2)); then
  echo "try-lines: give it QueryKeys.js and binds.nix, with the lines on standard input; try-lines --help says more" >&2
  exit 64
fi
query_keys=$1
binds=$2
text=$(cat)
bad=0

refuse() {
  printf 'try-lines: %s\n' "$1" >&2
  bad=1
}

unreadable() {
  printf 'try-lines: %s; fix try-lines or the file, not the line\n' "$1" >&2
  exit 70
}

# The table without its comments, on one line: a // comment to its line's
# end, where it starts the line or follows a space, a comma or a brace (not
# a URL's colon), then each /* */ block.
# A brace a comment holds goes with it; a brace in a key's string, as } is,
# stays.
table=$(
  sed -E 's@(^|[[:space:],}])//.*$@\1@' "${query_keys}" 2>/dev/null |
    tr '\n' ' ' |
    sed -E 's@/\*([^*]|\*+[^*/])*\*+/@ @g'
) || unreadable "can't read ${query_keys}"

# The table's rows as JSON, each key as the field names it and a sequence
# joined as it's typed (gg, or Space w). No row found is none read, which
# the count below says; only jq failing on what was found is a parse fault.
s='[[:space:]]*'
rows=$(
  { grep -oE "\{${s}act:${s}\"[^\"]*\"${s},${s}mode:${s}\"[^\"]*\"${s},${s}keys:${s}\[(\"([^\"\\\\]|\\\\.)*\"|[][[:space:],])*\]${s},?${s}\}" <<<"${table}" || true; } |
    sed -E -e 's/,[[:space:]]*\]/]/g' \
      -e "s/^\{${s}act:${s}(\"[^\"]*\")${s},${s}mode:${s}(\"[^\"]*\")${s},${s}keys:${s}(.*\])${s},?${s}\}$/{\"act\":\1,\"mode\":\2,\"keys\":\3}/" |
    jq -cs 'map(.keys |= map(
      if type == "array" then
        (if all(length == 1) then join("") else join(" ") end)
      else . end))'
) || unreadable "couldn't parse the rows of ${query_keys}"
count=$(jq length <<<"${rows}")
# Every row names its mode; the code's own { act: ... } objects don't.
written=$(grep -oE "\{${s}act:${s}\"[^\"]*\"${s},${s}mode:" <<<"${table}" | wc -l || true)
if ((count == 0 || count != written)); then
  unreadable "read ${count} of the ${written} rows in ${query_keys}"
fi

# niri's chords, without the comments beside them.
chords=$(sed 's/#.*//' "${binds}" 2>/dev/null | grep -oE 'chord = "[^"]*";' || true)
[[ -n ${chords} ]] || unreadable "read no chord from ${binds}"

# An arrow said in words or drawn, as the right arrow, the arrows or →,
# wherever it stands; one pressed by name is judge's.
arrow="an arrow, which Joel's vi-keyed launcher never asks for"
if arrows=$(grep -inE '(^|[^[:alnum:]])arrows?([^[:alnum:]]|$)|←|→|↑|↓' <<<"${text}"); then
  refuse "${arrow}: ${arrows}"
fi

# A word as a key: without the sentence's punctuation after it, or the
# brackets, quotes, backticks, emphasis or angle brackets before and after
# it, as one word or a sequence's halves (`Space w`). A key that is itself
# punctuation (? or }) keeps the last of it that's left.
clean() {
  local word=$1 was
  while
    was=${word}
    word=${word%[.,;:!?)\]\"\'\`\>*]}
    word=${word#[(\[\"\'\`\<*]}
    [[ ${word} != "${was}" && -n ${word} ]]
  do :; done
  [[ -n ${word} ]] || word=${was}
  printf '%s' "${word}"
}

# first, behind KEY, begins (only a sequence's first key) or unbound. A key
# is first in a row when no key but an arrow comes before it, and the key it
# stands behind is its row's first that isn't an arrow.
verdict() {
  jq -r --arg key "$1" '
    def lead: [.keys[] | select(test("^(Right|Left|Up|Down)$") | not)][0];
    [.[] | select(any(.keys[]; . == $key))] as $in
    | if ($in | length) > 0 then
        (if any($in[]; lead == $key) then "first"
         else "behind \($in[0] | lead)" end)
      elif any(.[].keys[]; startswith($key + " ")) then "begins"
      else "unbound" end' <<<"${rows}"
}

# Says in keylike, yes or no, whether a word after hit or tap, or joined on
# by a comma or or, is meant as a key: a chord, a capital, an arrow by glyph
# or name, or a short word that isn't a number or one of English's own. It
# and the two askers after it answer in a variable and never by how they
# end, so a fault inside one stops the run where it happens rather than
# reading as a no.
looks_like_key() {
  keylike=no
  if [[ $1 == *+* || $1 =~ ^[A-Z] ]]; then
    keylike=yes
    return
  fi
  case $1 in
  ← | → | ↑ | ↓ | right | left | up | down) keylike=yes ;;
  by | of | in | on | at | to | it | is | as | or | if | so | we | me | my | no | do | go | be | an | us) ;;
  *)
    if [[ ${#1} -le 2 && ! $1 =~ ^[0-9]+$ ]]; then
      keylike=yes
    fi
    ;;
  esac
}

# Says in joined whether a word after hit, tap, hold or pressing, or joined
# on by a comma, and or then, is a key rather than the prose going on (the
# request hit
# Lighthouse; press Return, Disk opens; hold down Super): key-like, and
# short, a chord, a capital arrow or bound, and never a lowercase direction.
# One joined on by or is a key whenever it looks like one.
joined_key() {
  joined=no
  looks_like_key "$1"
  if [[ ${keylike} == no || $1 =~ ^(right|left|up|down)$ ]]; then
    return
  fi
  if [[ ${#1} -le 2 || $1 == *+* || $1 =~ ^(Right|Left|Up|Down|←|→|↑|↓)$ ]]; then
    joined=yes
    return
  fi
  local said
  said=$(verdict "$1")
  if [[ ${said} != unbound ]]; then
    joined=yes
  fi
}

# Judges the key at words[at], taking the word after it when the key only
# begins sequences; sets at to the last word it took.
judge() {
  local key next
  key=$(clean "${words[at]}")
  case ${key} in
  Right | Left | Up | Down | right | left | up | down | ← | → | ↑ | ↓ | *+Right | *+Left | *+Up | *+Down)
    refuse "${arrow}: ${key}"
    return
    ;;
  *) ;;
  esac
  # A key niri binds (Super+L, Print, a media key) is bound, whatever the
  # launcher's table says.
  if grep -qF "chord = \"${key}\";" <<<"${chords}"; then
    return
  fi
  if [[ ${key} == Super+* ]]; then
    refuse "niri binds no ${key} (modules/niri/binds.nix)"
    return
  fi
  local said seq
  said=$(verdict "${key}")
  if [[ ${said} == begins ]]; then
    # The sequence's second key, past a comma's then, an and or a press
    # again between them: press Space, then press w.
    seq=$((at + 1))
    next=$(clean "${words[seq]:-}")
    while [[ ${next,,} =~ ^(then|and|press)$ ]]; do
      seq=$((seq + 1))
      next=$(clean "${words[seq]:-}")
    done
    if ((seq < ${#words[@]})); then
      at=${seq}
      key="${key} ${next}"
      said=$(verdict "${key}")
      [[ ${said} == begins ]] && said=unbound
    else
      said=unbound
    fi
  fi
  case ${said} in
  first) ;;
  unbound) refuse "the launcher binds no \"${key}\" (modules/quickshell/QueryKeys.js)" ;;
  *) refuse "\"${key}\" stands ${said} wherever it's bound; name that key" ;;
  esac
}

# The word at or after at that isn't an article, in at; found says no when
# none is. Press and hold X needs nothing here: hold is read in its turn.
past_articles() {
  found=no
  while ((at < ${#words[@]})); do
    case $(clean "${words[at]}") in
    the | a | an | The | A | An) at=$((at + 1)) ;;
    *)
      found=yes
      return
      ;;
    esac
  done
}

while read -r line; do
  read -ra words <<<"${line}"
  i=0
  while ((i < ${#words[@]})); do
    word=$(clean "${words[i]}")
    at=$((i + 1))
    case ${word,,} in
    press | presses) always=1 ;;
    pressing | hit | hitting | tap | tapping | hold | holding) always=0 ;;
    *)
      i=$((i + 1))
      continue
      ;;
    esac
    # Hold down X holds X: the down is the verb's, not an arrow, when a
    # word follows it.
    after=$(clean "${words[at]:-}")
    if [[ ${word,,} =~ ^hold(ing)?$ && ${after} == down ]] &&
      ((at + 1 < ${#words[@]})); then
      at=$((at + 1))
    fi
    past_articles
    if [[ ${found} == no ]]; then
      break
    fi
    key=$(clean "${words[at]}")
    case ${key} in
    it | any | each | one | and | or | to | on | of | key | keys | :*) ;;
    *)
      joined=yes
      if ((!always)); then
        joined_key "${key}"
      fi
      if [[ ${joined} == yes ]]; then
        judge
        # Each key joined on: press j, k or l, press gg and then Space w.
        # A word that isn't a key is left where it is, so a press after
        # then (press j, then press Down) is read in its turn.
        while ((at + 1 < ${#words[@]})); do
          by=soft
          took=${at}
          # A word that ends its clause with a comma, inside a quote or
          # not, has the word after it joined on: press j, k or l.
          if [[ ${words[at]} =~ ,[\"\'\`]?$ ]]; then
            at=$((at + 1))
          else
            case $(clean "${words[at + 1]}") in
            or) by=or at=$((at + 2)) ;;
            and | then) at=$((at + 2)) ;;
            *) break ;;
            esac
          fi
          case $(clean "${words[at]:-}") in
          or) by=or at=$((at + 1)) ;;
          and | then) at=$((at + 1)) ;;
          *) ;;
          esac
          case $(clean "${words[at]:-}") in
          then) at=$((at + 1)) ;;
          *) ;;
          esac
          # A key is never joined on behind an article: press Return, and
          # the UI arms it.
          art=${at}
          past_articles
          if [[ ${found} == no ]] || ((at != art)); then
            at=${took}
            break
          fi
          key=$(clean "${words[at]}")
          if [[ ${by} == or ]]; then
            looks_like_key "${key}"
            joined=${keylike}
          else
            joined_key "${key}"
          fi
          if [[ ${joined} == yes ]]; then
            judge
          else
            at=${took}
            break
          fi
        done
      fi
      ;;
    esac
    i=$((at + 1))
  done
done <<<"${text}"

exit "${bad}"
