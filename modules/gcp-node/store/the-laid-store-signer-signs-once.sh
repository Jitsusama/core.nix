# shellcheck shell=bash
# Root's signer of a room's laid store (laid-store-signs.sh, $1), against
# stand-ins for nix, stat, mv and sync: at a first boot it makes a key
# named for the machine, signs the booted system and the two paths named
# as laid with it by closure with it given as a file and nothing else, removes
# the secret before the trust file is in place, syncs the store's
# database, the written file and then its folder around the file's
# rename, and leaves one line, 0644, that a later boot takes as signed
# and signs nothing (HBZALA aed386db). A trust file that is a link (to a
# file or to nothing), a folder, another's than root's, of another mode
# or not that one line, a machine id giving no laid key's name, and a
# sign that fails each stop it with no trust file made (1OGSE7 b84bbca3,
# 3936ea40).
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
fail() {
  echo "the laid store's signer $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
tool() {
  command -v "$1" || fail "is run without ${1} to give it"
}
realStat=$(tool stat)
realMv=$(tool mv)

mkdir -p bin
# stat -c FORMAT -- FILE, as the real one answers but with the owner
# root unless ./owner names another, since the test runs as nobody that
# root is.
cat >bin/stat <<EOF
#!${BASH}
owner=0
[[ ! -e "${here}/owner" ]] || owner=\$(<"${here}/owner")
exec "${realStat}" -c "\${2//%u/\${owner}}" -- "\${!#}"
EOF
# mv FROM TO, written down and refused while the key's secret is still
# there.
cat >bin/mv <<EOF
#!${BASH}
printf 'mv %s\n' "\$*" >>"${here}/calls"
[[ ! -e "${here}/run/secret" ]] || { echo "moved with the secret still there" >&2; exit 9; }
exec "${realMv}" "\$@"
EOF
# sync, written down.
cat >bin/sync <<EOF
#!${BASH}
printf 'sync %s\n' "\$*" >>"${here}/calls"
EOF
# nix key generate-secret, convert-secret-to-public and store sign, each
# call written down; a sign fails when ./sign-fails is there.
cat >bin/nix <<EOF
#!${BASH}
printf '%s\n' "\$*" >>"${here}/calls"
case " \$* " in
  *" key generate-secret --key-name "*) printf '%s:secret\n' "\${!#}" ;;
  *" key convert-secret-to-public "*)
    IFS=: read -r name _
    printf '%s:%s=\n' "\${name}" 0123456789abcdefghijklmnopqrstuvwxyzABCDEFG ;;
  *" store sign "*)
    [[ ! -e "${here}/sign-fails" ]] || exit 1
    [[ -s "${here}/run/secret" ]] || { echo "signed with no secret" >&2; exit 9; } ;;
  *) exit 2 ;;
esac
EOF
chmod +x bin/stat bin/mv bin/sync bin/nix

# The signer as root's unit runs it, given what nixos.nix gives it.
sign() {
  rm -rf run
  mkdir -m 0700 run
  set +o errexit
  PATH="${here}/bin:${PATH}" nix="${here}/bin/nix" runtime="${here}/run" trusted="${here}/state/trusted.conf" \
    machineId="${here}/machine-id" laid='/nix/store/laid-harness /nix/store/laid-mycelium' \
    "${BASH}" "${source}" >out 2>&1
  rc=$?
  set -o errexit
}
fresh() {
  rm -rf state calls sign-fails owner
  mkdir state
  : >calls
  printf '%s\n' 33062f1bc9bf0123456789abcdef0123 >machine-id
}
refused() { # refused WHAT: the run ended 1 and made no key
  [[ ${rc} == 1 ]] || fail "ended ${rc} for ${1}, not 1" "$(<out)"
  ! grep -q 'generate-secret' calls || fail "made a key for ${1}" "$(<calls)"
}

fresh
sign
[[ ${rc} == 0 ]] || fail "ended ${rc} at a first boot" "$(<out)"
want="--extra-experimental-features nix-command store sign --store local --key-file ${here}/run/secret --recursive -- /run/booted-system /nix/store/laid-harness /nix/store/laid-mycelium"
signed=$(grep ' store sign ' calls) || true
[[ "${signed}" == "${want}" ]] || fail "didn't sign the three by closure alone" "$(<calls)"
# After the sign: the store's database on disk, then the written file,
# its rename, and the folder holding the name, in that order.
after=$(sed -n '/ store sign /,$p' calls | tail -n +2)
wrote=${here}/state/trusted.conf
[[ "${after}" == "sync -f -- /nix/var/nix/db"$'\n'"sync -- ${wrote}.writing"$'\n'"mv -f -- ${wrote}.writing ${wrote}"$'\n'"sync -- ${here}/state" ]] ||
  fail "didn't sync the signatures, the trust file and its folder around its rename" "$(<calls)"
grep -q -- '--key-name room-33062f1bc9bf-laid-1$' calls || fail "named its key other than for the machine" "$(<calls)"
[[ ! -e run/secret ]] || fail "left the secret behind"
[[ "$(<state/trusted.conf)" == "extra-trusted-public-keys = room-33062f1bc9bf-laid-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=" ]] ||
  fail "wrote another trust line" "$(<state/trusted.conf)"
mode=$("${realStat}" -c %a state/trusted.conf)
[[ "${mode}" == 644 ]] || fail "left the trust file other than 0644"
[[ ! -e state/trusted.conf.writing ]] || fail "left its half-written file"

# A later boot takes the first boot's line and signs nothing.
: >calls
sign
[[ ${rc} == 0 ]] || fail "refused its own first boot's line at the next" "$(<out)"
[[ ! -s calls ]] || fail "called nix at a boot after the first" "$(<calls)"

line=$(<state/trusted.conf)
fresh
printf '%s\n' "${line}" >elsewhere
ln -s "${here}/elsewhere" state/trusted.conf
sign
refused "a trust file that is a link"
grep -q "isn't a plain file" out || fail "took a link for its mode, not as a link" "$(<out)"
fresh
ln -s "${here}/nowhere" state/trusted.conf
sign
refused "a trust file that is a link to nothing"
grep -q "isn't a plain file" out || fail "took a link to nothing for no trust file" "$(<out)"
fresh
printf '%s\n' "${line}" >state/trusted.conf
printf '%s\n' 1001 >owner
sign
refused "a trust file that isn't root's"
fresh
mkdir state/trusted.conf
sign
refused "a trust file that is a folder"
grep -q "isn't a plain file" out || fail "said bash's words, not its own, for a folder" "$(<out)"
fresh
printf '%s\n' "${line}" >state/trusted.conf
chmod 0664 state/trusted.conf
sign
refused "a trust file of mode 0664"
fresh
printf '%s\n%s\n' "${line}" "extra-trusted-public-keys = lane-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG=" >state/trusted.conf
sign
refused "a trust file of two lines"
fresh
: >state/trusted.conf
sign
refused "an empty trust file"
fresh
printf '%s\n' abc >machine-id
sign
refused "a machine id too short for a key's name"
fresh
: >sign-fails
sign
[[ ${rc} != 0 ]] || fail "ended 0 when its sign failed"
[[ ! -e state/trusted.conf ]] || fail "wrote a trust file when its sign failed"
echo "the laid store's signer signs once, by closure, and refuses what it can't trust"
