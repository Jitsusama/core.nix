# shellcheck shell=bash
# Keeps a Mac's mycelium node at the newest green its own check passed
# at, with nobody asked (darwin.nix runs it each quarter of an hour). A
# Mac's node moved only when a session built mycelium's check there and
# another named the commit, and on 16 December 2026 it stood three days
# behind every other machine with nobody having seen it.
#
# Long because one look is one script, read from its top in the order
# it acts, and each step says why where it stands: a second file would
# part a step from the files and the counts the steps before it read.
#
# One look: it reads the commit a ref names on the remote, the green, and
# where that isn't the commit it last asked for, it builds the check at
# that commit here; where the check passes it asks update-to-main to
# build the system with the input the node is built from at that commit,
# which update-to-main does only for an input it follows when asked, a
# commit on that input's main, signed, and never one behind what the
# machine ran. So the lock's pin of the input is only the floor.
#
# It builds nothing while the Mac can't spare it: sooner than the pace
# after its last pass, its last ask that went through or its last red
# kept, at a green the remote's main doesn't hold, on battery, with less
# free under /nix than the floor, with less memory free than the floor,
# while a cargo runs here or while another holds the lock. And it asks
# nothing while someone is at the Mac, since the switch starts the node
# again and cuts a terminal joined to a session through it: an ask
# waits, for as long as it is given, until nobody has touched a key or
# the pointer for the idle floor, and is left to the next look past
# that. Each is a wait, said to standard error at every look and kept in
# the record once, so a Mac that waits for days says so where it is
# read. What it can't read is a wait too, never leave to build or to
# ask. A commit that passed here and whose ask waited is asked for at a
# later look whatever the green then is, with nothing built again. One
# the green is behind is the ref taken back from under it: that pass is
# given up and told once, and the green is weighed as any other. A
# file named held in its state holds every look, and an ask within one:
# an ask of this is a person's to update-to-main, which its pause
# doesn't refuse, so the file is how a person keeps this Mac's node
# where it is.
#
# A check that fails is built once more at the next look, at whatever
# commit is then the green, since a test that races under load fails one
# run in many; two reds running are kept as a red, with the failed
# tests' names, and nothing is built again until the pace is over and
# the green has moved. An ask update-to-main refuses, or doesn't answer
# before a switch begins, is put off and asked again at each look, and
# one put off for a whole pace is given up, since what is refused for
# good would hold every newer green behind it; the pace is counted
# over its refusals, the time from one to the next for no more than a
# sixth of it, so looks that asked nothing count for little and none
# throws the count away. One that fails is a
# switch that went back, so it is asked once more at the next look; a
# second such end is kept, and so is one given up, and the commit isn't
# asked for again. A red
# kept, an ask kept and a pass given up under a green set back are
# each told once, to the command given after
# the settings, its line on standard input; what that answers is kept
# with the commit's words, and a telling that fails is said and fails
# nothing. An ask given up after a switch began is told again, once,
# where its telling failed and the node has been read since, unless
# that read found it silent and couldn't tell so either.
#
# An ask that went through started the node again, and one that
# failed having said it was switching may have, twice; what is told
# goes through that node, so one that didn't start would be told by
# nobody. Where a
# command follows a word `--` after the telling's, it is run once such
# an ask ends, to read whether the node answers, and again while it
# doesn't, seven times in all; what it found is kept in the record
# beside the ask, where whoever reads the record sees it, and a node
# that doesn't answer is said and told all the same.
#
# The record, <state>/record.jsonl, takes one line of JSON for each
# start and end of a build, each ask, each read of the node after one,
# each wait, each red kept and each ask kept. The lock, named apart, is a symbolic link whose
# target reads «PID keeps-up SHA» while a build runs here: a link is
# made whole or not at all, fails where one stands, and is read without
# opening anything. A builder that would have one cargo run at a time
# takes it the same way. It is taken from a holder whose process is gone
# and from any lock older than a build may run, and it is removed only
# by the look whose words it still holds. It is named apart since any
# builder writes it, a fenced one too, while the state is a folder only
# the account's unfenced programs should write: what is kept there says
# which green passed, and git runs what a folder it is run in names.
#
# It ends 0 whatever it did or waited for, 64 where its words are wrong
# and 69 where it can't read the green or keep its state, each said why.
# Its tools are found on PATH: git, nix, update-to-main, df, sysctl,
# pmset, pgrep, ioreg, find, ln, readlink, sleep and timeout.
#
# usage: keeps-up.sh <remote> <ref> <flake> <check> <input> <state>
#          <lock> <pace s> <free MiB> <memory level> <jobs> <cores>
#          <idle s> <waits s> [<tell>...] [-- <read>...]
set -euo pipefail

# Its help, in the shape every command of ours takes (docs/commands.md),
# by hand; darwin.nix's wrapper is the command a person types.
case "${1:-}" in
-h | --help)
  cat <<'EOF'
mycelium-keeps-up  move this Mac's node to the newest green

  One look: reads the commit REF names on REMOTE, builds
  CHECK of FLAKE at it on this Mac and, where that passes,
  asks update-to-main for INPUT at that commit. It waits
  rather than builds while the Mac can't spare it, and
  rather than asks while someone is at it. Its agent runs
  it each quarter of an hour with the machine's settings;
  typed, it takes the same fourteen words.

USAGE
  mycelium-keeps-up REMOTE REF FLAKE CHECK INPUT STATE
      LOCK PACE FREE_MIB MEMORY_LEVEL JOBS CORES IDLE
      WAITS [TELL...] [-- READ...]

FILES
  STATE/record.jsonl   a line for each build, ask, read
                       of the node, wait and red kept
  STATE/logs/          each build's and each ask's words
  STATE/held           laid by a person, it holds every
                       look until it is removed
  LOCK                 the lock a build on this Mac holds

EXIT
  0   it built, asked, waited or had nothing to do
  64  its words are wrong
  69  it can't read the green or keep its state
EOF
  exit 0
  ;;
*) ;;
esac

