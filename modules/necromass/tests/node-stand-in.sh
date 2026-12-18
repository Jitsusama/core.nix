#!/bin/sh
# Stands in for the node's command in gather-test.py: it answers `machines`
# and `sessions` with the files the test wrote under $STAND_IN, and runs
# what `run --need machine=<name> --folder <folder> --` is given as that
# machine's login, in the home the test made for it, the folder `login`
# of $STAND_IN/far/<name>, where any other folder is another account's home,
# or ends 75 where the test made none, as the node does for a machine out
# of reach. A run that names no folder, or names `/`, is refused as a
# machine another made refuses its maker's: its node begins such a run in
# its own home, which the account it runs as can't enter, and that
# account's fence takes no run in `/`. A run
# whose command is past the 8,192 bytes the node carries is refused in the
# node's words, as its worker socket refuses one asked from a hold. Each
# other run is written to $STAND_IN/ran, so a test can see what was asked
# of whom, and the script it was sent to $STAND_IN/sent.
# Where the test left `<what>.says` in a machine's folder, that is answered
# in place of running anything: what a machine that isn't to be trusted says.
# Where it left `<what>.dies` beside it, the run then fails with those words,
# as one that died part-way through its answer does.
# `<what>.once` is answered so too, and taken away as it is, so the next
# ask is answered as it would be without it.
# Where it left `minds` there, naming keys, a run that doesn't say
# `--tolerate` for each, after `run`, is refused in the node's words for a
# machine that takes only work tolerating them, as one being emptied does,
# the cause said last, past where a line's first four hundred letters end.
# The key `cordoned` among them is refused as the node refuses for a machine
# being emptied: it names no flag, and takes a run that says the key. So is
# the key `disk-full`, as the node refuses for one whose work disk is full.
# Where it left `minds.there` beside it, the refusal is the machine's own
# node's, as one kept for trials of a node's build refuses: in the words of
# a run refused and of what it minds at once.
# Where it left `complaint` there, the run fails saying that, as a run does
# whose last words were the machine's. Where it left `machines.fails` or
# `sessions.fails` under $STAND_IN, that is answered as a node that isn't
# there answers, as many times as the file says, and then taken away.
# Where it left files in a folder `machines.then` there, the first of them
# becomes what `machines` answers, one at each ask until none is left, as a
# node's list changes between asks.
# `stands --on <name> <session>... -o json` is answered as the node asked how
# sessions stand on another machine answers: with what the test left as
# `stands.says` in that machine's folder, and where it left none refused, in
# the words of `stands.refuses` there or as a node no link of which reaches
# that machine refuses. Each such ask is written to `stands.asked` there.
set -eu
: "${STAND_IN:?the test says where its realm is}"

