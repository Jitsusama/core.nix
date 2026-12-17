# shellcheck shell=sh
# A stand-in for curl in gcp-image's step tests. It keeps the config it's
# given on stdin as $STAND_IN/put.N for its Nth PUT, and prints the status
# in $STAND_IN/status.N, as `write-out` would, ending 7, as a curl that
# reached nothing does, when $STAND_IN/put.N.fails is there. Asked
# without -q first, which keeps curl from the account's own config, it
# answers nothing.
: "${STAND_IN:?the test names its folder}"
[ "${1-}" = -q ] || exit 2
count=${STAND_IN}/put.times
times=1
if [ -f "${count}" ]; then
  times=$(($(cat "${count}") + 1))
fi
echo "${times}" >"${count}"
cat >"${STAND_IN}/put.${times}"
cat "${STAND_IN}/status.${times}" 2>/dev/null
echo
[ ! -f "${STAND_IN}/put.${times}.fails" ] || exit 7
