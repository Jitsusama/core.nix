# shellcheck shell=bash # run by a check with nixpkgs' bash.
# The mounter of a disk let for reading (read-copy.sh, $1), run as it
# ships over stand-ins for udevadm and blkid in a folder of the test's
# own, as no build is root: a device udev names other than read-DISK,
# and one named so that holds no ext4, are left alone, each said and
# ended well, with nothing asked of mount; a name that is no block
# device's, and a word that is neither start nor stop, end 64.
set -euo pipefail
source=$1
here=$(pwd)
mkdir -p bin
wrong() {
  printf 'a-disk-not-let-for-reading-is-left-alone: %s\n' "$1" >&2
  [[ ! -e out ]] || cat out >&2
  exit 1
}
# udevadm says the serial the test names, blkid the filesystem, and
# mount only that it was asked.
cat >bin/udevadm <<EOF
#!${BASH}
cat "${here}/serial"
EOF
cat >bin/blkid <<EOF
#!${BASH}
cat "${here}/holds"
EOF
cat >bin/mount <<EOF
#!${BASH}
echo "\$*" >>"${here}/mounted"
EOF
chmod +x bin/udevadm bin/blkid bin/mount
# reads WORD KERNEL: the mounter as its unit runs it; its end is ${rc}.
reads() {
  rc=0
  udevadm="${here}/bin/udevadm" blkid="${here}/bin/blkid" mount="${here}/bin/mount" \
    "${BASH}" "${source}" "$@" >out 2>&1 || rc=$?
}
left() { # left WHY SAYS: ended 0 saying SAYS, with nothing mounted
  [[ ${rc} == 0 ]] || wrong "ended ${rc} for $1, not 0"
  grep -qF -- "$2" out || wrong "didn't say '$2' for $1"
  [[ ! -e mounted ]] || wrong "asked mount for $1"
}

echo boot-disk >serial
echo ext4 >holds
reads start zzz9
left "a disk not named read-DISK" "is named 'boot-disk', not read-DISK, so nothing is mounted"

echo read-other >serial
echo vfat >holds
reads start zzz9
left "a copy holding no ext4" "holds vfat, so nothing is mounted"

: >holds
reads start zzz9
left "a copy holding a partition table" "holds no filesystem, so nothing is mounted"

reads start ../zzz9
[[ ${rc} == 64 ]] || wrong "ended ${rc} for a name that is no block device's, not 64"
reads mount zzz9
[[ ${rc} == 64 ]] || wrong "ended ${rc} for a word that is neither start nor stop, not 64"
echo "a disk not let for reading is left alone"
