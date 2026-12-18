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
# file nix.conf includes, which adds it to any key nix.conf itself
# names and replaces none, so it signs what it builds from then on and
# nothing built before: nothing here signs a path. That line is laid
# last, since a daemon told to sign with a file that isn't there fails
# every build, and the daemon is started again once it lies, a start
# that ends no build (its unit stops the listener alone). The public
# half is one line any account reads, for who hands on what the machine
# built, and is said to the machine's maker as a guest attribute of its
# own instance. That attribute is root's word only where the metadata
# server answers root alone, as it does on a machine given gcp-node
# (../nixos.nix, the nftables table metadata-to-root): on a machine
# that takes these units by lib.ownStoreKey with no such table, any
# account there can say a key of its own as the machine's.
#
# The key is named for the instance as the metadata server names it,
# asked at every run, never for a name the disk keeps: a disk copied
# from another machine carries that machine's kept name beside its
# key, and would sign as it. Its number is 1, or, where the machine
# trusts a list (dropped, listed), the lowest whose name that list
# neither holds nor has dropped, so a machine on a new disk makes the
# next and is trusted again once that one is listed. A machine whose
# own key is dropped signs with it no longer and says so: nothing it
# signed would be taken, and its next key is a new disk's.
#
# The mark says only that a key may be made, and is believed only as
# root's own file in a folder only root writes. It is read again once
# the key is made and before it is kept, since making one takes
# seconds: a mark taken away in them is a machine that may give an
# account root again, and it keeps no key. A key once made stays
# and signs whether the mark still lies or not, since taking a key from
# under a daemon fails its builds: a key is dropped where it is
# trusted. A key that is no longer root's own file of mode 0600, that
# is named for another machine or that gives no public half is signed
# with no longer: its line is taken away and the daemon started again,
# once, and the key's file is left for a hand to read.
#
# It ends 78 where no later run would end otherwise by itself, which
# its unit doesn't start it again for, and 1 where one would: no
# answer from the metadata server, the dropped keys not there to read
# yet, a daemon that didn't start again.
#
# Given by own-key.nix: nix, systemctl and curl, the mark (mark), the
# metadata server (metadata), the guest attribute's name (attribute),
# the key's folder (folder) and the folders of the dropped keys' names
# (dropped) and of the keys listed (listed), both empty where the
# machine trusts no list.
set -o errexit
set -o nounset
set -o pipefail
# The shapes below are read byte by byte, in no machine's locale.
export LC_ALL=C

kept=${folder:?}/kept
secret=${kept}/secret
public=${folder}/public
signs=${folder}/signs.conf
# Lies from before the signing line changes until the daemon has been
# started again, so a run cut short between the two starts it at the
# next.
unread=${kept}/unread

