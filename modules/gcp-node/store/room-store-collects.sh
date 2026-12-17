# shellcheck shell=bash # writeShellApplication gives it bash.
# The one collector of a room's store, as root, started when the store
# changes (nixos.nix): once less than `keep` bytes of the store's disk
# is free, it takes one pass of `nix-store --gc` until `stop` is,
# taking only paths no root holds. The Nix daemon collects nothing
# itself, since each build's daemon process started a whole pass of
# its own, seven at once on one room (LS2S9R 31ca0419), and competing
# passes stalled checks on 15 December (1OGSE7 cfa7074e). `keep` and
# `stop` come from the
# file named ($1), written by room-nix-free.sh at each boot; where it is
# missing, or doesn't name both with the stop over the keep, those of a
# large disk stand, 120 GiB and 135 GiB.
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
room-store-collects  collects a store under its floor

USAGE
  room-store-collects FILE

  Run by root when the store changes. Once the store's
  disk has less free than FILE says to keep, it takes
  one pass, freeing only paths no root holds.

EXIT
  1 the store's free space can't be read, and nothing
  is collected; else as nix-store ends
EOF
  exit 0
  ;;
*) ;;
esac
conf=${1:?the file room-nix-free writes}
gib=$((1024 * 1024 * 1024))
keep=$((120 * gib)) stop=$((135 * gib))
saidKeep='' saidStop=''
if [[ -e ${conf} ]]; then
  while IFS='=' read -r key value; do
    [[ ${value} =~ ^[1-9][0-9]*$ ]] || continue
    case ${key} in
    keep) saidKeep=${value} ;;
    stop) saidStop=${value} ;;
    *) ;;
    esac
  done <"${conf}"
fi
if [[ -n ${saidKeep} && -n ${saidStop} ]] && ((saidStop > saidKeep)); then
  keep=${saidKeep} stop=${saidStop}
else
  printf "room-store-collects: %s isn't there or doesn't say both, so it keeps %s free and collects to %s\n" "${conf}" "${keep}" "${stop}" >&2
fi
said=$(df -B1 --output=avail /nix/store 2>/dev/null) || said=
free=${said##*[[:space:]]}
if [[ ! ${free} =~ ^[0-9]+$ ]]; then
  printf "room-store-collects: the store's free space can't be read (df said '%s'), so it collects nothing\n" "${said//[[:space:]]/ }" >&2
  exit 1
fi
((free < keep)) || exit 0
want=$((stop - free))
printf 'room-store-collects: %s bytes free, under %s, so it collects %s\n' "${free}" "${keep}" "${want}"
nix-store --gc --max-freed "${want}"
