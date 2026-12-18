#!/usr/bin/env bash
# Three of the repository's waiting lists, judged at what git makes of
# origin's main and a head in seconds, before the head's run starts a
# lane: laid-run.sh beside this runs main's copy of it first.
#
#   bash waiting-lists.sh MAIN HEAD FOLDER
#
# run in a clone, with a work tree, that holds both commits, each by
# its whole id. FOLDER is a folder that isn't there yet, which this
# makes, fills with the trees it reads and removes as it ends.
#
# On 18 December two heads each lost a whole run to a list that a rule
# of the repository reads against the whole tree. One took lines out
# of four files and left their entries under
# tests/repository/stands-alone-waiting/ as they were: every lane
# passed, and the repository's gate refused the head 26 minutes in.
# The other gave a folder its note and left it on the list of folders
# still waiting for one. Either is a count git can be asked for in
# seconds, of the tree it makes of the two.
#
# The three rules, each a script under tests/repository that its
# check runs over the whole tree with a list beside it:
#
#   stands-alone-waits               each file's lines that name what
#                                    builds on core.nix are the count
#                                    its entry holds, no more, no fewer
#   stands-alone-holds               each folder's such lines, by other
#                                    names, are no more than its row
#   every-folder-says-what-it-holds  each folder says what it holds or
#                                    is on the list, and none on the
#                                    list says it or is gone
#
# This counts nothing itself. It lays the tree git makes of the two in
# FOLDER, whole and as git holds it, and runs each rule's own script
# there, as its check runs it: over that tree, in an environment that
# holds a path alone, with the list the tree holds. So a count is the
# rule's, by the rule's own ripgrep words, and there is no second
# definition of one here. What it reads for itself is what the rule's
# Nix file works out before its script runs: the words, the patterns
# and the list's entries, each read from that file's text in the one
# shape it is written in today.
#
# It never refuses a head the run's end would pass, so it reads a rule
# only where all of these hold, and says which didn't where one
# doesn't, the run going on as it did before:
#
# - the rule's script is main's own in what git makes of the two: a
#   head that moves a rule is judged by the run's end, and no script
#   a head wrote is run here;
# - the rule's Nix file holds, whole, each line this knows it to run
#   its script by (the lines under `NIX`, below), and the list's
#   entries are each
#   of the one shape: where a rule comes to be run another way this
#   stands down, and says the line it missed, until it is taught;
# - the machine has ripgrep on its path, with PCRE2 for the patterns;
# - the rule passes at origin's main alone. Main's own red holds no
#   head (tools/merge-net/src/ready/merged/red.rs), and what a head
#   adds to a red main the repository's gate tells by the end of a
#   build's log, which this doesn't make. So a rule that fails at
#   main too is said and passed over.
#
# Where a rule passes at main and fails at what git makes of the two,
# the head brought the failure, and this ends 1 with a line for each
# count, opening `lists: red: `: the list's file, what it holds, what
# git's tree counts, and what to write there. The rule's own words
# come before those lines. It ends 0 otherwise, each rule on a line
# opening `lists: `, one it couldn't read on a line opening
# `lists: unread: `; and 64 for words of no form, having read nothing.
#
# What it doesn't read: every other rule of the repository, which
# `tools/rules-here/rules-here.sh` runs in a writer's own tree; and a
# list as origin's main moves it after the run began, which the
# repository's gate judges at the main it merges into.
set -uo pipefail
unset GIT_DIR GIT_WORK_TREE
MAIN=${1-}
HEAD=${2-}
WORK=${3-}
RULES=tests/repository
WAITS=$RULES/stands-alone-waiting
HOLDS=$RULES/stands-alone-holds-waiting
CHECKS=$RULES/checks.nix
NOTES=$RULES/every-folder-says-what-it-holds-harness.nix
JOIN="what git makes of main and the head"
# The seconds a rule may take over one tree, and the most names a line says.
WITHIN=300
NAMED=8