case "$1" in
  machines | sessions)
    if [ -e "$STAND_IN/$1.fails" ]; then
      left=$(cat "$STAND_IN/$1.fails")
      if [ "$left" -gt 1 ]; then
        echo "$((left - 1))" > "$STAND_IN/$1.fails"
      else
        rm "$STAND_IN/$1.fails"
      fi
      echo "mycelium: no node answers" >&2
      exit 1
    fi
    for next in "$STAND_IN/$1.then"/*; do
      if [ -e "$next" ]; then
        mv "$next" "$STAND_IN/$1.json"
      fi
      break
    done
    cat "$STAND_IN/$1.json"
    ;;
  stands)
    there="$STAND_IN/far/$3/login"
    if [ -d "$there" ]; then
      echo "$*" >> "$there/stands.asked"
    fi
    if [ -e "$there/stands.says" ] && [ ! -e "$there/stands.refuses" ]; then
      cat "$there/stands.says"
      exit 0
    fi
    if [ -e "$there/stands.refuses" ]; then
      why=$(cat "$there/stands.refuses")
      echo "mycelium: $why" >&2
    else
      dials="is reached by no link here now, and this ask dials none"
      echo "mycelium: $3 $dials; ask again once \`mycelium machines\` says a link reaches it" >&2
    fi
    exit 1
    ;;
  run)
    shift
    tolerated=
    while [ "$1" = --tolerate ]; do
      tolerated="$tolerated $2 "
      shift 2
    done
    set -- run "$@"
    machine="${3#machine=}"
    if [ "$4" != --folder ]; then
      begins="can't begin this in /home/node, since its launcher runs it as account 1001"
      echo "mycelium: $machine refused the run: $machine $begins (worker)" >&2
      exit 255
    fi
    if [ "$5" = / ]; then
      echo "pi-fence: pi-fence --kind fence won't let commands write /, so no command runs." >&2
      exit 126
    fi
    # It begins where it was asked to, as a machine does, so a script that
    # named a place by where it began would find nothing there.
    cd "$5" || exit 255
    # Past `run --need machine=<name> --folder <folder> --` and
    # `sh -c <script> far`.
    shift 6
    asked="$5"
    command="$*"
    if [ "${#command}" -gt 8192 ]; then
      most="a run's command may be 8192 bytes at most, its words joined by spaces"
      echo "mycelium: $most, so nothing was asked" >&2
      exit 255
    fi
    echo "$machine $asked" >> "$STAND_IN/ran"
    printf '%s' "$3" > "$STAND_IN/sent"
    there="$STAND_IN/far/$machine/login"
    if [ ! -d "$there" ]; then
      echo "mycelium: no machine $machine is in reach" >&2
      exit 75
    fi
    if [ -e "$there/minds" ]; then
      flags=
      while read -r key; do
        case "$tolerated" in
          *" $key "*) ;;
          *)
            if [ "$key" = cordoned ]; then
              emptied="refuses: being emptied on its keeper's ruling; taken out only if"
              meanwhile="work that names no machine goes wherever one takes it"
              echo "mycelium: $machine $emptied the emptying is called off; $meanwhile" >&2
              exit 1
            fi
            if [ "$key" = disk-full ]; then
              full="refuses: its work disk is 83% used and takes no new work from 70%"
              frees="(work that frees it may tolerate disk-full)"
              meanwhile="work that names no machine goes wherever one takes it"
              echo "mycelium: nowhere: $machine $full $frees; $meanwhile" >&2
              exit 1
            fi
            flags="$flags --tolerate $key"
            ;;
        esac
      done < "$there/minds"
      if [ -n "$flags" ] && [ -e "$there/minds.there" ]; then
        minds="takes only work that tolerates stepping, since kept for trials of a node's"
        placed="build, so no session or carry is placed on it; a trial's run asks with"
        lifts="--tolerate stepping, and whoever keeps this machine lifts it"
        echo "mycelium: $machine refused the run: nowhere: $machine" \
          "$minds $placed $lifts: ask again with$flags" >&2
        exit 1
      fi
      if [ -n "$flags" ]; then
        sent="the person's run naming a room made for agents is sent there as an agent's,"
        since="since no booking on this node says the room is the person's (each node"
        keeps="keeps its own, and books its own makes again as it starts, so this room was"
        made="made by another node, or by this one in a line of its book that can't be read,"
        names="names no realm or names a provider it no longer asks), and nowhere:"
        minds="takes only work that tolerates what it minds, since it is being emptied"
        echo "mycelium: $sent in the agent fence, $since $keeps $made $names $machine" \
          "$minds: ask again with$flags" >&2
        exit 1
      fi
    fi
    if [ -e "$there/complaint" ]; then
      cat "$there/complaint" >&2
      exit 75
    fi
    if [ -e "$there/$asked.once" ]; then
      # Taken away before it is said, since whoever hears enough stops this.
      once=$(cat "$there/$asked.once")
      rm "$there/$asked.once"
      printf '%s\n' "$once"
      exit 0
    fi
    if [ -e "$there/$asked.says" ]; then
      cat "$there/$asked.says"
      if [ -e "$there/$asked.dies" ]; then
        cat "$there/$asked.dies" >&2
        exit 75
      fi
      exit 0
    fi
    HOME="$there" XDG_STATE_HOME='' exec "$@"
    ;;
  *)
    exit 64
    ;;
esac