# What it says goes to the agent's log, which keeps no time of its own,
# so each line opens with when it was said. A log that can't be
# written ends no look: what a look keeps and tells is worth more
# than what it says of it, and the record's own lines are written
# all the same.
say() {
  TZ=UTC printf 'keeps-up %(%FT%TZ)T: %s\n' -1 "$*" >&2 || true
}

[ "$#" -ge 14 ] || {
  say "it takes 14 words or more, given $#: <remote> <ref> <flake> <check> <input> <state>" \
    "<lock> <pace s> <free MiB> <memory level> <jobs> <cores> <idle s> <waits s> [<tell>...]" \
    "[-- <read>...]"
  exit 64
}
remote=$1
ref=$2
flake=$3
check=$4
input=$5
state=$6
lock=$7
pace=$8
free_floor=$9
memory_floor=${10}
jobs=${11}
cores=${12}
idle_floor=${13}
waits_for=${14}
shift 14
# The telling's command, and past a word `--` the one that reads
# whether the node answers.
tells=()
while [ "$#" -gt 0 ] && [ "$1" != -- ]; do
  tells+=("$1")
  shift
done
[ "$#" -eq 0 ] || shift
reads=("$@")

# At most 18 digits with no leading zero, as bash's integers hold and
# never read as octal.
number='^(0|[1-9][0-9]{0,17})$'
commit='^[0-9a-f]{40}$'
for given in "${pace}" "${free_floor}" "${memory_floor}" "${jobs}" "${cores}" "${idle_floor}" \
  "${waits_for}"; do
  [[ ${given} =~ ${number} ]] || {
    say "${given} is no whole number of at most 18 digits with no leading zero"
    exit 64
  }
done
# The record writes these two as they are given, so neither may hold
# what JSON would escape.
plain='^[A-Za-z0-9_./-]+$'
for given in "${check}" "${input}"; do
  [[ ${given} =~ ${plain} ]] || {
    say "${given} names no check or input: letters, digits, dots, dashes, underscores and slashes"
    exit 64
  }
done

# The longest a look at the remote, a build and an ask may each take: one
# that hangs would hold every look after it, since one runs at a time.
look_within=60
# And the longest reading main's commits may: the first read brings every
# commit main holds, some tens of megabytes.
main_within=600
build_within=$((3 * 60 * 60))
ask_within=$((2 * 60 * 60))
# How often an ask that waits for nobody at the Mac reads again.
reads_every=20
# How often the node is read again after an ask while it doesn't
# answer, how many reads it is given, how long each may take and how
# long one that doesn't end when it is told to is left before it is
# killed: a minute in all where each fails at once, as with no node at
# the socket, three minutes and twenty seconds where each hangs, as
# with a node that takes the question and never answers, and three
# minutes and fifty-five where each has to be killed. A node answers
# within seconds of its start. A telling is left as long past its own
# limit, since it goes through the node a read may just have found
# hung.
answers_every=10
answers_most=7
answers_given=20
killed_on=5
# How many days a build's and an ask's words are kept.
words_kept=30

