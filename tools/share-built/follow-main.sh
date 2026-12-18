# shellcheck shell=bash
# What this store built of each main of core.nix, handed on as the main's
# record lands here, for as long as this runs.
#
# share-built hands on for one main when a gate or a keeper asks it to. A
# machine that only runs heads' gates asks for a main once a gate based on
# it ends, so a main's outputs reached where others fetch them late or
# never, and what no record names never did: on 18 December every machine
# that ran gates compiled a kernel's module tree of 653 MiB for itself,
# and after a merge that moved the kernel thirty machines compiled it for
# hours, until one build of it stood where the rest fetch.
#
#   FOLLOW_MAIN_LISTING=LISTING bash tools/share-built/follow-main.sh -- PUSH [WORD...]
#
# It keeps no main and evaluates nothing: changed-checks keeps a main's
# record here, or one is carried here. At each record of a first-parent
# main it hasn't handed on for, newest merge first:
#
# 1. The share-built.sh beside this is asked for that main with PUSH, and
#    builds nothing. An output of up to 1024 MiB goes, where share-built's
#    own bound is 256, since the smaller bound left out that module tree
#    and all that refers to it; what that may cost is PUSH's to bound. One
#    row «had».
# 2. Where the main falls to this machine of those that share its builds,
#    it merged inside the hour and fewer than three builds are in hand:
#    what the record names that other checks build on and this store lacks
#    is built, and so is every kernel and Qt module beneath the main's
#    checks, named by a check or not, with ninety minutes where the rest
#    has thirty. Only the outputs lacking are asked for, by name, and never
#    one named debug, which no check rests on: asked for every output, a
#    machine compiled qtbase twice on 18 December for its debug alone. The
#    build is made here and not by share-built's --build, which holds this
#    store's hand-on lock for the whole build, so no other main and no
#    gate could hand on beside it. share-built is asked again. One row
#    «built».
# 3. Each row waits for every path of its main that this store handed on
#    in the last four hours to stand where PUSH puts them, as LISTING says
#    it. Where not all stand at the first look the row is written at once
#    with no second, so a restart finds it to wait for again, and written
#    once more, the same but for that second, when they do, four hours at
#    the most. A call whose push share-built cut short, that failed, as
#    one that said no line did, or that found this store's hand-on lock
#    held at every try gives one row with no second and no wait. Where the store doesn't say what a
#    main's derivations make, its row waits for every path handed on in
#    those four hours, and where it doesn't say what the store lacks, the
#    row «built» says so with no second: a store that wasn't heard is
#    never read as a main that stands.
# 4. A merge that moves the kernel's package or a patch of it, a Qt patch
#    of the shell's or flake.lock makes every machine compile a kernel or
#    Qt until one build of it can be fetched. A machine that runs gates
#    holds too few of a main's derivations to know such an output as that
#    main's, so steps 1 and 2 never hand one on. So, each five minutes,
#    every output this store built itself whose name is a kernel's or a Qt
#    module's, that LISTING doesn't list and that is no larger than the
#    bound of step 1, is handed to PUSH, whichever head's run built it: an
#    output's path names its derivation, so only a machine that asks for
#    that very derivation takes it. The names take in more than compiles:
#    a kernel's modules output is one, and an output of the same name of a
#    few MiB is a join of a module tree that each machine makes for itself
#    in seconds, which goes too and spares nobody a build. They go to
#    PUSH as many at once as share-built's own go, each part kept as it
#    goes, and each of a part that failed is offered alone, so one that
#    PUSH can't carry holds back no other. One row «wide» for each such
#    hand-on, and one with no second at each main whose merge moved such
#    a file.
#
# A row is ten fields between tabs, in puts.tsv: the main, the second it
# merged, the second its record was met here, the second handed on, the
# second all of it stood (0 where not yet), how many paths the call
# handed on, this machine's name, had, built or wide, how many of the
# record's derivations this store holds of how many, and what share-built
# or the build said. newest-put.sh, beside this, reads them.
#
# What the caller gives, in its environment, and nothing here names one:
#
#   FOLLOW_MAIN_LISTING  a program that prints, a line each, the name of
#                         each narinfo where PUSH puts them and the time it
#                         was put as date reads one, 0123abcd.narinfo
#                         2026-12-18T11:44:03Z; it must be given
#   FOLLOW_MAIN_FOLDER   where this keeps its rows, logs and clone; under
#                         share-built's own state folder where unsaid
#   FOLLOW_MAIN_NAME     this machine in its rows; the name bash knows it
#                         by where unsaid
#   FOLLOW_MAIN_OF       how many machines share the mains' builds, and
#   FOLLOW_MAIN_TURN     which of them this is, from 0: a main's build
#                         falls to one of them by its name, so they never
#                         build one main as many times; every main falls
#                         to this machine where unsaid, and none where it
#                         is none, on a machine that only hands on
#   FOLLOW_MAIN_THROUGH  a program step 2's build is run through, given
#                         the build as its words, as a machine that runs a
#                         build only where its cores fit has
#   FOLLOW_MAIN_CARRY    a program run with the file of the newest 400
#                         rows as its one word, five minutes apart at the
#                         least and only where they differ from the last
#                         it took, to take them where newest-put.sh reads
#   FOLLOW_MAIN_SIGNED_BY  the name of the key this store signs with:
#                         step 4 then hands on only what bears it
#   FOLLOW_MAIN_WAITS    how long a row waits for its paths to stand, in
#                         seconds; four hours where unsaid
#
# It runs with what its caller's path holds: git, nix, nix-store, flock
# and what LISTING and PUSH need. On 18 December a copy of this that set a
# path of its own found no program to list with, hid that, and no row said
# a second for hours: a listing that fails is said in follow.log, once for
# each run of failures. It ends nothing and removes nothing but its own
# logs past two days; stopping it changes nothing else.
#
# Its rows' waits, its builds and step 4 run beside it, and it ends none
# of them when it ends: whatever keeps it running ends its whole group,
# as a unit does, or the one begun next runs beside what the last left.
# A restart takes up a main whose hand-on was begun and a row «had» or
# «built» left waiting. It takes up no build that was in hand, whose
# main then has no row «built», and no row «wide» left waiting: what
# either would have handed on goes with a later main's call or pass.
#
# A store whose nix signs nothing it builds hands on nothing another
# machine takes, so while nix.conf names no key the follower hands on
# and builds for no main and step 4 rests: it says so once, looks again
# each minute, and once a key is named takes up the mains whose records
# came meanwhile. On 18 December a switch took one machine's key, and
# for eighty minutes each row it wrote said a push that failed. Whether
# it signs is nix's own word, the keys nix config show says it signs
# with, so a key named in a file nix.conf includes is read, and an ask
# of it that fails reads as none. What the store built while none was named
# bears no signature once one is: a PUSH that refuses such an output
# cuts short each later call that offers it, until it is signed or gone.
#
# Long because its four steps are one loop over one folder's files, each
# writing its rows through the same wait for the listing, and a seventh
# of it is this comment: a step in a file of its own would be read by
# this file alone, with every name here passed to it.
#
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

