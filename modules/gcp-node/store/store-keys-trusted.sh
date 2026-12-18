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
# A line is taken only where it is signed: a third folder holds,
# under the key's name, one line SIGNER:SIGNATURE, an Ed25519
# signature over `store-key-line-1;` and the key's line, by a key
# whose public half the machine's image carries (signers), so the
# list's writer alone adds no key. The folder the list lies in can be
# written by more hands than may say which machines' builds every
# other takes; the signer's secret half lies where none of them
# reaches. A line with no signature beside it, one misshapen, by a
# key the image doesn't carry or that doesn't verify, is said and
# left out, and leaves trust where it was trusted: a signature out of
# sight for a while costs builds made again and nothing else. A
# signature this machine couldn't weigh at all (no room for its work,
# an openssl that said neither yes nor no) is no word on the line:
# it is a fault, as a file that can't be read is. A key's file or a
# signature's that is a link is no file of the list and is left out,
# so nothing a writer of the list points at is read.
#
# What a signature doesn't say. A drop is believed unsigned: one
# nobody meant takes a machine's key out of every store for good,
# and that machine signs for none until its boot disk is made anew
# and it makes its next key, which whoever writes the list can
# bring about and no signature here stops. The signed bytes say the
# key and nothing of when or of which list, so a writer of the list
# who takes a drop away brings its key back on a machine that never
# saw the drop, one who puts back a line the signer once signed is
# believed, and a line a signer signed for one list is taken from
# every list whose readers carry that signer: a signer's key is one
# list's.
#
# A key trusted before is kept through a list that can't be taken
# only where it was weighed by the signers carried now: beside what
# it trusts the reader keeps those signers' lines, and a line of
# trust it finds beside others, or beside none, as an older reader
# that weighed nothing left it, is emptied before anything else, to
# be taken again by its signatures. A list its writer keeps from
# being taken whole would else keep such a key trusted for as long
# as that writer chose.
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
# dropped from drops out of sight. A signature that is there and
# can't be read or weighed adds no key either, and ends the run 1,
# and so does the folder of signatures gone from a machine that
# trusts a key by one; on a machine that trusts none, a list with no
# such folder yet is a list of lines nobody signed, and no fault.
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
# Given by own-key.nix: systemctl and openssl, the list's folder
# (from), the dropped keys' folder (dropped), the folder of the
# lines' signatures (signed), the public lines of the keys a
# signature may be under, with a blank between them (signers), where
# this machine keeps what it read (folder), how many files either of
# the first two may hold (most) and the mark (only), empty where the
# list is believed whatever lies.
set -o errexit
set -o nounset
set -o pipefail
# The shapes below are read byte by byte, in no machine's locale.
export LC_ALL=C

