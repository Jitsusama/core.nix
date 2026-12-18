#!/usr/bin/env bash
# A writer lands its own harness head: this lays the one run that
# gates it, waits for that run's end and says whether the head may
# merge. No cell gates a head, lays a run for one or merges one.
#
#   git fetch -q origin main &&
#     git show FETCH_HEAD:harness/scripts/head-lands/lay.sh |
#     bash -s -- ADDRESS FULLSHA BRANCH [AGAIN]
#
# run from a checkout of the repository, as a background command of
# the writer's session, so its end starts the writer's turn. It is
# main's copy that runs, never the head's. ADDRESS is the writer's own
# mesh address, FULLSHA the head as origin's BRANCH holds it. It sends
# no message and asks nobody anything.
#
# Before it a writer asked the cell that held the harness's gate to
# gate its sha, and a second cell merged what passed. On 17 December
# the first was sent 6,165 messages and the second 3,327, about two
# thirds of what cells sent the first being that one round: gate this
# sha, here is the new sha, will you lay it. Each step of the round
# was a read of git, a count or a run laid, so it is a program here
# and whoever wrote the head runs it.
#
# What it reads first, of origin by git alone, refusing with the step
# that mends each, since a head that can't land costs a run otherwise:
#
# - origin's BRANCH is at FULLSHA, and origin's main doesn't hold it;
# - the head moves a path under harness/, the folder this gate judges;
# - the head meets origin's main at one commit: the host refuses one
#   that meets it at more as a conflict, where git merges it clean;
# - git makes one tree of origin's main and the head.
#
# It reads no count: the gate's own count rules refuse a head in
# seconds at what git makes of main and the head, and the repository's
# gate judges the counts of what lands.
#
# Then it lays ONE run folder in the machine's run road, whose run.sh
# is main's copy of laid-run.sh beside this file with its settings said
# before its text. A run machine takes the folder, runs it and sends
# ./out back; the road lays a file under ended/ named for the run
# when that is done. The run gates the head at what git makes of main
# and the head, builds the checks the change moved, weighs the merged
# folder where main moved it meanwhile, gates again by itself, twice
# at most, where main moved past what a gate judged, and asks the
# repository's own gate, whose yes is written on the head where the
# host shows it (laid-run.sh says each step). This waits for the run's
# end and prints what it left, ending 0 on a yes.
#
# While it waits it prints each step the run says, as the road
# carries it: the run adds a line a step to its out/said.txt, and a
# road that carries those as the run goes adds each to said/TAG in
# its folder at the writer's seat, which this reads each two seconds.
# On 18 December a run was weighed four times in 72 minutes, the
# repository's gate refusing it each time for the same count, and
# its writer's seat showed nothing between the lay and the end:
# three cells read the refused run as a hung one. Now the line of a
# refusal is printed as it is carried, with the gate's reason in it,
# and whoever reads the lay's output, or said/TAG, reads the run as
# it stands. On a road that carries nothing before a run's end the
# lay waits as it did, and the result says each step.
#
# The writer then merges its own head: `review_offer merge` with the
# head's whole id as expectedHead, which finds the yes standing and
# merges. A yes another holder owes before the gate (docs/
# before-the-gate.md) stays the writer's to get, and nothing here
# asks anybody for one. One of them the repository's gate does hold
# a head to: a his-side reader's read, of a head that moves a file
# tools/merge-net/his-side.txt lists. A writer that hadn't asked for
# it heard so only at its run's end, twenty minutes in, and laid a
# second run once it was written. So where the head moves a listed
# file, by this file's own plain read of main's list (the gate's read
# is the one that counts), the lay says so as it lays, and the writer
# asks for the read while the run goes; the run asks the gate again
# for fifteen minutes for a read written meanwhile.
#
# A run's name is the writer's address, `hl`, and eight characters of
# the head, and a name runs once. Run again for the same head, this
# lays nothing and waits for the run already laid, so a session begun
# again mid-run loses nothing. AGAIN (2, 3, a word of at most four
# small letters or digits) names another run of the same head, for a
# head a machine failed or one main moved past after its yes.
#
# Where the road lies and what a run machine keeps are the machine's
# to say, and nothing here names either. A machine with a run road
# says both in one file, head-lands/machine.sh, which its setup lays
# for every account under /etc/xdg (each folder XDG_CONFIG_DIRS
# names, where that is set) and an account may lay for itself under
# ~/.config (XDG_CONFIG_HOME, where set), the account's read first:
# bash a run of its road begins with, written into each run laid
# after its settings, with two lines among its comments that this
# reads,
#
#   # road FOLDER      the road's folder, which holds inbox/ and ended/
#   # carried FOLDER   where a run's out comes back, a folder a run
#
# Where no line says the second, the road's own word of a run's end
# is read for where its out came back.
#
# Settings, each a machine's or a test's to say: HEAD_LANDS_MACHINE,
# that file by another path; HEAD_LANDS_ROAD and HEAD_LANDS_CARRIED,
# which stand over its two lines; HEAD_LANDS_FROM, the commit
# laid-run.sh is read from in place of origin's main, for the head
# that changes it; HEAD_LANDS_WAIT, the seconds it waits for the run's
# end, three hours where unsaid; HEAD_LANDS_CORES, what the run asks
# of the road, 48 where unsaid; HEAD_LANDS_PAUSE, the seconds before
# a read of origin that failed is made again, and as many more before
# each after it, 3 where unsaid.
#
# It ends 0 on a yes; 1 where the run ended with none, having printed
# why; 3 where the wait ran out, the run still going; 64 for words of
# no form; 65 for a head it refuses to lay; 69 where the machine
# names no run road or the checkout no such origin.