usage() {
  printf '%s\n' "✕ follow-main $1" \
    "  try  bash tools/share-built/follow-main.sh --help" >&2
  exit 64
}

case ${1:-} in
-h | --help)
  cat << 'EOF'
follow-main  what this store built of each main, handed on as its record lands

EXAMPLES
  FOLLOW_MAIN_LISTING=LISTING bash tools/share-built/follow-main.sh -- PUSH

ENVIRONMENT
  FOLLOW_MAIN_LISTING    a program that lists where PUSH puts, name and time
  FOLLOW_MAIN_FOLDER     where the rows, logs and clone are kept
  FOLLOW_MAIN_NAME       this machine in its rows
  FOLLOW_MAIN_OF         how many machines share the mains' builds
  FOLLOW_MAIN_TURN       which of them this is, from 0, or none to build none
  FOLLOW_MAIN_THROUGH    a program a build is run through
  FOLLOW_MAIN_CARRY      a program given the file of the newest rows
  FOLLOW_MAIN_SIGNED_BY  the key a kernel or Qt handed on must bear
  FOLLOW_MAIN_WAITS      how long a row waits for its paths, in seconds

EXIT
  0 another follower runs in the folder
  1 it couldn't begin, or a step of its own ended: follow.log says which
  64 asked wrongly
EOF
  exit 0
  ;;
--) shift ;;
*) usage "takes -- and a command" ;;
esac
[ "$#" -gt 0 ] || usage "takes a command after --"
push=("$@")

home=${HOME:-}
listing=${FOLLOW_MAIN_LISTING:-}
[ -n "$listing" ] ||
  usage "takes, as FOLLOW_MAIN_LISTING, a program that lists where the command puts"
