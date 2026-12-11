# shellcheck shell=bash
# shellcheck disable=SC2154 # XDG_RUNTIME_DIR is the session's, set by systemd.
# pi, as the shell opens it, for the VM tests, which have no pi
# (tests/stand-ins/pi-stand-in.nix): where it started and the quest it was told to
# load, then what it was told, a line each, written down.
# A sprouted session's first words, as `mycelium sprout` gives them, go in
# a file of their own so pi-opened reads as it always has, and first, so a
# test that sees pi-opened finds them already there.
if [ -n "${QUEST_WORKFLOW_FIRST_TEXT:-}" ]; then
  printf '%s\n' "$QUEST_WORKFLOW_FIRST_TEXT" >"$XDG_RUNTIME_DIR/pi-first-text"
fi
echo "$PWD ${QUEST_WORKFLOW_AUTOLOAD_ID:-}" >"$XDG_RUNTIME_DIR/pi-opened"
printf '%s\n' "$@" >>"$XDG_RUNTIME_DIR/pi-opened"
# While a test leaves pi-moves-in-place, a held session's pi moves into a
# pi host in its own window, as the harness's does (its mesh-workflow's
# in-place.ts and host-join.ts), each step a start of its holder's on the
# same terminal (desktop-moves-keep-their-window): pi draws its frame and
# takes keys, then on ~/move-ID names the join as what its holder starts
# next and exits as a park does, drawing nothing more, its terminal put
# back as it began, echo on, as the runtime the real pi runs on puts it
# back at its end; the join draws nothing, sets no mode, as the
# harness's sets none, and, on ~/hosted-ID, names the host's viewer, or on
# ~/refused-ID, plain pi on the session's log; and either draws the same
# frame again, as a viewer catching up does, and takes the keys from there.
# The viewer runs under a shell that, on any exit but 0, starts the join
# again with --released, and with PI_HOST_ATTACH_FAILED set to the exit
# code unless it was 3, as a host's release ends mycelium's attach
# (harness viewingWords). Released, the join names plain pi on the log;
# after a failed attach, it says so and names the viewer again, as the
# harness's joinAfterFailedAttach does. The viewer exits 3 on
# ~/released-ID, and fails once, drawing nothing, as a host refusing it
# does, while ~/refuse-attach-ID is there.
if [ -e "$XDG_RUNTIME_DIR/pi-moves-in-place" ]; then
  frame() {
    # The same frame each time, every line placed, so one drawn again over
    # it changes no pixel; in one synchronized update, as pi's are.
    printf '\033[?2026h\033[H\033[1;1Hpi, held in its window: %s\033[2;1H%s\033[?2026l' \
      "$1" 'Every key typed here is kept, whatever starts next.'
  }
  viewer_again() {
    # The words have no spaces, so the shell needs no quotes to keep them.
    # shellcheck disable=SC2016 # The shell's $1, $? and $# are for it to expand.
    viewing='$1 $2 $3 $4 $5 $6; s=$?; [ $s -eq 0 ] && exit 0; shift 6; [ $# -gt 0 ] || exit $s; if [ $s -eq 3 ]; then unset PI_HOST_ATTACH_FAILED; else export PI_HOST_ATTACH_FAILED=$s; fi; exec $*'
    {
      printf '["sh","-c","%s","sh",' "$viewing"
      printf '"pi","attach","--host","harbour-attended","--session","%s",' "$1"
      printf '"pi","join","--released","--session","%s"]' "$1"
    } >"$MYCELIUM_AGAIN"
  }
  sized=
  whole() {
    # Pi draws itself whole each time its terminal's size changes, as a
    # window joining its hold changes it: a start asked of the node runs
    # pi before any window joins, and a join shows nothing drawn before
    # it. It says it runs only once drawn at a size other than the 24 by
    # 80 a holder opens a terminal with, so the frame the test sees first
    # is the one the window shows, whichever of pi and its window came
    # first.
    size=$(stty size)
    [ "$size" != "$sized" ] || return 0
    sized=$size
    printf '\033]2;pi --session %s\007\033[?1049h\033[?25l\033[2J' "$1"
    frame "$1"
    [ "$size" = '24 80' ] || echo "$$ ${MYCELIUM_WAKE:-}" >"$XDG_RUNTIME_DIR/moves-$1"
  }
  keys() {
    # Each key as it comes, to the file the test reads, a byte a read, so
    # none is taken from the terminal but those written down, until
    # ~/$2-ID says to stop; with a third word, pi drawn whole between
    # them as its terminal's size changes.
    while [ ! -e "$HOME/$2-$1" ]; do
      [ -z "${3:-}" ] || whole "$1"
      if IFS= read -r -s -n 1 -t 0.2 key; then printf '%s' "$key" >>"$HOME/typed-$1"; fi
    done
  }
  case "${1:-} ${2:-}" in
  "--session "*/*)
    # Plain pi again on the session's log, as the join falls back to.
    session=$(basename "$2" .jsonl)
    stty raw -echo
    frame "$session"
    echo "$$ again" >"$XDG_RUNTIME_DIR/moves-$session"
    cat >>"$HOME/typed-$session"
    exit 0
    ;;
  "--session "*)
    session=$2
    # The real pi goes quiet before it ends for a move, its own putting
    # back of the terminal blunted so no key echoes over its last frame
    # (the harness's goQuiet), yet the runtime it runs on puts the
    # terminal back as it began all the same as the process ends: a
    # program made as goQuiet makes pi, ending by an exit, left «icanon
    # echo» where it had set «-icanon -echo» (node 24.22.2, run
    # 2026-12-10). A stand-in that ended raw would be kinder than pi is:
    # the join sets no mode, so it is the holder that must quiet the
    # terminal before it starts the join, whatever pi left. A putting
    # back that fails changes nothing more, as the runtime's doesn't.
    began=$(stty -g)
    stty raw -echo
    keys "$session" move whole
    printf '["pi","join","--session","%s"]' "$session" >"$MYCELIUM_AGAIN"
    : >"$MYCELIUM_WAKE"
    stty "$began" || :
    exit 75
    ;;
  "join --session")
    session=$3
    # Whether the terminal echoes as the join begins, written down first
    # for the test to read: the join sets no mode, so a key typed while
    # it waits shows wherever this says echo, however short the wait.
    found=$(stty -a)
    grep -ow -- '-\?echo' <<<"$found" >"$XDG_RUNTIME_DIR/join-echo-$session"
    echo "$$ join" >"$XDG_RUNTIME_DIR/moves-$session"
    until [ -e "$HOME/hosted-$session" ] || [ -e "$HOME/refused-$session" ]; do
      sleep 0.1
    done
    if [ -e "$HOME/hosted-$session" ]; then
      viewer_again "$session"
    else
      printf '["pi","--session","%s/%s.jsonl"]' "$HOME" "$session" >"$MYCELIUM_AGAIN"
    fi
    : >"$MYCELIUM_WAKE"
    exit 75
    ;;
  "attach --host")
    session=$5
    if [ -e "$HOME/refuse-attach-$session" ]; then
      rm "$HOME/refuse-attach-$session"
      echo refused >>"$HOME/refusals-$session"
      echo "$$ attach-refused" >"$XDG_RUNTIME_DIR/moves-$session"
      exit 1
    fi
    stty raw -echo
    frame "$session"
    echo "$$ attach" >"$XDG_RUNTIME_DIR/moves-$session"
    keys "$session" released
    exit 3
    ;;
  "join --released")
    # Released: plain pi on the log, once no host holds it, which the
    # harness's own tests prove it waits for.
    session=$4
    if [ -n "${PI_HOST_ATTACH_FAILED:-}" ]; then
      printf '\r\nThe host couldn'"'"'t show this conversation (attach ended %s); looking again.\r\n' \
        "$PI_HOST_ATTACH_FAILED"
      echo "$$ looked-again" >"$XDG_RUNTIME_DIR/moves-$session"
      viewer_again "$session"
      : >"$MYCELIUM_WAKE"
      exit 75
    fi
    echo "$$ released" >"$XDG_RUNTIME_DIR/moves-$session"
    printf '["pi","--session","%s/%s.jsonl"]' "$HOME" "$session" >"$MYCELIUM_AGAIN"
    : >"$MYCELIUM_WAKE"
    exit 75
    ;;
  *) ;;
  esac
fi
# While a test leaves pi-stays, it stays, its window titled with all it was
# told, so the test can find where it opened, and its process and kitty
# window written down by its session, so a test can say its record as pi
# would (desktop-reopens-under-orchestrators); a sprouted one, told its
# first words and no session, by the name sprouted. It stays while a test
# leaves ~/pi-stays too, which a boot's end leaves where it takes the
# runtime folder's, so one begun again after a boot stays before any test
# can say so; and where a test made ~/pi-begun, each start of a session is
# written there by its session, with the fence its environment names, or
# none, and all it was told, a line a start, so a test counts how often
# each was begun and under what (desktop-comes-back-after-a-boot).
if [ -e "$XDG_RUNTIME_DIR/pi-stays" ] || [ -e "$HOME/pi-stays" ]; then
  printf '\033]2;pi %s\007' "$*"
  if [ "${1:-}" = --session ]; then
    echo "$$ ${KITTY_LISTEN_ON:-} ${KITTY_WINDOW_ID:-}" >"$XDG_RUNTIME_DIR/pi-owner-$2"
    [ ! -d "$HOME/pi-begun" ] || echo "$$ ${PI_SANDBOX:-none} $*" >>"$HOME/pi-begun/$2"
  elif [ -n "${QUEST_WORKFLOW_FIRST_TEXT:-}" ]; then
    echo "$$" >"$XDG_RUNTIME_DIR/pi-owner-sprouted"
  fi
  # It stands in for a session's pi as long as a test keeps its window, ten
  # minutes at most, and a test's cleanup ends it sooner.
  exec sleep 600
fi