PROGRAM=harness/scripts/head-lands/laid-run.sh
HIS_SIDE=tools/merge-net/his-side.txt

# Of the paths on its input, a line each, those the list in LIST
# names: a line of it whole, or a folder of it (a line ending in a
# slash) the path lies under, a test or a README apart. A line's
# trailing ? or ~ is a mark and no part of its path.
read -r -d '' LISTED << 'LISTS' || true
BEGIN {
  count = split(ENVIRON["LIST"], lines, "\n")
  for (i = 1; i <= count; i++) {
    line = lines[i]
    gsub(/^[ \t]+|[ \t]+$/, "", line)
    if (line == "" || line ~ /^#/) continue
    while (line ~ /[ \t][?~]$/) sub(/[ \t]+[?~]$/, "", line)
    if (line ~ /\/$/) folders[line] = 1; else files[line] = 1
  }
}
($0 in files) { print; next }
{
  parts = split($0, part, "/")
  if (part[parts] == "README.md" || part[parts] == "tests.rs") next
  for (i = 1; i < parts; i++) if (part[i] == "tests") next
  for (folder in folders) if (index($0, folder) == 1) { print; next }
}
LISTS

# Ends `$1`, saying `$2`.
refused() {
  echo "head-lands: $2" >&2
  exit "$1"
}
# What a file holds is another program's to write, so no return or
# escape of its own reaches whoever reads this, and a line is bounded,
# at `$1` characters where that is said.
plain() { tr -d '\000-\010\013-\037\177' | cut -c1-"${1:-600}"; }

# A read of origin, `$@`, made again where it fails, three times
# more at the most with a longer pause before each, and each said: a
# host that refuses one connection mostly takes the next, and a lay
# that read it once ended 69 within a second of a fetch that passed.
# What git says of a failure is the host's, and is not printed.
of_origin() {
  local try pause=${HEAD_LANDS_PAUSE:-3}
  [[ -n $pause && $pause != *[!0123456789]* ]] || pause=3
  for try in 1 2 3; do
    "$@" 2> /dev/null && return
    echo "head-lands: origin wasn't read, try $try of 4, and is read again in $((try * pause)) s" >&2
    sleep "$((try * pause))"
  done
  "$@" 2> /dev/null
}
# Reads origin, refuses a head that can't land, and lays the run
# `$tag` for the head `$h` of the branch `$b`, asked by `$a`.
lay() {
  local origin heads main tip met count moved made paths such rc text laying from runtime
  local list all his
  origin=$(git remote get-url origin 2> /dev/null) ||
    refused 69 "this folder is no checkout with an origin, so nothing was read: run it from a checkout of the repository"
  heads=$(of_origin git ls-remote origin refs/heads/main "refs/heads/$b") ||
    refused 69 "origin, $origin, couldn't be read, so nothing was laid"
  main=$(awk '$2 == "refs/heads/main" { print $1 }' <<< "$heads") || main=
  tip=$(awk -v ref="refs/heads/$b" '$2 == ref { print $1 }' <<< "$heads") || tip=
  [[ ${#main} == 40 ]] || refused 69 "origin, $origin, names no main, so nothing was laid"
  [[ $tip == "$h" ]] ||
    refused 65 "origin's $b is at ${tip:-no commit}, not $h, so nothing was laid: push the head, or name the one origin holds"
  # Asked by name and kept under none: no ref of the checkout moves.
  of_origin git fetch --quiet --no-tags origin refs/heads/main "refs/heads/$b" || true
  if ! git cat-file -e "$main^{commit}" 2> /dev/null || ! git cat-file -e "$h^{commit}" 2> /dev/null; then
    refused 69 "origin's main $main and the head couldn't be fetched, or origin moved as they were, so nothing was read of them: run this again"
  fi
  ! git merge-base --is-ancestor "$h" "$main" 2> /dev/null ||
    refused 65 "origin's main $main holds $h already, so there is nothing to land"
  met=$(git merge-base --all "$main" "$h" 2> /dev/null) ||
    refused 65 "$h and origin's main $main share no commit, so nothing was laid"
  count=$(grep -c . <<< "$met") || count=0
  [[ $count == 1 ]] ||
    refused 65 "$h meets origin's main at $count commits, and the host refuses such a head as a conflict where git merges it with none: take origin's main in by one merge, push, and run this at that head"
  moved=$(git diff --name-only --no-renames "$met" "$h" -- harness 2> /dev/null) || moved=
  [[ -n $moved ]] ||
    refused 65 "$h moves no path under harness/, so it owes no harness gate and this lays none: \`merge-net ready\` is asked of it as of any head"
  made=$(git merge-tree --write-tree --name-only --no-messages "$main" "$h" 2> /dev/null)
  rc=$?
  if [[ $rc == 1 ]]; then
    paths=$(tail -n +2 <<< "$made" | LC_ALL=C sort -u | plain) || paths=
    count=$(grep -c . <<< "$paths") || count=0
    such=$(head -n 12 <<< "$paths" | cut -c1-160 | tr '\n' ' ') || such=
    refused 65 "git makes no one tree of origin's main $main and $h, where $count path(s) conflict: $such. Take origin's main in by one merge, mend them, push, and run this at that head"
  fi
  [[ $rc == 0 ]] ||
    refused 69 "git couldn't say what it makes of origin's main $main and $h (merge-tree ended $rc), so nothing was laid: that is this machine's git and no fault of the head"

  from=${HEAD_LANDS_FROM:-$main}
  text=$(git cat-file blob "$from:$PROGRAM" 2> /dev/null) ||
    refused 69 "$from holds no $PROGRAM, so there is no run to lay"
  laying=$(mktemp -d "$road/.laying.XXXXXX") ||
    refused 69 "nothing could be written under $road, so nothing was laid"
  runtime=$(readlink -f "${XDG_STATE_HOME:-$HOME/.local/state}/pi-host/runtime" 2> /dev/null) || runtime=
  mkdir "$laying/$tag"
  {
    echo "# needs pi-host-runtime"
    echo "# cores $cores"
    echo "# asker $a"
    echo "export HEAD_SHA=$h BRANCH=$b"
    [[ $runtime != /nix/store/* ]] || echo "export HGATE_RUNTIME=$runtime"
    [[ ! -r $machine ]] || cat "$machine"
    echo "$text"
  } > "$laying/$tag/run.sh"
  if ! bash -n "$laying/$tag/run.sh"; then
    rm -rf "$laying"
    refused 69 "$from's $PROGRAM under this machine's settings is no program bash reads, so nothing was laid"
  fi
  # Moved in whole, so the road takes a folder or none.
  if ! mv "$laying/$tag" "$road/inbox/$tag"; then
    rm -rf "$laying"
    refused 69 "the run couldn't be moved into $road/inbox, so nothing was laid"
  fi
  rmdir "$laying"
  echo "head-lands: laid $tag for $h on origin's main $main; to stop it, make the empty file $road/inbox/$tag.stop"
  list=$(git cat-file blob "$main:$HIS_SIDE" 2> /dev/null) || list=
  all=$(git diff --name-only --no-renames "$met" "$h" 2> /dev/null) || all=
  his=$(LIST=$list awk "$LISTED" <<< "$all") || his=
  if [[ -n $his ]]; then
    count=$(grep -c . <<< "$his") || count=0
    such=$(head -n 5 <<< "$his" | cut -c1-160 | tr '\n' ' ') || such=
    echo "head-lands: $h moves $count file(s) that main's $HIS_SIDE lists: ${such% }. The repository's gate says no yes of such a head until a his-side reader has read it. Unless a read of this head stands already, ask for one NOW, while the run goes, by a need put to the mesh about \"his-side read\" with the head's whole name: the run asks the gate again for fifteen minutes after a no for want of one, and ends with no yes after that"
  fi
}

# The waiter, run as a program of its own whose words hold the run's
# name: it ends when the file `$1` holds the run's end, when the
# second `$2` has come, or within two seconds of the lay's going, so
# none outlives the lay that would read the end. Read here as text,
# since the lay comes down a pipe and has no file beside it to run.
read -r -d '' WAITER << 'WAITS' || true
until [[ -s $1 ]]; do
  parent=$(ps -o ppid= -p $$ 2> /dev/null) || parent=
  [[ ${parent// /} == "$PPID" ]] || exit 4
  [[ $EPOCHSECONDS -lt $2 ]] || exit 3
  sleep 2
done
WAITS

# Prints each whole line the run has said since the last look, as
# the road has carried them into `$said`, and counts them in `told`.
# A line still being written, with no end yet, waits for the next
# look: only what a newline ends is counted. A run says no line of
# a thousand bytes, so none is cut short here. A road that has
# carried nothing has laid no file, and that is asked before the
# file is opened: the shell says a file it can't open for a
# command's input in its own words, before the command's own `2>`
# is read, so a count of no file said so at every look.
heard() {
  local lines
  [[ -r $said ]] || return 0
  lines=$(wc -l < "$said" 2> /dev/null) || return 0
  lines=$((lines))
  [[ $lines -gt $told ]] || return 0
  sed -n "$((told + 1)),${lines}p" "$said" | plain 1000 | sed "s/^/head-lands: $tag says: /"
  told=$lines
}

# Waits for the end of the run `$tag`, prints what it left and ends
# as it ended.
#
# The road tells an asker of each run's end by a line on the mesh,
# and asks an answer of one it finds at rest. A lay reads the end
# itself, so while it waits it says so where the road looks: the
# file waits/TAG in the road's folder, holding the pid of a live
# program whose words hold the run's name, which is how the road
# knows a pid for a waiter and not a number used again. The road
# then says nothing of that end. A lay that can't write the file
# waits all the same, and is told the end as any asker is.
#
# A waiter that ends with no end laid and the wait not run out, as
# one killed under the lay does, is started again and said anew: a
# lay that went on waiting with none was told its end by the road
# as well as reading it.
#
# What the run says as it goes is printed while the waiter lives,
# and what is left of it once the end is laid: a lay run again for
# the same run prints it from its first line.
await() {
  local ended=$road/ended/$tag out came waits=$road/waits/$tag
  local until=$((EPOCHSECONDS + secs)) first='' word='' waiter
  echo "head-lands: each step $tag says is printed here as the road carries it, and kept in $said"
  # However a waiter ended, the file below is what says the end.
  until [[ -s $ended ]]; do
    if [[ $EPOCHSECONDS -ge $until ]]; then
      rm -f "$waits"
      echo "head-lands: $tag has no end laid after $secs s; it runs still, and this run again waits on"
      exit 3
    fi
    bash -c "$WAITER" "head-lands-waits-$tag" "$ended" "$until" &
    waiter=$!
    { mkdir -p "$road/waits" && echo "$waiter" > "$waits"; } 2> /dev/null || true
    while kill -0 "$waiter" 2> /dev/null; do
      heard
      sleep 2
    done
    # The pause keeps a waiter that can't run from being started over
    # and over with nothing between.
    wait "$waiter" || sleep 2
  done
  rm -f "$waits"
  heard
  echo "head-lands: $tag ended"
  plain < "$ended"
  out=$carried/$tag/out
  if [[ -z $carried ]]; then
    # The road's second line of an end says where the out came back.
    came=$(awk 'NR == 2 { for (i = 1; i < NF; i++) if ($i == "at" && $(i + 1) ~ /^\//) { print $(i + 1); exit } }' "$ended") || came=
    out=$came/out
  fi
  if [[ -r $out/result.txt ]]; then
    plain < "$out/result.txt" | tail -n 80
    read -r word < "$out/result.txt" || true
  else
    echo "head-lands: the run left no result at $out/result.txt, so what it found is said above alone"
  fi
  read -r first < "$ended" || true
  if [[ $first == rc=0\ * && $word == GREEN* ]]; then
    echo "head-lands: merge it now, yourself: review_offer merge with expectedHead $h"
    exit 0
  fi
  echo "head-lands: no yes was written on $h. Mend what is said above and push, then run this at the new head; where a machine and not the head failed it, run this again at the same head with a fourth word, as 2"
  exit 1
}

# Read whole before any of it runs, and run with nothing to read: it
# comes down a pipe, and a command that read its input would take the
# rest of this text.
main() {
  set -uo pipefail
  unset GIT_DIR GIT_WORK_TREE
  local a=${1-} h=${2-} b=${3-} n=${4-}
  local machine=${HEAD_LANDS_MACHINE:-} folder
  local -a folders
  IFS=: read -r -a folders <<< "${XDG_CONFIG_HOME:-${HOME-}/.config}:${XDG_CONFIG_DIRS:-/etc/xdg}"
  for folder in "${folders[@]}"; do
    [[ -n $machine || ! -r $folder/head-lands/machine.sh ]] || machine=$folder/head-lands/machine.sh
  done
  [[ -n $machine ]] || machine=${folders[0]}/head-lands/machine.sh
  local road=${HEAD_LANDS_ROAD:-} carried=${HEAD_LANDS_CARRIED:-}
  local secs=${HEAD_LANDS_WAIT:-10800} cores=${HEAD_LANDS_CORES:-48}
  if [[ -r $machine ]]; then
    [[ -n $road ]] || road=$(awk '$1 == "#" && $2 == "road" { print $3; exit }' "$machine") || road=
    [[ -n $carried ]] ||
      carried=$(awk '$1 == "#" && $2 == "carried" { print $3; exit }' "$machine") || carried=
  fi

  # Each digit and letter named: a range takes more in some locales.
  [[ ${#a} -ge 6 && ${#a} -le 8 && $a != *[!0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ]* ]] ||
    refused 64 "'$a' is no address: say your own, six to eight capitals and digits, then the head's whole id and its branch"
  [[ ${#h} == 40 && $h != *[!0123456789abcdef]* ]] ||
    refused 64 "'$h' is no commit's whole id, so nothing was laid"
  [[ $b =~ ^[A-Za-z0-9_][A-Za-z0-9._/-]{0,119}$ ]] ||
    refused 64 "'$b' is no branch's name, so nothing was laid"
  [[ ${#n} -le 4 && $n != *[!0123456789abcdefghijklmnopqrstuvwxyz]* ]] ||
    refused 64 "the fourth word, which names another run of the same head, is at most four small letters or digits, not '$n'"
  [[ -n $secs && $secs != *[!0123456789]* && -n $cores && $cores != *[!0123456789]* ]] ||
    refused 64 "HEAD_LANDS_WAIT and HEAD_LANDS_CORES are each a count, not '$secs' and '$cores'"
  [[ -n $road ]] ||
    refused 69 "this machine names no run road, in HEAD_LANDS_ROAD or a '# road' line of $machine, so nothing was laid. Where the machine has a run road, a folder holding inbox/ and ended/ that run machines take runs from, write that file yourself, as harness/scripts/head-lands/README.md says, and run this again; where it has none, run this from a session on a machine that has one"
  [[ -d $road/inbox ]] ||
    refused 69 "this machine has no run road at $road (no inbox there), so nothing was laid: run this from a session on a machine that has one"

  local tag=${a,,}-hl${n}-${h:0:8}
  local said=$road/said/$tag told=0
  if [[ -e $road/inbox/$tag || -e $road/ended/$tag || (-n $carried && -e $carried/$tag) ]]; then
    echo "head-lands: the run $tag was laid before, so nothing is laid and this waits for it"
  else
    lay
  fi
  await
}

main "$@" < /dev/null