folder=${FOLLOW_MAIN_FOLDER:-${XDG_STATE_HOME:-$home/.local/state}/share-built/follow-main}
[[ $folder == /* ]] || usage "takes a folder named from / as FOLLOW_MAIN_FOLDER, not $folder"
name=${FOLLOW_MAIN_NAME:-}
if [ -z "$name" ]; then name=${HOSTNAME:-}; fi
[[ $name =~ ^[A-Za-z0-9._-]+$ ]] ||
  usage "takes letters, digits, dots and dashes as FOLLOW_MAIN_NAME, not $name"
of=${FOLLOW_MAIN_OF:-1}
turn=${FOLLOW_MAIN_TURN:-0}
[[ $of =~ ^[1-9][0-9]{0,3}$ ]] || usage "takes a count above 0 as FOLLOW_MAIN_OF, not $of"
if [ "$turn" != none ] && { [[ ! $turn =~ ^(0|[1-9][0-9]{0,3})$ ]] || [ "$turn" -ge "$of" ]; }; then
  usage "takes none or a turn below FOLLOW_MAIN_OF as FOLLOW_MAIN_TURN, not $turn of $of"
fi
through=()
if [ -n "${FOLLOW_MAIN_THROUGH:-}" ]; then through=("$FOLLOW_MAIN_THROUGH"); fi
carry=${FOLLOW_MAIN_CARRY:-}
signed_by=${FOLLOW_MAIN_SIGNED_BY:-}
# Where main is fetched from, which a test names a made repository as.
from=${FOLLOW_MAIN_FROM:-https://github.com/Jitsusama/core.nix.git}
# How old the listing kept may be before a look reads it anew, so one
# read serves every row that waits, and how far apart two carries are:
# each may make a folder of its own where it lands. In seconds.
list_age=${FOLLOW_MAIN_LIST_AGE:-30}
carry_each=${FOLLOW_MAIN_CARRY_EACH:-300}
# How long a row waits for its paths to stand, which is how far back a
# call's hand-on is still waited for and a row left waiting is taken up
# again at a restart.
waits=${FOLLOW_MAIN_WAITS:-14400}
for bound in "$list_age" "$carry_each" "$waits"; do
  [[ $bound =~ ^[0-9]{1,9}$ ]] ||
    usage "takes whole seconds as its FOLLOW_MAIN_ bounds, not $bound"
done
# What share-built is asked with, where the caller sets none: fifteen
# minutes for a main's pushes, sixteen outputs at once, and the largest
# output of step 1, in MiB, which step 4 holds to as well.
within=${SHARE_BUILT_WITHIN:-900}
at_once=${SHARE_BUILT_AT_ONCE:-16}
largest=${SHARE_BUILT_LARGEST:-1024}
[[ $largest =~ ^[1-9][0-9]{0,8}$ ]] ||
  usage "takes whole MiB above 0, nine digits at most, as SHARE_BUILT_LARGEST, not $largest"
[[ $at_once =~ ^[1-9][0-9]{0,3}$ ]] ||
  usage "takes a count above 0 as SHARE_BUILT_AT_ONCE, not $at_once"
[[ $within =~ ^[1-9][0-9]{0,8}$ ]] ||
  usage "takes whole seconds above 0 as SHARE_BUILT_WITHIN, not $within"

# A row waits by looks half a minute apart. A kernel or Qt goes each
# five minutes. A main merged over an hour before its record was met is
# not built for, and one over three hours is left: a store's first run
# meets sixty records, newer mains name nearly all an old one names, and
# what it alone names no gate bases on any more.
look_each=30
looks=$((waits / look_each))
wide_each=300
builds_since=3600
left_since=10800
# What share-built's line says of a call whose push was cut short, of
# one that failed, which under load is a step of its own ending or the
# store not saying what closures hold, and of one that found this
# store's hand-on lock held. The dot stands for the mark a kept line
# has lost. A record gone when share-built read it, as one a whole keep
# of its main has set aside for the minutes it evaluates, failed too.
cut_short='dropped until a later run'
failed='a step of its own ended|the store didn.t say what the closures|no record of'
held='another share-built hands on or bounds'
# A record met this long before a fetch of main began names a commit
# that fetch would hold were it a main, with room for a clock that
# differs from the one its record was made by.
resolved_after=60
# A kernel's or a Qt module's derivation, an output of one by its name in
# the store, and the files whose move makes every machine build one.
kernel_or_qt='/[0-9a-z]{32}-(linux-[0-9][0-9.]*|qt[a-z0-9]*-[0-9][0-9.]*)\.drv$'
widely_built='^[0-9a-z]{32}-(linux-[0-9][0-9.]*(-modules|-dev|-modules-shrunk)?'
widely_built+='|qt[a-z0-9]*-[0-9][0-9.]*(-dev|-bin)?)$'
moves_widely='^modules/kernel/(package\.nix|[^/]*\.patch)$'
moves_widely+='|^modules/quickshell/qt[a-z0-9]*-[^/]*\.patch$|^flake\.lock$'

system=${SHARE_BUILT_SYSTEM:-x86_64-linux}
records=${XDG_CACHE_HOME:-$home/.cache}/changed-checks
state=${XDG_STATE_HOME:-$home/.local/state}/share-built
handed=$state/handed-on
# The share-built beside this, named from / since this works in its folder.
beside=$(dirname "${BASH_SOURCE[0]}")
beside=$(cd "$beside" && pwd)
share_built=$beside/share-built.sh
store=${NIX_STORE_DIR:-/nix/store}
conf=${NIX_CONF_DIR:-/etc/nix}/nix.conf
# Every time it says is UTC's, and git asks nothing of a terminal.
export TZ=UTC GIT_TERMINAL_PROMPT=0

mkdir -p "$folder/done" "$folder/logs" "$folder/building" "$folder/rows"
cd "$folder"

# One line in follow.log, with the second it was said.
say() {
  printf 'follow-main %(%FT%TZ)T %s\n' -1 "$*" >> "$folder/follow.log"
}
# What another program said, as one line of plain letters.
plain() {
  tr -c 'A-Za-z0-9 .,:;_/=\n-' '?' | cut -c 1-220
}

exec 9> lock
if ! flock --nonblock 9; then
  say "another follower holds this folder's lock: this one ends"
  exit 0
fi
# A step that fails ends the follower, or the part of it that ran beside
# the loop, and says where: whatever keeps it running begins it again,
# and a main begun and a row left waiting are taken up as below.
set -E
trap 'say "a step of its own ended $? at line $LINENO"' ERR

say "begins, pid $$, as $name, turn $turn of $of that share the mains' builds"
# Sets signs to whether this store's nix signs what it builds, by the
# keys nix itself says it signs with: asked of nix, not read from
# nix.conf, since a machine's key may be named in a file that includes.
# An ask that fails names none.
signs=''
ask_signs() {
  local keys
  keys=$(timeout 60 nix config show secret-key-files 2> /dev/null) || keys=''
  signs=''
  if [[ $keys == *[![:space:]]* ]]; then signs=yes; fi
}
if [ ! -r "$share_built" ]; then
  say "no share-built.sh stands beside this ($share_built): ends"
  exit 1
fi
# The clone holds commits alone, and fetches the two trees of a merge
# when step 4 asks what it moved.
if [ ! -d core.git ]; then
  rm -rf core.git.making
  if timeout 600 git clone --quiet --bare --filter=tree:0 --single-branch --branch main \
    "$from" core.git.making < /dev/null >> follow.log 2>&1; then
    mv core.git.making core.git
  else
    say "the clone of $from failed: ends, to be begun again"
    exit 1
  fi
fi
rm -f building/*
# A main whose hand-on was begun and not ended when the follower last
# stopped is handed on for again: what it carried then is kept by
# share-built and goes no second time.
begun=$(grep -rl '^begun ' "$folder/done" || true)
if [ -n "$begun" ]; then xargs -r -d '\n' rm -f <<< "$begun"; fi

# Asks the store of the paths on its standard input, a line each, with
# the words given, and is left after two minutes. An ask that fails says
# what it had said by then and fails nothing: under load one does, and
# the main's call or its row then says less, where ending here would
# leave the main with neither.
ask=(timeout --kill-after=10 120 xargs -r -d '\n')
asked() {
  sed '/^$/d' | "${ask[@]}" "$@" || true
}

# Reads what LISTING says into the file listed, a line each of a narinfo's
# name and the second it was put, where that file is older than its age:
# one read serves every row that waits. A listing that fails, names no
# narinfo or says a time date can't read leaves the file as it stood and
# is said, once for each run of failures, so a wait that can find no
# second is never silent.
list() {
  (
    flock 7
    # The age is the last ask's, whether or not it could be read: a
    # listing that fails is asked again once in that time, not by every
    # row that waits, each behind the last.
    now=$(date +%s)
    written=$(stat -c %Y listed.said 2> /dev/null || echo 0)
    if [ $((now - written)) -lt "$list_age" ]; then exit 0; fi
    ended=0
    timeout 120 "$listing" < /dev/null > listed.said 2> listing.err || ended=$?
    awk 'NF == 2 && $1 ~ /^[0-9a-z]+\.narinfo$/' listed.said > listed.lines
    seconds=''
    if [ "$ended" = 0 ] && [ -s listed.lines ]; then
      seconds=$(awk '{ print $2 }' listed.lines | date -f - +%s 2>> listing.err) || seconds=''
    fi
    if [ -n "$seconds" ]; then
      narinfos=$(awk '{ print $1 }' listed.lines)
      paste -d ' ' <(printf '%s\n' "$narinfos") <(printf '%s\n' "$seconds") |
        sort -u > listed.next
      mv listed.next listed
      rm -f listing.failed
    elif [ ! -e listing.failed ]; then
      touch listing.failed
      why=$(tail -n 1 listing.err | plain)
      say "the listing of where the push puts failed ($listing ended $ended), so no row" \
        "can say a second until one succeeds: $why"
    fi
  ) 7>> listing.lock
}

# Sets stood to the second the last of the paths the file $1 names came
# to stand, which is the newest of their narinfos' seconds as listed (a
# narinfo is put after its nar), or to 0 where one of them is still not
# listed after $2 looks. With no path named it is this second.
stood=0
stood_by() {
  local left=$2 want
  want=$(sed -n 's|.*/\([0-9a-z]\{32\}\)-.*|\1.narinfo|p' "$1" | sort -u)
  stood=$(date +%s)
  if [ -z "$want" ]; then return 0; fi
  while :; do
    list
    stood=0
    if [ -s listed ]; then
      stood=$(awk '
        NR == FNR { want[$1] = 1; next }
        $1 in want { seen[$1] = 1; if ($2 + 0 > last) last = $2 + 0 }
        END { for (one in want) if (!(one in seen)) last = 0; print last + 0 }
      ' <(printf '%s\n' "$want") listed)
    fi
    left=$((left - 1))
    if [ "$stood" -gt 0 ] || [ "$left" -le 0 ]; then return 0; fi
    sleep "$look_each"
  done
}

# One call of share-built for the main $1 with no build, one at a time
# among this follower's own, and made again where another's run holds
# this store's hand-on lock, as a gate's does for its base, five minutes
# at the most. It leaves share-built's line in $2.line, what the call
# handed on in $2.handed, what its row waits for in $2.all and, in
# $2.ended, whether it handed on, was cut short, failed or found the
# lock held to the last: read from the line as share-built said it,
# since the line kept is cut to fit a row and may have lost the words.
share() {
  local main=$1 log=$2 line ended=handed
  (
    flock 8
    mkdir -p "$state"
    touch "$handed"
    again=0
    while :; do
      # Counted anew at each try: what the run that held the lock handed
      # on meanwhile is its own, not this call's.
      before=$(wc -l < "$handed")
      SHARE_BUILT_WITHIN=$within SHARE_BUILT_AT_ONCE=$at_once SHARE_BUILT_LARGEST=$largest \
        bash "$share_built" "$main" -- "${push[@]}" < /dev/null > "$log.out" 2>> "$log.err" ||
        true
      again=$((again + 1))
      if ! grep -q "$held" "$log.out" || [ "$again" -gt 30 ]; then break; fi
      sleep 10
    done
    tail -n "+$((before + 1))" "$handed" > "$log.handed"
    # A row waits for all of this main's that this follower handed on
    # within the time a row waits, at this call or before it: the outputs of what
    # its checks build on among what its calls handed on. What an older
    # main's call carried may still be on its way when a newer main, with
    # nothing new, is handed on for. It isn't share-built's own list,
    # which holds every path since the store was made: one never put,
    # days ago, would keep every later main from ever being said to stand.
    if [ -s "logs/$main.beneath" ]; then
      # A log the loop removes meanwhile, past its two days, fails no call.
      { find logs -name '*.handed' -mmin "-$((waits / 60))" -exec cat {} + || true; } |
        sort -u > "$log.recent"
      makes=$(sed '/^$/d' "logs/$main.beneath" | "${ask[@]}" nix-store --query --outputs) ||
        makes=''
      if [ -n "$makes" ]; then
        grep -xFf <(printf '%s\n' "$makes") "$log.recent" | sort -u > "$log.all" || true
      else
        # An ask that failed names nothing, and a row that waited for
        # nothing would say its main stood, unlooked for.
        cp "$log.recent" "$log.all"
        say "main ${main:0:12}: the store didn't say what its derivations make, so its" \
          "row waits for every path handed on of late"
      fi
    else
      cp "$log.handed" "$log.all"
    fi
  ) 8>> share.lock
  line=$(grep -a '^share-built: ' "$log.out" | tail -n 1 || true)
  if [ -z "$line" ]; then
    # One ended from outside, or that refused how it was asked, says no
    # line: read as handed on, its row would say its main stood.
    ended=failed
    line='share-built said no line, as one ended from outside or asked wrongly does'
  elif grep -qE "$failed" <<< "$line"; then
    ended=failed
  elif grep -q "$held" <<< "$line"; then
    ended=held
  elif grep -q "$cut_short" <<< "$line"; then
    ended=short
  fi
  echo "$ended" > "$log.ended"
  plain <<< "$line" > "$log.line"
}

# Hands CARRY the newest 400 rows, where one is given, the last carry is
# far enough behind and they aren't the rows it took last. A row written
# between two goes at a later turn of the loop, which asks this too: a
# main's second is mostly written inside five minutes of its first row,
# and hours may pass before another row is.
carry_rows() {
  if [ -z "$carry" ] || [ ! -s puts.tsv ]; then return 0; fi
  (
    flock 6
    now=$(date +%s)
    last=$(stat -c %Y carry.last 2> /dev/null || echo 0)
    if [ $((now - last)) -lt "$carry_each" ]; then exit 0; fi
    touch carry.took
    tail -n 400 puts.tsv > "rows/puts-$name.tsv"
    if [ "$(< "rows/puts-$name.tsv")" = "$(< carry.took)" ]; then exit 0; fi
    if timeout 60 "$carry" "$folder/rows/puts-$name.tsv" < /dev/null > carry.last 2>&1; then
      cp "rows/puts-$name.tsv" carry.took
    else
      why=$(tail -n 1 carry.last | plain)
      say "the carry of the rows failed: $why"
    fi
  ) 6>> carry.lock
}

# Writes one row, says it and has the rows carried: the main, when it
# merged, when its record was met, when it was handed on, when it stood,
# how many paths, the kind, the store's share and the line.
put_row() {
  local main=$1 merged=$2 met=$3 handed_at=$4 stood_at=$5 paths=$6 kind=$7 holds=$8 line=$9
  local stands='not yet, and is waited for' said
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$main" "$merged" "$met" "$handed_at" \
    "$stood_at" "$paths" "$name" "$kind" "$holds" "$line" >> puts.tsv
  if [ "$stood_at" -gt 0 ]; then
    printf -v stands '%(%TZ)T, %s s after the merge' "$stood_at" "$((stood_at - merged))"
  fi
  printf -v said 'merged %(%TZ)T, record here %(%TZ)T, handed on %s by %(%TZ)T' \
    "$merged" "$met" "$paths" "$handed_at"
  say "main ${main:0:12} $kind: $said, stood $stands; holds $holds; $line"
  carry_rows
}

# Waits for what $6.all names to stand and writes the row of the main $1,
# merged at $2, its record met at $3, of the kind $4, the store holding
# $5. The second it stood is never before the call ended, since only then
# was nothing left to hand on. With a seventh word the row says first
# that this machine does not sign: the loop gives it for the call the
# key went under, whose main it leaves undone, and for no other, so a
# row newest-put counts out is never one whose main stays handed on for.
row() {
  local main=$1 merged=$2 met=$3 kind=$4 holds=$5 log=$6 handed_at paths line='' short=''
  local ended=handed unsigned=${7:-}
  handed_at=$(date +%s)
  paths=$(grep -c . "$log.handed" 2> /dev/null || true)
  if [ -r "$log.line" ]; then line=$(< "$log.line"); fi
  if [ -r "$log.ended" ]; then ended=$(< "$log.ended"); fi
  if [ "$ended" != handed ]; then short=yes; fi
  if [ -n "$unsigned" ]; then
    line="does not sign: this machine's nix signs nothing it builds; $line"
  fi
  # One look first, so the row stands at once and a restart loses none.
  stood=0
  if [ -z "$short" ]; then stood_by "$log.all" 1; fi
  if [ "$stood" -gt 0 ] && [ "$stood" -lt "$handed_at" ]; then stood=$handed_at; fi
  put_row "$main" "$merged" "$met" "$handed_at" "$stood" "${paths:-0}" "$kind" "$holds" "$line"
  if [ "$stood" -gt 0 ] || [ -n "$short" ]; then return 0; fi
  stood_by "$log.all" "$looks"
  if [ "$stood" = 0 ]; then return 0; fi
  if [ "$stood" -lt "$handed_at" ]; then stood=$handed_at; fi
  put_row "$main" "$merged" "$met" "$handed_at" "$stood" "${paths:-0}" "$kind" "$holds" "$line"
}

# Keeps what the record of the main $1 names that this store holds, in
# logs/MAIN.named, and every derivation those build on, themselves among
# it or not, in logs/MAIN.beneath, by three asks of the store as
# share-built's own; and sets holds to how many of the record's it holds.
holds='0 of 0'
graph() {
  local main=$1 recorded named referred inputs rested derivation
  recorded=$(grep -oE '"/[A-Za-z0-9+._?=/-]+\.drv"' "$records/$main-$system.json" |
    tr -d '"' | sort -u || true)
  named=$(
    while IFS= read -r derivation; do
      if [ -f "$derivation" ]; then printf '%s\n' "$derivation"; fi
    done <<< "$recorded"
  )
  printf '%s\n' "$named" > "logs/$main.named"
  referred=$(asked nix-store --query --references <<< "$named")
  inputs=$(grep '\.drv$' <<< "$referred" | sort -u || true)
  rested=$(asked nix-store --query --requisites <<< "$inputs")
  grep '\.drv$' <<< "$rested" | sort -u > "logs/$main.beneath" || true
  holds="$(grep -c . <<< "$named" || true) of $(grep -c . <<< "$recorded" || true)"
}

# Step 2 for the main $1, merged at $2, its record met at $3, the store
# holding $4: builds what it lacks, hands that on and writes the row
# «built». Run beside the loop.
build() {
  local main=$1 merged=$2 met=$3 share_of=$4 log=logs/$1.2
  local built_on wanted invalid lacked derivation base makes output made chosen installable
  local limit ended line unheard=''
  : > "building/$main"
  built_on=$({
    grep -xFf "logs/$main.named" "logs/$main.beneath" || true
    grep -E "$kernel_or_qt" "logs/$main.beneath" || true
  } | awk '!seen[$0]++')
  # Each derivation, each output of it that isn't named debug, and that
  # output's path. An output's name is what its path adds to the
  # derivation's own name; where the path reads otherwise, every output
  # is asked for.
  wanted=$(
    while IFS= read -r derivation; do
      if [ -z "$derivation" ]; then continue; fi
      base=${derivation##*/}
      base=${base%.drv}
      base=${base#*-}
      # One the store doesn't answer for is kept with no output named.
      if ! makes=$(timeout 60 nix-store --query --outputs "$derivation" 2> /dev/null); then
        printf '%s\t\t\n' "$derivation"
        continue
      fi
      while IFS= read -r output; do
        if [ -z "$output" ]; then continue; fi
        made=${output##*/}
        made=${made#*-}
        if [ "$made" = "$base" ]; then
          made=out
        elif [[ $made == "$base"-* ]]; then
          made=${made#"$base"-}
        else
          made='*'
        fi
        if [ "$made" != debug ]; then printf '%s\t%s\t%s\n' "$derivation" "$made" "$output"; fi
      done <<< "$makes"
    done <<< "$built_on"
  )
  if grep -q $'\t\t$' <<< "$wanted"; then unheard=yes; fi
  invalid=$(cut -f 3 <<< "$wanted" | sed '/^$/d' | sort -u |
    "${ask[@]}" nix-store --check-validity --print-invalid --) || unheard=yes
  lacked=$(grep -c . <<< "$invalid" || true)
  if [ -n "$unheard" ]; then
    # A store that wasn't heard lacks nothing it named, which would read
    # as a main with nothing to build.
    printf 'no build: the store did not say which outputs of the %s derivations %s\n' \
      "$(grep -c . <<< "$built_on" || true)" "other checks build on it lacks" > "$log.line"
    : > "$log.handed"
    : > "$log.all"
    echo unheard > "$log.ended"
  elif [ -z "$built_on" ] || [ "$lacked" = 0 ]; then
    printf 'nothing to build: the store holds every output of the %s derivations %s\n' \
      "$(grep -c . <<< "$built_on" || true)" \
      "other checks build on, $(grep -cE "$kernel_or_qt" <<< "$built_on" || true) a kernel or Qt" \
      > "$log.line"
    : > "$log.handed"
    : > "$log.all"
    echo handed > "$log.ended"
    if [ -r "logs/$main.1.all" ]; then cp "logs/$main.1.all" "$log.all"; fi
  else
    # Each derivation with an output lacking, once, in the record's
    # order, and after ^ the names of those outputs or * for all.
    chosen=$(awk -F '\t' '
      NR == FNR { lacks[$0] = 1; next }
      $3 in lacks {
        if (!($1 in names)) order[++count] = $1
        if ($2 == "*") all[$1] = 1
        names[$1] = names[$1] (names[$1] == "" ? "" : ",") $2
      }
      END {
        for (at = 1; at <= count; at++)
          print order[at] "^" (order[at] in all ? "*" : names[order[at]])
      }' <(printf '%s\n' "$invalid") <(printf '%s\n' "$wanted"))
    mapfile -t installables <<< "$chosen"
    limit=1800
    for installable in "${installables[@]}"; do
      if [[ ${installable%^*} =~ $kernel_or_qt ]]; then limit=5400; fi
    done
    ended=0
    "${through[@]}" timeout --kill-after=10 "$limit" \
      nix build --no-link --keep-going "${installables[@]}" < /dev/null > "$log.build" 2>&1 ||
      ended=$?
    share "$main" "$log"
    line="built for $lacked outputs lacking of ${#installables[@]} derivations,"
    line+=" the build ended $ended; $(< "$log.line")"
    plain <<< "$line" > "$log.line.next"
    mv "$log.line.next" "$log.line"
  fi
  rm -f "building/$main"
  row "$main" "$merged" "$met" built "$share_of" "$log"
}

# The names of the outputs given, each once, with how many bear it where
# more than one does.
names_of() {
  printf '%s\n' "$@" | sed 's|.*/[0-9a-z]\{32\}-||' | sort | uniq -c |
    awk '{ print ($1 > 1 ? $1 " " : "") $2 }' | paste -s -d ' '
}

# Step 4's hand-on, one pass at a time and five minutes apart, beside the
# loop. Its row names the newest main as this machine has fetched it,
# since the outputs are no one main's. The push is made under the lock;
# the row's wait is not, so a slow put holds no later pass.
wide() {
  local did=wide.did.$BASHPID main merged log
  (
    flock --nonblock 5 || exit 0
    now=$(date +%s)
    last=$(stat -c %Y wide.last 2> /dev/null || echo 0)
    if [ $((now - last)) -lt "$wide_each" ]; then exit 0; fi
    touch wide.handed
    log=logs/wide.$now
    list
    # Only a pass that could read the listing takes the five minutes: one
    # that couldn't comes again.
    if [ ! -s listed ]; then exit 0; fi
    touch wide.last
    want=()
    entries=$(find "$store" -mindepth 1 -maxdepth 1 -printf '%f\n' |
      grep -E "$widely_built" | sort || true)
    while IFS= read -r entry; do
      if [ -z "$entry" ]; then continue; fi
      output=$store/$entry
      if grep -qxF "$output" wide.handed; then continue; fi
      if grep -q "^${entry%%-*}\.narinfo " listed; then continue; fi
      # Nix says the path, its bytes, and then how it is signed: one this
      # store built itself is marked ultimate.
      info=$(nix path-info --size --sigs "$output" 2> /dev/null) || continue
      bytes=$(awk -v key="$signed_by" '{
        for (word = 3; word <= NF; word++) {
          if ($word == "ultimate") built = 1
          if (index($word, key ":") == 1) signed = 1
        }
        if (built && (signed || key == "")) print $2
      }' <<< "$info")
      if [[ ! $bytes =~ ^[0-9]+$ ]] || [ "$bytes" -gt $((largest * 1048576)) ]; then continue; fi
      want+=("$output")
    done <<< "$entries"
    if [ "${#want[@]}" = 0 ]; then exit 0; fi
    newest=$(git --git-dir=core.git log -1 --format='%H %ct' main 2> /dev/null || true)
    if [[ ! $newest =~ ^[0-9a-f]{40}\ [0-9]+$ ]]; then exit 0; fi
    # In parts, twenty-five minutes for them all, each kept as it goes.
    # One output PUSH can't carry fails the part it goes in, so each of
    # a failed part of several is offered alone: it holds back no other,
    # and is offered again at the next pass.
    ends=$((SECONDS + 1500))
    : > "$log.handed"
    # Hands PUSH the outputs given in the time left, keeps them as
    # handed on where it carried them, and says where it didn't.
    offer() {
      local left=$((ends - SECONDS)) why names
      refused=''
      if [ "$left" -le 0 ]; then return 0; fi
      if timeout --kill-after=10 "$left" "${push[@]}" "$@" < /dev/null >> "$log.out" 2>&1; then
        printf '%s\n' "$@" | tee -a wide.handed >> "$log.handed"
        return 0
      fi
      refused=yes
      why=$(tail -n 1 "$log.out" | plain)
      names=$(names_of "$@")
      say "wide rebuild: the push of $# outputs ($names) failed: $why"
    }
    for ((at = 0; at < ${#want[@]}; at += at_once)); do
      part=("${want[@]:at:at_once}")
      offer "${part[@]}"
      if [ -n "$refused" ] && [ "${#part[@]}" -gt 1 ]; then
        for output in "${part[@]}"; do offer "$output"; done
      fi
    done
    if [ ! -s "$log.handed" ]; then exit 0; fi
    mapfile -t went < "$log.handed"
    cp "$log.handed" "$log.all"
    names=$(names_of "${went[@]}")
    plain > "$log.line" <<< \
      "wide rebuild: handed on ${#went[@]} outputs this store built: $names"
    printf '%s %s\n' "$newest" "$log" > "$did"
  ) 5>> wide.lock
  if [ ! -s "$did" ]; then return 0; fi
  read -r main merged log < "$did"
  rm -f "$did"
  row "$main" "$merged" 0 wide - "$log"
}

# Where the merge of the main $1, merged at $2, its record met at $3,
# moved a file that makes a wide rebuild: one row «wide» with no second,
# naming the file, by which a reader says one is not put yet until a
# hand-on of step 4 stands after it.
moved() {
  local main=$1 files file now
  files=$(timeout 120 git --git-dir=core.git diff --name-only "$main^1" "$main" 2> /dev/null ||
    true)
  file=$(grep -E -m 1 "$moves_widely" <<< "$files" || true)
  if [ -z "$file" ]; then return 0; fi
  now=$(date +%s)
  printf '%s\t%s\t%s\t%s\t0\t0\t%s\twide\t-\t%s\n' "$main" "$2" "$3" "$now" \
    "$name" "wide rebuild: the merge moved $file" >> puts.tsv
  say "main ${main:0:12} makes a wide rebuild: its merge moved $file"
}

# Rows left waiting when the follower last stopped are waited for again,
# so a restart loses no main's second: the last row of a main and kind
# that says no second, was handed on within the time a row waits and
# whose call handed on, by what its log keeps and by its line.
if [ -s puts.tsv ]; then
  now=$(date +%s)
  waiting=$(awk -F '\t' -v since="$((now - waits))" -v short="$cut_short|$failed|$held" '
    $8 == "had" || $8 == "built" { last[$1 "\t" $8] = $0 }
    END {
      for (key in last) {
        split(last[key], field, "\t")
        if (field[5] == 0 && field[4] >= since && field[10] !~ short) print last[key]
      }
    }' puts.tsv)
  while IFS=$'\t' read -r main merged met handed_at _ paths _ kind share_of line; do
    if [ -z "$main" ]; then continue; fi
    log=logs/$main.2
    if [ "$kind" = had ]; then log=logs/$main.1; fi
    if [ ! -s "$log.all" ]; then continue; fi
    if [ -r "$log.ended" ] && [ "$(< "$log.ended")" != handed ]; then continue; fi
    (
      stood_by "$log.all" "$looks"
      if [ "$stood" = 0 ]; then exit 0; fi
      if [ "$stood" -lt "$handed_at" ]; then stood=$handed_at; fi
      put_row "$main" "$merged" "$met" "$handed_at" "$stood" "$paths" "$kind" "$share_of" \
        "$line"
    ) 9>&- &
  done <<< "$waiting"
fi

# The second the last fetch of main that succeeded began, in this run.
fetched_at=0
while :; do
  carry_rows
  # While this store's nix signs nothing it builds, no main is handed on
  # or built for and step 4 rests, said once: a row of such a hand-on
  # would wait for a second that can't come. Its records are kept, so
  # their mains are taken up, newest first, once a key is named again.
  ask_signs
  if [ -z "$signs" ]; then
    if [ ! -e not-signing ]; then
      date +%s > not-signing
      say "this machine's nix signs nothing it builds (nix names no key in secret-key-files," \
        "read from $conf and what it includes): it hands on and builds for no main until it does"
    fi
    sleep 60
    continue
  fi
  if [ -e not-signing ]; then
    now=$(date +%s)
    since=$(< not-signing)
    if [[ ! $since =~ ^[0-9]+$ ]]; then since=$now; fi
    say "this machine's nix signs what it builds again, $(((now - since) / 60)) min after it" \
      "was found not to: mains are handed on for again. What this store built" \
      "meanwhile bears no signature, and stays so"
    rm -f not-signing
  fi
  wide 9>&- &
  # The sixty newest records kept here, of mains not handed on for yet,
  # newest first, and the second each was met.
  kept=$(find "$records" -maxdepth 1 -name "*-$system.json" -printf '%T@ %f\n' 2> /dev/null |
    sort -rn | sed -n '1,60p' || true)
  todo=()
  mets=()
  while read -r met record; do
    main=${record%"-$system.json"}
    if [[ $main =~ ^[0-9a-f]{40}$ ]] && [ ! -e "done/$main" ]; then
      todo+=("$main")
      mets+=("${met%.*}")
    fi
  done <<< "$kept"
  if [ "${#todo[@]}" = 0 ]; then
    sleep 15
    continue
  fi
  # Main is fetched only while a record is newer than the last fetch
  # can answer for: a machine that runs gates keeps a record of every
  # head's commit too, and each would else have main fetched four times
  # a minute. A fetch that fails is said once for each run of failures.
  if [ "${mets[0]}" -ge $((fetched_at - resolved_after)) ]; then
    began=$(date +%s)
    if timeout 120 git --git-dir=core.git fetch --quiet --filter=tree:0 origin \
      '+refs/heads/main:refs/heads/main' < /dev/null >> follow.log 2>&1; then
      fetched_at=$began
      rm -f fetch.failed
    elif [ ! -e fetch.failed ]; then
      touch fetch.failed
      say "the fetch of main failed; main is read as it stood until one succeeds"
    fi
  fi
  mains=$(git --git-dir=core.git log --first-parent -n 800 --format='%H %ct' main \
    2> /dev/null || true)
  main=''
  merged=''
  while read -r commit when; do
    for one in "${todo[@]}"; do
      if [ "$one" = "$commit" ]; then
        main=$commit
        merged=$when
        break 2
      fi
    done
  done <<< "$mains"
  now=$(date +%s)
  if [ -z "$main" ]; then
    # None of them is among main's newest 800 first parents as fetched: a
    # head's commit or a gate's base that is no main, or a main this
    # clone hasn't fetched yet. A main is merged before its record is
    # made, so one whose record a fetch that succeeded came after is no
    # main and is left; one no fetch has answered for is kept, since a
    # fetch that failed once left real mains for good.
    for at in "${!todo[@]}"; do
      if [ "${mets[at]}" -lt $((fetched_at - resolved_after)) ]; then
        echo "no main of the first parents" > "done/${todo[at]}"
      fi
    done
    sleep 15
    continue
  fi
  met=$(stat -c %Y "$records/$main-$system.json" 2> /dev/null || echo 0)
  echo "begun $now" > "done/$main"
  if [ $((now - merged)) -gt "$left_since" ]; then
    echo "left: merged $(((now - merged) / 60)) min before its record was met" > "done/$main"
    continue
  fi
  log=logs/$main.1
  : > "$log.err"
  graph "$main"
  share "$main" "$log"
  line=''
  if [ -r "$log.line" ]; then line=$(< "$log.line"); fi
  ended=$(< "$log.ended")
  # A call that failed, as one did on 18 December where an ask of the
  # store ended 123 on a machine at load 92, is made again, the main's
  # third such call being its last: the main is left undone and the loop
  # comes back to it.
  failures=$(grep -c . "logs/$main.failed" 2> /dev/null || true)
  if [ "$ended" = failed ] && [ "${failures:-0}" -lt 2 ]; then
    echo "$now" >> "logs/$main.failed"
    say "main ${main:0:12}: $line; it is handed on for again"
    rm -f "done/$main"
    sleep 30
    continue
  fi
  ask_signs
  if [ "$ended" != handed ] && [ -z "$signs" ]; then
    # The key went while the call ran: its row says so, and the main is
    # handed on for again once a key is named.
    rm -f "done/$main"
    row "$main" "$merged" "$met" had "$holds" "$log" unsigned 9>&- &
    continue
  fi
  echo "handed on for at $now" > "done/$main"
  if [ "$ended" = held ]; then
    say "main ${main:0:12}: another run held this store's hand-on lock at every try, so" \
      "nothing of it was handed on: what it names goes with a later main's call"
  fi
  moved "$main" "$merged" "$met"
  row "$main" "$merged" "$met" had "$holds" "$log" 9>&- &
  in_hand=$(find building -type f | wc -l || true)
  if [ $((16#${main:0:7} % of)) != "$turn" ]; then
    # It falls to another machine, or this one builds for none.
    :
  elif [ $((now - merged)) -gt "$builds_since" ]; then
    say "main ${main:0:12}: no build, merged $(((now - merged) / 60)) min before its record" \
      "was met here"
  elif [ "$in_hand" -ge 3 ]; then
    say "main ${main:0:12}: no build, three builds are in hand"
  else
    build "$main" "$merged" "$met" "$holds" 9>&- &
  fi
  # One a part beside the loop moves meanwhile is left for a later turn.
  find logs -type f -mtime +2 -delete || true
done