refuses() {
  echo "$1" >&2
  exit 78
}
waits() {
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
# The key is signed with no longer: its two lines go and the daemon is
# started again, only where a line lay or a start is still owed, so a
# run that finds the same key again starts nothing.
signsNoLonger() {
  [[ -e "${signs}" || -L "${signs}" || -e "${public}" || -L "${public}" || -e "${unread}" ]] ||
    return 0
  : >"${unread}"
  rm -f -- "${signs}" "${public}"
  daemonReads
}
# Asked as the host key is published (../nixos.nix): reading no
# .curlrc, through no proxy, and for two minutes at the most.
asks=("${curl:?}" -q --noproxy '*' -fsS --max-time 30
  --retry 5 --retry-all-errors --retry-delay 3 --retry-max-time 120
  -H 'Metadata-Flavor: Google')

# marks: `lies` is yes where the mark lies as root's own and no where
# none lies; it ends the run where one lies as anything else.
marks() {
  local is=
  lies=no
  [[ -e "${mark:?}" || -L "${mark}" ]] || return 0
  [[ ! -f "${mark}" || -L "${mark}" ]] || is=$(stat -c %u -- "${mark}")
  [[ "${is}" == 0 ]] ||
    refuses "${mark} isn't root's own plain file, so no store key is made by it"
  # Its folder too: an account that could write there could move a
  # file of root's in as the mark.
  is=$(stat -c '%u %a' -- "${mark%/*}")
  [[ "${is}" == "0 "* && "${is: -2:1}" != [2367] && "${is: -1}" != [2367] ]] ||
    refuses "${mark%/*} isn't a folder only root writes, so no store key is made by a mark in it"
  lies=yes
}

keyed=yes
[[ -e "${secret}" || -L "${secret}" ]] || keyed=no
if [[ ${keyed} == no ]]; then
  marks
  if [[ ${lies} == no ]]; then
    echo "${mark} doesn't lie, so this machine makes no store key of its own"
    exit 0
  fi
fi

machine=$("${asks[@]}" "${metadata:?}/instance/name") ||
  waits "the metadata server gave this instance no name, so no store key is its own yet"
[[ "${machine}" =~ ^[a-z]([a-z0-9-]{0,61}[a-z0-9])?$ ]] ||
  waits "the metadata server named this instance other than as an instance is named"

if [[ ${keyed} == no ]]; then
  number=1
  if [[ -n "${dropped-}" ]]; then
    [[ -d "${dropped}" ]] ||
      waits "${dropped} isn't there to say which of this machine's keys were dropped, so none is made yet"
    # Both folders listed, so one that can't be read is no answer; a
    # list not there yet holds none.
    declare -A taken=()
    for where in "${dropped}" "${listed-}"; do
      [[ -n "${where}" && -d "${where}" ]] || continue
      names=$(ls -A -- "${where}") ||
        waits "${where} couldn't be listed to number this machine's key, so none is made yet"
      while IFS= read -r name; do
        [[ -z "${name}" ]] || taken[${name}]=1
      done <<<"${names}"
    done
    while [[ -n "${taken[${machine}-store-${number}]-}" ]]; do
      number=$((number + 1))
      ((number <= 9999)) || refuses "every key ${machine} could be named for was dropped"
    done
  fi
  umask 022
  mkdir -p -- "${folder}"
  chmod 0755 -- "${folder}"
  umask 077
  mkdir -p -- "${kept}"
  chmod 0700 -- "${kept}"
  rm -f -- "${secret}.writing"
  # Until the key takes its name the secret being made goes with the
  # run, however the run ends: stopped as the key is made, or at a
  # mark refused below, it keeps none.
  trap 'rm -f -- "${secret}.writing"' EXIT
  "${nix:?}" --extra-experimental-features nix-command key generate-secret \
    --key-name "${machine}-store-${number}" >"${secret}.writing" ||
    waits "no store key could be made, so nothing is signed"
  # The mark again.
  marks
  if [[ ${lies} == no ]]; then
    echo "${mark} went while this machine's store key was made, so none is kept"
    exit 0
  fi
  sync -- "${secret}.writing"
  mv -f -- "${secret}.writing" "${secret}"
  trap - EXIT
  sync -- "${kept}"
  echo "made the store key ${machine}-store-${number}"
fi

umask 022
# A plain file, no link, root's, of mode 0600.
is=
[[ ! -f "${secret}" || -L "${secret}" ]] || is=$(stat -c '%u %a' -- "${secret}")
if [[ "${is}" != "0 600" ]]; then
  signsNoLonger
  refuses "${secret} isn't root's own plain file of mode 0600, so nothing is signed with it"
fi
held=$(<"${secret}")
held=${held%%:*}
if [[ ! "${held}" =~ ^"${machine}"-store-[0-9]{1,4}$ ]]; then
  signsNoLonger
  # Its name only where it has one, never the file's own bytes.
  [[ "${held}" =~ ^[a-z0-9-]{1,90}$ ]] || held="of no name"
  refuses "${secret} is the key ${held}, not one of ${machine}'s, so nothing is signed with it"
fi
if [[ -n "${dropped-}" ]] && [[ -e "${dropped}/${held}" || -L "${dropped}/${held}" ]]; then
  signsNoLonger
  refuses "this machine's key ${held} is dropped, so nothing is signed with it; a new boot disk makes its next"
fi
line=
if ! line=$("${nix:?}" --extra-experimental-features nix-command key convert-secret-to-public <"${secret}") ||
  [[ ! "${line}" =~ ^"${held}":[A-Za-z0-9+/]{43}=$ ]]; then
  signsNoLonger
  refuses "${secret} gives no public half of a store key's shape, so nothing is signed with it"
fi
[[ -f "${public}" && ! -L "${public}" && "$(<"${public}")" == "${line}" ]] || lays "${public}" "${line}"

want="extra-secret-key-files = ${secret}"
if [[ ! -f "${signs}" || -L "${signs}" || "$(<"${signs}")" != "${want}" ]]; then
  : >"${unread}"
  lays "${signs}" "${want}"
  sync -- "${folder}"
fi
[[ ! -e "${unread}" ]] || daemonReads

# Said at every run, since the attribute is the instance's and goes
# when the instance is made again. An answer that the instance takes
# no such attribute comes the same at every asking, so it ends 78.
if ! code=$("${asks[@]}" -o /dev/null -w '%{http_code}' -X PUT --data "${line}" \
  "${metadata}/instance/guest-attributes/${attribute:?}"); then
  [[ ! "${code}" =~ ^4[0-9][0-9]$ || "${code}" == 408 || "${code}" == 429 ]] ||
    refuses "the metadata server takes no guest attribute of this instance (${code}), so its maker isn't told its key ${held}, which signs all the same"
  waits "the machine's maker couldn't be told its key ${held}, which signs all the same"
fi
echo "this machine signs what its store builds as ${held}"
