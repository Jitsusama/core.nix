# shellcheck shell=bash # writeShellScript gives it bash.
# Makes the key a machine signs what its own store builds with, once,
# where the file its repository names as the mark lies, and keeps it
# through every boot and switch after.
#
# A machine that only runs what it is handed builds much that other
# machines would fetch, and they take a path only when a key they trust
# signed it. One key on every such machine would cost them all at one
# theft, so each makes its own, named for it, and what trusts a key
# reads a list a key can be dropped from (store-keys-trusted.sh).
#
# The secret half is root's 0600 in a folder of root's alone and never
# leaves the machine. The Nix daemon is told of it by one line in a
# file nix.conf includes, so it signs what it builds from then on and
# nothing built before: nothing here signs a path. That line is laid
# last, since a daemon told to sign with a file that isn't there fails
# every build, and the daemon is started again once it lies, a start
# that ends no build (its unit stops the listener alone). The public
# half is one line any account reads, for who hands on what the machine
# built, and is said to the machine's maker as a guest attribute of its
# own instance, which only root here can write.
#
# The mark says only that a key may be made. A key once made stays and
# signs whether the mark still lies or not, since taking a key from
# under a daemon fails its builds: a key is dropped where it is
# trusted. A key that isn't root's own file is no key to go on with,
# and one named for another machine, as a disk copied from that
# machine holds, is signed with no longer, its line taken away.
#
# Given by nixos.nix: nix, systemctl and curl, the mark (mark), the
# file holding the machine's name (named), the key's folder (folder)
# and the guest attribute's address (attribute).
set -o errexit
set -o nounset
set -o pipefail

kept=${folder:?}/kept
secret=${kept}/secret
public=${folder}/public
signs=${folder}/signs.conf
# Lies from before the signing line changes until the daemon has been
# started again, so a run cut short between the two starts it at the
# next.
unread=${kept}/unread

stops() {
  echo "$1" >&2
  exit 1
}
# lays FILE LINE: the one line as the file, 0644, on disk before it
# takes its name.
lays() {
  printf '%s\n' "$2" >"$1.writing"
  chmod 0644 -- "$1.writing"
  sync -- "$1.writing"
  mv -f -- "$1.writing" "$1"
}
daemonReads() {
  "${systemctl:?}" try-restart nix-daemon.service
  rm -f -- "${unread}"
}

if [[ ! -e "${secret}" && ! -L "${secret}" ]]; then
  if [[ ! -e "${mark:?}" && ! -L "${mark}" ]]; then
    echo "${mark} doesn't lie, so this machine makes no store key of its own"
    exit 0
  fi
  is=
  [[ ! -f "${mark}" || -L "${mark}" ]] || is=$(stat -c %u -- "${mark}")
  [[ "${is}" == 0 ]] ||
    stops "${mark} isn't root's own plain file, so no store key is made by it"
fi

[[ -f "${named:?}" ]] || stops "${named} holds no name for this machine, so no store key is its own"
machine=$(<"${named}")
# A name as the cloud gives an instance one, so the key's name is one
# the list's reader takes (store-keys-trusted.sh).
[[ "${machine}" =~ ^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$ ]] ||
  stops "${named} holds «${machine}», no machine's name, so no store key is its own"

if [[ ! -e "${secret}" && ! -L "${secret}" ]]; then
  umask 022
  mkdir -p -- "${folder}"
  chmod 0755 -- "${folder}"
  umask 077
  mkdir -p -- "${kept}"
  chmod 0700 -- "${kept}"
  rm -f -- "${secret}.writing"
  "${nix:?}" --extra-experimental-features nix-command key generate-secret \
    --key-name "${machine}-store-1" >"${secret}.writing" || {
    rm -f -- "${secret}.writing"
    stops "no store key could be made, so nothing is signed"
  }
  sync -- "${secret}.writing"
  mv -f -- "${secret}.writing" "${secret}"
  sync -- "${kept}"
  echo "made the store key ${machine}-store-1"
fi

# A plain file, no link, root's, of mode 0600.
is=
[[ ! -f "${secret}" || -L "${secret}" ]] || is=$(stat -c '%u %a' -- "${secret}")
[[ "${is}" == "0 600" ]] ||
  stops "${secret} isn't root's own plain file of mode 0600, so it is no key to go on with"
held=$(<"${secret}")
held=${held%%:*}
umask 022
if [[ ! "${held}" =~ ^"${machine}"-store-[0-9]{1,4}$ ]]; then
  : >"${unread}"
  rm -f -- "${signs}" "${public}"
  daemonReads
  stops "${secret} is the key ${held}, not this machine's, so nothing is signed with it"
fi

line=$("${nix:?}" --extra-experimental-features nix-command key convert-secret-to-public <"${secret}")
[[ "${line}" =~ ^"${held}":[A-Za-z0-9+/]{43}=$ ]] ||
  stops "${secret} gives no public half of a store key's shape, so it is no key to go on with"
[[ -f "${public}" && ! -L "${public}" && "$(<"${public}")" == "${line}" ]] || lays "${public}" "${line}"

want="secret-key-files = ${secret}"
if [[ ! -f "${signs}" || -L "${signs}" || "$(<"${signs}")" != "${want}" ]]; then
  : >"${unread}"
  lays "${signs}" "${want}"
  sync -- "${folder}"
fi
[[ ! -e "${unread}" ]] || daemonReads

# Asked as the host key is published (../nixos.nix): reading no
# .curlrc, through no proxy. Said at every run, since the attribute is
# the instance's and goes when the instance is made again.
"${curl:?}" -q --noproxy '*' -fsS --max-time 30 \
  --retry 5 --retry-all-errors --retry-delay 3 \
  -X PUT -H 'Metadata-Flavor: Google' --data "${line}" "${attribute:?}"
echo "this machine signs what its store builds as ${held}"