# The lines each rule's Nix file runs its script by, and reads its
# list by. This reads the words, the patterns and the entries as those
# lines use them, so a file that no longer holds one, whole, is a rule
# this no longer knows how to run. Each is said as Nix writes it.
mapfile -t WAITS_WIRED << 'NIX'
  waiting = (import ../rules/waiting.nix { inherit lib; }).counts ./stands-alone-waiting;
    lib.concatStrings (lib.mapAttrsToList (path: count: "${path}:${toString count}\n") waiting)
    ${lib.getExe pkgs.bash} ${./stands-alone-waits.sh} ${import ../rules/as-stored.nix ../..} ${kept} \
      ${lib.escapeShellArgs leaving}
NIX
mapfile -t HOLDS_WIRED << 'NIX'
  inherit (import ./stands-alone-waits.nix { inherit lib pkgs; }) leaving;
  counted = "(?i:${lib.concatMapStringsSep "|" (word: "\\Q${word}\\E") leaving})";
  patterns = map (name: "^(?!.*${counted}).*(?:${name})") names;
  held = (import ../rules/waiting.nix { inherit lib; }).counts ./stands-alone-holds-waiting;
    lib.concatStrings (lib.mapAttrsToList (folder: count: "${folder}:${toString count}\n") held)
  ${lib.getExe pkgs.bash} ${./stands-alone-holds.sh} ${import ../rules/as-stored.nix ../..} \
    ${pkgs.writeText "stands-alone-holds-names" (lib.concatLines patterns)} ${rows}
NIX
# The folders' rule, and core's own word for it in lib-outputs.nix.
mapfile -t NOTES_WIRED << 'NIX'
  ${lib.getExe bash} ${./every-folder-says-what-it-holds.sh} ${import ../rules/as-stored.nix src} ${writeText "waiting" (lib.concatLines waiting)}
NIX
mapfile -t NOTES_GIVEN << 'NIX'
    pkgs: pkgs.callPackage ./tests/repository/every-folder-says-what-it-holds.nix { };
NIX
# How tests/rules/waiting.nix names an entry's file and reads its count.
mapfile -t ENTRIES_WIRED << 'NIX'
  fileFor = key: lib.replaceStrings [ "/" " " ] [ "+" "@" ] key + ".nix";
  counts = ofOne "a count above 0" (count: builtins.isInt count && count > 0);
