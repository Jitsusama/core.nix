# shellcheck shell=bash
# The room's way (node-way.sh, $1) is one line: the name node-said kept,
# the metadata's inner address, the public half of the room bar's link
# key and the host key. It's written beside the file, open to any reader,
# and renamed in, leaving nothing beside it, asked of the metadata as
# node-said asks. Before the bar lays its key it ends well, saying so,
# asking nothing and changing nothing. A name not a room's, a link key
# that is no key, a host key not in SSH's shape, an address not in
# numbers and a metadata server that fails each leave the way kept
# before as it was, and say why in one line (KP0L6A 7a510f3b). Run
# against a stand-in curl that keeps what it was asked and answers the
# inner address, or as STAND_IN says: fails, or gives one not in numbers.
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
fail() {
  echo "the room's way $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir said badsaid link kept elsewhere bin nokey
# A script that made its file elsewhere than beside the way fails here.
chmod 555 elsewhere
echo made-gcp-machine-1 >said/name
echo 'Room 1' >badsaid/name
ssh-keygen -q -t ed25519 -N '' -C '' -f link/key
ssh-keygen -q -t ed25519 -N '' -C '' -f host
echo 'not a key' >notkey
chmod 600 notkey
echo ssh-ed25519 >onlykind
cat >bin/curl <<STAND_IN
#!${BASH}
printf '%s\n' "\$@" >"${here}/asked"
case \${STAND_IN:-} in
  fails) exit 22 ;;
  wide)
    echo 10.128.0.256
    exit 0
    ;;
esac
case \${*: -1} in
  */instance/network-interfaces/0/ip) echo 10.128.0.7 ;;
  *) echo 34.1.2.3 ;;
esac
STAND_IN
chmod 0755 bin/curl
runs=(env -i PATH="${here}/bin:${PATH}" TMPDIR="${here}/elsewhere"
  said="${here}/said" metadata=http://metadata.test
  linkKey="${here}/link/key" hostKey="${here}/host.pub" way="${here}/kept/way")
link=$(cut -d' ' -f1-2 link/key.pub)
host=$(cut -d' ' -f1-2 host.pub)

echo old >kept/way
chmod 644 kept/way
before=$(stat -c %i kept/way)
said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error where it should say its way" "${said}"
[[ -z ${said} ]] || fail "says something where it says its way" "${said}"
kept=$(<kept/way)
[[ ${kept} == "made-gcp-machine-1 10.128.0.7 ${link} ${host}" ]] ||
  fail "says other than the room's own way" "${kept}"
mode=$(stat -c %a kept/way)
[[ ${mode} == 644 ]] || fail "is kept where not every reader may read it" "${mode}"
after=$(stat -c %i kept/way)
[[ ${after} != "${before}" ]] || fail "is written in place rather than renamed in"
left=$(find kept -mindepth 1 ! -name way) || true
[[ -z ${left} ]] || fail "leaves a file beside it" "${left}"
asked=$(<asked)
meant=$(printf '%s\n' -q --noproxy '*' -fsS --max-time 30 --retry 20 \
  --retry-max-time 120 --retry-all-errors --retry-delay 3 \
  -H 'Metadata-Flavor: Google' http://metadata.test/instance/network-interfaces/0/ip)
[[ ${asked} == "${meant}" ]] ||
  fail "asks the metadata other than as node-said does, for the inner address" "${asked}"

# Before the bar lays its key: ends well, says so, asks nothing.
echo old >kept/way
rm -f asked
said=$("${runs[@]}" linkKey="${here}/nokey/key" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error before the bar lays its key" "${said}"
[[ ${said} == "mycelium-way: the room bar has laid no link key yet, so no way is said" ]] ||
  fail "says other than that the bar has laid no key" "${said}"
[[ ! -e asked ]] || fail "asks the metadata before the bar lays its key"
kept=$(<kept/way)
[[ ${kept} == old ]] || fail "is changed before the bar lays its key" "${kept}"

# refuses WHAT SAYS SETTING...: run with each SETTING, it fails, saying
# SAYS alone, and the way kept before stays, with nothing beside it.
refuses() {
  local what=$1 says=$2 said kept left
  shift 2
  echo old >kept/way
  if said=$("${runs[@]}" "$@" "${BASH}" "${source}" 2>&1); then
    fail "keeps ${what}" "${said}"
  fi
  kept=$(<kept/way)
  [[ ${kept} == old ]] || fail "is changed by ${what}" "${kept}"
  [[ ${said} == "mycelium-way: ${says}" ]] ||
    fail "says other than why it refused ${what}" "${said}"
  left=$(find kept -mindepth 1 ! -name way) || true
  [[ -z ${left} ]] || fail "leaves a file beside it, refusing ${what}" "${left}"
}
refuses "an address not in numbers" \
  "the metadata gave an inner address not in numbers" STAND_IN=wide
refuses "an address the metadata never gave" \
  "asking the metadata for the inner address failed, ending 22" STAND_IN=fails
refuses "a name not a room's" \
  "the name kept for this machine is not a room's" said="${here}/badsaid"
refuses "a link key that is no key" \
  "${here}/notkey holds no key of its links" linkKey="${here}/notkey"
refuses "a host key not in SSH's shape" \
  "${here}/onlykind holds no host key" hostKey="${here}/onlykind"
