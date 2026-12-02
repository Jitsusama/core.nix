#!/usr/bin/env bash
# Runs keep-granted.sh, $1, over each thing that may stand where the
# grant's folder goes, and fails unless it leaves a real folder at 0700,
# removing a link or a file without touching what a link led to, and
# keeping a real folder's grant; and unless a folder it can't make is
# said rather than failing the switch.
set -euo pipefail

keep=$1
work=$(mktemp -d)
trap 'rm -rf -- "${work}"' EXIT

fail() {
  printf 'the-grants-folder-stays-its-own: %s\n' "$1" >&2
  exit 1
}

kept_private() {
  local granted=$1 case=$2
  [[ ! -L ${granted} ]] || fail "${case}: a link is left"
  [[ -d ${granted} ]] || fail "${case}: no folder is left"
  local mode
  mode=$(stat -c %a -- "${granted}")
  [[ ${mode} == 700 ]] || fail "${case}: the folder is at ${mode}, not 700"
}

# Missing, with no folder above it either.
bash "${keep}" "${work}/missing/nix-offload/granted"
kept_private "${work}/missing/nix-offload/granted" missing

# A link to another folder, whose grant stays where it is.
mkdir -p "${work}/link/nix-offload" "${work}/elsewhere"
printf 'key 200\n' >"${work}/elsewhere/grant"
ln -s "${work}/elsewhere" "${work}/link/nix-offload/granted"
bash "${keep}" "${work}/link/nix-offload/granted"
kept_private "${work}/link/nix-offload/granted" link
[[ ! -e "${work}/link/nix-offload/granted/grant" ]] || fail "link: the grant it led to is read"
[[ -f "${work}/elsewhere/grant" ]] || fail "link: what it led to is touched"

# A plain file.
mkdir -p "${work}/file/nix-offload"
printf 'key 200\n' >"${work}/file/nix-offload/granted"
bash "${keep}" "${work}/file/nix-offload/granted"
kept_private "${work}/file/nix-offload/granted" file

# A real folder others may read, holding a grant that stays.
mkdir -p "${work}/open/nix-offload/granted"
chmod 0755 "${work}/open/nix-offload/granted"
printf 'key 200\n' >"${work}/open/nix-offload/granted/grant"
bash "${keep}" "${work}/open/nix-offload/granted"
kept_private "${work}/open/nix-offload/granted" open
[[ -f "${work}/open/nix-offload/granted/grant" ]] || fail "open: its grant is gone"

# A real folder carrying setgid, which nix-offload refuses as not 700.
# Nix's build sandbox refuses to set setgid at all, so the folder carries
# it in fakeroot's record alone, which GNU chmod reads and writes as it
# would the folder's own. The mode before is said too, so a fakeroot
# that dropped the bit fails here rather than passing with nothing tested.
mkdir -p "${work}/setgid/nix-offload/granted"
cat >"${work}/setgid.sh" <<'SETGID'
chmod 2700 "$2" && stat -c %a -- "$2" && bash "$1" "$2" && stat -c %a -- "$2"
SETGID
modes=$(fakeroot -- bash "${work}/setgid.sh" "${keep}" "${work}/setgid/nix-offload/granted")
[[ ${modes%%$'\n'*} == 2700 ]] || fail "setgid: the folder starts at ${modes%%$'\n'*}, not 2700"
[[ ${modes#*$'\n'} == 700 ]] || fail "setgid: the folder is at ${modes#*$'\n'}, not 700"

# A folder that can't be made, under one this account can't write.
mkdir -p "${work}/shut/nix-offload"
chmod 0500 "${work}/shut/nix-offload"
said=$(bash "${keep}" "${work}/shut/nix-offload/granted" 2>&1) || fail "shut: the switch fails"
chmod 0700 "${work}/shut/nix-offload"
[[ ${said} == *"can't be made, so no grant"* ]] || fail "shut: it says nothing of the folder"
