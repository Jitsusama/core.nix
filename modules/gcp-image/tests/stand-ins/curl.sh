# shellcheck shell=sh
# A stand-in for curl in gcp-image's step tests. It keeps the config it's
# given on stdin as $STAND_IN/put.N for its Nth PUT, and prints the status
# in $STAND_IN/status.N, as `write-out` would.
: "${STAND_IN:?the test names its folder}"
count=${STAND_IN}/put.times
times=1
if [ -f "${count}" ]; then
  times=$(($(cat "${count}") + 1))
fi
echo "${times}" >"${count}"
cat >"${STAND_IN}/put.${times}"
cat "${STAND_IN}/status.${times}" 2>/dev/null
echo
