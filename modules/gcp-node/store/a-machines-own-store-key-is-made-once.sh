# shellcheck shell=bash
# Root's maker of a machine's own store key (own-store-key.sh, $1),
# against stand-ins for nix, stat, sync, systemctl and curl: with its
# mark lying it makes one key named for the instance as the metadata
# server names it, the secret 0600 in a folder of root's alone, the
# public line and the line nix.conf includes beside it, starts the Nix
# daemon again once that line is in place and says the public line to
# the machine's maker; a later run makes nothing and starts nothing
# again. Without the mark, with a mark that is a link, another's or in
# a folder others write, it makes no key, nor keeps one whose mark
# went or turned into a link while it was made or whose run was
# stopped as it was, and none while the metadata
# server gives no name or the dropped keys aren't there to read; its
# number is the lowest the list hasn't dropped. A key that isn't
# root's own file, is named for another machine, as a copied disk's
# is, or gives no public half is signed with no longer, the daemon
# started again once and never at a later run; and a daemon it
# couldn't start again, or a maker it couldn't tell, is tried at the
# next run with the key kept.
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
# root unless ./owner names another for a file, or ./folder-owner for
# a folder, since the test runs as nobody that root is.
cat >bin/stat <<EOF
#!${BASH}
owner=0
names="${here}/owner"
[[ ! -d "\${!#}" ]] || names="${here}/folder-owner"
[[ ! -e "\${names}" ]] || owner=\$(<"\${names}")
exec "${realStat}" -c "\${2//%u/\${owner}}" -- "\${!#}"
EOF
# sync, written down.
cat >bin/sync <<EOF
#!${BASH}
printf 'sync %s\n' "\$*" >>"${here}/calls"
EOF
# nix key generate-secret and convert-secret-to-public, each call
# written down; a generate fails when ./generate-fails is there,
# takes the mark away as it makes the key when ./mark-goes is and
# leaves a link in its place when ./mark-turns is, stops the maker
# that called it when ./run-stops is, and a convert gives a half too
# short when ./half-short is.
cat >bin/nix <<EOF
#!${BASH}
printf 'nix %s\n' "\$*" >>"${here}/calls"
case " \$* " in
  *" key generate-secret --key-name "*)
    [[ ! -e "${here}/generate-fails" ]] || exit 1
    [[ ! -e "${here}/mark-goes" && ! -e "${here}/mark-turns" ]] || rm -f "${here}/marks/mark"
    [[ ! -e "${here}/mark-turns" ]] || ln -s "${here}/name" "${here}/marks/mark"
    printf '%s:secret' "\${!#}"
    [[ ! -e "${here}/run-stops" ]] || kill -TERM "\${PPID}" ;;
  *" key convert-secret-to-public "*)
    IFS=: read -r name _ || true
    half=0123456789abcdefghijklmnopqrstuvwxyzABCDEFG
    [[ ! -e "${here}/half-short" ]] || half=\${half:1}
    printf '%s:%s=\n' "\${name}" "\${half}" ;;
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
# curl: asked the instance's name it says what ./name holds, or fails
# with none there; told the key it is written down, and fails when
# ./tell-fails is there, and as refused, with the status
# ./tell-refused holds, when that is; the status it was asked to
# write out is what it says.
cat >bin/curl <<EOF
#!${BASH}
if [[ "\${!#}" == */instance/name ]]; then
  printf 'named %s\n' "\$*" >>"${here}/calls"
  [[ -e "${here}/name" ]] || exit 7
  cat "${here}/name"
  exit 0
fi
printf 'curl %s\n' "\$*" >>"${here}/calls"
if [[ -e "${here}/tell-refused" ]]; then
  cat "${here}/tell-refused"
  exit 22
fi
if [[ -e "${here}/tell-fails" ]]; then
  printf 000
  exit 7
fi
printf 200
EOF
chmod +x bin/stat bin/sync bin/nix bin/systemctl bin/curl

