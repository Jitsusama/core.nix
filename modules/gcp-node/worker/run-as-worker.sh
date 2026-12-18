# shellcheck shell=bash
# A run's launcher on a made machine, one for each level the node
# declares: mycelium puts a run's shell and command after
# the launcher's own words, which end with `--`, so this takes that `--`
# and hands the rest to worker, through the one program sudo's rule lets
# mycelium run as worker for this level (nixos.nix, beside this). So no run, at any
# level, runs as the node's account, which holds the node's socket, its
# lend and its record of runs (ISXEG8 ad8869cf). A strict run's fence is
# laid after sudo, since pi-fence's landrun sets no_new_privs, which sudo
# refuses.
#
# A run whose command is the kit's `pi`, as a room reviewer's is (`mycelium
# run -- pi --review ...`), can't go into the fence first: the kit's pi
# sudoes to root for pi-as-worker, which no_new_privs refuses. So at the
# strict and fenced levels such a run goes to pi-as-worker at its level
# through the rule held starts already take, which makes the same
# session, as worker at that level, in a home of its own; a reviewer's
# pi lays no sandbox, so at the strict level its start is refused by
# the session's own program.
# mycelium puts its shell before the command (src/hold/start.rs): the
# login shell's six words, SHELL -lc SCRIPT mycelium REALM KIT for a run
# and SHELL -lic SCRIPT mycelium REALM KIT for a held start, or, for the
# person's run sent to an agent's room, the plain run's eight, /bin/sh -c
# SCRIPT mycelium JUDGE HOME REALM KIT (plain_run, which names its path's
# judge since mycelium dffded2a); the command's first word follows the
# kit's. Since mycelium
# #763 an unfenced start on a room comes through the agent fence's
# launcher too, as -lic, so a held pi missed this and ran the kit's pi in
# the fence, whose sudo no_new_privs refused: no session started on the
# image of 4 December's 06:17Z (S99IA2 5405fe3a).
#
# A start carrying a zone comes behind the words that cut its tree first
# (mycelium's src/node/cut.rs): sh -c SCRIPT cut CUT NAME ZONE. For pi,
# the cut runs here as worker, by the unfenced run, as the room's own
# hand cut was proven, and pi-as-worker begins the session in the folder
# it printed, since this account can't enter
# worker's trees; where the cut fails or prints none, the session begins
# where it was started, as mycelium's own words do. The cut is taken
# only when its program is the one the node declares as trees.cut
# (treeCut), with its one zone, as cut.rs gives it: any
# other program in that place is no cut, and runs with the rest in the
# level's run, fenced, so a start's own words can't name a program to
# run unfenced as worker.
#
# A sprout asked with no repository comes behind the words that make its
# own folder first (cut.rs, within_own): sh -c SCRIPT own OWN NAME. For
# pi it's made here the same way, as worker by the unfenced run, and
# taken only when its program is the machine's own (treeOwn),
# with its one name; pi-as-worker begins the session in the folder it
# printed, and where it prints none the session begins where it was
# started, said as mycelium's own words say it. Any other program in
# that place runs with the rest in the level's run, fenced. No mark of
# a hold stood is made for it, as no tree was asked.
#
# A carried session's arrival (mycelium's src/carry/mod.rs, arriving)
# comes as sh -c SCRIPT pi-carry QUEST FROM SESSION TOLD, then who
# ordered it and why where one did, held or not. Run as a plain command
# in the fence, its script's pi sudoes, which no_new_privs refuses, and
# its pi-carry looks for the handover outside the node's share, so no
# session came of it (VTE40Q 946fcc45). So at the strict and fenced
# levels it goes to pi as worker as `--arrive QUEST FROM SESSION`, by
# and why joined to their flags, then `--` and the words pi is told
# first, where pi-in-session arrives, enters the folder it arrived in
# and takes the session up. The script is never run: it's taken only
# when it opens with mycelium's own arrive, and pi-in-session runs the
# same steps itself, checking each word's kind.
#
# A session at rest that is moved arrives parked (mycelium's
# src/carry/arrival/parked.rs): no pi starts, and its start is sh -c
# SCRIPT pi-carry QUEST FROM SESSION BY WHY, nine words, the script
# one line that becomes pi-carry's arrive with `--parked`, which lays
# the session down and ends 75 so its hold reads parked (KP0L6A
# 9d37ad60). Run as a plain command in the fence it lands nothing,
# as an arrival didn't. So where the machine says its session's
# program lands one (landsParked), it goes to that program as
# `--arrive QUEST FROM SESSION`, by and why joined to their flags,
# and `--parked` last, with no `--` and no word after, as none is
# told to a pi that never starts; the launcher ends as that program
# ends. It is taken only as exactly those nine words, behind a hold's
# shell or not, the script mycelium's own letter for letter: a word
# more or fewer, or a script any letter off, is no parked arrival and
# goes where it went, so no other work comes in behind one. A machine
# that doesn't say so runs the nine words as any command, as every
# machine did, and the beside launcher refuses one as it refuses an
# arrival.
#
# Either arrival behind a sprout's guard, `sh -c GUARD sprout`, held
# or not, is refused with 64 and one line, and nothing starts, on
# every machine (VTE40Q 638ffbfe). mycelium never makes that shape:
# taken as an arrival, the guard's check would be dropped unrun, and
# no sender means it as a plain run either.
#
# The node's pass that lays a session's scratch ahead, where it would
# land before any carry is ordered, comes as the login shell's six
# words and then PROGRAM ahead QUEST --session SESSION --from MACHINE,
# PROGRAM pi-carry or a path to it, with --dropped last where the
# landing was dropped, and no word before PROGRAM: its temporary
# folder is told by the run's environment (PGL4Y4 12367bed; its
# sender, mycelium's node, is not on main as this is written, so
# these are the words its writer gave). It runs in the fence, which
# can write a scratch and no tree, so the session's trees were still
# cut at its arrival, most of a move's seconds. So where the level
# declares a program that cuts a session's trees ahead (treeAhead),
# the launcher runs it first, as worker by the unfenced run, as a
# start's cut is: with the three names and, for a drop, the word
# `dropped`, and nothing else of the asker's, neither its input nor
# the folder it stands in, which a fenced session chooses and writes.
# What the program says goes to the journal and never to the asker,
# and its end isn't read, so it fails no pass; then the pass runs as
# it came, fenced.
#
# The pass waits for the program, which is the cost: no stop of the
# node's reaches what sudo began, and the program is in no scope of
# the run's, so a stop that falls while it runs ends the launcher and
# leaves the program to end itself. So it is run under timeout, as
# worker, and ends 150 seconds in whatever it does (aheadWithin), as
# does the pass's wait on it. The door is taken by position, as an
# arrival's is, so any run with those words reaches it, a session's
# own too, as often as it likes: the program reads each name as a
# claim and bounds what it leaves (VTE40Q 16cb303b, PUR3W9 1def50dc).
# A level that declares none runs the pass as any command, and the
# beside launcher never takes it.
#
# A run the node bounds as a room beside's, asked by a room for another
# room's door, comes through the level's declared `runs_beside`, whose
# words end `--beside --` (DU4LUY 0e9dafcf, KP0L6A 6ed7477d). Such a run
# starts no session: a command of `pi`, by its word or a path ending in
# /pi, and a carried session's arrival are refused, and a pineapple stop
# is never held, since only home gives one. Every level declares the one
# beside launcher, whose level takes the room's door as worker and then
# runs any other command in pi's strict fence with the room's Nix door
# (KP0L6A a1a990a5); pi spelt some other way runs there as a
# plain command, whose sudo the fence refuses, so no session comes of it
# either. That
# launcher runs nothing but a room beside's run, and the others refuse
# one, so no run reaches that door by `runs` and a room beside's run is
# never unfenced (HBZALA 66c6771a).
#
# Given by nixos.nix, beside this: sudo, the setuid wrapper; level, the
# program run as worker; cut, the unfenced run, for a zone's cut;
# treeCut, the one program that cut may run; treeOwn, the one program
# that makes a sprout's own folder by it; treeAhead, the program that
# cuts a session's trees ahead, empty where the level has none;
# session and sessionLevel,
# pi-as-worker and its level, empty for the unfenced level, whose pi
# runs as any command, and for the beside launcher; besideOnly, 1 for
# the beside launcher; landsParked, 1 where the machine's session
# program lands a parked arrival; stops, the folder the person's stops are kept
# in; trees, the folder every tree is cut in; jq, mv and rm, which a
# stop's give and take are read and kept by; stopRuns, the stopper;
# systemdRun, which makes a run's scope; cgroups, where the kernel's
# control groups are mounted; runtimes, which holds each account's
# runtime folder, its user manager's socket in it; sleep, which waits
# out a stop's grace; timeout, which ends the program that cuts trees
# ahead; say, which writes a line to the journal; and
# mycelium, the node's own, which marks a hold begun with no tree.
#
# A hold marked as begun with no tree comes with MYCELIUM_STOOD set by
# its holder, and mycelium's words that cut its tree then cut none
# (VTE40Q 33bf27db). Those words never run here, as the cut is run by
# position, so the launcher reads the mark itself, before any sudo:
# such a start cuts no tree and begins where it was started. And where
# a start's cut gives no tree, or it stood, the launcher makes the mark
# as mycelium's words do, with `mycelium holds self stood` run as
# mycelium, its worker socket unset, so it writes the mark beside
# MYCELIUM_PARKED itself (VTE40Q 24d6ac07). Its end isn't read: a node
# before that word, or a hold with no MYCELIUM_PARKED, starts its
# session all the same. A refused run, one that enters its tree and a
# start with no cut mark nothing, as mycelium's own words mark none.
set -o errexit
set -o nounset
set -o pipefail

