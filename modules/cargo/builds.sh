#!/usr/bin/env bash
# Gives cargo's builds a filesystem of their own: an ext4 image in a file on
# the system's disk, attached with direct IO and mounted where every
# account's cargo puts its intermediates. nixos.nix says why.
#
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

# Whether the image's filesystem is sound, repairing what e2fsck can: 0 is
# clean and 1 repaired, and anything above means it's past repairing.
sound() {
  local loop status=0
  loop=$(losetup --find --show "$1")
  e2fsck -p "$loop" >/dev/null 2>&1 || status=$?
  losetup -d "$loop"
  [ "$status" -le 1 ]
}

# The size in bytes to make or grow IMAGE to: the one asked, or half what
# its disk would have free without it, when that's less. The image holds
# only what its builds write, so the size is a ceiling, and on a small
# disk, such as a stick's, half keeps builds from filling it. What the
# image holds counts as free, and half of that stays put once reached, so
# attaching again at each boot doesn't creep the image up.
room() {
  local image=$1 asked has=0 blocks block most disk
  asked=$(numfmt --from=iec "$2")
  disk=$(dirname "$image")
  # Btrfs counts a file's new blocks at once but its free space only once
  # they're committed, so the two are read after a sync, or what was just
  # written would count twice.
  sync -f "$disk"
  if [ -e "$image" ]; then
    has=$(($(stat -c '%b * %B' "$image")))
  fi
  read -r blocks block < <(stat -f -c '%a %S' "$disk")
  most=$(((blocks * block + has) / 2))
  echo $((asked < most ? asked : most))
}

# The number in what it's given, or 0 where it's anything else, so nothing
# a filesystem says of itself is read as more than a number.
number() {
  local value=${1//[[:space:]]/}
  case $value in
    '' | *[!0-9]*) echo 0 ;;
    *) echo $((10#$value)) ;;
  esac
}

# How many bytes of its disk IMAGE holds, each run of blocks counted whole,
# as Btrfs keeps it while any part of it is named. stat's blocks count only
# the parts named, which is what's left once holes are punched. 0 where
# compsize can't say.
held_on_disk() {
  local listing kind held
  listing=$(compsize -b "$1" 2>/dev/null) || listing=""
  while read -r kind _ held _; do
    if [ "$kind" = TOTAL ]; then
      number "$held"
      return
    fi
  done <<<"$listing"
  echo 0
}

# How many bytes the filesystem in IMAGE uses, its own journal and tables
# among them, by its count of blocks, which e2fsck has just set right. 0
# where dumpe2fs can't say.
used_inside() {
  local listing name value count=0 free=0 block=0
  listing=$(dumpe2fs -h "$1" 2>/dev/null) || listing=""
  while IFS=: read -r name value; do
    case $name in
      'Block count') count=$value ;;
      'Free blocks') free=$value ;;
      'Block size') block=$value ;;
      *) ;;
    esac
  done <<<"$listing"
  count=$(number "$count")
  free=$(number "$free")
  block=$(number "$block")
  echo $(((count - free) * block))
}

# Says IMAGE, holding HELD of the disk for the USED its filesystem uses, is
# left as it was, and WHY.
left() {
  printf 'cargo-builds: %s holds %s of the disk for the %s its filesystem uses, %s\n' \
    "$1" "$2" "$3" "and is left as it was: $4" >&2
}

