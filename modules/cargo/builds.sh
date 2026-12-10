#!/usr/bin/env bash
# Gives cargo's builds a filesystem of their own: an ext4 image in a file on
# the system's disk, attached with direct IO and mounted where every
# account's cargo puts its intermediates. nixos.nix says why.
#
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.
set -euo pipefail

# Whether the image's filesystem is sound, repairing what e2fsck can: 0 is
# clean and 1 repaired, and anything above means it's past repairing. Read
# as the file it is: through a loop device of its own, the device was at
# times still attached when the copy looked, udev reading it as it was
# let go, and the copy was passed by without a word.
sound() {
  local status=0
  e2fsck -p "$1" >/dev/null 2>&1 || status=$?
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

# What the filesystem in IMAGE says of itself: its count of blocks, how
# many are free and a block's bytes, each 0 where dumpe2fs can't say.
counted() {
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
  echo "$count $free $block"
}

# How many bytes the filesystem in IMAGE uses, its own journal and tables
# among them, by its count of blocks, which e2fsck has just set right. 0
# where dumpe2fs can't say.
used_inside() {
  local says count free block
  says=$(counted "$1")
  read -r count free block <<<"$says"
  echo $(((count - free) * block))
}

# The same of an image mounted at FOLDER, whose own count of free blocks
# is only written as it's unmounted: all its blocks, less those the
# mounted filesystem says are free. So a mounted image is judged by the
# figure its copy reads once it's unmounted, its tables among it. 0 or
# less where either can't say.
used_mounted() {
  local says count block free size
  says=$(counted "$1")
  read -r count _ block <<<"$says"
  says=$(stat -f -c '%f %S' "$2") || says="0 0"
  read -r free size <<<"$says"
  if [ "$free" -le 0 ]; then
    echo 0
    return
  fi
  echo $((count * block - free * size))
}

# Says IMAGE, holding HELD of the disk for the USED its filesystem uses, is
# left as it was, and WHY.
left() {
  printf 'cargo-builds: %s holds %s of the disk for the %s its filesystem uses, %s\n' \
    "$1" "$2" "$3" "and is left as it was: $4" >&2
}

# The loop device IMAGE is attached to whole, from its first byte to its
# last, or nothing where it's attached to none: one over a part of the
# file isn't this filesystem. It fails where losetup can't say, by its
# own return, since a substitution's shell doesn't end at a failure, so
# no failure reads as none.
attached_to() {
  local listing loop offset limit
  listing=$(losetup -n -O NAME,OFFSET,SIZELIMIT -j "$1") || return
  while read -r loop offset limit; do
    if [ "$offset" = 0 ] && [ "$limit" = 0 ]; then
      echo "$loop"
      return
    fi
  done <<<"$listing"
}

# Lets go of the loop device LOOP and waits for udev to have read it,
# since the device stays attached while udev's reading of it is open, and
# the copy passes by an image still attached. One that anything else has
# open, as a filesystem mounted on it does, stays attached until that
# closes it.
let_loose() {
  losetup -d "$1" || true
  udevadm settle --timeout=10 || true
}

# What a look found: the loop device something has open over the image,
# through which its folder is now mounted, and the last device that went
# when it was let go, nothing having had it open. And the device a
# let-go's own unmounting left attached, which its attaching lets go as
# a matter of course.
through=""
loosed=""
ours=""

# Looks for a filesystem of IMAGE's that may be live though FOLDER is
# unmounted: under a container's own mount of it, under a mount let go
# lazily while a build held it, in a namespace no process is in. No table
# of mounts names them all, so the kernel is asked: each device over the
# image is let go, and one nothing has open goes, as one a failed mount
# left does. One that stays is open somewhere, so FOLDER is mounted
# through it: a check of its file, or a second device, would give one
# filesystem two writers.
#
# A device let go while open lets go of its file by itself as its last
# opener closes it. So one that stayed and then can't be mounted is asked
# after again: gone, it had nothing live on it after all, and the look
# goes on; still there, the verb fails rather than guess. And its name
# may be another file's by the time it's mounted, so what was mounted is
# asked after too, the mount now holding it: no longer the image's, it's
# unmounted and the look goes on.
look() {
  local image=$1 folder=$2 open asked="" again
  through=""
  loosed=""
  while :; do
    open=$(attached_to "$image")
    if [ "$open" != "$asked" ]; then
      if [ -n "$asked" ]; then
        loosed=$asked
      fi
      if [ -z "$open" ]; then
        return 0
      fi
      let_loose "$open"
      asked=$open
      continue
    fi
    if [ -z "$open" ]; then
      return 0
    fi
    if mount -o noatime,discard "$open" "$folder"; then
      again=$(attached_to "$image")
      if [ "$again" = "$open" ]; then
        through=$open
        return 0
      fi
      umount "$folder"
      asked=""
      continue
    fi
    again=$(attached_to "$image")
    if [ "$again" = "$open" ]; then
      printf 'cargo-builds: %s is open elsewhere through %s, %s %s\n' "$image" "$open" \
        "which couldn't be mounted at" "$folder" >&2
      return 1
    fi
  done
}

# Whether IMAGE, holding HELD bytes of a Btrfs disk for the USED its
# filesystem uses, is to be copied afresh, said as yes or no: yes where
# it holds over a sixteenth of its size more than it uses, uses a quarter
# of its size or less, no copy failed in the last week, and the disk has
# twice what it uses free, since the copy stands beside the image until
# it's whole. One rule, so a mounted image is never unmounted for a copy
# the attaching then declines. Why not is said where it's worth a line.
# Any MARK after USED puts it off a week from when it was last written,
# as a failed copy's does: a let-go's own, which a start never reads, so
# a let-go put off never puts off a start's copy.
wanted() {
  local image=$1 held=$2 used=$3 disk mark young recent="" size holds uses most blocks block
  shift 3
  disk=$(dirname "$image")
  for mark in "$image.left" "$@"; do
    young=$(find "$mark" -mtime -7 2>/dev/null) || young=""
    recent=$recent$young
  done
  size=$(stat -c %s "$image") || size=0
  # A filesystem that uses nothing is one that couldn't be read.
  if [ -n "$recent" ] || [ "$used" -le 0 ] || [ $((held - used)) -le $((size / 16)) ]; then
    echo no
    return
  fi
  holds=$(numfmt --to=iec "$held") || holds=$held
  uses=$(numfmt --to=iec "$used") || uses=$used
  if [ "$used" -gt $((size / 4)) ]; then
    most=$(numfmt --to=iec $((size / 4))) || most=$((size / 4))
    printf 'cargo-builds: %s holds %s of the disk for the %s its filesystem uses, %s %s\n' \
      "$image" "$holds" "$uses" "and is copied afresh once it uses under" "$most" >&2
    echo no
    return
  fi
  blocks=$(stat -f -c %a "$disk") || blocks=0
  block=$(stat -f -c %S "$disk") || block=0
  if [ $((blocks * block)) -le $((used * 2)) ]; then
    left "$image" "$holds" "$uses" "the disk hasn't twice that free for a copy"
    echo no
    return
  fi
  echo yes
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
# minutes, and one using more waits until its builds are collected. Only
# an image attached nowhere is copied, so no build writes while it is.
# Whatever fails leaves the image as it was and the start to carry on,
# and is tried again a week on rather than at each start.
let_go() {
  local image=$1 disk kind attached held used size holds uses copy why status=0
  disk=$(dirname "$image")
  kind=$(stat -f -c %T "$disk") || return 0
  if [ "$kind" != btrfs ]; then
    return 0
  fi
  # Any device over the file, a part of it too; where losetup can't say,
  # the image is left as it was.
  attached=$(losetup -j "$image") || return 0
  if [ -n "$attached" ]; then
    printf 'cargo-builds: %s is still attached, so it is left as it was: %s\n' \
      "$image" "$attached" >&2
    return 0
  fi
  # What a copy cut short left, which holds as much again until it goes.
  if ! why=$(rm -f -- "$image.new" 2>&1); then
    touch "$image.left" || true
    printf 'cargo-builds: %s, left by a copy cut short, %s: %s\n' \
      "$image.new" "can't be removed, so the image is left as it was" "$why" >&2
    return 0
  fi
  sync -f "$disk" || return 0
  held=$(held_on_disk "$image")
  used=$(used_inside "$image")
  copy=$(wanted "$image" "$held" "$used")
  if [ "$copy" != yes ]; then
    return 0
  fi
  size=$(stat -c %s "$image") || return 0
  holds=$(numfmt --to=iec "$held") || return 0
  uses=$(numfmt --to=iec "$used") || return 0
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
  # image takes the copy's place only once e2fsck finds no fault in it,
  # and by this shell's own hand: one ended while the copy is made, whose
  # folder is then mounted as it was, leaves a copy that takes no place.
  if why=$({
    (umask 077 && touch "$image.new") && chattr +C "$image.new" &&
      chmod --reference="$image" "$image.new" &&
      chown --reference="$image" "$image.new" &&
      timeout 300 e2image -ra "$image" "$image.new" &&
      truncate -s "$size" "$image.new" &&
      e2fsck -fn "$image.new" &&
      sync "$image.new"
  } 2>&1) && why=$(mv "$image.new" "$image" 2>&1); then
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
  # An image still attached while its folder is unmounted has a filesystem
  # that may be live, so it's looked for before the file is touched.
  through=""
  loosed=""
  if [ -e "$image" ] && ! mountpoint -q "$folder"; then
    look "$image" "$folder"
  fi
  if [ -n "$through" ]; then
    printf 'cargo-builds: %s is open elsewhere while unmounted, %s, %s %s\n' "$image" \
      "as under a mount of its own" "so it's mounted as it is, through" "$through" >&2
  elif [ -n "$loosed" ] && [ "$loosed" != "$ours" ]; then
    printf 'cargo-builds: %s was attached to %s, which nothing had open, %s\n' "$image" \
      "$loosed" "so the device was let go" >&2
  fi
  # A machine stopped mid-build leaves the image as a crash would. What it
  # holds is only cache, so one past repairing is made again.
  if [ -e "$image" ] && ! mountpoint -q "$folder" && ! sound "$image"; then
    rm -f "$image"
  fi
  # Root's alone, as each account's folder in it is that account's: the
  # file holds every account's builds, and read raw it would show them to
  # any other. An image made before this keeps the mode it was made with
  # until it's attached, and one already root's alone is written nothing,
  # so a disk too full to take a write still mounts it, as it does one
  # it couldn't narrow, saying so.
  local mode=600
  if [ -e "$image" ]; then
    mode=$(stat -c %a "$image")
  fi
  if [ "$mode" != 600 ]; then
    chmod 0600 "$image" ||
      echo "cargo-builds: $image couldn't be made root's alone, and is mounted as it is" >&2
  fi
  if [ -e "$image" ] && ! mountpoint -q "$folder"; then
    let_go "$image"
  fi
  if [ ! -e "$image" ]; then
    # Copy-on-write is turned off while the file is still empty, the only
    # time Btrfs lets it be, so a block the filesystem inside writes over is
    # written in place. Other filesystems never copy on write. Root's alone
    # from its making, so no account opens it before it's narrowed.
    rm -f -- "$image.new"
    (umask 077 && touch "$image.new")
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
  local folder=$1 loop file now
  if mountpoint -q "$folder"; then
    loop=$(findmnt -n -o SOURCE --target "$folder")
    file=$(losetup -n -O BACK-FILE "$loop") || file=""
    umount "$folder"
    # A device a look found open elsewhere lets go of its file by itself
    # as the last of its openers closes it, which the unmounting may have
    # been, and its name may be another file's a moment on. So it's let
    # go only while it still names the file it did, and one gone between
    # the asking and the letting go fails no stop.
    now=$(losetup -n -O BACK-FILE "$loop" 2>/dev/null) || now=""
    if [ -n "$file" ] && [ "$now" = "$file" ]; then
      losetup -d "$loop" || true
    fi
  fi
}

# The file of the KIND named that the program keeps for FOLDER in /run,
# which root alone writes, a disk too full to take a write still takes,
# and a reboot clears: the lock its verbs take, and the note a let-go
# leaves while the folder is unmounted.
beside() {
  local folder=$1
  echo "/run/cargo-builds${folder//\//-}.$2"
}

# The image and folder a let-go has unmounted and not yet mounted again.
unmounted=()

# Mounts the folder a let-go unmounted, where it ends before it has, as
# when a step of attaching fails or the unit is stopped: through the loop
# device a look finds open over the image, or a new one, as it was, and
# without the copy it was making. Its note stays where that fails, for
# the next let-go to attach it.
#
# Nothing the let-go started is still at work on the image by then: a
# signal that ends the let-go is taken only once the step under way has
# ended (ended_by), so the folder is never mounted under a check or a
# copy still writing, and an unmounting begun has landed or failed. A
# signal that comes as this mends is passed by, so the mending isn't cut
# short with the folder bare.
back() {
  local image=${unmounted[0]} folder=${unmounted[1]} loop note
  trap '' HUP INT TERM
  if ! mountpoint -q "$folder"; then
    look "$image" "$folder"
    if [ -z "$through" ]; then
      loop=$(losetup --find --show --direct-io=on "$image")
      mount -o noatime,discard "$loop" "$folder"
    fi
    printf 'cargo-builds: %s is mounted again as it was, its let-go having ended early\n' \
      "$folder" >&2
  fi
  # What the copy left, which the next attaching clears where this can't.
  rm -f -- "$image.new" || true
  note=$(beside "$folder" unmounted)
  rm -f -- "$note"
}

# Ends the let-go as the signal numbered would have, once the step under
# way has ended: bash takes a trapped signal only between its commands,
# so the unmounting, a check or the copy's making is never left running
# under the folder mounted again. A unit's stop signals every step too,
# so each ends at once; one signalled alone waits out its step, a copy's
# five minutes at most.
ended_by() {
  exit $((128 + $1))
}

# Copies a mounted image afresh where nothing holds its folder: a start
# copies one, but a machine that stays up for weeks has none, and holes
# punched as builds are deleted leave runs the disk keeps whole. It
# unmounts the folder, which fails while a build or anything else holds
# it, leaving all as it was, and attaches it again, where the copy is
# made. Meanwhile the folder is the bare one underneath, root's, so a
# build begun in those seconds fails to make its own in it, where one
# begun before holds the mount and stops the unmounting. So its unit asks
# by night, which the script holds to itself, from 01:00 to 06:00, since
# a laptop asleep at the timer's hour fires it on waking, when it says
# what it would copy and waits; and it's asked only of an image the
# attaching will copy, by the same rule (wanted).
#
# A let-go that ends with the folder unmounted, as when it's killed,
# leaves a note, and the next one, at any hour, attaches the folder
# again. One whose unmounting leaves the filesystem open elsewhere, as
# under a container's own mount of it, has the attaching mount it back
# through the same loop device. That, or any attaching that copied
# nothing, puts the next let-go off a week, by a mark of its own.
idle() {
  local night=$1
  shift
  local image=$1 folder=$3 note disk kind held used copy loop why before after hour holds uses
  note=$(beside "$folder" unmounted)
  if ! mountpoint -q "$folder"; then
    if [ -e "$note" ]; then
      printf 'cargo-builds: %s was left unmounted by a let-go that ended early, %s\n' \
        "$folder" "so it is attached again" >&2
      attach "$@"
      rm -f -- "$note"
    fi
    return 0
  fi
  rm -f -- "$note"
  if [ ! -e "$image" ]; then
    return 0
  fi
  disk=$(dirname "$image")
  kind=$(stat -f -c %T "$disk") || return 0
  if [ "$kind" != btrfs ]; then
    return 0
  fi
  sync -f "$folder" || return 0
  sync -f "$disk" || return 0
  held=$(held_on_disk "$image")
  used=$(used_mounted "$image" "$folder")
  copy=$(wanted "$image" "$held" "$used" "$image.put-off")
  if [ "$copy" != yes ]; then
    return 0
  fi
  if [ "$night" = by-night ]; then
    hour=$(date +%-H)
    if [ "$hour" -lt 1 ] || [ "$hour" -ge 6 ]; then
      holds=$(numfmt --to=iec "$held") || holds=$held
      uses=$(numfmt --to=iec "$used") || uses=$used
      left "$image" "$holds" "$uses" \
        "it's copied afresh only from 01:00 to 06:00, with the machine awake"
      return 0
    fi
  fi
  before=$(stat -c %i "$image") || return 0
  ours=$(findmnt -n -o SOURCE --target "$folder") || ours=""
  # From before the unmounting, so one ended as it unmounts is mended too.
  touch "$note"
  unmounted=("$image" "$folder")
  trap back EXIT
  trap 'ended_by 1' HUP
  trap 'ended_by 2' INT
  trap 'ended_by 15' TERM
  if ! why=$(umount "$folder" 2>&1); then
    trap - EXIT HUP INT TERM
    rm -f -- "$note"
    printf 'cargo-builds: %s is left mounted, and its image as it was: %s\n' "$folder" "$why"
    return 0
  fi
  # The attaching lets go of the device the folder was mounted through,
  # by the image it's attached to, not the name it had: one a look found
  # open elsewhere may have let go of its file by itself as the folder was
  # unmounted, and that name be another file's by now. The name is kept
  # only so the attaching doesn't say of it what it says of a device a
  # failed mount left.
  attach "$@"
  after=$(stat -c %i "$image") || after=$before
  if [ "$after" = "$before" ]; then
    touch "$image.put-off" || true
    printf 'cargo-builds: %s was unmounted and not copied, %s\n' \
      "$image" "so it is not asked again for a week" >&2
  else
    rm -f -- "$image.put-off" || true
  fi
  trap - EXIT HUP INT TERM
  rm -f -- "$note"
}

# One at a time, by a lock in /run that root alone opens: a switch's
# reload arriving while an image is copied would otherwise clear the copy
# away as one cut short. A verb that finds another at work says it waits,
# for SECONDS at most, a copy's fifteen minutes unless it's told, and then
# ends 75 rather than hang a switch for good. A detach is told a minute,
# under the minute and a half its unit's stop is given, so a shutdown
# behind a copy ends by its own word.
alone() {
  local wait=${2-900} file lock mask
  file=$(beside "$1" lock)
  mask=$(umask)
  umask 077
  exec {lock}>>"$file"
  umask "$mask"
  if ! flock -n "$lock"; then
    echo "cargo-builds: waits for another of its verbs to end, $wait seconds at most" >&2
    if ! flock -w "$wait" "$lock"; then
      echo "cargo-builds: another of its verbs still holds $file after $wait seconds" >&2
      exit 75
    fi
  fi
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
  again, where nothing holds FOLDER, and with --by-night
  only from 01:00 to 06:00. Its units run all three.

EXAMPLES
  cargo-builds attach /var/cache/cargo-builds.img 96G \
    /var/cache/cargo-builds jitsusama:users
  cargo-builds let-go /var/cache/cargo-builds.img 96G \
    /var/cache/cargo-builds jitsusama:users
  cargo-builds detach /var/cache/cargo-builds

EXIT
  0   attached or detached, or left as it was, saying why
  64  asked wrongly
  75  another of its verbs kept its lock past its wait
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
    night=any-hour
    if [ "${1-}" = --by-night ]; then
      night=by-night
      shift
    fi
    asked 3 $#
    alone "$3"
    idle "$night" "$@"
    ;;
  detach)
    shift
    asked 1 $#
    alone "$1" 60
    detach "$@"
    ;;
  *) asked 1 0 ;;
esac
