# shellcheck shell=bash
# Fails if a file it's handed names what hears Joel's keys in this shell,
# so the margin can't be made to wait on his typing again unseen (Joel,
# 2026-12-14: "I really don't want my typing stopping anything"): the
# idle monitor and what it says of them, the keys' times, the two
# singletons that wrap a monitor (Still and Away, as a word, since a
# Connections names its target with no dot) and the three more that pass
# Still on (Sessions.stillAnHour, keysInUse and keysTouch). It reads for
# those names alone, a
# comment's too, so a line of prose that names one fails, and a hold
# brought back under another name, or through what another file hands
# these, passes. The names are first seen to be found in lines planted
# with each, since a pattern that matched nothing would pass every file.
# usage: margin-names-no-keys.sh <file>...
set -euo pipefail

hearing='IdleMonitor|KeyTimes|[iI]sIdle|stillAnHour|keysInUse|keysTouch|\b(Still|Away)\b'

planted=(
    'IdleMonitor {'
    'import KeyTimes'
    'idle.isIdle'
    'function onIsIdleChanged() {'
    'Sessions.stillAnHour'
    'Sessions.keysInUse'
    'Sessions.keysTouch.went'
    'Still.inUse'
    'target: Away'
)
for line in "${planted[@]}"; do
    if ! grep -qE "$hearing" <<< "$line"; then
        echo "the read misses what hears his keys in: $line" >&2
        exit 1
    fi
done

found=0
grep -nE "$hearing" "$@" || found=$?
case $found in
    0)
        echo "the lines above name what hears his keys, a comment's too" >&2
        exit 1
        ;;
    1) ;;
    *)
        echo "the read of $* failed" >&2
        exit 1
        ;;
esac