record=${state}/record.jsonl
mains=${state}/main.git
mkdir -p "${state}/logs" "${state}/cache" || {
  say "it can't make ${state}/logs and cache, so it keeps nothing and builds nothing"
  exit 69
}
# The lock's folder, where it names one; a lock it can't make there is a
# wait below.
case "${lock}" in
*/*) mkdir -p "${lock%/*}" 2>/dev/null || true ;;
*) ;;
esac
# The state, and what lies one and two deep in it, may not be a link:
# one laid in a kept file's place would have this look write over
# whatever it names. Where that can't be read, nothing is kept either.
linked=""
[ ! -L "${state}" ] || linked=${state}
[ -n "${linked}" ] || linked=$(find "${state}" -maxdepth 2 -type l -print -quit 2>/dev/null) || {
  say "it can't read ${state} for links, so it keeps nothing there and builds nothing"
  exit 69
}
[ -z "${linked}" ] || {
  say "${linked} is a link, so it keeps nothing there and builds nothing"
  exit 69
}

# A second of the clock as the record writes one, set as the variable
# named.
stamp() {
  TZ=UTC printf -v "$1" '%(%FT%TZ)T' "$2"
}

# One line of the record, written whole. A look that can't write it
# ends there, but for one that owes a telling no later look makes:
# of a giving up it has kept, or of the node an ask that went
# through started again, which this look alone reads. Such a look
# goes on to its read and its tellings and ends as this would have
# ended it only after them.
owes_telling=false
unwritten=0
line() {
  printf '%s\n' "$1" >>"${record}" && return 0
  say "it can't write ${record}"
  [ "${owes_telling}" = true ] || exit 69
  unwritten=69
}

# A kept file that can't be written, with what the next look then
# does: said, and the look's ending once it has read the node where
# a switch began, as a record's line that can't be written is. The
# shell would else end the look there with 1 and nothing said.
unkept() {
  say "it can't keep $1, so $2"
  unwritten=69
}

# The first line of a kept file, or nothing, set as `was`.
kept() {
  was=""
  [ ! -f "${state}/$1" ] || read -r was <"${state}/$1" || true
}

# A wait's line in the record, once: the last wait alone is remembered,
# so the same commit and reason at look after look is one line, and a
# wait that comes back after another is kept again. Its words are this
# file's own, with numbers it read and the check and input it held to a
# plain shape, so none holds what JSON would escape. Its commit is the
# one the look is about: the green, or what passed and waits its ask.
green=""
subject=""
once() {
  local at row
  kept waits
  if [ "${was}" != "${subject:-none} $1" ]; then
    stamp at "${EPOCHSECONDS}"
    printf -v row '{"step":"waits","at":"%s","sha":"%s","why":"%s"}' "${at}" "${subject}" "$2"
    line "${row}"
    echo "${subject:-none} $1" >"${state}/waits" ||
      unkept "${state}/waits" "this wait is a line of the record at each look"
  fi
}
# A wait: said at every look, in the third word's fuller way where one
# is given, kept once, and the look's end.
waits() {
  say "${3:-$2}"
  once "$1" "$2"
  exit "${unwritten}"
}

# A look does nothing whose ending it can't keep: a pass or a red
# unkept is built again at every look, and an ask or a failure unkept
# is asked again at each, a switch of the system each time. So what
# the files named would keep is neither built nor asked for where
# one can't be written, which is read without making or changing
# it: said, a line of the record once, and the look's end.
keeps() {
  local doing=$1 file
  shift
  for file in "$@"; do
    if [ -e "${state}/${file}" ]; then
      [ -f "${state}/${file}" ] && [ -w "${state}/${file}" ] && continue
    else
      [ ! -w "${state}" ] || continue
    fi
    say "it can't keep ${state}/${file}, so it ${doing}"
    once "unkept ${file}" "it can't keep ${file}, so it ${doing}"
    exit 69
  done
}

# What is told of a red kept, an ask that failed twice or was given
# up, a pass given up under a green set back or a node that doesn't
# answer after an ask, of the commit
# named first, to the command given after the settings, inside the
# limit every outside command has. What the command answers is kept
# with the commit's words, under the third word where one is given,
# since a read's telling and an ask's may be of one commit: one that
# ends well whatever became of its message, as `mycelium send` does,
# says there alone that none was sent. How the last telling ended,
# and what became of its answer, are kept for whoever would tell
# again: nothing, where there is nobody to tell.
tell_ended=0
tell_kept=""
tell() {
  local answer=${state}/logs/$1.${3:+$3.}tell.log how
  tell_ended=0
  tell_kept="its answer is in ${answer}"
  [ "${#tells[@]}" -gt 0 ] || return 0
  # An answer that can't be kept mustn't cost the telling: the shell
  # opens the file before it runs the command, and runs nothing where
  # it can't, as where a folder lies at the name, ending 1 as the
  # command itself might. So each command whose words are kept has
  # its file opened first, under bash's own words for why it can't
  # be, and for adding to, so that nothing kept is emptied by the
  # asking. What can't be opened here is said, and the telling is
  # made with its answer kept nowhere, which leaves nothing to say
  # afterwards whether one that ended well was sent.
  { true >>"${answer}"; } || {
    say "what the telling answers can't be kept in ${answer}, so it is kept nowhere"
    answer=/dev/null
    tell_kept="its answer could be kept nowhere"
  }
  # Killed where it doesn't end when told to: it asks the node, and
  # one told of a node that hangs would else hang with it.
  timeout -k "${killed_on}" "${look_within}" "${tells[@]}" <<<"$2" >"${answer}" 2>&1 ||
    tell_ended=$?
  # One stopped at its limit ends by timeout's two, as the node it
  # asked hanging has it end, and may have sent its message before it
  # was stopped: said as a likeness, as of a read, and not as sent
  # nowhere.
  case "${tell_ended}" in
  0) return 0 ;;
  124 | 137)
    how="the telling, as one stopped at its ${look_within} s does, ended ${tell_ended}, so it"
    how+=" may be told nowhere but here"
    ;;
  *) how="the telling ended ${tell_ended}, so it is told nowhere but here" ;;
  esac
  say "${how}; ${tell_kept}"
}

# A person's hold, read as a look opens and again before it asks, each
# time it reads who is at the Mac: a file laid while a look builds or
# waits for the keys holds its ask too.
held() {
  local said="a file named held lies in its state, so it does nothing until that is removed"
  [ -e "${state}/held" ] || return 0
  # One hold is one line of the record, whichever commit the look it
  # was laid under was about.
  kept waits
  [[ ${was} != *" held" ]] || {
    say "${said}"
    exit 0
  }
  waits held "${said}"
}
held

# Git's own words go to standard error with this look's: a green unread
# for days is a sign-in that lapsed or a remote that moved, and only git
# says which.
listed=$(timeout "${look_within}" git ls-remote "${remote}" "${ref}") || listed=""
while read -r sha name; do
  [ "${name}" != "${ref}" ] || green=${sha}
done <<<"${listed}"
[[ ${green} =~ ${commit} ]] || {
  green=""
  say "${remote} named no commit as ${ref}, so nothing is judged"
  once unread "the remote named no commit as the ref, so nothing is judged"
  exit 69
}
subject=${green}
# A green read ends what was kept of a look that read none.
kept waits
[[ ${was} != "none "* ]] || rm -f "${state}/waits"

now=${EPOCHSECONDS}
kept asked
read -r asked asked_at <<<"${was}" || true
kept passed
read -r passed passed_at <<<"${was}" || true
kept red
read -r red reds red_at <<<"${was}" || true
kept refused
read -r refused asks _ <<<"${was}" || true
kept put-off
read -r put_off put_off_for put_off_last <<<"${was}" || true
# A put-off whose counts can't be read is none, and so is one counted
# a pace or more, which no look leaves behind it: a time in the
# count's place, read as a count, would give the commit up at its next
# refusal.
if ! [[ ${put_off_for:-} =~ ${number} ]] || ! [[ ${put_off_last:-} =~ ${number} ]] ||
  [ "${put_off_for}" -ge "${pace}" ]; then
  put_off=""
  put_off_for=0
  put_off_last=0
fi
[[ ${asked_at:-} =~ ${number} ]] || asked_at=0
[[ ${passed_at:-} =~ ${number} ]] || passed_at=0
[[ ${reds:-} =~ ${number} ]] || reds=0
[[ ${red_at:-} =~ ${number} ]] || red_at=0
[[ ${asks:-} =~ ${number} ]] || asks=0

# What the Mac can spare for a build, or for the system an ask builds,
# with the disk and the memory it has set as `free` and `memory`.
spare() {
  local available power shown
  power=$(pmset -g batt 2>/dev/null) || power=""
  [[ ${power} == *"'AC Power'"* ]] || waits power "it isn't on mains, or can't read whether it is"
  free=""
  shown=$(df -m /nix 2>/dev/null) || shown=""
  while read -r _ _ _ available _; do
    free=${available}
  done <<<"${shown}"
  [[ ${free} =~ ${number} ]] || waits disk "it can't read how much is free under /nix"
  [ "${free}" -ge "${free_floor}" ] ||
    waits disk "${free} MiB are free under /nix, under its floor of ${free_floor}"
  memory=$(sysctl -n kern.memorystatus_level 2>/dev/null) || memory=""
  [[ ${memory} =~ ${number} ]] || waits memory "it can't read the memory level"
  [ "${memory}" -ge "${memory_floor}" ] ||
    waits memory "the memory level is ${memory}, under its floor of ${memory_floor}"
}

# How many seconds since a key or the pointer was last touched, or
# nothing where that can't be read: HIDIdleTime counts them in
# nanoseconds.
idle() {
  local read_as='"HIDIdleTime" = ([0-9]{1,18})$' seen told
  seen=$(ioreg -c IOHIDSystem -d 4 -r -k HIDIdleTime 2>/dev/null) || seen=""
  while read -r told; do
    if [[ ${told} =~ ${read_as} ]]; then
      echo $((BASH_REMATCH[1] / 1000000000))
      return
    fi
  done <<<"${seen}"
}

# Whether the node answers once update-to-main was asked for the
# commit named and did what the second word says, by the command given
# for it, kept with the commit's words and in the record, whose line
# says by the third word what the read came after: an ask that went
# through (asked) or one that ended badly having said it was switching
# (switching). It is read again while it doesn't, since the switch has
# only just started it, and one that still doesn't is told: through
# that node, which is all this has, so the record's line is what says
# it where the telling can't. What answers is whatever node holds the
# socket: nothing here reads which build it is. What the last read
# found is kept for whoever would tell through that node after it,
# true, false or unread where its command couldn't be run: nothing,
# where no command reads it.
answered=""
answers() {
  local at ended=0 made=0 row said yes=true
  local words=${state}/logs/$1.read.log
  local where="its words are kept in ${words} until this commit's next read"
  answered=""
  [ "${#reads[@]}" -gt 0 ] || return 0
  # A read whose words can't be kept is made all the same, with them
  # kept nowhere: the shell's ending for a read it never made would
  # else be read as a node that doesn't answer.
  { true >>"${words}"; } || {
    say "what the node's read says can't be kept in ${words}, so it is kept nowhere"
    words=/dev/null
    where="its words could be kept nowhere"
  }
  while :; do
    ended=0
    # Killed where it doesn't end when told to, or one read that takes
    # no telling would hold this look and every look after it.
    timeout -k "${killed_on}" "${answers_given}" "${reads[@]}" >"${words}" 2>&1 ||
      ended=$?
    made=$((made + 1))
    if [ "${ended}" -eq 0 ] || [ "${made}" -ge "${answers_most}" ]; then
      break
    fi
    # A node the switch started takes some seconds to answer.
    sleep "${answers_every}"
  done
  [ "${ended}" -eq 0 ] || yes=false
  answered=${yes}
  stamp at "${EPOCHSECONDS}"
  printf -v row '{"step":"read","after":"%s","at":"%s","sha":"%s",' "$3" "${at}" "$1"
  printf -v row '%s"answers":%s,"rc":%s,"reads":%s}' "${row}" "${yes}" "${ended}" "${made}"
  if [ "${yes}" = true ]; then
    line "${row}"
    say "the node answers after $2"
    return 0
  fi
  # A command that couldn't be run read nothing, which the shell says
  # by its two endings, so the node is said unread and not silent. And
  # one stopped at its limit ends by timeout's two, as a node that
  # hangs has it end, so that is said apart from one that refuses: as
  # a likeness, since a command may end by either number by itself.
  # One commit's reads write one file, so the words are the last
  # read's until its next.
  case "${ended}" in
  126 | 127)
    answered=unread
    said="the node is unread after $2: the command that reads it couldn't be run,"
    ;;
  124 | 137)
    said="the node doesn't answer after $2: the command that reads it, as one stopped at"
    said+=" its ${answers_given} s does,"
    ;;
  *) said="the node doesn't answer after $2: the command that reads it" ;;
  esac
  said+=" ended ${ended} at the last of ${made} reads, ${answers_every} s apart; ${where}"
  # Kept before it is told, so a look stopped in the telling, which
  # goes through the silent node and may take a minute, leaves its
  # line. But a record that can't take the line ends the look only
  # once the silence is told: no later look need read the node after
  # this ask.
  local owed=${owes_telling}
  owes_telling=true
  line "${row}"
  owes_telling=${owed}
  say "${said}"
  tell "$1" "${said}" read
  [ "${owed}" = true ] || [ "${unwritten}" -eq 0 ] || exit "${unwritten}"
}

# The node read after an ask for the commit named that ended badly as
# the third word says, where the first word says update-to-main had
# said it was switching: a switch that began and failed started the
# node again, twice where it went back, so the node is read after it
# as after an ask that went through. That line is said before anything
# switches, so a stop taken just after it switched nothing, and where
# the daemon stopped answering (69) the switch may still run: the node
# that answers may then be the one from before it. The words say what
# update-to-main said and no more, and the commit's next ask reads the
# node again. Called only once the failure is kept, since the read may
# take minutes and a look stopped in it would else forget the failure
# and ask as if for the first time.
switched() {
  [ "$1" = true ] || return 0
  answers "$2" "update-to-main said it was switching and its ask for $2 ended $3" switching
}

# Asks update-to-main for the node at the commit named, which passed
# here, once the Mac can spare the system's build and nobody is at it,
# and keeps how that ended.
ask() {
  local at bad=0 began=false begun counted=0 ending="" gap heard how last="" most put=0 rc=0 row
  local said
  local said_again since takes="" target=$1 twice unsent why words
  local until=$((EPOCHSECONDS + waits_for))
  subject=${target}
  [ "${refused:-}" != "${target}" ] || bad=${asks}
  spare
  while :; do
    held
    since=$(idle)
    [ -n "${since}" ] || waits someone "it can't read whether someone is at the Mac"
    [ "${since}" -lt "${idle_floor}" ] || break
    [ "${EPOCHSECONDS}" -lt "${until}" ] ||
      waits someone "someone is at the Mac, so what passed here waits to be asked for"
    sleep "${reads_every}"
  done
  words=${state}/logs/${target}.ask.$((bad + 1)).log
  # The shell's ending for an ask it never made would else be read as
  # a switch that failed, and the commit given up at the second. It
  # is a line of the record once, which alone shows it where the log
  # can't be written either.
  { true >>"${words}"; } || {
    say "update-to-main's words can't be kept in ${words}, so it asks for nothing"
    once "unkept ask" "the words of its ask can't be kept, so it asks for nothing"
    exit 69
  }
  keeps "asks for nothing" asked refused
  # Said before the ask, which may take as long as a system's build:
  # a log whose last line is this one is a look still asking, which
  # whoever would undo something of its state waits out.
  say "asking update-to-main for ${input} at ${target}; this look ends once it has answered"
  timeout "${ask_within}" update-to-main ask --at "${input}=${target}" >"${words}" 2>&1 || rc=$?
  stamp at "${EPOCHSECONDS}"
  if [ "${rc}" -eq 0 ]; then
    # Kept before its line of the record, so a record that can't
    # take the line has no look ask again. And that line ends the
    # look only once the node is read and a silent one told: the
    # switch has started the node again by now, and no later look
    # reads it after an ask that is kept. One that could be kept as
    # the ask began and can't be now is said, and ends the look
    # only once its line is written and the node read; the next
    # look asks for nothing while the file stays so.
    echo "${target} ${EPOCHSECONDS}" >"${state}/asked" ||
      unkept "${state}/asked" "the next look takes ${target} as unasked for"
    owes_telling=true
    printf -v row '{"step":"asked","at":"%s","sha":"%s","input":"%s"}' \
      "${at}" "${target}" "${input}"
    line "${row}"
    # One that can't be removed, as rm's own words say, mustn't end
    # the look here, with the node it asked for still unread.
    rm -f "${state}/waits" "${state}/refused" "${state}/put-off" ||
      say "what it kept of ${target} before this ask couldn't all be removed"
    say "asked for ${input} at ${target}, which passed here"
    # Read only now, with the ask kept: a look stopped while it reads
    # then asks for nothing twice. It may have moved nothing, as where
    # the Mac was there already, which ends as well.
    answers "${target}" "the ask for ${target} went through" asked
    [ "${unwritten}" -eq 0 ] || exit "${unwritten}"
    return 0
  fi
  # A switch that began is read from update-to-main's own line of one.
  ! grep -qF '"step":"switching"' "${words}" 2>/dev/null || began=true
  # What is said of an ask put off goes by that line too: one put off
  # that had said it was switching, which update-to-main doesn't
  # write, isn't said to have begun no switch beside a read of the
  # node that says it had.
  begun="with no switch begun"
  [ "${began}" = false ] || begun="having said it was switching"
  # An ask put off began no switch: update-to-main refused it (77), as
  # during a call or while another update runs, which it does before it
  # switches; or its daemon didn't answer (69) and said no switch
  # first, as while it starts again. A 69 after a switch began is the
  # daemon reloaded under it, and counts as a switch that failed does:
  # the node may have been started again.
  case "${rc}" in
  77) put=1 ;;
  69) [ "${began}" = true ] || put=1 ;;
  *) ;;
  esac
  if [ "${put}" -eq 1 ]; then
    # It is no switch that failed, so it isn't counted, and the commit
    # is asked for again at the next look. But a refusal may be for
    # good, as of a commit behind what the Mac now runs, and what
    # passed is asked for ahead of every newer green: one put off at
    # each look for a whole pace is given up as one that failed twice
    # is, so the green after it has its build. The pace is one of
    # refusals: a look that asked nothing, as with someone at the Mac
    # all day, refused nothing, so the time from one refusal to the
    # next counts for no more than a sixth of a pace. Two refusals a
    # pace apart then give nothing up, and six at the least follow the
    # first before the commit is; and no gap throws the count away, so
    # a Mac asked in bits, between a person's hours at it, gives up
    # what is refused for good as one left alone all night does.
    most=$(((pace + 5) / 6))
    if [ "${put_off:-}" = "${target}" ]; then
      gap=$((EPOCHSECONDS - put_off_last))
      [ "${gap}" -ge 0 ] || gap=0
      [ "${gap}" -le "${most}" ] || gap=${most}
      counted=$((put_off_for + gap))
    fi
    if [ "${counted}" -lt "${pace}" ]; then
      echo "${target} ${counted} ${EPOCHSECONDS}" >"${state}/put-off" ||
        unkept "${state}/put-off" "the refusals of ${target} count no further"
      switched "${began}" "${target}" "${rc}"
      [ "${unwritten}" -eq 0 ] || exit "${unwritten}"
      why="update-to-main ended ${rc} asked for ${input} at what passed here, ${begun}"
      # The look says how far the count has come, since a pace of
      # refusals may take days and nothing else shows it move.
      said="${why}, so it is asked again at the next look, ${counted} s of the ${pace} that"
      said+=" give it up counted; its words are kept in ${words}"
      waits "ask ${rc}" "${why}" "${said}"
    fi
    bad=2
    # The count is of every ask put off, refused or unanswered, and
    # of no other: one that failed with no switch begun is a failure.
    # So it is said of those and not of this one's ending.
    how="ended ${rc} ${begun}, and its asks put off so far have counted ${pace} s,"
    how+=" the time from one to the next for ${most} s at most, asked for ${input} at ${target}"
  else
    # A switch that fails goes back to the system it left, and each of
    # the two starts the node again, so an ask that ends so is asked
    # once more and no more.
    bad=$((bad + 1))
    if [ "${bad}" -lt 2 ]; then
      echo "${target} ${bad} ${EPOCHSECONDS}" >"${state}/refused" ||
        unkept "${state}/refused" "${target} is asked for as if for the first time once it can be"
      switched "${began}" "${target}" "${rc}"
      [ "${unwritten}" -eq 0 ] || exit "${unwritten}"
      waits "ask ${rc}" \
        "update-to-main ended ${rc} asked for ${input} at what passed here, and is asked once more"
    fi
    how="ended ${rc} at its second ask for ${input} at ${target}"
  fi
  # Given up: kept as failed twice, which later looks leave alone. The
  # record says whether the last ask's switch began, which alone tells
  # an ask put off for a pace from a switch that failed twice where
  # both ended 69, and a build that failed from a switch that did.
  # A giving up that can't be kept is told to nobody, since every
  # look after would give the commit up and tell it again: it is
  # said, the node a switch started is read, and the look ends.
  echo "${target} ${bad} ${EPOCHSECONDS}" >"${state}/refused" || {
    unkept "${state}/refused" "${target} isn't given up and is asked for again once it can be"
    switched "${began}" "${target}" "${rc}"
    exit "${unwritten}"
  }
  # Nothing may end the look between the giving up's keeping and its
  # telling, since no later look tells it: a record that can't be
  # written ends the look only once it has told, and a put-off that
  # stays is said, and counts for nothing while the giving up is
  # kept, since the commit isn't asked for.
  owes_telling=true
  rm -f "${state}/put-off" || say "what was put off, ${state}/put-off, couldn't be removed"
  printf -v row '{"step":"refused","at":"%s","sha":"%s","input":"%s","rc":%s,%s}' \
    "${at}" "${target}" "${input}" "${rc}" "\"switch_began\":${began}"
  line "${row}"
  # update-to-main's ending says why, as a hold of a person's or a
  # commit it won't take, which this can't tell apart: a line of JSON
  # with its why, after which its own last line says only that the
  # update was refused or failed. So the last line with a why is told,
  # or the last line it wrote where none has one, as of a daemon that
  # didn't answer: three hundred letters of it at most, with nothing
  # in them that would start a line of the log or move the terminal.
  while IFS= read -r heard || [ -n "${heard}" ]; do
    [ -z "${heard}" ] || last=${heard}
    [[ ${heard} != '{"step":'*'"why":'* ]] || ending=${heard}
  done <"${words}" || true
  last=${ending:-${last}}
  last=${last:0:300}
  last=${last//[^[:print:]]/?}
  said="update-to-main ${how}, which passed here, so this Mac's node stays where it is until a"
  said+=" newer green passes; update-to-main's words are kept in ${words}"
  said+=", the last of them: ${last:-none}"
  say "${said}"
  # A commit given up before, and asked for again once a person
  # removed what was kept of that, may have left a second telling's
  # answer, which would read as this giving up's. One that can't be
  # removed is said and stays, for the same reason as the put-off
  # above; a second telling that can't write over it is made all the
  # same, its answer kept nowhere.
  rm -f "${state}/logs/${target}.again.tell.log" ||
    say "an earlier second answer, ${state}/logs/${target}.again.tell.log, couldn't be removed"
  tell "${target}" "${said}"
  unsent=${tell_ended}
  # Read last, with the giving up kept and told: the read may take
  # minutes, and a look stopped in it would else have given the commit
  # up and told nobody, which no later look would mend.
  switched "${began}" "${target}" "${rc}"
  # But that telling went through a node the failed switch had just
  # started again, which may not have answered yet, and the read has
  # since waited for it: so one that didn't end well is made once
  # more after that read, which is made only where a switch began and
  # a command reads the node. Not through a node the read found
  # silent, where it would only fail again, a minute on, unless the
  # telling of that read ended well, which is the most a look knows
  # of a node having taken one; and a read that couldn't be run found
  # no node silent.
  # One stopped at its limit may have been sent, so it may be told
  # twice, which is better than not at all: the second says that it
  # is one, since whoever is told can't else tell it from another
  # giving up. Its answer is kept under its own name, since the look
  # has just said where the first is. No look after this one tells
  # it.
  case "${answered}" in
  true) takes="the node answers" ;;
  unread) takes="the node couldn't be read, so wasn't found silent" ;;
  false) [ "${tell_ended}" -ne 0 ] || takes="the telling of the node's read ended well" ;;
  *) ;;
  esac
  if [ "${unsent}" -ne 0 ] && [ -n "${takes}" ]; then
    case "${unsent}" in
    124 | 137) twice=", and may so be told twice" ;;
    *) twice="" ;;
    esac
    said_again="${takes}, and the giving up's first telling ended ${unsent}"
    say "${said_again}, so it is told once more${twice}"
    tell "${target}" "told a second time, the first telling having ended ${unsent}: ${said}" again
    [ "${tell_ended}" -ne 0 ] || say "that second telling ended well; ${tell_kept}"
  fi
  exit "${unwritten}"
}

# Git asks the remote by itself for a commit a clone kept without its
# trees is named and lacks. That is forbidden for every question asked
# of what is kept of main, which is said where main is read below.
export GIT_NO_LAZY_FETCH=1

# A commit that passed here and hasn't been asked for since is asked
# for first, with nothing built, whatever the green now is: its ask
# waited for someone to leave the Mac, or for update-to-main, and the
# ref moved meanwhile. One whose ask failed twice, or was given up, is
# left. And one the green is behind is asked for no more: the ref was
# taken back from under it since it passed, so the pass is given up,
# kept in the record once, and isn't asked for when the green is past
# it again; the green is weighed below as any other, inside the pace
# that pass began. Git ends 1 for a green that doesn't hold it, and
# otherwise where what is kept of main lacks the green, as one newer
# than the last read, which is nothing known against the pass.
if [[ ${passed:-} =~ ${commit} ]] && [ "${passed}" != "${asked:-}" ] &&
  [ "${passed_at}" -gt "${asked_at}" ]; then
  if [ "${refused:-}" != "${passed}" ] || [ "${asks}" -lt 2 ]; then
    behind=0
    [ "${passed}" = "${green}" ] ||
      timeout "${look_within}" git --git-dir "${mains}" merge-base --is-ancestor "${passed}" \
        "${green}" 2>/dev/null || behind=$?
    if [ "${behind}" -ne 1 ]; then
      ask "${passed}"
      exit 0
    fi
    subject=${passed}
    say "the green is behind what passed here, so that pass is given up and asked for no more"
    once "set back" "the green is behind what passed here, so that pass is given up"
    subject=${green}
    # One that can't be kept is told to nobody and ends the look, as
    # an ask's giving up does: every look after would give the pass
    # up and tell it again.
    echo "none ${passed_at}" >"${state}/passed" || {
      unkept "${state}/passed" "that pass is given up again at the next look"
      exit "${unwritten}"
    }
    # Told once, as an ask given up is: a ref taken back is a green
    # found wrong, which whoever set it wants to know reached a Mac,
    # and one set out of order costs this Mac a build a pace on. The
    # pass may have been asked for and failed once, and the green may
    # be one already asked for or kept red, so it promises neither.
    said="the green, ${green}, is behind ${passed}, which passed here and whose ask hadn't gone"
    said+=" through: the ref was taken back or set out of order, so that pass is given up and"
    said+=" asked for no more, and the green is weighed here as any other"
    tell "${passed}" "${said}"
    passed=""
  fi
fi

# The node is asked at the green, the green is where a red was kept, or
# its ask failed twice: nothing to do until the ref moves.
[ "${asked:-}" != "${green}" ] || exit 0
if [ "${red:-}" = "${green}" ] && [ "${reds}" -ge 2 ]; then
  exit 0
fi
if [ "${refused:-}" = "${green}" ] && [ "${asks}" -ge 2 ]; then
  exit 0
fi

# The pace is counted from its last build that passed, its last ask that
# went through or its last red kept, whichever is the latest. A pass
# counts whether or not its ask went through: one whose ask failed
# twice would otherwise leave every newer green built at once.
last=${asked_at}
[ "${passed_at}" -le "${last}" ] || last=${passed_at}
if [ "${reds}" -ge 2 ] && [ "${red_at}" -gt "${last}" ]; then
  last=${red_at}
fi
if [ "${last}" -gt 0 ] && [ $((now - last)) -lt "${pace}" ]; then
  waits pace \
    "it last passed, moved or kept a red $((now - last)) s ago, and builds again once in ${pace} s"
fi
# A red kept is over with its pace: the green after it has its two
# tries. One red alone stands, and the build below is its second try at
# whatever the green now is, so a main that moves between two looks
# can't have a red check built at every green with none kept or told.
[ "${reds}" -lt 2 ] || reds=0

# Only a commit the remote's main holds is built. The ref is a name that
# whoever may push to the remote can set to any commit, and a build here
# runs what its commit says, with no sandbox on a Mac that has none; main
# moves only by a merge. So main's commits alone, no tree or file of
# them, are kept under the state and asked whether the green is among
# them. The commit's signature is update-to-main's to judge, before root
# builds anything of it.
#
# Kept without their trees, the commits are a partial clone, and git asks
# the remote by itself for a commit such a clone is named and lacks:
# the green, where main doesn't hold it. That is forbidden above, so a
# green off main is refused from what is kept and nothing of it is read.
#
# Made at each look, which changes nothing in one that stands and mends
# one a stopped look left half made.
git init -q --bare "${mains}" || {
  say "it can't keep the remote's main in ${mains}, so it builds nothing"
  exit 69
}
timeout "${main_within}" git --git-dir "${mains}" fetch -q --no-tags --filter=tree:0 "${remote}" \
  "+refs/heads/main:refs/heads/main" ||
  waits main "it can't read the remote's main, so it can't tell whether the green is on it"
# Git ends unsuccessfully for a commit main doesn't hold and for one it
# was never given, and says so only of the second: both are off main.
timeout "${look_within}" git --git-dir "${mains}" merge-base --is-ancestor "${green}" \
  refs/heads/main 2>/dev/null ||
  waits "off main" "the green is a commit the remote's main doesn't hold, so it isn't built"
# Nor is a green behind the commit it last asked for, which the ref
# names where it is set back or two set it out of order: update-to-main
# refuses one behind what the Mac ran, so its build would move nothing.
# Git ends 1 for a commit that isn't an ancestor, and otherwise where
# it lacks one of the two, which is nothing known against the green.
if [[ ${asked:-} =~ ${commit} ]]; then
  behind=0
  timeout "${look_within}" git --git-dir "${mains}" merge-base --is-ancestor "${asked}" \
    "${green}" 2>/dev/null || behind=$?
  [ "${behind}" -ne 1 ] ||
    waits behind "the green is behind the commit it last asked for, so it isn't built"
fi

spare

# One cargo at a time on the Mac: another's, or a build whose holder
# still runs.
running=0
pgrep -x cargo >/dev/null 2>&1 || running=$?
[ "${running}" -ne 0 ] || waits cargo "a cargo runs here already"
[ "${running}" -eq 1 ] || waits cargo "it can't read whether a cargo runs here"
mine="$$ keeps-up ${green}"
# The lock's folder is one any builder writes, a fenced one too, and a
# link standing in its place would have the lock made and removed
# wherever it names, the state among them.
case "${lock}" in
*/*)
  [ ! -L "${lock%/*}" ] || waits lock "the lock's folder is a link" \
    "${lock%/*} is a link, so no lock is made there and nothing is built"
  ;;
