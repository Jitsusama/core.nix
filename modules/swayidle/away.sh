# shellcheck shell=bash
# What happens as Joel steps away, each after the seconds it's given since
# the last key or touch: `swayidle-away MARK LOCK OFF` stops marking
# someone at the machine, locks the screen and turns the screens off. A key
# or touch after a second without one marks someone there again, so the
# mark comes back at once even when this swayidle has only just started and
# hasn't yet reached MARK. A swayidle told to end by SIGTERM or SIGINT
# marks as a key would, once a second has passed without one, so its unit
# ends it by SIGHUP (home.nix).
#
# It runs a swayidle of its own that asks logind nothing, so logind's lock
# against going idle stops none of these. A swayidle that hears logind
# drops every timeout while anything holds that lock, and mycelium holds it
# whenever it holds work, so the screen went unlocked for as long as Joel
# was away (2026-11-10). What does ask the screen to stay holds that lock
# too, so the lock and the screens going off ask screen-kept first. A video
# or a call in Chrome keeps the screen through Wayland's own inhibitor,
# which niri honours and this swayidle hears.

case ${1-} in
  -h | --help)
    cat << 'EOF'
swayidle-away  marks Joel away, locks, and turns screens off

EXAMPLES
  swayidle-away 120 300 600   each step's seconds idle

EXIT
  64  asked wrongly, and otherwise swayidle's own
EOF
    exit 0
    ;;
  *) ;;
esac
# Anything but three whole numbers is refused, so a typo never starts a
# second watcher that locks the screen.
if [ "$#" -ne 3 ] || ! [[ "$1 $2 $3" =~ ^[0-9]+\ [0-9]+\ [0-9]+$ ]]; then
  printf '%s\n' "swayidle-away needs three whole numbers of seconds" \
    "  try  swayidle-away --help" >&2
  exit 64
fi

mark=$1
lock=$2
off=$3
here=${XDG_RUNTIME_DIR:?}/someone-at-the-machine

exec swayidle \
  timeout 1 true resume "touch '$here'" \
  timeout "$mark" "rm -f '$here'" \
  timeout "$lock" "screen-kept || lock-screen --reason 'Joel stepped away'" \
  timeout "$off" "screen-kept || niri msg action power-off-monitors"
