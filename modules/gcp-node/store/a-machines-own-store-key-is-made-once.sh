# shellcheck shell=bash
# Root's maker of a machine's own store key (own-store-key.sh, $1),
# against stand-ins for nix, stat, sync, systemctl and curl: with its
# mark lying it makes one key named for the machine, the secret 0600 in
# a folder of root's alone, the public line and the line nix.conf
# includes beside it, starts the Nix daemon again once that line is in
# place and says the public line to the machine's maker; a later run
# makes nothing and starts nothing again. Without the mark, with a mark
# that is a link or another's, or with a name no key may hold it makes
# no key. A key that isn't root's own file stops it, a key named for
# another machine is signed with no longer, and a daemon it couldn't
# start again, or a maker it couldn't tell, is tried at the next run
# with the key kept.
set -o errexit
set -o nounset
set -o pipefail

source=$1
here=${PWD}
fail() {
  echo "a machine's own store key $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}
tool() {
  command -v "$1" || fail "is tested without ${1} to give it"
}
realStat=$(tool stat)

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
# sync, written down.
cat >bin/sync <<EOF
#!${BASH}
printf 'sync %s\n' "\$*" >>"${here}/calls"
EOF
# nix key generate-secret and convert-secret-to-public, each call
# written down; a generate fails when ./generate-fails is there.
cat >bin/nix <<EOF
#!${BASH}
printf 'nix %s\n' "\$*" >>"${here}/calls"
case " \$* " in
  *" key generate-secret --key-name "*)
    [[ ! -e "${here}/generate-fails" ]] || exit 1
    printf '%s:secret' "\${!#}" ;;
  *" key convert-secret-to-public "*)
    IFS=: read -r name _ || true
    printf '%s:%s=\n' "\${name}" 0123456789abcdefghijklmnopqrstuvwxyzABCDEFG ;;
  *) exit 2 ;;
esac
EOF
# systemctl, written down with whether the signing line lay as it was
# called; it fails when ./restart-fails is there.
cat >bin/systemctl <<EOF
#!${BASH}
lay=no
[[ ! -e "${here}/key/signs.conf" ]] || lay=yes
printf 'systemctl %s (signs.conf: %s)\n' "\$*" "\${lay}" >>"${here}/calls"
[[ ! -e "${here}/restart-fails" ]]
EOF
# curl, written down; it fails when ./tell-fails is there.
cat >bin/curl <<EOF
#!${BASH}
printf 'curl %s\n' "\$*" >>"${here}/calls"
[[ ! -e "${here}/tell-fails" ]]
EOF
chmod +x bin/stat bin/sync bin/nix bin/systemctl bin/curl

# The maker as root's unit runs it, given what nixos.nix gives it.
make() {
  set +o errexit
  PATH="${here}/bin:${PATH}" nix="${here}/bin/nix" systemctl="${here}/bin/systemctl" \
    curl="${here}/bin/curl" mark="${here}/mark" named="${here}/name" folder="${here}/key" \
    attribute=http://metadata.test/instance/guest-attributes/room/store-key \
    "${BASH}" "${source}" >out 2>&1
  rc=$?
  set -o errexit
}
fresh() {
  rm -rf key calls owner mark name generate-fails restart-fails tell-fails elsewhere
  : >calls
  : >mark
  printf '%s\n' made-test >name
}
called() { # called WORDS: the calls that held them in `said`, how many in `count`
  said=$(grep -- "$1" calls) || true
  count=0
  [[ -z "${said}" ]] || count=$(wc -l <<<"${said}")
}
mode() { # mode FILE MODE WHAT: FILE's mode is MODE, or the test fails saying WHAT
  local is
  is=$("${realStat}" -c %a "$1")
  [[ "${is}" == "$2" ]] || fail "$3"
}
keyless() { # keyless WHAT: no key was made nor signed with
  called 'generate-secret'
  [[ ${count} == 0 ]] || fail "made a key ${1}" "$(<calls)"
  [[ ! -e key/signs.conf ]] || fail "signs ${1}" "$(<key/signs.conf)"
}
line="made-test-store-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG="
restart='systemctl try-restart nix-daemon.service (signs.conf: yes)'
told="curl -q --noproxy * -fsS --max-time 30 --retry 5 --retry-all-errors --retry-delay 3 -X PUT"
told="${told} -H Metadata-Flavor: Google --data ${line}"
told="${told} http://metadata.test/instance/guest-attributes/room/store-key"