beside=0
if [[ "${1-}" == --beside ]]; then
  beside=1
  shift
fi
[[ "${1-}" == -- ]] || {
  echo "run-as-worker: its words begin with -- or --beside --, as a launcher's end" >&2
  exit 64
}
# The beside launcher runs a room beside's run and nothing else, and no
# other launcher runs one, so none runs at an unfenced level.
((beside == ${besideOnly:?})) || {
  echo "run-as-worker: --beside -- goes to the beside launcher alone, and it takes nothing else" >&2
  exit 64
}
shift
# A room beside's run that would start a session ends here, saying why.
besideRefuses() {
  ((beside)) || return 0
  echo "run-as-worker: a room beside's run starts no session; a session starts only by a start's or an arrival's door" >&2
  exit 77
}
# mycelium stops a run, as its reader goes, its bound passes or its
# hold ends, by the process group the launcher leads: the terminate
# signal, then the kill signal ten seconds on (its src/run.rs and
# src/hold/end.rs). sudo is root's, and with use_pty it starts the
# command in a session of its own, so a launcher that became sudo left
# the stop nothing it may signal, and the command ran on until it ended
# itself (HBZALA b50583fe). So the launcher stays, beside its sudo, and
# at a stop, or a hang-up, has stop-worker-runs end as worker what that
# sudo began, within the grace. An interrupt or a quit from the terminal
# is sudo's to pass on, as it was, so the launcher outlasts it. The
# command is given this launcher's input and signals as an exec would,
# since bash's run beside sets interrupt and quit aside.
#
# A run not already held in its session's scope, as a held start is by
# its node (mycelium-pi-<id>), is held in a scope of its own,
# mycelium-run-<id>, made by this account's user manager in the slice
# the node's unit is in, and capped as a session's is
# (../cores/nixos.nix). Only
# root moves a process out of it, so what the run detaches into a
# session or a group of its own, its parent gone, is still found there
# (HBZALA af63eb00, KP0L6A 33a35675): at a stop the stopper tells each
# of worker's in it the terminate signal, and once the stopper is done
# this writes the scope's cgroup.kill, which ends all still in it,
# sudo's included. systemd-run puts its own pid in the scope before it
# becomes sudo, so no process of root's is moved. Where the user
# manager has no socket, or the launcher isn't in a unit of that
# manager's, whose unit the scope couldn't name (HBZALA 1be41044), the
# run goes unscoped as before, and the stopper's passes over /proc
# alone hold it; where it has one but
# refuses the scope, systemd-run says why and the run fails rather than
# going unheld; where it has one but the launcher is in no unit of it,
# the launcher says so, so a seat that drifted shows, on stderr and in
# the journal. A run that ends by itself leaves what it left there
# until the node's stop, restart or failure, whose unit writes each run
# scope's cgroup.kill once its own processes are gone
# (../runs/end-run-scopes.sh), since the manager's own stop of the scope, bound
# to the node's unit, signals as the node's account (1OGSE7 ccf93b1c).
#
# The scope is ordered before the node's unit, so at the node's stop
# the node is told first, each launcher's stopper acts and its writer
# ends the scope, and the scope's own stop finds it empty. Ordered
# after, the scope would be stopped first, its launchers waiting, and a
# manager's stop signals each process as the node's account, its kill
# too (systemd's unit_kill_context), which worker's refuse: the node's
# stop would wait out the scope's whole stop (1OGSE7 710e5a41). Its stop
# is bounded at fifteen seconds for the same reason.
scope=''
runsIn=()
heldIn=$(<"/proc/self/cgroup")
heldIn=${heldIn#0::}
slice=${heldIn%/*}
manager=${runtimes:?}/${UID}
if [[ "${heldIn##*/}" != mycelium-pi-*.scope && -S "${manager}/systemd/private" ]]; then
  if [[ "${slice##*/}" == *.slice && "${slice}" == /user.slice/user-"${UID}".slice/user@"${UID}".service/* ]]; then
    read -r scope </proc/sys/kernel/random/uuid
    scope=mycelium-run-${scope//-/}.scope
    # --expand-environment=no, since a scope's systemd-run otherwise
    # rewrites ${NAME}, $NAME and $$ in the run's words against its own
    # environment before it execs them (systemd's run.c,
    # replace_env_argv).
    runsIn=("${systemdRun:?}" --user --scope --quiet --collect --expand-environment=no "--slice=${slice##*/}" "--unit=${scope}" -p TimeoutStopSec=15s)
    # Bound to the node's unit, so the node's stop, restart or failure
    # ends the scope as it ended a run held in the unit itself.
    [[ "${heldIn##*/}" != *.service ]] || runsIn+=(-p "BindsTo=${heldIn##*/}" -p "Before=${heldIn##*/}")
    runsIn+=(--)
    scope=${cgroups:?}${slice}/${scope}
  else
    # Said to the journal too, since the run's own stderr is the
    # asker's, read as the command's (1OGSE7 ccf93b1c).
    echo "run-as-worker: ${heldIn} is in no unit of this account's user manager, so the run goes unscoped" >&2
    "${say:?}" -t run-as-worker -- "${heldIn} is in no unit of this account's user manager, so the run goes unscoped" 2>/dev/null || :
  fi
fi
# Sets the variable named $2 to when process $1 started, in clock ticks
# since boot, or to nothing once it is gone: its stat read whole, past
# its name's last bracket. It forks nothing, so no signal to the group
# can end the read and, under errexit, the launcher with it (1OGSE7
# 710e5a41).
startOf() {
  local stat='' tick=''
  if { IFS= read -r -d '' stat <"/proc/$1/stat" || [[ -n "${stat}" ]]; } 2>/dev/null; then
    read -r _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ tick _ <<<"${stat##*) }"
  fi
  printf -v "$2" '%s' "${tick}"
}
ran=''
# ranAt, when sudo started, is left unset until read, so a sudo found
# gone at its fork is told from one not yet read (1OGSE7 da93d453).
# A stop caught once the run is being forked but before its pid is
# known is kept, and taken once it is, so what sudo began is still
# ended; one caught before ends the launcher, as nothing has begun.
forking=0
stopping=0
# Ends as sudo ends, as sudo ended: a signal caught on the way is waited
# past, since bash keeps the end of what it ran beside; a pid given
# again once sudo is reaped isn't waited on.
waited() {
  local at=''
  while [[ -n "${ranAt-}" ]]; do
    startOf "${ran}" at
    [[ "${at}" == "${ranAt}" ]] || break
    wait "${ran}" || true
  done
  ended=0
  wait "${ran}" || ended=$?
  exit "${ended}"
}
# All still in the run's scope, once the stopper is done, its grace past,
# is ended at once, sudo's included. A scope that stands and refuses the
# write is said to the journal, since the writer's own output goes
# nowhere (1OGSE7 ccf93b1c).
endScope() {
  if [[ -n "${scope}" && -e "${scope}/cgroup.kill" ]] && ! { echo 1 >"${scope}/cgroup.kill"; } 2>/dev/null; then
    [[ ! -e "${scope}/cgroup.kill" ]] || "${say:?}" -t run-as-worker -- "could not end ${scope}" 2>/dev/null || :
  fi
}
# shellcheck disable=SC2329 # Run by the trap below.
stopped() {
  trap : TERM HUP
  if [[ -z "${ran}" ]]; then
    ((forking)) || exit 143
    stopping=1
    return 0
  fi
  local nowAt
  [[ -v ranAt ]] || startOf "${ran}" ranAt
  # Mycelium kills this launcher's group ten seconds after its terminate
  # signal, so a child that doesn't wait on the stopper ends the scope at
  # nine: a stopper slowed past its grace leaves nothing in the scope
  # (1OGSE7 dbbb760e). Job control puts it in a group of its own, so
  # that kill, or one sent sooner, never reaches it (HBZALA dfcead5f),
  # and it is forked with the terminate and hang-up signals set aside,
  # so the node's stop, told to all in the node's control group, doesn't
  # end it either. It looks each second and leaves once the scope it
  # saw is gone, or once sudo is gone with no scope made, so a stop
  # ended sooner keeps no sleeper in the node's group (1OGSE7 da93d453),
  # while a scope still being made when the stop fell is still ended
  # (1OGSE7 710e5a41).
  if [[ -n "${scope}" ]]; then
    trap '' TERM HUP
    (
      set -m
      {
        seen=0
        for _ in 1 2 3 4 5 6 7 8 9; do
          "${sleep:?}" 1 || :
          if [[ -e "${scope}/cgroup.kill" ]]; then
            seen=1
            continue
          fi
          ((seen == 0)) || exit 0
          startOf "${ran}" nowAt
          [[ -n "${ranAt}" && "${nowAt}" == "${ranAt}" ]] || exit 0
        done
        endScope
      } </dev/null >/dev/null 2>&1 &
    )
    trap : TERM HUP
  fi
  "${sudo:?}" -n -u worker -- "${cut:?}" "${stopRuns:?}" "${ran}" ${scope:+"${scope}"} </dev/null >/dev/null || true
  endScope
  # A sudo still there is killed where the kernel lets it, so a command
  # it had yet to begin never begins (1OGSE7 5cb6cb01). bash reaps what
  # it runs beside without a wait, so its pid may be given again once it
  # ends: it is killed only while it is the one that started then.
  startOf "${ran}" nowAt
  [[ -z "${ranAt}" || "${nowAt}" != "${ranAt}" ]] || kill -s KILL "${ran}" 2>/dev/null || true
  waited
}
trap stopped TERM HUP
trap : INT QUIT
alongside() {
  forking=1
  (
    trap - TERM HUP INT QUIT
    ((${#runsIn[@]} == 0)) || export XDG_RUNTIME_DIR="${manager}"
    exec "${runsIn[@]}" "$@"
  ) <&0 &
  ran=$!
  startOf "${ran}" ranAt
  ((stopping == 0)) || stopped
  waited
}
# The person's stops, given to a machine by their pineapple
# (pineapple::pause::carry, script and taken_away), are held here as this
# launcher's own account, mycelium, which alone writes the stops folder:
# no group of worker's does (KP0L6A be42adce, HBZALA bc142467). A give is
# taken only as the person's run, mycelium's plain run, which only home
# asks (KP0L6A de345ee3), whose command is exactly `sh -c SCRIPT`, the
# script byte-equal to what carry.rs writes for the name and record read
# from it. The script is never run and no shell starts; nothing of the
# asker's environment is used. Anything else runs as worker, as before,
# and so fails at the stops' write.
stopName='[A-Za-z0-9][A-Za-z0-9.-]{0,127}'
# shellcheck disable=SC2016 # carry.rs's words, read as they're written.
stopsAt='${XDG_STATE_HOME:-$HOME/.local/state}/pineapple/stops'
said='pineapple: begun there'
begun="echo '${said}' >&2"
if ((beside == 0 && $# == 11)) && [[ "${1}:${2}:${4}:${9}:${10}" == /bin/sh:-c:mycelium:sh:-c ]]; then
  asked=${11}
  # carry.rs's script(): its head, the record quoted as one word for sh
  # (quoted() in pause/mod.rs), then its tail, naming the stop twice.
  # shellcheck disable=SC2016 # carry.rs's words, read as they're written.
  printf -v giveHead '%s\n%s\nd="%s"\n%s\n%s' 'set -e' "${begun}" "${stopsAt}" 'mkdir -p "$d"' "printf '%s\\n' "
  giveName=$'\nmv "\\$d/('"${stopName}"$')\\.new" '
  if [[ "${asked}" == "${giveHead}"* && "${asked}" =~ ${giveName} ]]; then
    name=${BASH_REMATCH[1]}
    # shellcheck disable=SC2016 # carry.rs's words, read as they're written.
    printf -v giveTail ' > "$d/%s.new"\nmv "$d/%s.new" "$d/%s.json"\n' "${name}" "${name}" "${name}"
    quotedRecord=${asked#"${giveHead}"}
    quotedRecord=${quotedRecord%"${giveTail}"}
    record=
    if [[ "${quotedRecord}" == \'*\' ]] && ((${#quotedRecord} >= 2)); then
      record=${quotedRecord:1:${#quotedRecord}-2}
      record=${record//"'\\''"/"'"}
    fi
    # Taken only where the script, made again from what was read, is the
    # one asked, byte for byte.
    if [[ "${asked}" == "${giveHead}'${record//"'"/"'\\''"}'${giveTail}" ]]; then
      echo "${said}" >&2
      bytes=$(LC_ALL=C && echo "${#record}")
      ((bytes <= 65536)) || {
        echo "run-as-worker: the stop ${name} is ${bytes} bytes, over 64 KiB, so it isn't held" >&2
        exit 65
      }
      "${jq:?}" -e 'type == "object" and has("carried_from")' >/dev/null <<<"${record}" || {
        echo "run-as-worker: the stop ${name} isn't a record carried from a machine, so it isn't held" >&2
        exit 65
      }
      [[ -d "${stops:?}" && ! -L "${stops}" ]] || {
        echo "run-as-worker: the stops folder ${stops} is no folder of its own" >&2
        exit 70
      }
      shopt -s nullglob
      held=("${stops}"/*.json)
      [[ -e "${stops}/${name}.json" ]] || ((${#held[@]} < 256)) || {
        echo "run-as-worker: 256 stops are held, so ${name} isn't" >&2
        exit 75
      }
      read -r staged </proc/sys/kernel/random/uuid
      staged=${stops}/.${name}.${staged}.new
      umask 022
      set -o noclobber
      printf '%s\n' "${record}" >"${staged}"
      exec "${mv:?}" -T -- "${staged}" "${stops}/${name}.json"
    fi
  fi
  # carry.rs's taken_away(), naming the stop once.
  takeName='/pineapple/stops/('"${stopName}"')\.json"'$'\n'
  if [[ "${asked}" =~ ${takeName} ]]; then
    name=${BASH_REMATCH[1]}
    # shellcheck disable=SC2016 # carry.rs's words, read as they're written.
    printf -v meant '%s\n%s\nf="%s/%s.json"\n%s\n' 'set -e' "${begun}" "${stopsAt}" "${name}" \
      'if grep -q '\''"carried_from"'\'' "$f" 2>/dev/null; then rm -f "$f"; fi'
    if [[ "${asked}" == "${meant}" ]]; then
      echo "${said}" >&2
      stop=${stops:?}/${name}.json
      # Only a stop carried here is taken, as taken_away takes it; none
      # held is taken already.
      [[ -f "${stop}" && ! -L "${stop}" ]] || exit 0
      kept=$(<"${stop}")
      [[ "${kept}" == *'"carried_from"'* ]] || exit 0
      exec "${rm:?}" -f -- "${stop}"
    fi
  fi
fi
# The unfenced level starts no session here, as its pi runs as any
# command, but a room beside's run is read for one at every level.
if [[ -n "${session-}" ]] || ((beside)); then
  cutting=()
  owning=()
  at=0
  guardedSprout=0
  if (($# > 7)) && [[ "${1}:${2}:${4}" == sh:-c:cut && "${5}" == "${treeCut:?}" ]]; then
    cutting=("${5}" "${6}" "${7}")
    at=7
  elif (($# > 6)) && [[ "${1}:${2}:${4}" == sh:-c:own && "${5}" == "${treeOwn:?}" ]]; then
    owning=("${5}" "${6}")
    at=6
  fi
  case "${*:at+2:1}:${*:at+4:1}" in
    -lc:mycelium | -lic:mycelium) command=$((at + 7)) ;;
    -c:mycelium) command=$((at + 9)) ;;
    # A sprout, its tree cut first or not, comes unheld (cut.rs, sprout.rs).
    -c:sprout | -c:pi-carry) command=$((at + 1)) ;;
    *) command=0 ;;
  esac
  # A start's command may set its variables first, as a starter's
  # `env PI_SANDBOX=fence NAME=VALUE ... pi ...` does (PUR3W9 45f2ca40):
  # the session's level is this launcher's, and sudo and the session's
  # home start pi with an environment of their own, as the kit's pi
  # always did, so those words are passed over. Only plain NAME=VALUE
  # words are; an env taking options runs as any command. Without this
  # every such start ran the kit's pi in the fence, whose sudo
  # no_new_privs refused: no session started on the room of 4 December's
  # 07:51Z candidate (PUR3W9 fcc8d544).
  # A sprout's command is pi behind mycelium's guard, `sh -c GUARD
  # sprout env QUEST_WORKFLOW_FIRST_TEXT=... pi`, which ends a session
  # that would begin in home. The session's home begins it in its tree
  # or its folder, and the one sprout that would begin in home by no
  # choice of its own, given no tree and no folder while it stands in
  # the trees' folder itself, is ended below in the guard's own words,
  # so the guard is passed over too. Without this a sprout placed on a
  # room ran the kit's pi in the fence after its tree was cut, and no
  # session started (WCJQSG 8c9915e5).
  if ((command > 0)) && [[ "${!command-}" == sh ]]; then
    flag=$((command + 1))
    guarded=$((command + 3))
    if [[ "${!flag-}" == -c && "${!guarded-}" == sprout ]]; then
      command=$((command + 4))
      guardedSprout=1
    fi
  fi
  if ((command > 0 && ${#cutting[@]} + ${#owning[@]} == 0)) && [[ "${!command-}" == sh ]]; then
    carried=("${@:command}")
    # shellcheck disable=SC2016 # mycelium's script, read as it's written.
    arrives='pi-carry arrive "$1" --from "$2" --session "$3"'
    # mycelium's script for a parked arrival, whole: its SCRIPT, in
    # src/carry/arrival/parked.rs.
    parks="exec pi-carry arrive \"\$1\" --from \"\$2\" --session \"\$3\""
    parks+=" --by=\"\$4\" --why=\"\$5\" --parked"
    arriving=0
    if ((${#carried[@]} == 8 || ${#carried[@]} == 10)) &&
      [[ "${carried[1]}" == -c && "${carried[3]}" == pi-carry && "${carried[2]}" == "${arrives}"* ]]; then
      arriving=1
    elif ((${#carried[@]} == 9)) && [[ "${carried[1]}" == -c && "${carried[2]}" == "${parks}" ]] &&
      [[ "${carried[3]}" == pi-carry ]]; then
      arriving=2
    fi
    if ((arriving && guardedSprout)); then
      echo "run-as-worker: mycelium starts no arrival behind a sprout's guard," \
        "so nothing was started" >&2
      exit 64
    fi
    if ((arriving == 1)); then
      arrival=(--arrive "${carried[4]}" "${carried[5]}" "${carried[6]}")
      ((${#carried[@]} == 8)) || arrival+=("--by=${carried[8]}" "--why=${carried[9]}")
      besideRefuses
      alongside "${sudo:?}" -n -u root -- "${session}" "${sessionLevel:?}" "${arrival[@]}" -- "${carried[7]}"
    fi
    if [[ "${landsParked:?}" == 1 ]] && ((arriving == 2)); then
      besideRefuses
      alongside "${sudo:?}" -n -u root -- "${session}" "${sessionLevel:?}" --arrive \
        "${carried[4]}" "${carried[5]}" "${carried[6]}" "--by=${carried[7]}" "--why=${carried[8]}" \
        --parked
    fi
  fi
  if ((beside == 0 && at == 0 && command == 7)) && [[ "${2}" == -lc && -n "${treeAhead-}" ]]; then
    passed=("${@:command}")
    ahead=()
    if ((${#passed[@]} == 7)); then
      ahead=("${passed[2]}" "${passed[4]}" "${passed[6]}")
    elif ((${#passed[@]} == 8)) && [[ "${passed[7]}" == --dropped ]]; then
      ahead=("${passed[2]}" "${passed[4]}" "${passed[6]}" dropped)
    fi
    # Each name is one plain word, so none is read as a flag or a path
    # by the program, which still takes all three as a claim. Each
    # letter is spelt out, since a range takes in whatever the node's
    # locale sorts between its ends: so a name is ASCII's alone, and
    # its 128 characters are its bytes.
    plain=ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789
    plain="^[${plain}][${plain}._-]{0,127}\$"
    # Past what the program gives itself: two minutes for its gits
    # (the harness's trees-ahead-asked.ts) and its own start.
    aheadWithin=150
    if ((${#ahead[@]} > 0)) &&
      [[ "${passed[0]}" == pi-carry || "${passed[0]}" == */pi-carry ]] &&
      [[ "${passed[1]}:${passed[3]}:${passed[5]}" == ahead:--session:--from ]] &&
      [[ "${ahead[0]}" =~ ${plain} && "${ahead[1]}" =~ ${plain} && "${ahead[2]}" =~ ${plain} ]]; then
      aheadEnded=0
      (
        cd /
        "${sudo:?}" -n -u worker -- "${cut:?}" "${timeout:?}" --kill-after=5 "${aheadWithin}" \
          "${treeAhead}" "${ahead[@]}" </dev/null 2>&1 | "${say:?}" -t run-as-worker-ahead
        exit "${PIPESTATUS[0]}"
      ) >/dev/null 2>&1 || aheadEnded=$?
      aheadEnded="cutting ${ahead[1]}'s trees ahead ended ${aheadEnded}"
      [[ "${aheadEnded}" == *' ended 0' ]] ||
        "${say:?}" -t run-as-worker -- "${aheadEnded}" 2>/dev/null || :
    fi
  fi
  if ((command > 0)) && [[ "${!command-}" == env ]]; then
    word=$((command + 1))
    while ((word <= $#)) && [[ "${!word}" =~ ^[A-Za-z_][A-Za-z0-9_]*= ]]; do
      # A sprout's first words and seed, and a quest to load, are the
      # session's work: the machine's sudo keeps these four for the session,
      # so they go on as the launcher's own.
      case "${!word%%=*}" in
        QUEST_WORKFLOW_FIRST_TEXT | QUEST_WORKFLOW_SPROUT | QUEST_WORKFLOW_AUTOLOAD_ID | QUEST_WORKFLOW_FIRST_WORDS)
          ((beside)) || export "${!word?}"
          ;;
        # And the harness's word that a session carried away is opened
        # here again, its door back where its carry failed after the far
        # room was asked (PPXNM0 9f96ea20): kept too, for pi-in-session
        # to pass on only where it names the session the start resumes.
        # Passed over, a seat whose carry failed could start nowhere
        # (KP0L6A 67e22b5e, PUR3W9 53a1f042).
        PI_CARRIED_OPEN_HERE)
          ((beside)) || export "${!word?}"
          ;;
        # Any other is passed over, as above.
        *) ;;
      esac
      word=$((word + 1))
    done
    command=${word}
  fi
  if ((command > 0)) && [[ "${!command-}" == pi || "${!command-}" == */pi ]]; then
    besideRefuses
  fi
  if ((command > 0)) && [[ "${!command-}" == pi ]]; then
    shift "${command}"
    here=
    if ((${#cutting[@]} > 0)) && [[ -n "${MYCELIUM_STOOD-}" ]]; then
      echo "run-as-worker: ${cutting[2]} stood with no tree, so it begins where it was started" >&2
    elif ((${#cutting[@]} > 0)); then
      here=$("${sudo:?}" -n -u worker -- "${cut:?}" "${cutting[@]}" </dev/null) || here=
      # sudo runs mycelium's on a terminal of its own (use_pty), which
      # ends each line it passes on with a carriage return.
      here=${here%$'\r'}
      if [[ "${here#/}" != "${here}" ]]; then
        alongside "${sudo}" -n -u root -- "${session}" "${sessionLevel:?}" --begin-in "${here}" "$@"
      fi
      here=
      echo "run-as-worker: no tree was cut for ${cutting[2]}, so it begins where it was started" >&2
    elif ((${#owning[@]} > 0)); then
      here=$("${sudo:?}" -n -u worker -- "${cut:?}" "${owning[@]}" </dev/null) || here=
      here=${here%$'\r'}
      if [[ "${here#/}" != "${here}" ]]; then
        alongside "${sudo}" -n -u root -- "${session}" "${sessionLevel:?}" --begin-in "${here}" "$@"
      fi
      here=
      echo "run-as-worker: no folder of its own was made for ${owning[1]}, so it begins where it was started" >&2
    fi
    # The one test of whether a start marks its hold as stood, so a
    # further condition (KP0L6A: a hold's first start alone) joins it
    # here: a cut was asked and no tree came.
    if ((${#cutting[@]} > 0)) && [[ -z "${here}" ]]; then
      (
        unset MYCELIUM_WORKER_SOCKET
        exec "${mycelium:?}" holds self stood
      ) </dev/null >/dev/null 2>&1 || :
    fi
    # A sprout asked for no cut and no folder of its own, standing in
    # the trees' folder itself, is one whose zone never came, as where
    # home sent none (WT3NC4 2eac4251): its holder entered the folder
    # every tree is cut in, which is none to work in, and pi as worker
    # would begin it in worker's home with no tree. It ends here as the
    # guard passed over above would, saying its words, and starts
    # nothing. A sprout asked for no repository, which begins in home
    # by design where no folder of its own is made, stands in home, and
    # one whose start stood stands where it was started, so neither
    # ends here.
    treesRoot=${trees:?}
    standing=$(pwd -P 2>/dev/null) || standing=
    if ((guardedSprout && ${#cutting[@]} + ${#owning[@]} == 0)) &&
      [[ -z "${MYCELIUM_STOOD-}" && "${standing}" == "${treesRoot}" ]]; then
      echo "mycelium sprout: that machine has no such folder, so this session would begin in its home; nothing was started" >&2
      exit 1
    fi
    alongside "${sudo:?}" -n -u root -- "${session}" "${sessionLevel:?}" "$@"
  fi
fi
alongside "${sudo:?}" -n -u worker -- "${level:?}" "$@"