*) ;;
esac
# Makes the lock, setting `taken` to how that ended. A folder standing
# in its place, or a link to one, is no place to make it: ln would lay
# the link inside.
take() {
  taken=1
  [ -d "${lock}" ] || taken=0
  [ "${taken}" -ne 0 ] || ln -sn "${mine}" "${lock}" 2>/dev/null || taken=$?
}
# Removes the lock where it still holds this look's words: one taken
# from this look, as past its age, is another's.
release() {
  local there
  there=$(readlink "${lock}" 2>/dev/null) || there=""
  [ "${there}" != "${mine}" ] || rm -f "${lock}"
}
take
if [ "${taken}" -ne 0 ]; then
  # Nothing stands there, so no build holds it: it can't be made.
  [ -e "${lock}" ] || [ -L "${lock}" ] || waits lock "the lock can't be made" \
    "it can't make ${lock}, so it builds nothing"
  seen=$(readlink "${lock}" 2>/dev/null) || seen=""
  read -r holder _ <<<"${seen}" || true
  # Its words are whoever made it's, so they are said with nothing in
  # them that would start a line of the log or move the terminal.
  shown=${seen//[^[:print:]]/?}
  # A lock older than a build may run is nobody's: its holder ended
  # without removing it, as at a restart, and its number may by now be
  # another process's.
  aged=$(find "${lock}" -maxdepth 0 -mmin "+$((build_within / 60))" -print 2>/dev/null) || aged=""
  # A holder is gone only where the system says there is no such
  # process: one it may not signal, as another account's, still runs,
  # and what names no process at all is held to its age alone.
  runs=1
  if [[ ${holder:-} =~ ${number} ]]; then
    gone=$(kill -0 "${holder}" 2>&1) || {
      [[ ${gone} != *"No such process"* ]] || runs=0
    }
  fi
  if [ -z "${aged}" ] && [ "${runs}" -eq 1 ]; then
    waits lock "a build holds the lock" \
      "a build holds ${lock}: ${shown:-it is no link, and is taken once it is older than a build}"
  fi
  # Taken only as it was read: one made since is a living holder's.
  there=$(readlink "${lock}" 2>/dev/null) || there=""
  [ "${there}" != "${seen}" ] || rm -f "${lock}" 2>/dev/null || true
  take
  [ "${taken}" -eq 0 ] || waits lock "a build took the lock first, or it can't be made" \
    "a build took ${lock} first, or it can't be made there"
fi
trap release EXIT

# Words older than they are kept for go before more are written.
find "${state}/logs" -type f -mtime "+${words_kept}" -delete 2>/dev/null || true
# Nix's cache for the build takes each green's source and what it
# evaluated of it, and removes none by itself. So it is made anew once
# it is as old as words are kept for, whole, since Nix keeps git's
# objects in it and one without its oldest files reads as broken; the
# build after reads the flake's inputs again. When it was made is kept
# beside it and made anew only once the cache is: a removal stopped
# part-way leaves the old time, and the next look removes the rest.
since=${state}/cache-since
stale=$(find "${since}" -mtime "+${words_kept}" -print 2>/dev/null) || stale=""
if [ -n "${stale}" ]; then
  if ! rm -rf "${state}/cache" || ! mkdir -p "${state}/cache"; then
    say "it can't make ${state}/cache anew, so it builds nothing"
    exit 69
  fi
  rm -f "${since}"
fi
[ -e "${since}" ] || : >"${since}" || true

try=$((reds + 1))
began=${EPOCHSECONDS}
log=${state}/logs/${green}.${try}.log
# The shell's ending for a build it never ran would else be kept as a
# red, and two of them told as a check that failed. It is a line of
# the record once, as an ask's words that can't be kept are.
{ true >>"${log}"; } || {
  say "the build's words can't be kept in ${log}, so it builds nothing"
  once "unkept build" "the words of its build can't be kept, so it builds nothing"
  exit 69
}
keeps "builds nothing" passed red
# What the Mac had as the build began, said in its start and its end.
had="\"try\":${try},\"free_mib\":${free},\"memory_level\":${memory}"
began_at=""
ended_at=""
stamp began_at "${began}"
row=""
printf -v row '{"step":"start","sha":"%s","began":"%s","check":"%s",%s}' \
  "${green}" "${began_at}" "${check}" "${had}"
line "${row}"
# The jobs and cores are all that bound the build: Nix's daemon runs it,
# at the daemon's own priority, whatever this look's is.
#
# Nix reads the flake and keeps what it evaluated through the account's
# cache, which a fenced command may write; this build is given a cache
# of its own within the state, which the fence hides, so none can have
# another flake or another check read in this one's place.
#
# And it stays in the look's own process group, which launchd ends whole
# where it stops the agent: timeout otherwise makes itself a group, and
# a build in it would run on with nothing reading how it ended.
rc=0
XDG_CACHE_HOME=${state}/cache timeout --foreground "${build_within}" nix build --no-link -L \
  --max-jobs "${jobs}" --cores "${cores}" "${flake}/${green}#${check}" >"${log}" 2>&1 || rc=$?
ended=${EPOCHSECONDS}
stamp ended_at "${ended}"

# The failed tests, as cargo names each in the build's log, fifty at
# most and none longer than two hundred letters: a name is letters,
# digits, underscores and colons, so none needs escaping in the record.
failed=""
names=""
named=0
# A log that names none ends grep unsuccessfully, which is no fault.
found=$(
  grep -oE 'test [A-Za-z0-9_:]{1,200} \.\.\. FAILED' "${log}" | cut -d ' ' -f 2 | sort -u
) || found=""
while read -r name; do
  [ -n "${name}" ] || continue
  [ "${named}" -lt 50 ] || break
  failed+="${failed:+,}\"${name}\""
  names+="${names:+ }${name}"
  named=$((named + 1))
done <<<"${found}"
ok=false
[ "${rc}" -ne 0 ] || ok=true
printf -v row '{"step":"end","sha":"%s","began":"%s","ended":"%s","rc":%s,"minutes":%s,%s' \
  "${green}" "${began_at}" "${ended_at}" "${rc}" "$(((ended - began) / 60))" \
  "\"passed\":${ok},${had},\"failed\":[${failed}]}"
line "${row}"
release
trap - EXIT

if [ "${rc}" -eq 0 ]; then
  echo "${green} ${ended}" >"${state}/passed" ||
    unkept "${state}/passed" "the next look takes ${green} as unbuilt"
  # One that can't be removed, as rm's own words say, mustn't end the
  # look here, with what passed unasked for.
  rm -f "${state}/red" "${state}/refused" "${state}/put-off" ||
    say "what it kept of the commits before ${green} couldn't all be removed"
  refused=""
  put_off=""
  ask "${green}"
  exit 0
fi

# Timeout ends 124 where it stopped the build at its limit.
how="ended ${rc}"
[ "${rc}" -ne 124 ] || how="was stopped at its limit of ${build_within} s"
echo "${green} ${try} ${ended}" >"${state}/red" ||
  unkept "${state}/red" "the next look takes ${green} as unbuilt"
if [ "${try}" -lt 2 ]; then
  say "the check ${how} at ${green}, and the green is built once more at the next look"
  exit "${unwritten}"
fi
said="the check ${check} failed here twice running, last at ${green}, where it ${how}, so this"
said+=" Mac's node stays where it is until a newer green passes:"
said+=" ${names:-no test is named, so the build itself failed};"
said+=" the build's words are kept in ${log}"
# Given up, and kept so above: as of an ask given up, a record that
# can't be written ends the look only once it has told.
owes_telling=true
printf -v row '{"step":"red","at":"%s","sha":"%s","failed":[%s]}' \
  "${ended_at}" "${green}" "${failed}"
line "${row}"
say "${said}"
tell "${green}" "${said}"
exit "${unwritten}"