# No mark: nothing is made, and that is no failure.
fresh
rm mark
make
[[ ${rc} == 0 ]] || fail "ended ${rc} with no mark, not 0" "$(<out)"
keyless "with no mark"
[[ ! -e key ]] || fail "made its folder with no mark"

# The mark: one key, named for the machine, kept as root's alone.
fresh
make
[[ ${rc} == 0 ]] || fail "ended ${rc} at its first run with the mark" "$(<out)"
grep -q -- '^nix .* key generate-secret --key-name made-test-store-1$' calls ||
  fail "named its key other than for the machine" "$(<calls)"
[[ "$(<key/kept/secret)" == made-test-store-1:secret ]] || fail "kept another secret"
mode key/kept 700 "left the secret's folder other than 0700"
mode key/kept/secret 600 "left the secret other than 0600"
mode key 755 "left its folder closed to who reads the public half"
[[ "$(<key/public)" == "${line}" ]] || fail "wrote another public line" "$(<key/public)"
mode key/public 644 "left the public line other than 0644"
[[ "$(<key/signs.conf)" == "secret-key-files = ${here}/key/kept/secret" ]] ||
  fail "wrote another signing line" "$(<key/signs.conf)"
mode key/signs.conf 644 "left the signing line other than 0644"
called '^systemctl '
[[ "${said}" == "${restart}" ]] ||
  fail "didn't start the daemon again once, after its signing line lay" "$(<calls)"
called '^curl '
[[ "${said}" == "${told}" ]] || fail "told its maker other than the public line" "$(<calls)"
left=$(find key -name '*.writing')
[[ -z "${left}" && ! -e key/kept/unread ]] || fail "left a half-done run's files"

# A later run keeps the key, starts nothing again and tells its maker
# once more, since a maker's record of it may have gone.
: >calls
make
[[ ${rc} == 0 ]] || fail "refused its own key at a later run" "$(<out)"
called 'generate-secret'
[[ ${count} == 0 ]] || fail "made a second key" "$(<calls)"
called '^systemctl '
[[ ${count} == 0 ]] || fail "started the daemon again with nothing changed" "$(<calls)"
called '^curl '
[[ "${said}" == "${told}" ]] || fail "didn't tell its maker again" "$(<calls)"

# The mark gone, the key stays and signs: only the list other machines
# read takes a key away.
rm mark
: >calls
make
[[ ${rc} == 0 && -s key/kept/secret && -s key/signs.conf ]] ||
  fail "dropped its key as its mark went" "$(<out)"

# A lost public line or signing line is written again from the key.
: >mark
rm key/public key/signs.conf
: >calls
make
[[ ${rc} == 0 && "$(<key/public)" == "${line}" ]] || fail "left the public line lost" "$(<out)"
called '^systemctl '
[[ "${said}" == "${restart}" ]] ||
  fail "laid its signing line again and didn't start the daemon again" "$(<calls)"

# What stops it before a key is made.
fresh
rm mark
ln -s "${here}/name" mark
make
[[ ${rc} == 1 ]] || fail "ended ${rc} for a mark that is a link, not 1" "$(<out)"
keyless "by a mark that is a link"
fresh
printf '%s\n' 1001 >owner
make
[[ ${rc} == 1 ]] || fail "ended ${rc} for a mark that isn't root's, not 1" "$(<out)"
keyless "by a mark that isn't root's"
for odd in '' Made-Test made_test -made made- "made test" "$(printf 'm%.0s' {1..64})"; do
  fresh
  printf '%s\n' "${odd}" >name
  make
  [[ ${rc} == 1 ]] || fail "ended ${rc} for the name «${odd}», not 1" "$(<out)"
  keyless "for the name «${odd}»"
