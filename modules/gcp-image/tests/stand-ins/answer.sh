# shellcheck shell=sh
# A stand-in for gcloud, and for git, in gcp-image's step tests. It
# writes down what it's asked in $STAND_IN/asked, a line each. Its step
# is its first three words joined by dashes, with any slash as an
# underscore. The Nth time a step is asked, it answers with
# $STAND_IN/<step>.N, or else with $STAND_IN/<step>, and says nothing
# when neither is there. It fails, as gcloud and git do on an error,
# the Nth time when $STAND_IN/<step>.N.fails is there.
: "${STAND_IN:?the test names its folder}"
echo "$*" >>"${STAND_IN}/asked"
step=$(printf '%s-%s-%s' "$1" "$2" "$3" | tr / _)
count=${STAND_IN}/${step}.times
times=1
if [ -f "${count}" ]; then
  times=$(($(cat "${count}") + 1))
fi
echo "${times}" >"${count}"
if [ -f "${STAND_IN}/${step}.${times}.fails" ]; then
  echo "ERROR: ${step} failed, as the test asked" >&2
  exit 1
fi
if [ -f "${STAND_IN}/${step}.${times}" ]; then
  cat "${STAND_IN}/${step}.${times}"
elif [ -f "${STAND_IN}/${step}" ]; then
  cat "${STAND_IN}/${step}"
fi
