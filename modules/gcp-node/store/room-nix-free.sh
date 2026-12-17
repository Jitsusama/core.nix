# shellcheck shell=bash # writeShellApplication gives it bash.
# What a room's store keeps free on its root disk, by that disk's size,
# written at each boot to the file named ($1) that the store's one
# collector reads (room-store-collects.sh; nixos.nix; LS2S9R d2809d26):
# once less than `keep` is free, it collects, taking only paths no root
# holds, until `stop` is. A disk of 480 GB or more keeps 120 GiB and
# stops at 135 GiB; a smaller one keeps a quarter of itself and stops at
# nine thirty-seconds, since 120 GiB of a 200 GB disk would have it
# collect the store to nothing. A size that can't be read writes
# nothing, and the collector keeps those of the larger disk.
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
room-nix-free  says what a store keeps free

USAGE
  room-nix-free FILE

  Run by root at each boot. It writes to FILE what the
  store keeps free and collects to, by the root disk's
  size, for the store's one collector to read.

EXIT
  1 the root disk's size can't be read, and nothing is
  written
EOF
  exit 0
  ;;
*) ;;
esac
out=${1:?the file to write}
gib=$((1024 * 1024 * 1024))
said=$(df -B1 --output=size / 2>/dev/null) || said=
size=${said##*[[:space:]]}
if [[ ! ${size} =~ ^[1-9][0-9]*$ ]]; then
  printf "room-nix-free: the root disk's size can't be read (df said '%s'), so the collector keeps its own\n" "${said//[[:space:]]/ }" >&2
  exit 1
fi
if ((size < 480000000000)); then
  keep=$((size / 4)) stop=$((size * 9 / 32))
else
  keep=$((120 * gib)) stop=$((135 * gib))
fi
printf 'keep=%s\nstop=%s\n' "${keep}" "${stop}" >"${out}.new" || exit 1
mv -f -- "${out}.new" "${out}" || exit 1
printf 'room-nix-free: a root disk of %s bytes keeps %s free and collects to %s\n' "${size}" "${keep}" "${stop}"