done
fresh
rm name
make
[[ ${rc} == 1 ]] || fail "ended ${rc} with no name kept, not 1" "$(<out)"
keyless "with no name kept"
fresh
: >generate-fails
make
[[ ${rc} != 0 ]] || fail "ended 0 when no key could be made"
left=$(find key -type f)
[[ -z "${left}" ]] || fail "kept a file of a key that wasn't made" "${left}"
called '^systemctl '
[[ ${count} == 0 ]] || fail "started the daemon again with no key made" "$(<calls)"

# A key that isn't root's own plain file of 0600 is no key to sign with.
fresh
make
chmod 0640 key/kept/secret
: >calls
make
[[ ${rc} == 1 ]] || fail "took a key of mode 0640" "$(<out)"
grep -q "isn't root's own plain file" out || fail "said another reason for a key of mode 0640" "$(<out)"
called '^curl '
[[ ${count} == 0 ]] || fail "told its maker of a key it didn't take" "$(<calls)"
fresh
make
printf '%s\n' 1001 >owner
make
[[ ${rc} == 1 ]] || fail "took a key that isn't root's" "$(<out)"
grep -q "isn't root's own plain file" out || fail "said another reason for a key that isn't root's" "$(<out)"
fresh
make
mv key/kept/secret elsewhere
ln -s "${here}/elsewhere" key/kept/secret
make
[[ ${rc} == 1 ]] || fail "took a key that is a link" "$(<out)"
grep -q "isn't root's own plain file" out || fail "said another reason for a key that is a link" "$(<out)"

# A key named for another machine, as a disk copied from one holds, is
# signed with no longer: its signing line goes and the daemon starts
# again, and no key is made over it.
fresh
make
printf '%s' other-test-store-1:secret >key/kept/secret
: >calls
make
[[ ${rc} == 1 ]] || fail "ended ${rc} for another machine's key, not 1" "$(<out)"
[[ ! -e key/signs.conf && ! -e key/public ]] || fail "still signs with another machine's key"
called '^systemctl '
[[ "${said}" == 'systemctl try-restart nix-daemon.service (signs.conf: no)' ]] ||
  fail "left the daemon signing with another machine's key" "$(<calls)"
called 'generate-secret'
[[ ${count} == 0 && "$(<key/kept/secret)" == other-test-store-1:secret ]] ||
  fail "made a key over another machine's"
called '^curl '
[[ ${count} == 0 ]] || fail "told its maker of another machine's key" "$(<calls)"

# A daemon it couldn't start again is started again at the next run,
# and a maker it couldn't tell is told then, the key kept through both.
fresh
: >restart-fails
make
[[ ${rc} != 0 ]] || fail "ended 0 with the daemon not started again"
rm restart-fails
: >calls
make
[[ ${rc} == 0 ]] || fail "ended ${rc} at the run after a failed one" "$(<out)"
called 'generate-secret'
[[ ${count} == 0 ]] || fail "made a second key after a failed run" "$(<calls)"
called '^systemctl '
[[ "${said}" == "${restart}" ]] ||
  fail "never started the daemon again after a run that couldn't" "$(<calls)"
fresh
: >tell-fails
make
[[ ${rc} != 0 ]] || fail "ended 0 with its maker not told"
[[ -s key/kept/secret && -s key/signs.conf ]] || fail "dropped its key when its maker wasn't told"
rm tell-fails
: >calls
make
called '^systemctl '
restarts=${count}
called '^curl '
[[ ${rc} == 0 && ${restarts} == 0 && "${said}" == "${told}" ]] ||
  fail "didn't tell its maker, and that alone, at the run after" "$(<calls)"
echo "a machine's own store key is made once, kept as root's and said to its maker"
