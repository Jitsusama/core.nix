# shellcheck shell=bash
# read-copy.sh start|stop KERNEL: mount a disk let to this room for
# reading at /read, read-only, or take it away once it's gone.
#
# The provider attaches a copy of another machine's disk read-only, as
# read-DISK, and Google's udev rules link it as google-read-DISK (and
# google-read-DISK-partN for each partition). Worker can't open a block
# device, so root mounts each filesystem the copy holds at
# /read/DISK[-partN], read-only, with no journal replay (noload: the
# device itself is read-only, and a replay would write), running nothing
# from it, set-uid or a device. Files keep their owners, so a stopped
# machine's worker files, uid 1001 as here, are worker's to read.
# It mounts by the device it was started for alone, never by label or
# UUID, so a boot disk's copy never meets this room's own root.
# Values set ahead of this file: udevadm, blkid, mount, umount,
# mountpoint, mkdir, rmdir, rm, cat.
set -euo pipefail
action=$1 kernel=$2
[[ "${kernel}" =~ ^[a-z0-9]+$ ]] || {
  echo "read-copy: ${kernel} isn't a block device's name" >&2
  exit 64
}
# Where the start recorded the mount point, since by the stop the
# device, and what udev said of it, may be gone.
record=/run/read-copy/${kernel}
case "${action}" in
start)
  device=/dev/${kernel}
  serial=$("${udevadm:?}" info --query=property --property=ID_SERIAL_SHORT --value "${device}")
  [[ "${serial}" =~ ^read-[a-z0-9][a-z0-9-]*$ ]] || {
    echo "read-copy: ${device} is named '${serial}', not read-DISK, so nothing is mounted" >&2
    exit 0
  }
  name=${serial#read-}
  if [[ -r /sys/class/block/${kernel}/partition ]]; then
    read -r part <"/sys/class/block/${kernel}/partition"
    name=${name}-part${part}
  fi
  # A partitioned disk shows a partition table here, not a filesystem, and
  # its partitions are mounted one by one; an ESP, or anything but ext4,
  # is left alone.
  type=$("${blkid:?}" -p -o value -s TYPE "${device}" || true)
  [[ "${type}" == ext4 ]] || {
    echo "read-copy: ${device} (${serial}) holds ${type:-no filesystem}, so nothing is mounted"
    exit 0
  }
  point=/read/${name}
  "${mkdir:?}" -p -m 0755 /read /run/read-copy
  [[ ! -L "${point}" ]] || "${rm:?}" -f -- "${point}"
  [[ -d "${point}" ]] || "${mkdir}" -m 0755 "${point}"
  "${mount:?}" -t ext4 -o ro,noload,nosuid,nodev,noexec "${device}" "${point}"
  echo "${point}" >"${record}"
  echo "read-copy: ${device} (${serial}) is read-only at ${point}"
  ;;
stop)
  [[ -r "${record}" ]] || exit 0
  point=$("${cat:?}" "${record}")
  if "${mountpoint:?}" -q "${point}"; then
    # A reader still in it would hold the unmount; a lazy one lets go of
    # the name now and of the disk once the reader leaves.
    "${umount:?}" "${point}" || "${umount}" -l "${point}"
  fi
  "${rmdir:?}" -- "${point}" 2>/dev/null || true
  "${rm:?}" -f -- "${record}"
  echo "read-copy: ${point} let go"
  ;;
*)
  echo "read-copy: say start or stop, not ${action}" >&2
  exit 64
  ;;
esac
