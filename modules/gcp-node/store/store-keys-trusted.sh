# shellcheck shell=bash # writeShellScript gives it bash.
# Writes the store keys this machine trusts beside those nix.conf
# names, from a list other machines' keys are added to and dropped
# from, and starts the Nix daemon again only when what it writes
# changed.
#
# The list is a folder with a file for each key, named for the key and
# holding its one public line, as own-store-key.sh writes it. A key is
# dropped by a file of its name in a second folder, whatever that file
# holds: the list is kept where its writer can add a file and write
# over none, so a drop is one more file, not a change to one. A name
# seen dropped is kept here and never trusted again, since a folder
# that can't be read for a while would else bring the key back.
#
# Only a line of a key's shape is taken, under the name of its own
# file, a name ending -store-N as a machine's own key does: what this
# writes becomes a line of nix.conf, so a line holding a blank or a
# second key would add trust nobody listed. A file that isn't such a
# line is said and left out, and the rest still stand. A list that
# isn't there, or can't be read, changes nothing: the last one read
# stays, as it does where the list holds more files than a list of
# keys would.
#
# Given by nixos.nix: systemctl, the list's folder (from), the dropped
# keys' folder (dropped), where this machine keeps what it read
# (folder) and how many files a list may hold (most).
set -o errexit
set -o nounset
set -o pipefail
shopt -s nullglob

trusted=${folder:?}/trusted.conf
seen=${folder}/dropped
# Lies from before the trusted line changes until the daemon has been
# started again, so a run cut short between the two starts it at the
# next.
unread=${folder}/trusted.unread
key='^[a-z][a-z0-9-]{0,80}-store-[0-9]{1,4}$'

stops() {
  echo "$1; the keys trusted stay as they were" >&2
  exit 1
}
# names FOLDER: the names of what it holds, one a line, or a failure
# where it can't be listed.
names() {
  local entries
  entries=$(ls -A -- "$1") || return 1
  [[ -z "${entries}" ]] || printf '%s\n' "${entries}"
}

if [[ ! -d "${from:?}" ]]; then
  echo "${from} isn't there, so the keys trusted stay as they were"
  exit 0
fi
listed=$(names "${from}") || stops "${from} couldn't be listed"
mapfile -t listed <<<"${listed}"
[[ -n "${listed[0]}" ]] || listed=()
((${#listed[@]} <= ${most:?})) || stops "${from} holds ${#listed[@]} files, more than ${most}"

umask 022
mkdir -p -- "${folder}"
declare -A gone=()
if [[ -f "${seen}" ]]; then
  while IFS= read -r name; do
    [[ ! "${name}" =~ ${key} ]] || gone[${name}]=1
  done <"${seen}"
fi
if [[ -d "${dropped:?}" ]]; then
  drops=$(names "${dropped}") || stops "${dropped} couldn't be listed"
  mapfile -t drops <<<"${drops}"
  [[ -n "${drops[0]}" ]] || drops=()
  ((${#drops[@]} <= most)) || stops "${dropped} holds ${#drops[@]} files, more than ${most}"
  for name in "${drops[@]}"; do
    [[ "${name}" =~ ${key} && -z "${gone[${name}]-}" ]] || continue
    gone[${name}]=1
    printf '%s\n' "${name}" >>"${seen}"
    echo "the key ${name} is dropped and is trusted no longer"
  done
fi

keys=()
for name in "${listed[@]}"; do
  file=${from}/${name}
  if [[ ! "${name}" =~ ${key} ]]; then
    echo "${file} isn't named as a machine's own store key, so it is left out" >&2
    continue
  fi
  [[ -z "${gone[${name}]-}" ]] || continue
  if [[ ! -f "${file}" ]]; then
    echo "${file} isn't a file, so it is left out" >&2
    continue
  fi
  # Read no further than a key's line and one byte past it, so a file
  # of any size costs the same to refuse.
  first=
  more=no
  {
    IFS= read -r -n 200 first || true
    ! IFS= read -r -n 1 _ || more=yes
  } <"${file}" || stops "${file} couldn't be read"
  if [[ ${more} == yes || ! "${first}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]]; then
    echo "${file} isn't the one public line of the key it is named for, so it is left out" >&2
    continue
  fi
  keys+=("${first}")
done

want="extra-trusted-public-keys ="
((${#keys[@]} == 0)) || want="${want} ${keys[*]}"
if [[ ! -f "${trusted}" || -L "${trusted}" || "$(<"${trusted}")" != "${want}" ]]; then
  : >"${unread}"
  printf '%s\n' "${want}" >"${trusted}.writing"
  chmod 0644 -- "${trusted}.writing"
  sync -- "${trusted}.writing"
  mv -f -- "${trusted}.writing" "${trusted}"
  sync -- "${folder}"
fi
if [[ ! -e "${unread}" ]]; then
  echo "the ${#keys[@]} store keys trusted stand as they were"
  exit 0
fi
# The daemon reads nix.conf as it starts; its unit stops the listener
# alone, so no build ends.
"${systemctl:?}" try-restart nix-daemon.service
rm -f -- "${unread}"
echo "trusts ${#keys[@]} store keys of the list now"