# The maker as root's unit runs it, given what own-key.nix gives it.
make() {
  set +o errexit
  PATH="${here}/bin:${PATH}" nix="${here}/bin/nix" systemctl="${here}/bin/systemctl" \
    curl="${here}/bin/curl" mark="${here}/marks/mark" metadata=http://metadata.test \
    attribute=room/store-key folder="${here}/key" dropped="${drops}" listed="${lists}" \
    "${BASH}" "${source}" >out 2>&1
  rc=$?
  set -o errexit
}
fresh() {
  rm -rf key calls owner folder-owner marks name generate-fails restart-fails tell-fails tell-refused \
    half-short elsewhere list mark-goes mark-turns run-stops
  : >calls
  mkdir marks
  chmod 0755 marks
  : >marks/mark
  printf '%s' made-test >name
  drops=
  lists=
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
# unsigned WHAT: the key in hand is signed with no longer, the daemon
# started again once for it, the secret left, and a run after starts
# nothing again.
unsigned() {
  [[ ${rc} == 78 ]] || fail "ended ${rc} for ${1}, not 78" "$(<out)"
  [[ ! -e key/signs.conf && ! -e key/public ]] || fail "still signs with ${1}"
  called '^systemctl '
  [[ "${said}" == 'systemctl try-restart nix-daemon.service (signs.conf: no)' ]] ||
    fail "left the daemon signing with ${1}" "$(<calls)"
  called '^curl '
  [[ ${count} == 0 ]] || fail "told its maker of ${1}" "$(<calls)"
  [[ -e key/kept/secret || -L key/kept/secret ]] || fail "removed ${1}"
  : >calls
  make
  [[ ${rc} == 78 ]] || fail "ended ${rc} at the run after refusing ${1}, not 78" "$(<out)"
  called '^systemctl '
  [[ ${count} == 0 ]] || fail "started the daemon again at every run for ${1}" "$(<calls)"
  called 'generate-secret'
  [[ ${count} == 0 ]] || fail "made a key over ${1}" "$(<calls)"
}
line="made-test-store-1:0123456789abcdefghijklmnopqrstuvwxyzABCDEFG="
restart='systemctl try-restart nix-daemon.service (signs.conf: yes)'
asked="curl -q --noproxy * -fsS --max-time 30 --retry 5 --retry-all-errors --retry-delay 3"
asked="${asked} --retry-max-time 120 -H Metadata-Flavor: Google"
told="${asked} -o /dev/null -w %{http_code} -X PUT --data ${line}"
told="${told} http://metadata.test/instance/guest-attributes/room/store-key"

# No mark: nothing is made, and that is no failure.
fresh
rm marks/mark
make
[[ ${rc} == 0 ]] || fail "ended ${rc} with no mark, not 0" "$(<out)"
keyless "with no mark"
[[ ! -e key ]] || fail "made its folder with no mark"

# The mark: one key, named for the instance, kept as root's alone.
fresh
make
[[ ${rc} == 0 ]] || fail "ended ${rc} at its first run with the mark" "$(<out)"
called '^named '
[[ "${said}" == "named ${asked#curl } http://metadata.test/instance/name" ]] ||
  fail "asked its name other than of the metadata server" "$(<calls)"
grep -q -- '^nix .* key generate-secret --key-name made-test-store-1$' calls ||
  fail "named its key other than for the instance" "$(<calls)"
[[ "$(<key/kept/secret)" == made-test-store-1:secret ]] || fail "kept another secret"
mode key/kept 700 "left the secret's folder other than 0700"
mode key/kept/secret 600 "left the secret other than 0600"
mode key 755 "left its folder closed to who reads the public half"
[[ "$(<key/public)" == "${line}" ]] || fail "wrote another public line" "$(<key/public)"
mode key/public 644 "left the public line other than 0644"
[[ "$(<key/signs.conf)" == "extra-secret-key-files = ${here}/key/kept/secret" ]] ||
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
rm marks/mark
: >calls
make
[[ ${rc} == 0 && -s key/kept/secret && -s key/signs.conf ]] ||
  fail "dropped its key as its mark went" "$(<out)"

# A lost public line or signing line is written again from the key,
# and so is a signing line that names another file.
: >marks/mark
rm key/public key/signs.conf
: >calls
make
[[ ${rc} == 0 && "$(<key/public)" == "${line}" ]] || fail "left the public line lost" "$(<out)"
called '^systemctl '
[[ "${said}" == "${restart}" ]] ||
  fail "laid its signing line again and didn't start the daemon again" "$(<calls)"
printf '%s\n' 'extra-secret-key-files = /elsewhere/secret' >key/signs.conf
: >calls
make
[[ ${rc} == 0 && "$(<key/signs.conf)" == "extra-secret-key-files = ${here}/key/kept/secret" ]] ||
  fail "left a signing line that names another file" "$(<key/signs.conf)"
called '^systemctl '
[[ "${said}" == "${restart}" ]] ||
  fail "mended its signing line and didn't start the daemon again" "$(<calls)"

# What stops it before a key is made, for good until a hand mends it.
fresh
rm marks/mark
ln -s "${here}/name" marks/mark
make
[[ ${rc} == 78 ]] || fail "ended ${rc} for a mark that is a link, not 78" "$(<out)"
keyless "by a mark that is a link"
fresh
printf '%s\n' 1001 >owner
make
[[ ${rc} == 78 ]] || fail "ended ${rc} for a mark that isn't root's, not 78" "$(<out)"
grep -q "isn't root's own plain file" out || fail "said another reason for a mark that isn't root's" "$(<out)"
keyless "by a mark that isn't root's"
fresh
printf '%s\n' 1001 >folder-owner
make
[[ ${rc} == 78 ]] || fail "ended ${rc} for root's mark in a folder that isn't root's, not 78" "$(<out)"
grep -q "isn't a folder only root writes" out ||
  fail "said another reason for root's mark in a folder that isn't root's" "$(<out)"
keyless "by root's mark in a folder that isn't root's"
for open in 0775 0757 1777; do
  fresh
  chmod "${open}" marks
  make
  [[ ${rc} == 78 ]] || fail "ended ${rc} for a mark in a folder of mode ${open}, not 78" "$(<out)"
  grep -q "isn't a folder only root writes" out ||
    fail "said another reason for a mark in a folder of mode ${open}" "$(<out)"
  keyless "by a mark in a folder of mode ${open}"
done

# A mark that goes in the seconds the key is made leaves no key, kept
# or half written, and is no failure; one that is a link by then is
# refused and leaves none either.
unkept() { # unkept WHAT: a key was made and none is kept, signed with or said
  called 'generate-secret'
  [[ ${count} == 1 ]] || fail "made no key to weigh ${1}" "$(<calls)"
  left=$(find key -name 'secret*')
  [[ -z "${left}" ]] || fail "kept a key ${1}" "${left}"
  [[ ! -e key/signs.conf && ! -e key/public ]] || fail "signs ${1}"
  called '^systemctl '
  [[ ${count} == 0 ]] || fail "started the daemon again ${1}" "$(<calls)"
  called '^curl '
  [[ ${count} == 0 ]] || fail "told its maker of a key ${1}" "$(<calls)"
}
fresh
: >mark-goes
make
[[ ${rc} == 0 ]] || fail "ended ${rc} for a mark that went while its key was made, not 0" "$(<out)"
grep -q "went while this machine's store key was made" out ||
  fail "didn't say its mark went while its key was made" "$(<out)"
unkept "whose mark went while it was made"
fresh
: >mark-turns
make
[[ ${rc} == 78 ]] || fail "ended ${rc} for a mark that was a link once its key was made, not 78" "$(<out)"
unkept "whose mark was a link once it was made"
# A run stopped as the key is made, as its unit's bound stops one,
# leaves none either.
fresh
: >run-stops
# This shell's own word that the maker was stopped is no part of what
# the test says.
make 2>/dev/null
[[ ${rc} == 143 ]] || fail "ended ${rc} when stopped as its key was made, not as one stopped" "$(<out)"
unkept "when it was stopped as the key was made"

# What it waits out: no name from the metadata server, or one no
# instance has; no key made; the dropped keys not there to read.
for odd in '' Made-Test made_test -made made- "made test" "$(printf 'm%.0s' {1..64})"; do
  fresh
  printf '%s' "${odd}" >name
  make
  [[ ${rc} == 1 ]] || fail "ended ${rc} for the name «${odd}», not 1" "$(<out)"
  keyless "for the name «${odd}»"
done
fresh
rm name
make
[[ ${rc} == 1 ]] || fail "ended ${rc} with no name from the metadata server, not 1" "$(<out)"
keyless "with no name from the metadata server"
fresh
: >generate-fails
make
[[ ${rc} == 1 ]] || fail "ended ${rc} when no key could be made, not 1"
left=$(find key -type f)
[[ -z "${left}" ]] || fail "kept a file of a key that wasn't made" "${left}"
called '^systemctl '
[[ ${count} == 0 ]] || fail "started the daemon again with no key made" "$(<calls)"
fresh
drops=${here}/list/dropped
make
[[ ${rc} == 1 ]] || fail "ended ${rc} with its dropped keys not there to read, not 1" "$(<out)"
keyless "before it could read which of its keys were dropped"

# The key's number is the lowest the list hasn't dropped, another
# machine's drops counting for nothing.
fresh
drops=${here}/list/dropped
mkdir -p list/dropped
: >list/dropped/other-test-store-1
make
grep -q -- ' --key-name made-test-store-1$' calls ||
  fail "didn't make its first key where none of its own was dropped" "$(<calls)"
fresh
drops=${here}/list/dropped
mkdir -p list/dropped
: >list/dropped/made-test-store-1
: >list/dropped/made-test-store-2
: >list/dropped/made-test-store-4
make
[[ ${rc} == 0 ]] || fail "ended ${rc} making a key after two of its own were dropped" "$(<out)"
grep -q -- ' --key-name made-test-store-3$' calls ||
  fail "didn't take the lowest number not dropped" "$(<calls)"
[[ "$(<key/public)" == "${line/store-1/store-3}" ]] || fail "wrote another public line" "$(<key/public)"
# A name the list holds is taken too, so a machine on a new disk whose
# old key was never dropped makes the next; a list not there holds
# none, and one that can't be listed is no answer.
fresh
drops=${here}/list/dropped
lists=${here}/list/keys
mkdir -p list/dropped list/keys
: >list/keys/made-test-store-1
: >list/dropped/made-test-store-2
make
[[ ${rc} == 0 ]] || fail "ended ${rc} making a key where the list held its first" "$(<out)"
grep -q -- ' --key-name made-test-store-3$' calls ||
  fail "didn't number its key past one the list holds and one it dropped" "$(<calls)"
fresh
drops=${here}/list/dropped
lists=${here}/list/keys
mkdir -p list/dropped
make
grep -q -- ' --key-name made-test-store-1$' calls ||
  fail "didn't make its first key where the list wasn't there yet" "$(<calls)"
if [[ ${EUID} != 0 ]]; then
  fresh
  drops=${here}/list/dropped
  lists=${here}/list/keys
  mkdir -p list/dropped list/keys
  chmod a-r list/keys
  make
  chmod u+r list/keys
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a list it couldn't list, not 1" "$(<out)"
  keyless "before it could read which names the list holds"
fi

# A key that isn't root's own plain file of 0600 is signed with no
# longer.
fresh
make
chmod 0640 key/kept/secret
: >calls
make
grep -q "isn't root's own plain file" out || fail "said another reason for a key of mode 0640" "$(<out)"
unsigned "a key of mode 0640"
fresh
make
printf '%s\n' 1001 >owner
: >calls
make
grep -q "isn't root's own plain file" out || fail "said another reason for a key that isn't root's" "$(<out)"
unsigned "a key that isn't root's"
fresh
make
mv key/kept/secret elsewhere
ln -s "${here}/elsewhere" key/kept/secret
: >calls
make
grep -q "isn't root's own plain file" out || fail "said another reason for a key that is a link" "$(<out)"
unsigned "a key that is a link"

# A disk copied from another machine holds that machine's key, and
# whatever name it kept: the instance's own name is asked, so the key
# is signed with no longer, and no key is made over it.
fresh
make
printf '%s' copy-test >name
: >calls
make
grep -q "is the key made-test-store-1, not one of copy-test's" out ||
  fail "said another reason for another machine's key" "$(<out)"
unsigned "another machine's key"
[[ "$(<key/kept/secret)" == made-test-store-1:secret ]] || fail "wrote over another machine's key"
# A key file of no key's layout is refused the same, none of it said.
fresh
make
printf '%s' SECRETBYTESWITHNOCOLON >key/kept/secret
: >calls
make
! grep -q SECRETBYTES out || fail "said a key file's own bytes" "$(<out)"
unsigned "a file that names no key"
# So is a key that gives no public half of a key's shape.
fresh
make
: >half-short
: >calls
make
grep -q "gives no public half" out || fail "said another reason for a key with no public half" "$(<out)"
unsigned "a key that gives no public half"

# Its own key once dropped is signed with no longer, and it says so.
fresh
drops=${here}/list/dropped
mkdir -p list/dropped
make
[[ ${rc} == 0 ]] || fail "ended ${rc} making a key beside a folder of drops" "$(<out)"
: >list/dropped/made-test-store-1
: >calls
make
grep -q 'made-test-store-1 is dropped' out || fail "didn't say its own key was dropped" "$(<out)"
unsigned "its own key once dropped"

# A refused key whose daemon couldn't be started again is started
# again at the next run, so it signs with that key no longer.
fresh
make
printf '%s' copy-test >name
: >restart-fails
: >calls
make
[[ ${rc} != 0 && ${rc} != 78 ]] || fail "ended ${rc} with the daemon not started again after a refused key"
rm restart-fails
: >calls
make
called '^systemctl '
[[ ${rc} == 78 && "${said}" == 'systemctl try-restart nix-daemon.service (signs.conf: no)' ]] ||
  fail "never started the daemon again after refusing a key at a run that couldn't" "$(<calls)"

# A daemon it couldn't start again is started again at the next run,
# and a maker it couldn't tell is told then, the key kept through both.
fresh
: >restart-fails
make
[[ ${rc} != 0 && ${rc} != 78 ]] || fail "ended ${rc} with the daemon not started again"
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
[[ ${rc} == 1 ]] || fail "ended ${rc} with its maker not told, not 1"
[[ -s key/kept/secret && -s key/signs.conf ]] || fail "dropped its key when its maker wasn't told"
rm tell-fails
: >calls
make
called '^systemctl '
restarts=${count}
called '^curl '
[[ ${rc} == 0 && ${restarts} == 0 && "${said}" == "${told}" ]] ||
  fail "didn't tell its maker, and that alone, at the run after" "$(<calls)"
# An instance that takes no guest attribute says so at every asking:
# it ends 78, the key signing all the same.
# One it is only asked to wait for, or to ask less often, passes.
for status in 408 429; do
  fresh
  printf '%s' "${status}" >tell-refused
  make
  [[ ${rc} == 1 ]] || fail "ended ${rc} at a ${status} from the metadata server, not 1" "$(<out)"
done
fresh
printf 403 >tell-refused
make
[[ ${rc} == 78 ]] || fail "ended ${rc} with its guest attribute refused, not 78" "$(<out)"
grep -q 'takes no guest attribute of this instance (403)' out ||
  fail "didn't say its guest attribute was refused" "$(<out)"
[[ -s key/kept/secret && -s key/signs.conf ]] || fail "dropped its key when its guest attribute was refused"
echo "a machine's own store key is made once, kept as root's and said to its maker"
