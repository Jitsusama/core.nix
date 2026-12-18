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
# leaves trust by its drop alone: a list that isn't there, or holds no
# file, takes no key away.
#
# Only a line of a key's shape is taken, under the name of its own
# file, a name ending -store-N as a machine's own key does: what this
# writes becomes a line of nix.conf, so a line holding a blank or a
# second key would add trust nobody listed. A file that isn't such a
# line is said and left out, and the rest still stand.
#
# The drops come first and hold whatever becomes of the list. The
# drop of a key trusted now is looked for by that key's own name, so
# it is found though the folder of drops holds more than may be
# listed, and it is written, and the daemon started again, before the
# list is read, so a list slow to read keeps no dropped key trusted.
# A list that can't be listed, holds a file that can't be read or
# more files than a list of keys would, or stands beside no folder of
# drops, adds no key: the keys trusted before stay, less those
# dropped, and the run ends 1, saying which. So does a list that
# isn't there or holds no file on a machine that trusts a key of it,
# which has lost sight of its drops too; on a machine that trusts
# none it is no fault. The folder of drops stands from the list's
# first day, so a machine that has seen no drop yet can tell none
# dropped from drops out of sight.
#
# Where a mark is named (only), the list is believed only while that
# mark lies: a machine that signs with a key trusted further than the
# list's keys are would hand on, under that key, what it built from a
# path it took by the list. Without the mark no key of the list is
# trusted, those trusted before included.
#
# The daemon reads nix.conf as it starts, and its unit stops the
# listener alone, so the start ends no build; a connection opened
# before it goes on with the keys trusted then, so a drop holds for
# what is asked of the daemon after.
#
# Given by own-key.nix: systemctl, the list's folder (from), the
# dropped keys' folder (dropped), where this machine keeps what it
# read (folder), how many files either may hold (most) and the mark
# (only), empty where the list is believed whatever lies.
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
# Whether this run started the daemon again.
started=no
umask 022

# drops NAME: the key is trusted no longer, at this run or any later.
declare -A gone=()
drops() {
  gone[$1]=1
  mkdir -p -- "${folder}"
  printf '%s\n' "$1" >>"${seen}"
  echo "the key $1 is dropped and is trusted no longer"
}
# lays KEY...: the keys as the one line nix.conf includes, where it
# holds another.
lays() {
  local want="extra-trusted-public-keys ="
  (($# == 0)) || want="${want} $*"
  if [[ -f "${trusted}" && ! -L "${trusted}" && "$(<"${trusted}")" == "${want}" ]]; then
    return 0
  fi
  mkdir -p -- "${folder}"
  : >"${unread}"
  printf '%s\n' "${want}" >"${trusted}.writing"
  chmod 0644 -- "${trusted}.writing"
  sync -- "${trusted}.writing"
  mv -f -- "${trusted}.writing" "${trusted}"
  sync -- "${folder}"
}
daemonReads() {
  [[ -e "${unread}" ]] || return 0
  "${systemctl:?}" try-restart nix-daemon.service
  rm -f -- "${unread}"
  started=yes
}

# The keys trusted before, each as its line.
before=()
if [[ -f "${trusted}" && ! -L "${trusted}" ]]; then
  read -r -a words <"${trusted}" || true
  for held in "${words[@]:2}"; do
    name=${held%%:*}
    [[ ! "${name}" =~ ${key} || ! "${held}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]] || before+=("${held}")
  done
fi

if [[ -n "${only-}" ]] && [[ ! -f "${only}" || -L "${only}" ]]; then
  [[ ! -e "${trusted}" && ! -L "${trusted}" ]] || lays
  daemonReads
  echo "${only} doesn't lie, so this machine trusts no key of the list"
  exit 0
fi

# The names dropped: those seen at an earlier run, then the drop of
# each key trusted now, by its own name, then what the folder lists.
if [[ -f "${seen}" ]]; then
  while IFS= read -r name; do
    [[ ! "${name}" =~ ${key} ]] || gone[${name}]=1
  done <"${seen}"
fi
if [[ -d "${dropped:?}" ]]; then
  for held in "${before[@]}"; do
    name=${held%%:*}
    [[ -n "${gone[${name}]-}" ]] || [[ ! -e "${dropped}/${name}" && ! -L "${dropped}/${name}" ]] ||
      drops "${name}"
  done
  # The names of what it holds, one a line; a folder of none gives one
  # empty name, taken away below.
  if names=$(ls -A -- "${dropped}"); then
    mapfile -t listed <<<"${names}"
    [[ -n "${listed[0]}" ]] || listed=()
    if ((${#listed[@]} > ${most:?})); then
      fault="${dropped} holds ${#listed[@]} files, more than ${most}"
    else
      for name in "${listed[@]}"; do
        [[ ! "${name}" =~ ${key} || -n "${gone[${name}]-}" ]] || drops "${name}"
      done
    fi
  else
    fault="${dropped} couldn't be listed"
  fi
elif [[ -d "${from:?}" ]]; then
  fault="${dropped} isn't there beside the list, so which keys were dropped can't be told"
fi

# Those trusted before, less the dropped, written before the list is
# read.
kept=()
for held in "${before[@]}"; do
  [[ -n "${gone[${held%%:*}]-}" ]] || kept+=("${held}")
done
if ((${#kept[@]} != ${#before[@]})); then
  lays "${kept[@]}"
  daemonReads
fi

# The keys of the list, where it can be taken whole.
keys=()
took=no
listed=()
if [[ -n "${fault}" ]]; then
  :
elif [[ ! -d "${from:?}" ]]; then
  ((${#kept[@]} == 0)) || fault="${from} isn't there, on a machine that trusts keys it held"
  [[ -n "${fault}" ]] || echo "${from} isn't there, so no key is added"
elif ! names=$(ls -A -- "${from}"); then
  fault="${from} couldn't be listed"
else
  mapfile -t listed <<<"${names}"
  [[ -n "${listed[0]}" ]] || listed=()
  if ((${#listed[@]} > most)); then
    fault="${from} holds ${#listed[@]} files, more than ${most}"
  elif ((${#listed[@]} == 0)); then
    ((${#kept[@]} == 0)) || fault="${from} holds no file, on a machine that trusts keys it held"
    [[ -n "${fault}" ]] || echo "${from} holds no key, so none is added"
  else
    took=yes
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
# Else those trusted before, less the dropped; nothing is written for
# a list never taken on a machine that trusts none yet.
if [[ ${took} == yes ]]; then
  lays "${keys[@]}"
else
  keys=("${kept[@]}")
  [[ ! -f "${trusted}" ]] || lays "${keys[@]}"
fi
daemonReads
if [[ ${started} == yes ]]; then
  echo "trusts ${#keys[@]} store keys now"
else
  echo "the ${#keys[@]} store keys trusted stand as they were"
fi
if [[ -n "${fault}" ]]; then
  echo "${fault}; no key was added, and those trusted stay, less any dropped" >&2
  exit 1
fi