trusted=${folder:?}/trusted.conf
seen=${folder}/dropped
# The signers' lines every key in the trusted line was weighed by.
weighed=${folder}/trusted.signers
# Lies from before the trusted line changes until the daemon has been
# started again, so a run cut short between the two starts it at the
# next.
unread=${folder}/trusted.unread
key='^[a-z][a-z0-9-]{0,80}-store-[0-9]{1,4}$'
# What the signature of a key's line is over, before the line: no
# other thing signed by the signer's key reads as a line of the list.
said='store-key-line-1;'
# Where a line, its signer's key and its signature are laid for
# openssl to read, made at the first line weighed.
work=
trap '[[ -z "${work}" ]] || rm -rf -- "${work}"' EXIT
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
# Whose word that line is, is written after it: a run cut short
# between the two leaves a line weighed by nobody it can name, which
# the next run empties and takes again.
lays() {
  local want="extra-trusted-public-keys ="
  (($# == 0)) || want="${want} $*"
  if [[ ! -f "${trusted}" || -L "${trusted}" || "$(<"${trusted}")" != "${want}" ]]; then
    mkdir -p -- "${folder}"
    : >"${unread}"
    printf '%s\n' "${want}" >"${trusted}.writing"
    chmod 0644 -- "${trusted}.writing"
    sync -- "${trusted}.writing"
    mv -f -- "${trusted}.writing" "${trusted}"
    sync -- "${folder}"
  fi
  if [[ ! -f "${weighed}" || -L "${weighed}" || "$(<"${weighed}")" != "${signers-}" ]]; then
    printf '%s\n' "${signers-}" >"${weighed}.writing"
    mv -f -- "${weighed}.writing" "${weighed}"
    sync -- "${folder}"
  fi
}
daemonReads() {
  [[ -e "${unread}" ]] || return 0
  "${systemctl:?}" try-restart nix-daemon.service
  rm -f -- "${unread}"
  started=yes
}

# The public halves a signature may be under, by their keys' names,
# as the image carries them. One that is no key's public line signs
# for nothing.
declare -A signer=()
read -r -a words <<<"${signers-}" || true
for held in "${words[@]}"; do
  name=${held%%:*}
  [[ ! "${name}" =~ ^[a-z][a-z0-9-]{0,80}$ || ! "${held}" =~ ^"${name}":[A-Za-z0-9+/]{43}=$ ]] ||
    signer[${name}]=${held#*:}
done
# verifies LINE PUBLIC SIGNATURE: `good` is yes where the signature,
# in base64, is the key's over the line, no where openssl says it
# isn't, and unweighed where it couldn't be told: nowhere to lay
# the three, or an openssl that said neither. The public half is
# laid as the DER openssl reads, an Ed25519 key's twelve bytes of
# header before its 32.
verifies() {
  local told
  good=unweighed
  [[ -n "${work}" ]] || work=$(mktemp -d) || return 0
  printf '%s%s' "${said}" "$1" >"${work}/line" || return 0
  {
    printf '\x30\x2a\x30\x05\x06\x03\x2b\x65\x70\x03\x21\x00'
    printf '%s' "$2" | base64 -d
  } >"${work}/key" || return 0
  printf '%s' "$3" | base64 -d >"${work}/signature" || return 0
  if told=$("${openssl:?}" pkeyutl -verify -pubin -keyform DER -inkey "${work}/key" -rawin \
    -in "${work}/line" -sigfile "${work}/signature" 2>&1); then
    good=yes
  elif [[ "${told}" == *'Signature Verification Failure'* ]]; then
    good=no
  fi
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
# Weighed by the signers carried now, or trusted no longer.
if ((${#before[@]} > 0)) && [[ ! -f "${weighed}" || -L "${weighed}" || "$(<"${weighed}")" != "${signers-}" ]]; then
  echo "the ${#before[@]} store keys trusted before weren't weighed by the signers this machine carries now, so none is trusted until its line is taken again" >&2
  before=()
  lays
  daemonReads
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
if [[ ${took} == yes && ! -d "${signed:?}" ]] && ((${#kept[@]} > 0)); then
  took=no
  fault="${signed} isn't there beside the list, on a machine that trusts keys by it"
fi
# Said once, not of each line, at each run until a signer is named.
if [[ ${took} == yes ]] && ((${#signer[@]} == 0)); then
  echo "this machine is given no signer's key, so it takes none of the ${#listed[@]} files of ${from}"
  listed=()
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
    if [[ ! -f "${file}" || -L "${file}" ]]; then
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
    # Its signature, by the key's own name, read as the line was.
    proof=${signed:?}/${name}
    if [[ ! -f "${proof}" || -L "${proof}" ]]; then
      echo "${file} has no signature at ${proof}, so it is left out" >&2
      continue
    fi
    if ! sign=$(head -c 301 -- "${proof}" && printf .); then
      took=no
      fault="${proof} couldn't be read"
      break
    fi
    sign=${sign%.}
    sign=${sign%$'\n'}
    by=${sign%%:*}
    if [[ ! "${sign}" =~ ^[a-z][a-z0-9-]{0,80}:[A-Za-z0-9+/]{86}==$ ]]; then
      echo "${proof} isn't one signature's line, so ${file} is left out" >&2
      continue
    fi
    if [[ -z "${signer[${by}]-}" ]]; then
      echo "${proof} is by ${by}, a key this machine carries no public half of, so ${file} is left out" >&2
      continue
    fi
    verifies "${held}" "${signer[${by}]}" "${sign#*:}"
    case ${good} in
    yes) keys+=("${held}") ;;
    no) echo "${proof} isn't ${by}'s signature of the line in ${file}, so it is left out" >&2 ;;
    *)
      took=no
      fault="${proof} couldn't be weighed"
      break
      ;;
    esac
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
