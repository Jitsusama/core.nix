# shellcheck shell=bash
# The two lists main keeps among its gate's scripts, and what origin's
# main moved of each between two of its commits. gate-objects.sh
# sources it, so the gate that writes a pass asks both of one reader
# (gate_passed there).
#
# A pass names the main it was made against. Main moving on under it
# voids it only where main moved a file that decides what a lane runs
# (lanes_unmoved): the newer main's gate may then run more for the
# same head than the gate the pass was made by, and no run after the
# pass runs a lane. Any other file main's gate judges by may move
# under a pass, since a run over what git makes of the newer main and
# the head judges again what it judges; the gate then says a judge
# moved (judges_moved). The lists' own openings say what each names,
# and the shorter one why.

# The lists, by name, as main keeps them among its gate's scripts.
# JUDGES names what a gate reads of main's own tree by path, the
# judges. LANES names those of them that decide what a lane runs:
# which tests a change reaches, which lane a test runs in, whether
# test:host is owed, what a run over a join runs, which lanes there
# are.
JUDGES="judged-by-main.txt"
LANES="lanes-decided-by-main.txt"

# The folder of origin's repository the package is, nothing where it
# is the top, is gate-objects.sh's to name before it sources this, as
# the store the lists are read from is (stored there).
: "${GATE_FOLDER?gate-objects.sh, which sources this, sets it}"

# Says each path origin's main moved between the commits FROM and TO
# that the list LIST, as TO keeps it among its gate's scripts, names,
# and the list itself where it moved, a line a path: each line of the
# list is asked of git as the repository's own gate asks it, as a
# glob from the repository's top. It ends 1, saying nothing, where TO
# keeps no such list, or one that names no path, and where git
# couldn't say.
moved_of() {
  local from=$1 to=$2 list=${GATE_FOLDER:+$GATE_FOLDER/}scripts/$3 text line
  local specs=(":(top,literal)$list")
  text=$(stored cat-file blob "$to:$list" 2> /dev/null) || return 1
  while IFS= read -r line; do
    line=${line#"${line%%[![:space:]]*}"}
    line=${line%"${line##*[![:space:]]}"}
    if [[ -n $line && $line != \#* ]]; then specs+=(":(top,glob)$line"); fi
  done <<< "$text"
  [[ ${#specs[@]} -gt 1 ]] || return 1
  stored -c core.quotePath=false diff --name-only --no-renames "$from" "$to" -- "${specs[@]}" \
    2> /dev/null
}

# Whether origin's main, between the commits FROM and TO, moved
# nothing that decides what a lane runs: neither the list TO keeps of
# those files (LANES) nor a file a line of it names. It ends 1 where
# TO keeps no such list, or one that names no path, since nothing
# then says its gate runs what the gate of FROM did.
lanes_unmoved() {
  local moved
  moved=$(moved_of "$1" "$2" "$LANES") || return 1
  [[ -z $moved ]]
}

# Says what origin's main moved, between the commits FROM and TO, of
# what its gate judges by main's own copy (JUDGES, as TO keeps it):
# how many paths, a space, and the first of them as git says it,
# which quotes a name that holds a control character. It says nothing
# where main moved none, and nothing where TO keeps no such list or
# git couldn't say, since a pass stands or not by the lanes alone
# (lanes_unmoved) and this is said beside one that stands.
judges_moved() {
  local moved count
  moved=$(moved_of "$1" "$2" "$JUDGES") || return 0
  [[ -n $moved ]] || return 0
  count=$(grep -c '' <<< "$moved") || return 0
  echo "$count ${moved%%$'\n'*}"
}