NIX
# The lines tests/repository/checks.nix gives the folders' rule its
# list by, comments apart, after the list's own strings.
IFS= read -r -d '' NOTES_LISTED << 'NIX' || true
      ++ import ./every-folder-says-what-it-holds-harness.nix;
    in
    self.lib.everyFolderSaysWhatItHolds pkgs {
      src = ../..;
      inherit waiting;
NIX
NOTES_LISTED=${NOTES_LISTED%$'\n'}
# An entry's file, whole: one path and its count, as `nix fmt` writes it.
ENTRY='^\{ "([^"\\$+@]+)" = ([1-9][0-9]*); \}$'
# A string of a list, on a line of its own, in either of Nix's quotes
# and holding nothing Nix would read as other than itself.
PLAIN='^ +"([^"\\$]*)"$'
RAW="^ +''(.*)''\$"

declare -A NAME=(
  [waits]=stands-alone-waits
  [holds]=stands-alone-holds
  [notes]=every-folder-says-what-it-holds
)

say() { echo "lists: $*"; }
[[ ${#MAIN} -ge 40 && $MAIN != *[!0123456789abcdef]* && ${#HEAD} -ge 40 && $HEAD != *[!0123456789abcdef]* ]] || {
  echo "waiting-lists: its words are a main and a head, each a commit's whole id, and a folder, not '$MAIN' and '$HEAD', so nothing was read" >&2
  exit 64
}
[[ $WORK == /* && ! -e $WORK ]] || {
  echo "waiting-lists: its third word is a folder's whole path that isn't there yet, which it makes and removes, not '$WORK', so nothing was read" >&2
  exit 64
}
mkdir -p "$WORK/join.given" "$WORK/main.given" || exit 64
trap 'rm -rf "$WORK"' EXIT

# Git as the gate asks it for the tree of the two (`bare` in
# ../hgate-run.sh): no GIT_ variable of whoever started this, no
# config of the account's and no attributes shape what is made or
# laid, so the tree is the one the gate judges and each file is laid
# as git holds it.
clean=(env)
for name in "${!GIT_@}"; do clean+=(-u "$name"); done
clean+=(GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_NO_REPLACE_OBJECTS=1
  GIT_ATTR_SOURCE=4b825dc642cb6eb9a060e54bf8d69288fbee4904 GIT_ATTR_NOSYSTEM=1)
bare() { "${clean[@]}" git -c core.attributesFile=/dev/null "$@"; }
# What the logs hold is the tree's to print, so no return or escape
# of its own reaches whoever reads this, and each line is bounded.
plain() { tr -d '\000-\010\013-\037\177' | cut -c1-300; }

# The file `$2` of the tree `$1`, into `text`.
text_of() { text=$(bare cat-file blob "$1:$2" 2> /dev/null); }
# Whether the file `$2` of the tree `$1` holds each line after them,
# whole: its text into `text`, and into `why` what it lacks.
wired() {
  local at=$1 path=$2 line
  shift 2
  text_of "$at" "$path" || {
    why="the tree holds no $path"
    return 1
  }
  for line in "$@"; do
    grep -qxF -- "$line" <<< "$text" || {
      why="$path no longer holds the line '$line', by which this knows how the rule is run, and reads it again once it is taught the new one"
      return 1
    }
  done
}
# The strings of the list that the line `$2` opens and the line `$3`
# closes in the text `$1`, a line each. It fails where a line between
# them is other than a comment or one string Nix reads as written.
listed() {
  local line on='' one
  while IFS= read -r line; do
    if [[ -z $on ]]; then
      [[ $line != "$2" ]] || on=1
      continue
    fi
    [[ $line != "$3" ]] || return 0
    [[ -n ${line// /} && ! $line =~ ^\ *# ]] || continue
    if [[ $line =~ $PLAIN ]]; then
      echo "${BASH_REMATCH[1]}"
    elif [[ $line =~ $RAW ]]; then
      one=${BASH_REMATCH[1]}
      [[ $one != *"''"* && $one != *\$\{* ]] || return 1
      echo "$one"
    else
      return 1
    fi
  done <<< "$1"
  return 1
}
# The file an entry of a waiting folder lives in, for the key `$1`,
# into `file`, as tests/rules/waiting.nix names it.
file_for() {
  file=${1//\//+}
  file=${file// /@}.nix
}
# The entries of the waiting folder `$2` in the tree `$1`, each as
# `key:count` on a line of the file `$3`, as its rule's Nix file
# writes them for the script. It fails, saying why, where the folder
# holds anything its rule would refuse or this can't read.
counts() {
  local at=$1 folder=$2 into=$3 names name key count
  wired "$at" tests/rules/waiting.nix "${ENTRIES_WIRED[@]}" || return 1
  : > "$into" || return 1
  if bare cat-file -e "$at:$folder.nix" 2> /dev/null; then
    why="$folder.nix is back beside $folder/, which the rule refuses in its own words"
    return 1
  fi
  names=$(bare ls-tree --name-only "$at:$folder" 2> /dev/null) || {
    why="the tree holds no folder $folder"
    return 1
  }
  while IFS= read -r name; do
    [[ -n $name && $name != README.md ]] || continue
    text_of "$at" "$folder/$name" || text=
    if [[ $name != *.nix || $text == *$'\n'* || ! $text =~ $ENTRY ]]; then
      why="$folder/$name is no entry as this reads one, a path and its count on one line"
      return 1
    fi
    key=${BASH_REMATCH[1]}
    count=${BASH_REMATCH[2]}
    file_for "$key"
    if [[ $file != "$name" ]]; then
      why="$folder/$name holds $key, whose file is named $file, which the rule refuses in its own words"
      return 1
    fi
    echo "$key:$count" >> "$into"
  done <<< "$names"
}
# The words the rules count by, out of the tree `$1`, a line each in
# the file `$2`.
leaving() {
  wired "$1" "$RULES/stands-alone-waits.nix" "${WAITS_WIRED[@]}" || return 1
  listed "$text" '  leaving = [' '  ];' > "$2" && [[ -s $2 ]] || {
    why="the words of \`leaving\` in $RULES/stands-alone-waits.nix aren't each one plain string on a line"
    return 1
  }
}

# What each rule's script is given beside the tree, read from the
# tree `$1` into the folder `$2`. Each fails, saying why in `why`,
# where this can't read it as the rule's Nix file would.
given_waits() {
  leaving "$1" "$2/words" && counts "$1" "$WAITS" "$2/waits"
}
given_holds() {
  local word name counted=''
  leaving "$1" "$2/words" || return 1
  wired "$1" "$RULES/stands-alone-holds.nix" "${HOLDS_WIRED[@]}" || return 1
  listed "$text" '  names = [' '  ];' > "$2/names" && [[ -s $2/names ]] || {
    why="the patterns of \`names\` in $RULES/stands-alone-holds.nix aren't each one plain string on a line"
    return 1
  }
  # A name as the rule looks for it: on a line none of the words is on.
  while IFS= read -r word; do counted+="${counted:+|}\\Q$word\\E"; done < "$2/words"
  while IFS= read -r name; do echo "^(?!.*(?i:$counted)).*(?:$name)"; done < "$2/names" > "$2/patterns"
  counts "$1" "$HOLDS" "$2/rows"
}
given_notes() {
  local block lines
  wired "$1" lib-outputs.nix "${NOTES_GIVEN[@]}" || return 1
  wired "$1" "$RULES/every-folder-says-what-it-holds.nix" "${NOTES_WIRED[@]}" || return 1
  why="$CHECKS no longer gives every-folder-says-what-it-holds its list as this reads it: a \`waiting\` of strings, then the harness's list, and the whole tree"
  text_of "$1" "$CHECKS" || return 1
  block=${text#*$'\n'"  every-folder-says-what-it-holds ="$'\n'}
  [[ $block != "$text" ]] || return 1
  block=${block%%$'\n'"    };"*}
  lines=$(grep -v '^ *#' <<< "$block") || return 1
  [[ $lines == "    let"$'\n'"      waiting = ["$'\n'* && $lines == *$'\n'"      ]"$'\n'"$NOTES_LISTED" ]] || return 1
  listed "$lines" '      waiting = [' '      ]' > "$2/inline" || return 1
  why="$NOTES isn't a list of plain strings, each on a line"
  text_of "$1" "$NOTES" || return 1
  listed "$text" '[' ']' > "$2/harness" || return 1
  cat "$2/inline" "$2/harness" > "$2/waiting"
}

# The tree `$1`, whole and as git holds it, laid in the folder `$2`
# of the work, by an index of its own: no file of the clone moves.
laid() {
  local index=$WORK/$2.index
  "${clean[@]}" GIT_INDEX_FILE="$index" git -c core.attributesFile=/dev/null \
    read-tree "$1" >> "$WORK/git.said" 2>&1 &&
    "${clean[@]}" GIT_INDEX_FILE="$index" git -c core.attributesFile=/dev/null -c core.autocrlf=false \
      checkout-index --all --prefix="$WORK/$2/" >> "$WORK/git.said" 2>&1
}
# Runs the script of the rule `$2` over the tree laid as `$1`, as its
# check does: what it said and how it ended are left beside the tree.
timed=()
! command -v timeout > /dev/null 2>&1 || timed=(timeout "$WITHIN")
run() {
  local at=$1 rule=$2 tree=$WORK/$1 given=$WORK/$1.given
  local -a words=()
  case $rule in
    waits)
      mapfile -t words < "$given/words"
      set -- "$tree" "$given/waits" "${words[@]}"
      ;;
    holds) set -- "$tree" "$given/patterns" "$given/rows" ;;
    *) set -- "$tree" "$given/waiting" ;;
  esac
  "${timed[@]}" env -i PATH="$PATH" LC_ALL=C bash "$tree/$RULES/${NAME[$rule]}.sh" "$@" \
    > "$WORK/$at.$rule.said" 2>&1 < /dev/null
  echo "$?" > "$WORK/$at.$rule.rc"
}
# How the rule `$2` ended over the tree laid as `$1`, into `ended`:
# `held`, `failed` where it ended 1 in the words it fails in, and
# otherwise how it ended, which is no word on the tree.
verdict() {
  local said=$WORK/$1.$2.said rc=''
  read -r rc < "$WORK/$1.$2.rc" || rc=unread
  ended="ended $rc in words this doesn't know"
  [[ $rc != 0 ]] || ended=held
  [[ $rc == 1 ]] || return 0
  case $2 in
    waits) grep -q '^The lines that name what builds on core\.nix, counted by file, differ from$' "$said" ;;
    holds) grep -Eq ' names what builds on core\.nix on [0-9]+ lines, and its row holds [0-9]+\.$| is gone, so its row goes too\.$|^The lines above name what builds on core\.nix under no row of$| is no row: a row is a folder, a colon and a count\.$' "$said" ;;
    *) grep -Eq "^These folders don't say what they hold: |^These folders are waiting for a note they now have, or are gone; take\$" "$said" ;;
  esac || return 0
  ended=failed
}

# What a rule that the head fails found, a line each opening
# `lists: red: `, read from what its script said over the tree of the
# two: the list's file, what it holds, what the tree counts and what
# to write there.
red() { say "red: $*"; }
found_waits() {
  local was='^< (.+):([0-9]+)$' now='^> (.+):([0-9]+)$' line path paths have count
  local -A kept=() counted=()
  while IFS= read -r line; do
    if [[ $line =~ $was ]]; then
      kept[${BASH_REMATCH[1]}]=${BASH_REMATCH[2]}
    elif [[ $line =~ $now ]]; then
      counted[${BASH_REMATCH[1]}]=${BASH_REMATCH[2]}
    fi
  done < "$WORK/join.waits.said"
  paths=$(printf '%s\n' "${!kept[@]}" "${!counted[@]}" | LC_ALL=C sort -u) || paths=
  [[ -n $paths ]] ||
    red "${NAME[waits]} fails at $JOIN and passes at origin's main alone, in words this read no count from, which stand above"
  while IFS= read -r path; do
    [[ -n $path ]] || continue
    have=${kept[$path]-}
    count=${counted[$path]-}
    file_for "$path"
    if [[ -z $have ]]; then
      red "$WAITS/ holds no entry for $path, and $JOIN counts $count line(s) there that name what builds on core.nix: take the name out of each, since no entry is added for a new line"
    elif [[ -z $count ]]; then
      red "$WAITS/$file holds $have, and $JOIN counts no such line in $path: delete that file"
    elif [[ $count -lt $have ]]; then
      red "$WAITS/$file holds $have, and $JOIN counts $count such line(s) in $path: write { \"$path\" = $count; } there"
    else
      red "$WAITS/$file holds $have, and $JOIN counts $count such line(s) in $path: take the name out of the $((count - have)) it gained, since an entry is never raised"
    fi
  done <<< "$paths"
}
found_holds() {
  local over='^([A-Za-z0-9._/ -]+) names what builds on core\.nix on ([0-9]+) lines, and its row holds ([0-9]+)\.$'
  local gone='^stands-alone-holds: ([A-Za-z0-9._/ -]+) is gone, so its row goes too\.$'
  local line any=''
  while IFS= read -r line; do
    if [[ $line =~ $over ]]; then
      file_for "${BASH_REMATCH[1]}"
      red "$HOLDS/$file holds ${BASH_REMATCH[3]}, and $JOIN counts ${BASH_REMATCH[2]} line(s) under ${BASH_REMATCH[1]} that name what builds on core.nix: say $((BASH_REMATCH[2] - BASH_REMATCH[3])) of them in core's own words or take them out, since a row is never raised"
    elif [[ $line =~ $gone ]]; then
      file_for "${BASH_REMATCH[1]}"
      red "$HOLDS/$file holds a row for ${BASH_REMATCH[1]}, which $JOIN no longer has: delete that file"
    elif [[ $line == "The lines above name what builds on core.nix under no row of" ]]; then
      red "$JOIN names what builds on core.nix under no row of $HOLDS/, where a folder with no row may say none: say each such line in core's own words or take it out, as they stand above, since no row is added for a new line"
    else
      continue
    fi
    any=1
  done < "$WORK/join.holds.said"
  [[ -n $any ]] ||
    red "${NAME[holds]} fails at $JOIN and passes at origin's main alone, in words this read no count from, which stand above"
}
# The first of the folders after `$1`, which opens what is said of
# them, on one line into `such`, with how many more there are.
such_as() {
  local opens=$1
  shift
  such="$opens ${*:1:NAMED}"
  [[ $# -le $NAMED ]] || such+=" and $(($# - NAMED)) more, each named above"
}
found_notes() {
  local line into='' folder total left given=$WORK/join.given
  local -a silent=() inline=() harness=()
  while IFS= read -r line; do
    case $line in
      "These folders don't say what they hold: "*) into=silent ;;
      "These folders are waiting for a note they now have, or are gone; take") into=spoken ;;
      "  "?*)
        folder=${line#  }
        if [[ $into == silent ]]; then
          silent+=("$folder")
        elif [[ $into == spoken ]] && grep -qxF -- "$folder" "$given/inline"; then
          inline+=("\"$folder\"")
        elif [[ $into == spoken ]]; then
          harness+=("\"$folder\"")
        fi
        ;;
      *) ;;
    esac
  done < "$WORK/join.notes.said"
  if [[ ${#harness[@]} -gt 0 ]]; then
    total=$(grep -c . "$given/harness") || total=0
    left=$((total - ${#harness[@]}))
    such_as "take out the line(s)" "${harness[@]}"
    red "$NOTES lists $total folder(s) still waiting to say what they hold, and $JOIN leaves $left of them waiting: $such, each folder having its note there or being gone"
  fi
  if [[ ${#inline[@]} -gt 0 ]]; then
    total=$(grep -c . "$given/inline") || total=0
    left=$((total - ${#inline[@]}))
    such_as "take out the line(s)" "${inline[@]}"
    red "the list \`waiting\` of ${NAME[notes]} in $CHECKS holds $total folder(s), and $JOIN leaves $left of them waiting: $such, each folder having its note there or being gone"
  fi
  if [[ ${#silent[@]} -gt 0 ]]; then
    such_as "give each a README.md, or a line of its parent's README.md that opens with its name:" "${silent[@]}"
    red "${#silent[@]} folder(s) of $JOIN say nothing of what they hold, and the list of folders still waiting takes no new one: $such"
  fi
  [[ $((${#harness[@]} + ${#inline[@]} + ${#silent[@]})) -gt 0 ]] ||
    red "${NAME[notes]} fails at $JOIN and passes at origin's main alone, in words this read no folder from, which stand above"
}

joined=$(bare merge-tree --write-tree "$MAIN" "$HEAD" 2> /dev/null)
rc=$?
joined=${joined%%$'\n'*}
if [[ $rc != 0 || ${#joined} -lt 40 || $joined == *[!0123456789abcdef]* ]]; then
  say "unread: git makes no one tree of main $MAIN and the head $HEAD in this clone (merge-tree ended $rc), so no list was read, and the gate says what git couldn't join"
  exit 0
fi

# How each rule stands: `asked` while it is still to be judged, then
# `held`, `red`, `mains` or `unread`, with why for the last.
declare -A stands=() since=()
unread() {
  stands[$1]=unread
  since[$1]=$2
}
# Whether the machine has what the rule `$1` runs with.
tooled() {
  why="this machine has no ripgrep (rg) on its path, which the rule counts with"
  [[ $1 == notes ]] || command -v rg > /dev/null 2>&1 || return 1
  why="this machine's ripgrep has no PCRE2, which the rule's patterns are written in"
  [[ $1 != holds ]] || rg --pcre2-version > /dev/null 2>&1
}
for rule in waits holds notes; do
  script=$RULES/${NAME[$rule]}.sh
  ours=$(bare rev-parse --verify --quiet "$MAIN:$script" 2> /dev/null) || ours=
  theirs=$(bare rev-parse --verify --quiet "$joined:$script" 2> /dev/null) || theirs=
  if [[ -z $theirs ]]; then
    unread "$rule" "the tree holds no $script"
  elif [[ $theirs != "$ours" ]]; then
    unread "$rule" "the head moves $script, and only main's own copy of a rule is run here"
  elif ! tooled "$rule" || ! "given_$rule" "$joined" "$WORK/join.given"; then
    unread "$rule" "$why"
  else
    stands[$rule]=asked
  fi
done

# Judges each rule still asked over the tree `$1`, laid as `$2`, all
# at once, and leaves how each ended beside it. Where the tree can't
# be laid, or holds a submodule, which git lays as an empty folder
# and a check's tree doesn't hold, those it would misjudge are unread.
judged() {
  local at=$2 rule links
  local -a asked=()
  for rule in waits holds notes; do [[ ${stands[$rule]} != asked ]] || asked+=("$rule"); done
  [[ ${#asked[@]} -gt 0 ]] || return 0
  if ! laid "$1" "$at"; then
    for rule in "${asked[@]}"; do unread "$rule" "the tree couldn't be laid in $WORK, as the lines above say"; done
    plain < "$WORK/git.said"
    return 0
  fi
  links=$("${clean[@]}" GIT_INDEX_FILE="$WORK/$at.index" git ls-files --stage 2> /dev/null | grep -c '^160000 ') || links=0
  for rule in "${asked[@]}"; do
    if [[ $rule == notes && $links != 0 ]]; then
      unread notes "the tree holds $links submodule(s), which git lays as empty folders and a check's tree doesn't hold"
    else
      run "$at" "$rule" &
    fi
  done
  wait
}

judged "$joined" join
failing=()
for rule in waits holds notes; do
  [[ ${stands[$rule]} == asked ]] || continue
  verdict join "$rule"
  case $ended in
    held) stands[$rule]=held ;;
    failed) failing+=("$rule") ;;
    *)
      echo "-- what ${NAME[$rule]} said over $JOIN"
      head -n 40 "$WORK/join.$rule.said" | plain
      unread "$rule" "its script $ended"
      ;;
  esac
done

# A rule that fails over the tree of the two is the head's to mend
# only where main alone passes it.
for rule in "${failing[@]}"; do
  "given_$rule" "$MAIN" "$WORK/main.given" ||
    unread "$rule" "it fails at $JOIN, and at origin's main alone it couldn't be read, since $why, so whose the failure is isn't known here"
done
judged "$MAIN" main
reds=0
for rule in "${failing[@]}"; do
  [[ ${stands[$rule]} == asked ]] || continue
  verdict main "$rule"
  case $ended in
    held)
      stands[$rule]=red
      reds=$((reds + 1))
      ;;
    failed) stands[$rule]=mains ;;
    *) unread "$rule" "it fails at $JOIN, and at origin's main alone its script $ended, so whose the failure is isn't known here" ;;
  esac
done

for rule in waits holds notes; do
  [[ ${stands[$rule]} == red ]] || continue
  echo "-- what ${NAME[$rule]} said over $JOIN"
  head -n 80 "$WORK/join.$rule.said" | plain
done
for rule in waits holds notes; do
  case ${stands[$rule]} in
    held) say "${NAME[$rule]} holds at $JOIN" ;;
    mains) say "${NAME[$rule]} fails at $JOIN and at origin's main alone too, which is main's own red and holds no head here: the run's end says whether the head adds to it" ;;
    red) ;;
    *) say "unread: ${NAME[$rule]} wasn't read at $JOIN, since ${since[$rule]}; the run's end judges it as it did" ;;
  esac
done
for rule in waits holds notes; do
  [[ ${stands[$rule]} != red ]] || "found_$rule"
done
[[ $reds == 0 ]]
