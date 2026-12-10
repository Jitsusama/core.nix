# shellcheck shell=bash # kept-check.sh runs it with bash.
# Stands in for rm in kept-check.sh's paced cases: a removal that never
# ends, so only the bound of the run that started it ends it. It writes
# to the file KEPT_TURNS names when it began on the copy named last, and
# when it was ended, in millionths of a second. On a copy of a folder
# named fails it says it can't remove and ends 1 at once; on one of a
# folder named partly it says so and goes on; and ended, it first waits
# the seconds the file KEPT_LINGERS names holds.
set -uo pipefail

turns=${KEPT_TURNS:?} lingering=${KEPT_LINGERS:?}
copy=${!#}
echo "began ${EPOCHREALTIME//[!0-9]/} $copy" >>"$turns"
case $copy in
*/fails.*)
  echo "rm: cannot remove '$copy': not allowed" >&2
  exit 1
  ;;
*/partly.*) echo "rm: cannot remove '$copy/held': not allowed" >&2 ;;
*) ;;
esac

# Ended as timeout ends rm, by a signal, once what it waited on is gone.
ended() {
  local lingers
  kill "$waited" 2>/dev/null || true
  lingers=$(<"$lingering")
  sleep "$lingers"
  echo "ended ${EPOCHREALTIME//[!0-9]/}" >>"$turns"
  exit 143
}
waited=''
trap ended TERM
# Its output closed, so nothing reading the run's words waits on it.
sleep 60 >/dev/null 2>&1 &
waited=$!
wait