# Copies IMAGE afresh where it holds far more of a Btrfs disk than the
# filesystem in it uses: over a sixteenth of the image's size more. Btrfs
# keeps a run of blocks whole while any part of it is named, so a hole
# punched in a run gives nothing back until the last of it goes, and an
# image made with every byte reserved and trimmed since keeps nearly all it
# had: on 10 December one held 1.3 GB by its blocks and 45.3 GiB of its
# disk. The copy takes only the blocks the filesystem uses, into a file of
# new runs, and the old runs go whole with the old file.
#
# It comes before logins, so it's kept short: only an image whose
# filesystem uses a quarter of its size or less is copied, within five
# minutes, and one using more waits for a start that finds its builds
# collected. Only an image attached nowhere is copied, so no build writes
# while it is. Whatever fails leaves the image as it was and the start to
# carry on, and is tried again a week on rather than at each start.
let_go() {
  local image=$1 disk kind attached held used size free blocks block
  local holds uses most recent why status=0
  disk=$(dirname "$image")
  kind=$(stat -f -c %T "$disk") || return 0
  if [ "$kind" != btrfs ]; then
    return 0
  fi
  attached=$(losetup -j "$image" 2>/dev/null) || attached=""
  if [ -n "$attached" ]; then
    return 0
  fi
  # What a copy cut short left, which holds as much again until it goes.
  if ! why=$(rm -f -- "$image.new" 2>&1); then
    touch "$image.left" || true
    printf 'cargo-builds: %s, left by a copy cut short, %s: %s\n' \
      "$image.new" "can't be removed, so the image is left as it was" "$why" >&2
    return 0
  fi
  recent=$(find "$image.left" -mtime -7 2>/dev/null) || recent=""
  if [ -n "$recent" ]; then
    return 0
  fi
  sync -f "$disk" || return 0
  held=$(held_on_disk "$image")
  used=$(used_inside "$image")
  size=$(stat -c %s "$image") || return 0
  # A filesystem that uses nothing is one that couldn't be read.
  if [ "$used" -le 0 ] || [ $((held - used)) -le $((size / 16)) ]; then
    return 0
  fi
  holds=$(numfmt --to=iec "$held") || return 0
  uses=$(numfmt --to=iec "$used") || return 0
  if [ "$used" -gt $((size / 4)) ]; then
    most=$(numfmt --to=iec $((size / 4))) || return 0
    printf 'cargo-builds: %s holds %s of the disk for the %s its filesystem uses, %s %s\n' \
      "$image" "$holds" "$uses" "and is copied afresh at a start that finds it using under" \
      "$most"
    return 0
  fi
  blocks=$(stat -f -c %a "$disk") || return 0
  block=$(stat -f -c %S "$disk") || return 0
  free=$((blocks * block))
  # The copy stands beside the image until it's whole, with as much again
  # left over for the disk.
  if [ "$free" -le $((used * 2)) ]; then
    left "$image" "$holds" "$uses" "the disk hasn't twice that free for a copy"
    return 0
  fi
  printf 'cargo-builds: copying %s afresh, which holds %s of the disk for the %s %s\n' \
    "$image" "$holds" "$uses" "its filesystem uses"
  # A fault only a whole check sees would fail the copy's check each time,
  # so the image is checked whole, and repaired where it can be, first.
  why=$(e2fsck -fp "$image" 2>&1) || status=$?
  if [ "$status" -gt 1 ]; then
    touch "$image.left" || true
    left "$image" "$holds" "$uses" "e2fsck couldn't repair it, ending $status"
    printf '%s\n' "$why" >&2
    return 0
  fi
  # Raw and with its files' blocks, so the copy is the filesystem itself,
  # made as the image was: without copy-on-write, its mode and owner the
  # image's, and never smaller than it, whose size the unit grows only. The
  # image takes the copy's place only once e2fsck finds no fault in it.
  if why=$({
    touch "$image.new" && chattr +C "$image.new" &&
      chmod --reference="$image" "$image.new" &&
      chown --reference="$image" "$image.new" &&
      timeout 300 e2image -ra "$image" "$image.new" &&
      truncate -s "$size" "$image.new" &&
      e2fsck -fn "$image.new" &&
      sync "$image.new" &&
      mv "$image.new" "$image"
  } 2>&1); then
    rm -f -- "$image.left" || true
    printf 'cargo-builds: %s copied afresh: it held %s of the disk for the %s %s\n' \
      "$image" "$holds" "$uses" "its filesystem uses"
  else
    rm -f -- "$image.new" || true
    touch "$image.left" || true
    left "$image" "$holds" "$uses" "copying it afresh failed, and is tried again a week on"
    printf '%s\n' "$why" >&2
  fi
}

attach() {
  local image=$1 size=$2 folder=$3
  shift 3
  mkdir -p "$(dirname "$image")" "$folder"
  # A machine stopped mid-build leaves the image as a crash would. What it
  # holds is only cache, so one past repairing is made again.
  if [ -e "$image" ] && ! mountpoint -q "$folder" && ! sound "$image"; then
    rm -f "$image"
  fi
  # Root's alone, as each account's folder in it is that account's: the
  # file holds every account's builds, and read raw it would show them to
  # any other. An image made before this keeps the mode it was made with
  # until it's attached.
  if [ -e "$image" ]; then
    chmod 0600 "$image"
  fi
  if [ -e "$image" ] && ! mountpoint -q "$folder"; then
    let_go "$image"
  fi
  if [ ! -e "$image" ]; then
    # Copy-on-write is turned off while the file is still empty, the only
    # time Btrfs lets it be, so a block the filesystem inside writes over is
    # written in place. Other filesystems never copy on write.
    touch "$image.new"
    chmod 0600 "$image.new"
    if [ "$(stat -f -c %T "$(dirname "$image")")" = btrfs ]; then
      chattr +C "$image.new"
    fi
    # Sparse: the file is its size but holds no blocks until written.
    truncate -s "$(room "$image.new" "$size")" "$image.new"
    mkfs.ext4 -q -L cargo-builds "$image.new"
    mv "$image.new" "$image"
  fi
  # A size raised since the image was made, or room freed since it was made
  # smaller than asked, grows it in place; one lowered leaves it as it is,
  # since shrinking would lose builds for no room.
  local want made
  want=$(room "$image" "$size")
  made=$(stat -c %s "$image")
  if [ "$want" -gt "$made" ]; then
    truncate -s "$want" "$image"
  fi
  # Discard hands each block a build deletes back to the system's disk as
  # the filesystem frees it: the loop device punches it out of the image,
  # and the disk lets go of a run once the last block in it is punched.
  if ! mountpoint -q "$folder"; then
    local loop
    # Direct IO, so a block isn't cached twice, once for the image file and
    # once for the filesystem inside it.
    loop=$(losetup --find --show --direct-io=on "$image")
    mount -o noatime,discard "$loop" "$folder"
    resize2fs "$loop" >/dev/null 2>&1 || true
  else
    mount -o remount,noatime,discard "$folder"
    # A loop device keeps the size its file had when attached, so an image
    # grown while mounted, as at a switch, is read again and its
    # filesystem grown online; otherwise the room came only at a reboot.
    loop=$(findmnt -n -o SOURCE --target "$folder")
    losetup -c "$loop"
    resize2fs "$loop" >/dev/null 2>&1 || true
  fi
  # One trim hands back what was freed before discard was on, as in an
  # image made with every byte reserved, which older machines hold. On
  # Btrfs that punches holes the disk gives nothing back for until a start
  # copies the image afresh; on other disks, and where a copy was put off
  # or failed, it's all that hands the blocks back.
  fstrim "$folder" || true
  chmod 0755 "$folder"
  local owner
  for owner in "$@"; do
    install -d -o "${owner%%:*}" -g "${owner##*:}" -m 0700 "$folder/${owner%%:*}"
  done
}

