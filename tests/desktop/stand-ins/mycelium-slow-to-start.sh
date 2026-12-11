# shellcheck shell=bash
# mycelium as every hand on the comes-back-after-a-boot machine calls it by name
# (tests/desktop/desktop.nix's slowToStart), for the case of a node slow to answer one
# start: the realm's own, given as the first word, runs whatever was asked, but an ask to
# start the session ~/slow-start names first stops this machine's node. So that ask and
# every listing after it go unanswered until the test lets the node go on.
own=$1
shift
slow="$HOME/slow-start"
named=""
if [ -s "$slow" ]; then
  read -r named <"$slow" || true
fi
case " $* " in
*" start "*" --session $named "*)
  if [ -n "$named" ]; then
    systemctl --user kill --signal=STOP mycelium
  fi
  ;;
*) ;;
esac
exec "$own" "$@"
