#!/usr/bin/env bash
# lent-check.sh, as hgate-run's tests stand it in on an origin's main:
# it says that main's gate judged, the commit it stands at, the main
# origin itself answers (as the gate asks it, never the checkout's own
# record of it), the runtime and whether it was told it is judging,
# leaves the logs the gate leaves under the state folder, and ends as
# the commit says. The commit's `host` file says what became of
# test:host (`ran`, `unowed`, or no file where the gate says neither),
# and a `hostsays` file, lines its log holds after its counts;
# its `ends` file, how the check ends; a `nolog` file, that the check
# left no log of its own; a `spoils` file, what it wrote into the
# folder it was run from (`file`, one more there; `line`, one more
# line in this script as laid); a `says` file, lines of the commit's
# own that the check printed. It says the folder it was told to leave
# its pass in (HARNESS_GATE_OUT). Told one, it takes out of it as it
# begins what main's gate does (gate_pass_begun in gate-objects.sh),
# and where it passes it leaves there the log and the rc.txt main's
# gate does (gate_passed), unless the commit holds a `nopass` file;
# a `passes` file has it leave them however it ends, as the gate's
# own would be left by anything that wrote them and then failed.
# Where it leaves them, a `passlog` file is what the log holds in
# place of its own, and a `halves` file has it stop where main's
# gate can be stopped, between writing rc.txt under its own process
# number and naming it rc.txt (gate_passed): the log and that half
# lie there, and no rc.txt. An `unread` file has it leave the log
# with no leave to read it. A `stuck` file has it leave there, under
# a pass's name, a folder that holds a file, which nothing that
# takes a file out takes out; the file is of a pass's name too, so
# whatever looked below out/ itself would take both. An `unlisted`
# file has it take the folder's leave to be listed, so what lies
# there is opened by its name and found by no look.
sha=$(git rev-parse HEAD)
main=$(git ls-remote "$(git remote get-url origin)" refs/heads/main | cut -f1)
echo "lent-check-gate: main's gate judged $sha against $main, runtime ${PI_HOST_RUNTIME-none}"
echo "lent-check-gate: told it is judging: ${GATE_THERE_JUDGING-no}"
echo "lent-check-gate: told to leave its pass in: ${HARNESS_GATE_OUT:-nowhere}"
out=${HARNESS_GATE_OUT:-}
[[ -z $out ]] || rm -f "$out"/rc.txt "$out"/rc.txt.* "$out"/gate-*.log
state=${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi/merge-gate/here
mkdir -p "$state"
[[ -f nolog ]] || printf ' Test Files  3 passed (3)\n      Tests  28 passed (28)\n' > "$state/$sha.lent-check.log"
case $(cat spoils 2> /dev/null) in
  file) touch "$(dirname "$0")/spoiled" ;;
  line) echo "# a line more" >> "$0" ;;
esac
[[ ! -f says ]] || cat says
case $(cat host 2> /dev/null) in
  ran)
    printf ' Test Files  56 passed (56)\n      Tests  248 passed (248)\n' > "$state/$sha.test-host.log"
    [[ ! -f hostsays ]] || cat hostsays >> "$state/$sha.test-host.log"
    echo "host-gate: test:host passed here at $sha"
    ;;
  unowed)
    echo "host-gate: $sha touches nothing pi hosts run, so test:host isn't needed"
    ;;
esac
ends=$(cat ends 2> /dev/null || echo 0)
if [[ -n $out && ! -f nopass ]] && [[ $ends == 0 || -f passes ]]; then
  printf 'head %s base %s tip none\nthe folder pkg, judged as %s against %s\nrc=0\n' \
    "$sha" "$main" "$sha" "$main" > "$out/gate-${sha:0:8}.log"
  [[ ! -f passlog ]] || cat passlog > "$out/gate-${sha:0:8}.log"
  [[ ! -f unread ]] || chmod a-r "$out/gate-${sha:0:8}.log"
  echo "rc=0" > "$out/rc.txt.$$"
  [[ -f halves ]] || mv "$out/rc.txt.$$" "$out/rc.txt"
fi
if [[ -n $out && -f stuck ]]; then
  mkdir -p "$out/gate-stuck.log"
  touch "$out/gate-stuck.log/rc.txt"
fi
[[ -z $out || ! -f unlisted ]] || chmod a-r "$out"
exit "$ends"
