# shellcheck shell=bash # writeShellScript gives it bash.
# Signs the store a room was laid with, once, at its first boot, by a key
# made here and gone before the Nix daemon opens, so the image's own paths
# verify as signed (WCJQSG 5c8a660a; HBZALA aed386db, 988b1547).
# The image lays its store from a closure's registration, which holds no
# signatures, so every path a room boots with was unsigned (PUR3W9
# 3e1edf82: 1080 paths, none signed, on an 8sn7 room). A mycelium before
# #969 refused any take whose closure shared one; from #969 a take asks no
# signature of what the running system names, but still of the build it
# takes, which may itself be laid, and nix's `store verify --sigs-needed
# 1` of a closure laid with the image still asks of all.
#
# Only what the room booted is signed: the booted system's closure, and
# by name each path the machine says was laid with it, though that
# closure holds them; never `--all`, so a boot after lanes built signs
# nothing of theirs. The key's secret half
# is written only in root's own runtime folder, given to nix as a file,
# and removed before the trust file is written. The trust file holds one
# line adding the key to those nix.conf names, never replacing them, and
# once it is there a boot signs nothing and makes no key. No other
# machine trusts the key: its name holds the room's machine id.
#
# Given by nixos.nix: nix, the runtime folder (runtime), the trust file
# (trusted), the machine's id file (machineId) and the paths laid with
# the image (laid), as one word with a space between each, since a
# store path holds none.
set -o errexit
set -o nounset
set -o pipefail

read -ra named <<<"${laid-}"
if [[ -e "${trusted:?}" || -L "${trusted}" ]]; then
  if [[ ! -f "${trusted}" || -L "${trusted}" ]]; then
    echo "${trusted} isn't a plain file, so nothing trusts the room's store" >&2
    exit 1
  fi
  line=$(<"${trusted}")
  held=$(stat -c '%u %a' -- "${trusted}")
  if [[ "${held}" != "0 644" || ! "${line}" =~ ^extra-trusted-public-keys\ =\ room-[0-9a-f]{12}-laid-1:[A-Za-z0-9+/]{43}=$ ]]; then
    echo "${trusted} isn't the one line of the laid key, root's, so nothing trusts the room's store" >&2
    exit 1
  fi
  echo "the laid store was signed at the first boot; nothing is signed now"
  exit 0
fi

name="room-$(head -c 12 "${machineId:?}")-laid-1"
# The name is the one the trust line's check takes, so a first boot with
# a short or odd machine id fails here and makes no key (HBZALA 657740ef).
if [[ ! "${name}" =~ ^room-[0-9a-f]{12}-laid-1$ ]]; then
  echo "the machine id gives ${name}, not a laid key's name, so nothing is signed" >&2
  exit 1
fi
umask 077
"${nix:?}" --extra-experimental-features nix-command key generate-secret --key-name "${name}" >"${runtime:?}/secret"
public=$("${nix}" --extra-experimental-features nix-command key convert-secret-to-public <"${runtime}/secret")
"${nix}" --extra-experimental-features nix-command store sign --store local \
  --key-file "${runtime}/secret" --recursive -- /run/booted-system "${named[@]}"
rm -f -- "${runtime}/secret"
# The signatures on disk before the line that trusts them, so a reset
# can't keep the line and lose what it vouches for, which would leave
# every later boot signing nothing and every take of a laid build
# refused (1OGSE7 3936ea40).
sync -f -- /nix/var/nix/db
umask 022
mkdir -p -- "$(dirname -- "${trusted}")"
printf 'extra-trusted-public-keys = %s\n' "${public}" >"${trusted}.writing"
chmod 0644 -- "${trusted}.writing"
# On disk before its name, and its name on disk before the boot goes on,
# so a reset just after can't leave an empty file every later boot
# refuses (1OGSE7 b84bbca3).
sync -- "${trusted}.writing"
mv -f -- "${trusted}.writing" "${trusted}"
sync -- "$(dirname -- "${trusted}")"
echo "signed the laid store as ${name}"
