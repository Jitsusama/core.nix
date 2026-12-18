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
# that can't be read for a while would else bring the key back. A key
# leaves trust by its drop: a list whose every file was removed reads
# as a list that isn't there.
#
# Only a line of a key's shape is taken, under the name of its own
# file, a name ending -store-N as a machine's own key does: what this
# writes becomes a line of nix.conf, so a line holding a blank or a
# second key would add trust nobody listed. A file that isn't such a
# line is said and left out, and the rest still stand.
#
# The drops are read first and hold whatever becomes of the list. A
# list that isn't there, can't be listed, holds a file that can't be
# read or more files than a list of keys would, or stands beside no
# folder of drops, adds no key: the keys trusted before stay, less
# those dropped since, and all but the first of those ends the run 1,
# saying which. The folder of drops stands from the list's first day,
# so a machine that has seen no drop yet can tell none dropped from
# drops out of sight.
#
# Given by own-key.nix: systemctl, the list's folder (from), the
# dropped keys' folder (dropped), where this machine keeps what it
# read (folder) and how many files either may hold (most).
set -o errexit
set -o nounset
set -o pipefail
# The shapes below are read byte by byte, in no machine's locale.
export LC_ALL=C

trusted=${folder:?}/trusted.conf
seen=${folder}/dropped
# Lies from before the trusted line changes until the daemon has been
# started again, so a run cut short between the two starts it at the
# next.
unread=${folder}/trusted.unread
key='^[a-z][a-z0-9-]{0,80}-store-[0-9]{1,4}$'
# Why the list wasn't taken, where that is a fault to end 1 on.
fault=
umask 022

# The names dropped, those seen at an earlier run first.
declare -A gone=()
if [[ -f "${seen}" ]]; then
  while IFS= read -r name; do
    [[ ! "${name}" =~ ${key} ]] || gone[${name}]=1
  done <"${seen}"
fi
if [[ -d "${dropped:?}" ]]; then
  # The names of what it holds, one a line; a folder of none gives one
  # empty name, taken away below.
  if drops=$(ls -A -- "${dropped}"); then
    mapfile -t drops <<<"${drops}"
    [[ -n "${drops[0]}" ]] || drops=()
    if ((${#drops[@]} > ${most:?})); then
      fault="${dropped} holds ${#drops[@]} files, more than ${most}"
    else
      for name in "${drops[@]}"; do
        [[ "${name}" =~ ${key} && -z "${gone[${name}]-}" ]] || continue
        gone[${name}]=1
        mkdir -p -- "${folder}"
        printf '%s\n' "${name}" >>"${seen}"
        echo "the key ${name} is dropped and is trusted no longer"
      done
    fi
  else
    fault="${dropped} couldn't be listed"
  fi
elif [[ -d "${from:?}" ]]; then
  fault="${dropped} isn't there beside the list, so which keys were dropped can't be told"
fi

# The keys of the list, where it can be taken whole.
keys=()
took=yes
if [[ ! -d "${from:?}" ]]; then
  took=no
  echo "${from} isn't there, so no key is added"
elif [[ -n "${fault}" ]]; then
  took=no
elif ! listed=$(ls -A -- "${from}"); then
  took=no
  fault="${from} couldn't be listed"
else
  mapfile -t listed <<<"${listed}"
  [[ -n "${listed[0]}" ]] || listed=()
  if ((${#listed[@]} > most)); then
    took=no
    fault="${from} holds ${#listed[@]} files, more than ${most}"
  fi
fi
if [[ ${took} == yes ]]; then
  for name in "${listed[@]}"; do
    file=${from}/${name}
    if [[ ! "${name}" =~ ${key} ]]; then
      echo "${file} isn't named as a machine's own store key, so it is left out" >&2
      continue
    fi
    if [[ -n "${gone[${name}]-}" ]]; then
      echo "${file} is a dropped key's, so it is left out"
      continue
    fi
    if [[ ! -f "${file}" ]]; then
      echo "${file} isn't a file, so it is left out" >&2
      continue
    fi
    # Read no further than a key's line and what would show more
    # after it, so a file of any size costs the same to refuse; the
    # mark kept after it keeps a newline at its end from being lost.
    if ! held=$(head -c 201 -- "${file}" && printf .); then
      took=no
      fault="${file} couldn't be read"
      break
    fi
    held=${held%.}
    held=${held%$'\n'}
    if [[ ! "${held}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]]; then
      echo "${file} isn't the one public line of the key it is named for, so it is left out" >&2
      continue
    fi
    keys+=("${held}")
  done
fi
# Else those trusted before, less the dropped.
if [[ ${took} == no ]]; then
  keys=()
  if [[ -f "${trusted}" && ! -L "${trusted}" ]]; then
    read -r -a before <"${trusted}" || true
    for held in "${before[@]:2}"; do
      name=${held%%:*}
      [[ "${name}" =~ ${key} && -z "${gone[${name}]-}" ]] || continue
      [[ ! "${held}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]] || keys+=("${held}")
    done
  fi
fi

want="extra-trusted-public-keys ="
((${#keys[@]} == 0)) || want="${want} ${keys[*]}"
# Nothing is written for a list never taken on a machine that trusts
# none yet.
if [[ ${took} == yes || -f "${trusted}" ]] &&
  [[ ! -f "${trusted}" || -L "${trusted}" || "$(<"${trusted}")" != "${want}" ]]; then
  mkdir -p -- "${folder}"
  : >"${unread}"
  printf '%s\n' "${want}" >"${trusted}.writing"
  chmod 0644 -- "${trusted}.writing"
  sync -- "${trusted}.writing"
  mv -f -- "${trusted}.writing" "${trusted}"
  sync -- "${folder}"
fi
if [[ -e "${unread}" ]]; then
  # The daemon reads nix.conf as it starts; its unit stops the listener
  # alone, so no build ends.
  "${systemctl:?}" try-restart nix-daemon.service
  rm -f -- "${unread}"
  echo "trusts ${#keys[@]} store keys now"
else
  echo "the ${#keys[@]} store keys trusted stand as they were"
fi
if [[ -n "${fault}" ]]; then
  echo "${fault}; no key was added, and those trusted stay, less any dropped" >&2
  exit 1
fi