detach() {
  local folder=$1 loop
  if mountpoint -q "$folder"; then
    loop=$(findmnt -n -o SOURCE --target "$folder")
    umount "$folder"
    losetup -d "$loop"
  fi
}

# Copies a mounted image afresh where nothing holds its folder: a start
# copies one, but a machine that stays up for weeks has none, and holes
# punched as builds are deleted leave runs the disk keeps whole. It
# unmounts the folder, which fails while a build or anything else holds
# it, leaving all as it was, and attaches it again, where the copy is
# made. Meanwhile the folder is the bare one underneath, root's, so a
# build begun in those seconds fails to make its own in it, where one
# begun before holds the mount and stops the unmounting. So it's run in
# the small hours, and asked only of an image a start would copy.
idle() {
  local image=$1 folder=$3 disk kind recent held size blocks free block used loop why
  if [ ! -e "$image" ] || ! mountpoint -q "$folder"; then
    return 0
  fi
  disk=$(dirname "$image")
  kind=$(stat -f -c %T "$disk") || return 0
  if [ "$kind" != btrfs ]; then
    return 0
  fi
  recent=$(find "$image.left" -mtime -7 2>/dev/null) || recent=""
  if [ -n "$recent" ]; then
    return 0
  fi
  sync -f "$folder" || return 0
  sync -f "$disk" || return 0
  held=$(held_on_disk "$image")
  size=$(stat -c %s "$image") || return 0
  # What its files use, as the mounted filesystem counts it, which leaves
  # out its own tables; the copy counts those once it's unmounted.
  read -r blocks free block < <(stat -f -c '%b %f %S' "$folder") || return 0
  used=$(((blocks - free) * block))
  if [ $((held - used)) -le $((size / 16)) ] || [ "$used" -gt $((size / 4)) ]; then
    return 0
  fi
  loop=$(findmnt -n -o SOURCE --target "$folder") || return 0
  if ! why=$(umount "$folder" 2>&1); then
    printf 'cargo-builds: %s is left mounted, and its image as it was: %s\n' "$folder" "$why"
    return 0
  fi
  losetup -d "$loop" || true
  attach "$@"
}

# One at a time, by a lock beside the folder: a switch's reload arriving
# while an image is copied would otherwise clear the copy away as one cut
# short.
alone() {
  local folder=$1 lock
  mkdir -p "$(dirname "$folder")"
  exec {lock}>"$folder.lock"
  flock "$lock"
}

# Says how it's asked and ends 64, where it's given under COUNT words.
asked() {
  if [ "$2" -lt "$1" ]; then
    printf '%s\n' "cargo-builds takes attach, let-go or detach" \
      "  try  cargo-builds --help" >&2
    exit 64
  fi
}

case ${1-} in
  -h | --help)
    cat << 'EOF'
cargo-builds  give cargo's builds a filesystem of their own

  attach makes or grows an ext4 image of at most SIZE,
  or half the disk's room, and mounts it at FOLDER with
  a folder for each ACCOUNT:GROUP; detach unmounts it.
  An image holding far more of a Btrfs disk than its
  filesystem uses is copied afresh before it's mounted.
  let-go does that for a mounted image, attaching it
  again, where nothing holds FOLDER. Its units run all
  three.

EXAMPLES
  cargo-builds attach /var/cache/cargo-builds.img 96G \
    /var/cache/cargo-builds jitsusama:users
  cargo-builds let-go /var/cache/cargo-builds.img 96G \
    /var/cache/cargo-builds jitsusama:users
  cargo-builds detach /var/cache/cargo-builds

EXIT
  0   attached or detached, or left as it was, saying why
  64  asked wrongly
  else what failed: losetup, mkfs, e2fsck or mount
EOF
    ;;
  attach)
    shift
    asked 3 $#
    alone "$3"
    attach "$@"
    ;;
  let-go)
    shift
    asked 3 $#
    alone "$3"
    idle "$@"
    ;;
  detach)
    shift
    asked 1 $#
    alone "$1"
    detach "$@"
    ;;
  *) asked 1 0 ;;
esac
