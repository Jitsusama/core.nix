#!/usr/bin/env bash
# Runs a door's own command three ways, each over a store of its own with
# nothing to read and only the names its unit gives it, and fails unless
# each ends as a door must. As its unit starts it, which is what a caller
# gone before a word leaves it, it ends 0, having passed on what its daemon
# said and said on a line of its own that it counted a leaving clean. Its
# daemon alone, without nix-offload before it, ends otherwise, so the
# door's run is seen to be what makes that end clean. And given a flag its
# daemon doesn't know, it ends otherwise too, saying the flag and that its
# daemon said an error, so a door that can't start still fails its unit.
#
# Then the door alone, before two stand-ins for its daemon. One that ends
# 1 saying nothing while its caller is still there fails, the door saying
# its caller wasn't seen to have left, since the caller's own connection
# says so. And one that prints its environment has the names the door was
# given and no other, but one nix-offload sets for its own ssh, which the
# door passes on to no daemon though it was given.
#
# Arguments: the door's command, word by word: nix-offload, `door`, `--`,
# then its daemon's.
set -euo pipefail

here=$(mktemp -d)
trap 'rm -rf -- "${here}"' EXIT
within=$(command -v timeout)
shell=$(command -v sh)
printed=$(command -v env)
: >"${here}/said"

fail() {
  printf 'a-door-its-caller-left-ends-clean: %s\n' "$1" >&2
  cat -- "${here}/said" >&2
  exit 1
}

# How a command ends with nothing to read, what it said kept: 124 where it
# hasn't ended within a minute.
ended() {
  local code=0
  env -i HOME="${here}" NIX_REMOTE="local?root=${here}/store" NIX_CONF_DIR="${here}" \
    "${within}" 60 "$@" </dev/null >/dev/null 2>"${here}/said" || code=$?
  printf '%s' "${code}"
}

[[ ${2-} == door && ${3-} == -- && $# -gt 3 ]] || fail "the door isn't nix-offload's: $*"

left=$(ended "$@")
[[ ${left} == 0 ]] || fail "a caller gone before a word ended the door with ${left}, saying:"
grep -q 'unexpected end-of-file' "${here}/said" ||
  fail "the door ended clean and passed on none of what its daemon said of its caller:"
grep -q "^nix-offload: this door's daemon ended 1 with its caller gone, a clean end" \
  "${here}/said" ||
  fail "the door ended clean and didn't say, on a line of its own, that it judged a leaving:"

alone=$(ended "${@:4}")
[[ ${alone} != 0 && ${alone} != 124 ]] ||
  fail "its daemon alone ended ${alone} for a caller gone, so the door makes nothing clean:"

shut=$(ended "$@" --no-such-flag)
[[ ${shut} != 0 && ${shut} != 124 ]] || fail "a door whose daemon can't start ended ${shut}:"
grep -q 'no-such-flag' "${here}/said" ||
  fail "a door given a flag its daemon doesn't know ended ${shut} for another reason:"
grep -q "^nix-offload: this door's daemon ended 1 having said an error" "${here}/said" ||
  fail "a door whose daemon said an error ended ${shut} and didn't say why:"

# A caller that is still there: the open end of a pipe nothing is written to.
mkfifo "${here}/caller"
sleep 60 >"${here}/caller" &
caller=$!
held=0
env -i "${within}" 60 "$1" door -- "${shell}" -c 'exit 1' \
  <"${here}/caller" >/dev/null 2>"${here}/said" || held=$?
kill "${caller}"
[[ ${held} == 1 ]] ||
  fail "a daemon that ended 1 with its caller still there ended its door with ${held}:"
grep -q "^nix-offload: this door's daemon ended 1 with its caller not seen to have left" \
  "${here}/said" ||
  fail "a door that failed for a caller still there didn't say that was why:"

names=$(env -i HOME="${here}" NIX_REMOTE=daemon NIX_SSHOPTS=given "$1" door -- "${printed}" \
  </dev/null 2>"${here}/said" | cut -d= -f1 | sort | tr '\n' ' ')
[[ ${names} == "HOME NIX_REMOTE " ]] ||
  fail "the door's daemon got other names than the two it may of those given: ${names}"
