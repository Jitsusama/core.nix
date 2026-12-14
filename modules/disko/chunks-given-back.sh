# shellcheck shell=bash # writeShellApplication gives it bash.
# Gives Btrfs back room it can put metadata in, and gives the disk back
# the room metadata holds empty. Btrfs hands the disk out in chunks, each
# for data or for metadata, and a data chunk emptied by deletes stays a
# data chunk. Once every byte is in some chunk, metadata can't grow, and
# writes fail as the disk being full with many gigabytes free inside data
# chunks, after stalling as Btrfs hunts for room. So, while less than a
# tenth of the disk (at most 50 GiB) is in no chunk, this balances the
# emptiest data chunks, a step fuller each time, until enough is free or
# the chunks left are half full.
#
# A step moves ten chunks at the most, four of metadata, and a fullness
# is gone over again while its step moved as many as it may and left
# more room than there was: so balancing stops within a step of enough,
# where a whole fullness at once rewrote every chunk it found, and each
# step says the chunks it moved and the room it left. A step that moved
# its most and left no more room, as one chunk moved into a new one
# does, is passed for the next fullness, so no fullness is gone over
# for ever. A finished step whose words give no count is said, once,
# and taken to have moved its most, so its fullness is gone over while
# it gives more room, as each was before steps were counted.
#
# A metadata step's count is of the system chunks it balanced too,
# which btrfs balances under the metadata's filter: where they are
# emptier than the step's fullness one of the count is taken as theirs,
# so a step that moved its most of metadata chunks and theirs is known
# from one that ran out a chunk short.
#
# A metadata chunk emptied by deletes stays a metadata chunk too, and the
# room it holds empty is counted as used, by df as by anything that asks
# the disk how full it is: on 9 December a laptop that had held builds of
# millions of files kept 48 GiB of metadata chunks for 21.7 GiB of
# metadata, twice over as Btrfs keeps two copies, so 52 GiB of a 953 GiB
# disk read as used and held nothing. The kernel packs them only once
# under 10 GiB is in no chunk. So, on a night with enough in no chunk,
# while metadata chunks hold empty more than half of what's in them, and
# more than 8 GiB, this balances the emptiest of them, a step fuller each
# time, until a quarter of what's in them, 4 GiB at least, is empty or
# the chunks left are 70% full. Only with enough in no chunk, since the
# packed chunks are written there first, and since metadata packed tight
# grows into that room. A night short of it balances data alone, and
# one with enough whose metadata chunks hold empty no more than that
# says in one line what it judged by, to a tenth of a GiB: what they
# hold empty, the metadata beside it, what they may hold, the room in
# no chunk and the room wanted. The
# half and its 8 GiB, and the quarter and its 4, are what a unit that
# says nothing packs by: CHUNKS_GIVEN_BACK_PACKED_OVER and
# CHUNKS_GIVEN_BACK_PACKED_TO each name a percentage and GiB of their
# own, as "50 8" and "25 4", for a machine whose drive would sooner be
# written less, or hold less empty. A night that packs says what the
# device it is mounted from was written during its steps, as the
# kernel counts its sectors, beside what the chunks take less: packing
# moves metadata, so what it hands back is paid for in writes, and what
# systemd counts for the unit leaves out those the kernel makes for it.
# A wait for someone between steps is none of that cost. Each step
# whose chunks were read after it says the same of itself, in MiB, so
# what a GiB handed back costs in writes is known for each fullness:
# on 13 December a laptop's night was written 67 GiB to hand back
# 5 GiB a copy.
#
# The fuller a chunk, the more of it is moved to free what it holds
# empty. So a unit may name, as CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER,
# the GiB in no chunk under which the chunks over 40% full are packed
# too: with that much or more in no chunk a night packs only the
# chunks up to 40% full, since a disk with room to spare gains little
# from what the fuller ones hand back for their writes. It is judged
# as each step of chunks up to 40% full is about to start, one run
# again as much as its first run, by the room read again after any
# wait for someone, which may be hours of their writes, and after
# any step, which hands what it empties back into no chunk; the
# night says which way it went, and again where a later judging
# differs. Once a step of chunks over 40% full has begun it is
# judged no more, and the night packs on towards 70%. Every night,
# its unit naming a room or none, reads the room again after each
# step, whichever the next, and holds it to what packing wants in
# no chunk as it holds one read after a wait: with less, the night
# says so and goes to the data chunks. A rule kept only where a
# reading happened to be made would end the same disk's night two
# ways, packed on or sent to the data chunks, by whether its unit
# names a room and which step came next, and the read costs a
# second. So a room no
# larger than packing itself wants, a tenth of the disk and 50 GiB
# at the most, never packs the fuller chunks, as 0 never does, which
# the night says of such a room. A disk that stops at 40% may be
# left chunks that hold empty more than begins packing, so the next
# night begins again and finds little to move: that is how such a
# disk rests. A unit that names none judges no step by the room
# and packs up to 70% full while what packing wants is in no chunk.
# A night sent to the data chunks packs no more: they end it once
# what packing wants is in no chunk again, and the next night packs
# on from there. So a disk that rests just above what packing wants
# may be packed a step a night, where a night that read nothing
# after a step packed it to 70% in one: slow and safe, the data
# chunks having such a disk first, and a way back to packing in
# the same night would be a state no night has run.
#
#   chunks-given-back MOUNT   MOUNT a Btrfs file system's mount point
#
# It balances only from 01:00 to 06:00, since a laptop asleep at night
# fires its timer as it wakes and a switch can fire it at any hour: it
# starts no step outside those hours, and a step still running at 06:00
# is ended: btrfs balance start sets no handler for timeout's signals,
# so they kill it, and the kernel cancels a balance whose process is
# dying. A step that fails, or is killed by something else before 06:00,
# is said and the next is tried, since a fuller step can find room an
# emptier one didn't. Not after a step of packing's that left under
# what packing wants in no chunk: the night goes to the data chunks
# then, and once they are done it ends failed, saying which step,
# where that step failed otherwise than for want of room or was
# killed, since no fuller one was tried after it and a failed balance
# nobody is told of is the worse cost. One that failed for want of
# room is what the data chunks are for, and is known by btrfs's own
# words for it, asked for in the C locale. A night left short only because the data chunks
# are full, as the half-full step running out of chunks or failing for
# want of room shows, or because 06:00 came, says so and ends well, and
# so does one whose half-full step moved as many as it might and left
# no more room, which says chunks as full may be left: each is a state
# it was built to meet, which deleting files or the next night answers,
# and failing for it marked the unit failed every such night for nothing
# it could mend. Metadata chunks packed as far as their last step goes
# end well the same way.
#
# A night that ends with under a fifth of the room wanted in no chunk,
# as it last read it, ends as it otherwise would and says the room and
# the fifth, at error priority where a journal hears it, since a disk
# that short fails writes as full while df shows room. It keeps them,
# with the second the night ended, in the file short of the folder its
# unit names, whole or not at all and before it says them, for whoever
# reads the machine's disk: a night that ends with the fifth or more
# removes it, and a start that read no room, as one outside the hours,
# leaves it. On the disk, since the word must outlast a restart: the
# night makes the folder as it first keeps a word (nixos.nix says why
# systemd isn't asked to), and where the disk takes no new file it
# says so. It doesn't end failed for being short: a switch that finds
# any unit failed as it ends exits 4, which an update takes for its
# own switch failing and goes back from, so a failed night would undo
# every switch until a better one; and the failed mark is gone at the
# unit's next start, by day as by night, with the disk as short.
#
# It balances only while nobody is at the machine: on 10 December a
# night's packing, thirteen minutes of it, held a browser's drawing up
# to 5.8 seconds of every ten while it ran. Someone is there while an
# account's mark is up, which its watcher keeps from a key or touch
# until two minutes without one, and for as long as a video or a call
# keeps the screen by Wayland's inhibitor (../swayidle/away.sh). So it
# starts no step while a mark is up, asking again each half minute and
# saying as each wait begins and ends, and a step under way is ended, as 06:00
# ends one, within two seconds of the mark coming up, and run again
# once it is gone. A night someone is there until 06:00 says so and
# ends well. A machine with no watcher has no mark, and nobody at it.
# A night that met an account's folder it couldn't look in for a mark
# takes someone to be there, and ends failed however it went: that is
# its unit's setup at fault, which a night ending well would hide.
#
# The mark alone, and not the unlocked session a followed switch waits
# on too (../update-to-main/someone-is-here.sh): a switch restarts what
# someone reading looks at, where a balance holds only what is written
# or drawn anew, and ends at their next key. So someone reading with
# hands off two minutes is taken as gone, and a screen kept awake all
# night doesn't keep the disk from ever being mended. What a mark that
# never comes down costs is said each night, with what is in no chunk.
#
# Under a fifth of the room wanted in no chunk (10 GiB of 50), data
# chunks are balanced with someone there all the same, since metadata
# out of room fails every write: a chunk a step, ten seconds between
# steps, until a GiB past that fifth is in no chunk, so a disk at the
# fifth doesn't begin and end by turns, and the rest waits for them to
# go. Such a step is ended at 06:00 only. A night that did so says
# what was in no chunk as it began and after. Metadata chunks are
# packed only with nobody there, whatever is in no chunk, and a wait
# of theirs ends for the data chunks once the room falls under the
# fifth.
#
# CHUNKS_GIVEN_BACK_RUNTIME names the folder of the accounts' runtime
# folders, /run/user unless its check says another, and
# RUNTIME_DIRECTORY the folder a step's words are kept in, as its unit
# sets it, /run by hand, and CHUNKS_GIVEN_BACK_STATE the folder the
# word of a night that ended short is kept in, as its unit names it,
# and none by hand. CHUNKS_GIVEN_BACK_MOUNTS and CHUNKS_GIVEN_BACK_BLOCKS
# name where the mount's device and its sectors written are read, the
# kernel's own unless its check says others. Its help and failures
# take the shape every command of ours does (docs/commands.md), by hand.
#
# Long because it is one script, which its unit runs whole, and a third
# of its lines are the reasons for what it does, said beside the lines
# they explain.
set -euo pipefail

case "${1:-}" in
-h | --help)
  cat << 'EOF'
chunks-given-back  give Btrfs room for its metadata

  Balances the emptiest data chunks until a tenth of
  the disk, at most 50 GiB, is in no chunk, or the
  chunks left are half full. With that much in no
  chunk, packs metadata chunks that hold empty more
  than half of what's in them, and more than 8 GiB,
  until a quarter of it, 4 GiB at least, is empty
  (CHUNKS_GIVEN_BACK_PACKED_OVER and _TO name another
  percentage and GiB each, as "50 8" and "25 4") or
  the chunks left are 70% full, or 40% full with as
  many GiB in no chunk as
  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER names. Only
  from 01:00 to 06:00, and only while nobody is at
  the machine, but data chunks a chunk at a time
  once under a fifth of that room is in no chunk.

EXAMPLES
  chunks-given-back /

EXIT
  0   enough room, outside the night's hours, 06:00
      came, someone was at the machine until it,
      short only for full data chunks, or metadata
      packed as far as it goes
  1   no step finished, the last one was killed or
      failed for anything but room before 06:00, or
      an account's folder couldn't be looked in
  65  btrfs's usage couldn't be read
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 1 ]; then
  printf '%s\n' "chunks-given-back takes the mount point" \
    "  try  chunks-given-back /" >&2
  exit 64
fi

mount=$1
runtime=${CHUNKS_GIVEN_BACK_RUNTIME:-/run/user}

# Over how much empty metadata chunks are packed, and down to how
# much: each a percentage of the metadata in them, and GiB at the
# least. Four digits of a percentage, so a product of it and the
# bytes of metadata stays a number bash holds. Refused where packing
# would stop at no less than it begins over, on a disk of any size:
# such a night packs a step each time and hands back nothing for it.
# One named as nothing is refused as any other that isn't two numbers,
# and one with a line after its numbers, which a read takes none of.
read -r over_percent over_gib over_more <<<"${CHUNKS_GIVEN_BACK_PACKED_OVER-50 8}" || true
read -r to_percent to_gib to_more <<<"${CHUNKS_GIVEN_BACK_PACKED_TO-25 4}" || true
# What a refusal says to try: both, as they are with neither named,
# and the mount as it was given where that is plain. Any other is put
# in single quotes, a quote or a backslash of its own escaped outside
# them, so the line pasted into bash, zsh, dash or fish reads back
# whole and runs nothing; and one a line can't hold as it was given,
# with a byte past the letters and marks every terminal draws one cell
# wide, a run of blanks or nothing at all, leaves no line to try. All
# of it is read byte by byte, whatever the locale, where a range of
# letters would take in another alphabet's. The line is left in try,
# since a function's own answer asked in a condition would hide a
# failure inside it, and the mount as the line names it in named, for
# a refusal that says another line.
try=()
named=""
tried() {
  local LC_ALL=C at char
  if [[ -z $1 || $1 == *[![:print:]]* || $1 == *"  "* ]]; then
    return
  fi
  if [[ $1 =~ ^[A-Za-z0-9_./-]+$ ]]; then
    named=$1
  else
    for ((at = 0; at < ${#1}; at++)); do
      char=${1:at:1}
      case "$char" in
      "'") named+="'\\''" ;;
      "\\") named+="'\\\\'" ;;
      *) named+=$char ;;
      esac
    done
    named="'$named'"
  fi
  try=("  try  CHUNKS_GIVEN_BACK_PACKED_OVER=\"50 8\" CHUNKS_GIVEN_BACK_PACKED_TO=\"25 4\"")
  try[0]+=" chunks-given-back $named"
}
tried "$mount"
# Each of the two that isn't a percentage and GiB is added to wrong, a
# line of its own, by its name with what it was read as and what is
# taken, so a refusal found in a journal says which the unit misnamed
# and what the script saw, a number too long or led by a zero too.
# The value is said on one line whatever it holds: as it is between
# single quotes where every byte is one a terminal draws and none is
# a quote or a backslash, and else as bash escapes it; its first 40
# bytes, with how many more there were, where it is longer: left in
# shown and rest, for whichever refusal says a value.
wrong=()
shown=""
rest=""
said_as() {
  local LC_ALL=C value=$1
  rest=""
  if [ "${#value}" -gt 40 ]; then
    rest=" and $((${#value} - 40)) bytes more"
    if [ "${#value}" -eq 41 ]; then
      rest=" and 1 byte more"
    fi
    value=${value:0:40}
  fi
  if [[ $value == *[![:print:]]* || $value == *"'"* || $value == *"\\"* ]]; then
    printf -v shown '%q' "$value"
  else
    shown="'$value'"
  fi
}
misnamed() {
  local LC_ALL=C name=$1 value=$2 percent=$3 gib=$4 more=$5
  if [[ $percent =~ ^(0|[1-9][0-9]{0,3})$ && $gib =~ ^(0|[1-9][0-9]{0,5})$ &&
    -z $more && $value != *$'\n'* ]]; then
    return
  fi
  said_as "$value"
  wrong+=("  $name was $shown$rest, not a percentage up to 9999 and GiB up to 999999")
  wrong[-1]+=", each written with no zero before it"
}
misnamed CHUNKS_GIVEN_BACK_PACKED_OVER "${CHUNKS_GIVEN_BACK_PACKED_OVER-50 8}" \
  "$over_percent" "$over_gib" "$over_more"
misnamed CHUNKS_GIVEN_BACK_PACKED_TO "${CHUNKS_GIVEN_BACK_PACKED_TO-25 4}" \
  "$to_percent" "$to_gib" "$to_more"
if [ "${#wrong[@]}" -gt 0 ]; then
  printf '%s\n' "chunks-given-back packs by a percentage and GiB, two whole numbers each" \
    "${wrong[@]}" "${try[@]}" >&2
  exit 64
fi
if [ "$to_percent" -ge "$over_percent" ] || [ "$to_gib" -ge "$over_gib" ]; then
  printf '%s\n' "chunks-given-back packs down to less than it packs over, in both numbers" \
    "  it was named over $over_percent% and $over_gib GiB, down to $to_percent% and $to_gib GiB" \
    "${try[@]}" >&2
  exit 64
fi
# Under how many GiB in no chunk the metadata chunks over 40% full are
# packed too, where the unit names it: one whole number, each digit
# named so no locale reads another alphabet's as one. Named as
# nothing it is refused as a word is, since a unit that means none
# names none. The line to try names one, where a line holds the mount.
fuller_under=""
if [ -n "${CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER+named}" ]; then
  fuller_under=$CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER
  if [[ -z $fuller_under || $fuller_under == *[!0123456789]* || $fuller_under == 0?* ||
    ${#fuller_under} -gt 6 ]]; then
    said_as "$fuller_under"
    if [ "${#try[@]}" -gt 0 ]; then
      try=("  try  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 chunks-given-back $named")
    fi
    printf '%s\n' \
      "chunks-given-back packs the fuller metadata chunks under a whole number of GiB in no chunk" \
      "  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER was $shown$rest, not GiB up to 999999, written" \
      "  with no zero before it" "${try[@]}" >&2
    exit 64
  fi
fi

# What a step's btrfs says, kept in a file since the step runs beside
# the asking that may end it: in memory, under /run, since a disk this
# is run to mend may take no new file, and made as the first step
# begins, so a run that balances nothing makes none. A script that ends
# with a step under way ends the step with it, by the signal 06:00 ends
# one with: left to run, it would yield to nobody. Only a step bash
# still holds as running is signalled, never a number it has let go.
# A night that met a folder it couldn't look in ends failed and says
# so, however it ended otherwise, and so does one whose packing gave
# way to the data chunks after a step that failed. One that ends with under the floor
# in no chunk, by its last reading, keeps the word and then says so,
# and one that ends with the floor or more forgets it; neither changes
# how the night ends, nor can what the trap says, and one that read no
# room does neither. A line opens with a priority only where standard
# error is the journal's own stream, as JOURNAL_STREAM names it by
# device and inode: a night run by hand from a unit's terminal inherits
# the name and not the stream. A step under way is ended first, and
# the word is kept or forgotten next: it hangs on nothing a dying
# step changes, and it must outlast a script killed in the wait that
# follows. A step of packing's is then waited for before anything is
# said, so what the device was written is read once the step writes
# no more: it may write on until it dies. Nothing here bounds that,
# since timeout, which is what the script waits for, stays until the
# step is gone. The signal is fatal to btrfs, so the step dies where
# the kernel next looks whether to cancel its balance, and a unit
# being stopped is killed once systemd's time to stop it is up, the
# wait's own line the last it says.
# A data step is not waited for, since no count is read around one.
# The wait says itself first, since a hand at a terminal would take it
# for a hang and a unit killed in it would leave no word of why. What
# a step said is taken away before it: the step holds the file open,
# nothing here reads it again, and a night killed in the wait would
# leave it by hand. A second signal that comes in the wait ends the
# wait and nothing else, and one that comes before it ends nothing:
# left to end bash, it would end it part way through these words.
# A wait so cut short is said beside what was written, the step
# writing on past the figure. The line and the wait are for a step
# that runs as the night ends, asked of bash before the step is
# signalled: a night that started no btrfs, or whose step is gone
# already, waits for nothing and says nothing of a wait. An
# interrupt ends the night by words of its own, set before these:
# bash itself heeds one only where the program it runs died of it
# too, as at a terminal, and one sent to the night alone was seen to
# end nothing, the wait neither. After a stop's signal or a hang-up
# ended the night, though, an interrupt was seen to end the wait in
# four runs of five and not in the fifth, as bash stood when the
# first came; a second of those two ended it every time. All in the
# trap's own words, since a function a trap names is taken by its
# lint (shellcheck) for one never called.
gib=$((1024 * 1024 * 1024))
mib=$((1024 * 1024))
heard=""
unseen=0
unseen_said="an account's folder couldn't be looked in for a mark, so the night"
unseen_said+=" ends failed: its unit must see every account's folder"
unpacked=""
floor=""
free=""
ended=0
lost=""
short=0
under_way=""
hurried=0
state=${CHUNKS_GIVEN_BACK_STATE:-}
mounts=${CHUNKS_GIVEN_BACK_MOUNTS:-/proc/self/mountinfo}
blocks=${CHUNKS_GIVEN_BACK_BLOCKS:-/sys/class/block}
written=""
packing=0
stepping=0
started=0
unread=0
wrote=0
step_wrote=""
from=""
took=""
sectors=""
priority=""
stream=$(stat -Lc %d:%i "/proc/$$/fd/2" 2>/dev/null || true)
if [ -n "$stream" ] && [ "$stream" = "${JOURNAL_STREAM:-}" ]; then
  priority="<3>"
fi
trap 'exit 130' INT
trap 'trap : TERM INT HUP
  under_way=$(jobs -pr 2>/dev/null) || under_way=""
  kill -TERM %% 2>/dev/null || true
  if [ -n "$floor" ] && [ -n "$free" ] && [ "$free" -lt "$floor" ]; then
    short=1
    if [ -n "$state" ]; then
      ended=$(date +%s) || ended=0
      [[ $ended =~ ^[0-9]+$ ]] || ended=0
      if ! {
        mkdir -p "$state" &&
          printf "{\"ended\":%s,\"free\":%s,\"floor\":%s}\n" "$ended" "$free" "$floor" \
            >"$state/short.new" && mv -fT "$state/short.new" "$state/short"
      } 2>/dev/null; then
        rm -f "$state/short.new" 2>/dev/null || true
        lost="${priority}that couldn'\''t be kept in $state/short, so only these words hold it"
      fi
    fi
  elif [ -n "$floor" ] && [ -n "$free" ] && [ -n "$state" ]; then
    rm -f "$state/short" 2>/dev/null ||
      lost="${priority}the word of an earlier night couldn'\''t be removed from $state/short"
  fi
  rm -f "$heard"
  if [ "$stepping" -eq 1 ] && [ -n "$under_way" ]; then
    echo "the night was ended with a step of packing under way, and waits for the step" \
      "to die so that what it writes until then is counted; signalled again, it" \
      "waits no longer" >&2 || true
    wait 2>/dev/null || hurried=1
  fi
  say_under || true
  say_written || true
  if [ "$short" -eq 1 ]; then
    echo "$priority$((free / gib)).$((free * 10 / gib % 10)) GiB was in no chunk" \
      "when the night last read it, under the $((floor / gib)).$((floor * 10 / gib % 10)) GiB" \
      "that can'\''t wait: the disk is short of room in no chunk" >&2 || true
  fi
  [ -z "$lost" ] || echo "$lost" >&2 || true
  if [ -n "$unpacked" ]; then
    echo "$unpacked, and packing gave way to the data chunks before a fuller one" \
      "was tried, so the night ends failed" >&2 || true
  fi
  if [ "$unseen" -eq 1 ]; then
    echo "$unseen_said" >&2 || true
    exit 1
  fi
  [ -z "$unpacked" ] || exit 1' EXIT

# What was in no chunk as data chunks began to be balanced with someone
# at the machine, and nothing while they aren't. Says what that gave,
# once, as it is over or the night is: with someone gone, enough in no
# chunk, or the script ending however it does. To a tenth of a GiB,
# rounded down, as the floor is said: in whole ones a small disk's
# floor reads 0, and room just under a floor reads as the floor.
began=""
say_under() {
  if [ -n "$began" ]; then
    echo "data chunks were balanced with someone at the machine, since under" \
      "$((floor / gib)).$((floor * 10 / gib % 10)) GiB was in no chunk:" \
      "$((began / gib)).$((began * 10 / gib % 10)) GiB then," \
      "$((free / gib)).$((free * 10 / gib % 10)) GiB now"
    began=""
  fi
}

# Reads into sectors how many sectors of 512 bytes the device the mount
# is mounted from has been written since it appeared, as the kernel
# counts them, and nothing where that can't be read. The device is
# the one the kernel names last for the mount point, an opened
# volume's own, which every write to the file system goes through:
# the file system's own device number names no block device. The
# mount is found as btrfs takes it: a link to it, a folder under it or
# a slash after it resolved first, and the mount point the deepest one
# that holds it, each read as the kernel writes it, with a blank, a
# tab, a line break or a backslash as three octal digits, read once:
# a backslash a name holds is never taken for another's start. The
# deepest is so by its name alone, so a mount hidden under a later
# one on a shallower point would be taken for the one a path under
# it resolves in; the unit names /, which only / holds. It reaches
# awk in the environment, since a value awk is given by -v has its
# backslashes read as escapes.
read_written() {
  local source at
  sectors=""
  if [ -z "$written" ]; then
    if at=$(readlink -f -- "$mount" 2>/dev/null && echo .); then
      at=${at%$'\n'.}
    else
      at=$mount
    fi
    source=$(CHUNKS_GIVEN_BACK_AT=$at awk '
      function plain(word,    out, at) {
        out = ""
        while ((at = match(word, /\\[0-7][0-7][0-7]/)) > 0) {
          out = out substr(word, 1, at - 1) sprintf("%c", \
            substr(word, at + 1, 1) * 64 + substr(word, at + 2, 1) * 8 + substr(word, at + 3, 1))
          word = substr(word, at + 4)
        }
        return out word
      }
      {
        point = plain($5)
        under = point == "/" ? "/" : point "/"
        if (index(ENVIRON["CHUNKS_GIVEN_BACK_AT"] "/", under) == 1 && length(point) >= deepest) {
          deepest = length(point)
          for (i = 7; i < NF; i++) if ($i == "-") found = plain($(i + 2))
        }
      }
      END { print found }
    ' "$mounts" 2>/dev/null) || source=""
    if [ -z "$source" ] || ! source=$(readlink -f "$source" 2>/dev/null); then
      return
    fi
    written="$blocks/${source##*/}/stat"
  fi
  sectors=$(awk '{ print $7; exit }' "$written" 2>/dev/null) || sectors=""
  if ! [[ $sectors =~ ^[0-9]+$ ]]; then
    sectors=""
  fi
}

# A metadata step begins: the device's count is read into from, to
# be taken off the count as the step ends. So what packing is said to
# have cost is what was written as its steps ran, and a wait for
# someone between two of them, hours of their writes, is none of it.
# It is a step of packing's once its btrfs is started, which
# balance_step notes in started: one that ended for want of somewhere
# to keep its words ran nothing, and cost nothing.
step_begins() {
  stepping=1
  started=0
  read_written
  from=$sectors
}

# The step under way, where there is one, ends: what the device was
# written since it began is added to wrote. A count that can't be
# read at either end, or one under what the step began at, as a
# device come again gives, leaves the night's figure unread, and the
# step's own, kept in step_wrote for what the step says of itself.
step_ends() {
  if [ "$stepping" -eq 0 ]; then
    return
  fi
  stepping=0
  step_wrote=""
  if [ "$started" -eq 0 ]; then
    return
  fi
  packing=1
  read_written
  if [ -z "$from" ] || [ -z "$sectors" ] || [ "$sectors" -lt "$from" ]; then
    unread=1
  else
    step_wrote=$((sectors - from))
    wrote=$((wrote + step_wrote))
  fi
}

# Says what the step of packing's that just ended handed back and
# what the device was written as it ran: the chunks up to FULL% full,
# which took WAS bytes before it. A step with nowhere to keep its
# words ends the night before its btrfs starts, so none comes here
# that didn't start; and one the night was ended under, or that
# Btrfs gave no reading after, never comes here, its writes said in
# the night's own line alone. In MiB,
# since a step moves a few chunks and a tenth of a GiB would round
# most of one away. The night's own line sums the steps; a step's
# says what a GiB handed back cost at its fullness, which the room
# the fuller chunks are packed under is set from. The writes are
# everything's, as the night's are, and the line says so: a step
# another wrote beside would else read as costing more than it did.
# A count that couldn't be read is said so with no figure, as the
# night's is.
say_step() {
  local full=$1 was=$2 chunks
  if [ "$held" -gt "$was" ]; then
    chunks="$(((held - was) / mib)) MiB more"
  else
    chunks="$(((was - held) / mib)) MiB less"
  fi
  chunks="the step of metadata chunks up to $full% full left them taking $chunks a copy"
  if [ -z "$step_wrote" ]; then
    echo "$chunks, and what the device under $mount was written during it couldn't be read"
    return
  fi
  echo "$chunks, and the device under $mount was written $((step_wrote / 2048)) MiB during it," \
    "by the step and by whatever else wrote"
}

# Says, as the night ends however it does, what the device was
# written during packing's steps and what the metadata chunks take
# less, a copy, to a tenth of a GiB: what the packing cost beside
# what it handed back, which the settings above are judged by. Data
# steps run after packing gave way are none of it, being no step of
# packing's. The writes are everything's, since
# the kernel counts a device's and not a process's. Each reading is
# said for itself: chunks that take more, as metadata written in a
# wait leaves them, are said as more, and a reading that can't be had
# is said so with no figure, so a night is never judged by one nobody
# read: the chunks' where Btrfs gave none after the last step or the
# night ended with a step under way. Packing that ran no step cost
# nothing, and says nothing.
say_written() {
  local bytes less chunks cut=""
  # A night ended with a step under way read nothing of the chunks
  # after it, so what they take then goes unsaid; the step's writes
  # up to here are counted.
  if [ "$stepping" -eq 1 ]; then
    held=""
  fi
  step_ends
  if [ "$packing" -eq 0 ]; then
    return
  fi
  if ! [[ $held =~ ^[0-9]+$ ]]; then
    chunks="what packing left metadata chunks taking couldn't be read"
  elif [ "$held" -gt "$took" ]; then
    less=$((held - took))
    chunks="packing left metadata chunks taking $((less / gib)).$((less * 10 / gib % 10)) GiB"
    chunks+=" more a copy"
  else
    less=$((took - held))
    chunks="packing left metadata chunks taking $((less / gib)).$((less * 10 / gib % 10)) GiB"
    chunks+=" less a copy"
  fi
  if [ "$unread" -eq 1 ]; then
    echo "$chunks, and what the device under $mount was written during its steps" \
      "couldn't be read from ${written:-$mounts}, so the night says no cost for what" \
      "it handed back"
    return
  fi
  bytes=$((wrote * 512))
  if [ "$hurried" -eq 1 ]; then
    cut="; the wait for the last step was cut short, so what it wrote after that isn't counted"
  fi
  echo "$chunks, and the device under $mount was written" \
    "$((bytes / gib)).$((bytes * 10 / gib % 10)) GiB during its steps, by the packing" \
    "and by whatever else wrote$cut"
}

# Reads into bytes what Btrfs says of the line named, from its usage in
# bytes, and nothing where it says none. awk reads to the end, so btrfs
# never writes into a closed pipe.
ask_usage() {
  bytes=$(btrfs filesystem usage -b "$mount" | awk -v line="$1:" '
    { sub(/^[ \t]+/, "") }
    !found && index($0, line) == 1 { sub(line, ""); print $1; found = 1 }
  ') || true
  if ! [[ $bytes =~ ^[0-9]+$ ]]; then
    bytes=""
  fi
}

# The bytes Btrfs says of the line named, or the night ended where it
# says none.
usage() {
  local bytes
  ask_usage "$1"
  if [ -z "$bytes" ]; then
    echo "btrfs filesystem usage -b $mount gave no $1 in bytes," \
      "so nothing is balanced" >&2
    exit 65
  fi
  echo "$bytes"
}

# Reads into held and filled the bytes the metadata chunks take and the
# bytes of metadata in them, one copy's, from the line of Btrfs's usage
# that opens with their profile, as "Metadata,DUP: Size:1, Used:1 (..)".
# Into beside_held and beside_filled it reads the same of the system
# chunks, which a metadata step balances too, and nothing where Btrfs
# says none.
read_metadata() {
  local said
  # Until Btrfs answers, nothing is read: a usage that fails ends the
  # night here, and what it says of the chunks then is that they
  # weren't read, never the reading before the last step.
  held=""
  said=$(btrfs filesystem usage -b "$mount" | awk '
    { sub(/^[ \t]+/, "") }
    index($0, "Metadata,") == 1 || index($0, "System,") == 1 {
      kind = $0; sub(/,.*/, "", kind)
      size = $0; sub(/.*Size:/, "", size); sub(/,.*/, "", size)
      used = $0; sub(/.*Used:/, "", used); sub(/ .*/, "", used)
      if (size == "") size = "none"
      if (used == "") used = "none"
      if (!(kind in said)) said[kind] = size " " used
    }
    END {
      if (!("Metadata" in said)) said["Metadata"] = "none none"
      if (!("System" in said)) said["System"] = "none none"
      print said["Metadata"], said["System"]
    }
  ')
  read -r held filled beside_held beside_filled <<<"$said" || true
  if ! [[ ${beside_held:-} =~ ^[0-9]+$ && ${beside_filled:-} =~ ^[0-9]+$ ]]; then
    beside_held=""
    beside_filled=""
  fi
  if ! [[ ${held:-} =~ ^[0-9]+$ && ${filled:-} =~ ^[0-9]+$ ]]; then
    echo "btrfs filesystem usage -b $mount gave no metadata chunks' size and" \
      "use in bytes, so they aren't packed" >&2
    exit 65
  fi
}

# Reads into left the seconds until 06:00, or 0 outside 01:00 to 06:00,
# so the night's hours can be checked without a function in a condition,
# where set -e is off. The seconds are counted to 06:00 by the epoch, so
# a night the clocks go forward still ends its step at 06:00.
read_clock() {
  local now epoch six hours minutes seconds since
  now=$(date '+%H:%M:%S %s')
  read -r now epoch <<<"$now"
  IFS=: read -r hours minutes seconds <<<"$now"
  since=$((10#$hours * 3600 + 10#$minutes * 60 + 10#$seconds))
  left=0
  if [ "$since" -ge 3600 ] && [ "$since" -lt 21600 ]; then
    six=$(date -d 06:00 +%s)
    if [ "$six" -gt "$epoch" ]; then
      left=$((six - epoch))
    fi
  fi
}

# Reads into there whether someone is at the machine: 1 while any
# account's mark is up, and 0 with none. Root reads no file an account
# wrote but the mark's name. An account's folder it can't look in, as
# a unit made another account's couldn't, is taken for someone there
# and said once: taken for nobody, it would balance under them. A mark
# that is a link is a mark whatever it points at: its target is never
# asked after, the link being looked for first, so a wait tells an
# account nothing of a path only root may see.
read_someone() {
  local folder
  there=0
  for folder in "$runtime"/*/; do
    if [ ! -d "$folder" ]; then
      continue
    fi
    if [ ! -x "$folder" ]; then
      # One gone since, as an account's is when it logs out, has no mark.
      if [ ! -d "$folder" ]; then
        continue
      fi
      there=1
      if [ "$unseen" -eq 0 ]; then
        echo "$folder can't be looked in for a mark, so someone is taken to be" \
          "at the machine" >&2
        unseen=1
      fi
      return
    fi
    if [ -L "${folder}someone-at-the-machine" ] || [ -e "${folder}someone-at-the-machine" ]; then
      there=1
      return
    fi
  done
}

# Waits while someone is at the machine, asking each half minute, and
# reads the clock into left as read_clock does: it comes back with
# nobody there, or with left 0 once 06:00 came. It reads into waited
# whether it waited at all, and into came what ended the night at
# 06:00, that alone or someone there until it. Each wait says as it
# begins that it waits and as it ends that balancing goes on, so the
# journal's times say which steps ran beside whose stay: a line each
# two minutes at the most at the watcher's pace, and one each half
# minute's ask at the most for an account that flaps its own mark.
# With under UNDER bytes in no chunk, read into free at each ask since
# someone's writes take room as it waits, it comes back with someone
# there, and paced 1; an UNDER of 0 waits whatever is there. An ask
# btrfs doesn't answer is said, once a night, and what is in no chunk
# taken as it was: a wait asks hundreds of times, and only the night's
# own readings, which a step follows, end it for one. It reads into
# stale whether its last ask went unanswered, so what is said of the
# room after it says so. Balancing with someone there that an ask
# finds a GiB past the floor is over, and said, as after a step: the
# wait goes on to the floor itself.
deaf=0
stale=0
await_turn() {
  local under=$1 bytes
  waited=0
  paced=0
  stale=0
  came="it's past 06:00"
  while :; do
    read_clock
    read_someone
    if [ "$left" -eq 0 ]; then
      if [ "$waited" -eq 1 ]; then
        came="someone was at the machine until 06:00"
        if [ "$unseen" -eq 1 ]; then
          came="someone was taken to be at the machine until 06:00"
        fi
      fi
      return
    fi
    if [ "$there" -eq 0 ]; then
      if [ "$waited" -eq 1 ]; then
        echo "nobody is at the machine now, so balancing goes on"
      fi
      return
    fi
    if [ "$under" -gt 0 ]; then
      ask_usage "Device unallocated"
      if [ -n "$bytes" ]; then
        free=$bytes
        stale=0
        if [ "$free" -lt "$under" ]; then
          paced=1
          return
        fi
        if [ -n "$began" ]; then
          say_under
          under=$floor
        fi
      else
        stale=1
        if [ "$deaf" -eq 0 ]; then
          echo "btrfs filesystem usage -b $mount gave no Device unallocated in bytes as" \
            "balancing waited, so what is in no chunk is taken as it was" >&2
          deaf=1
        fi
      fi
    fi
    if [ "$waited" -eq 0 ]; then
      echo "someone is at the machine, so balancing waits for them to go"
    fi
    waited=1
    sleep 30
  done
}

# Balances MOST chunks of KIND at the most, data or metadata, up to
# FULL% full, for the seconds read into left at the longest, and reads
# into went how it went: finished, ended at 06:00, yielded to someone
# who came to the machine, killed by something else, room for a failure
# for want of it, or failed; into did what a finished one did, the
# chunks btrfs says it moved; and into spent whether it ran out of
# chunks as full: 1 where it finished having moved fewer than MOST. One
# whose words give no count ran out of none that can be told, which is
# said once a night: btrfs may word it another way some day, and taken
# as fewer, a count unread would end every fullness at its first step.
# Into most_said it reads what a finished step that ran out of none is
# said to have done: moved as many as it might, or given no count.
# ONWARD is said after a step that didn't finish and that another
# follows. YIELDS is 1 for a step someone who comes ends, and 0 for one
# run with them there.
uncounted=0
balance_step() {
  local kind=$1 full=$2 onward=$3 most=$4 yields=$5
  local filter=-dusage said status=0 running step yielded=0 beside=0 count
  if [ "$kind" = metadata ]; then
    filter=-musage
    # btrfs balances the system chunks under the metadata's filter, each
    # kind to the limit, and counts both in what it says it moved. With
    # the system chunks emptier than the step's fullness taken together,
    # one of them at the least is, and is moved: so one of the count is
    # no metadata chunk. Where Btrfs says nothing of them, or they are
    # as full, none is taken off, and a step is at worst run once more.
    if [ -n "$beside_held" ] && [ $((beside_filled * 100)) -lt $((beside_held * full)) ]; then
      beside=1
    fi
  fi
  spent=0
  did=""
  if [ -z "$heard" ]; then
    if ! heard=$(mktemp -p "${RUNTIME_DIRECTORY:-/run}" chunks-given-back.XXXXXX); then
      echo "what a step says can't be kept under ${RUNTIME_DIRECTORY:-/run}," \
        "so nothing is balanced" >&2
      exit 1
    fi
  fi
  # What btrfs says is kept to tell a step that failed for want of room,
  # the one failure that shows the chunks are full, and said after it. In
  # the C locale, so the error reads the same whatever the machine's.
  # In the foreground, as timeout calls leaving the step in the night's
  # own group: otherwise the kill a minute after a signal goes to a
  # group of timeout's own, timeout in it, and timeout is gone while a
  # step the kernel hasn't let die writes on, with nothing left here
  # to wait for. So it kills the step alone and stays until it is gone.
  LC_ALL=C timeout --foreground --kill-after=60 "$left" btrfs balance start \
    "$filter=$full,limit=$most" "$mount" >"$heard" 2>&1 &
  step=$!
  started=1
  # Someone who comes to the machine ends the step under way, by the
  # signal timeout itself sends at 06:00: timeout passes it on, and
  # kills a minute later a step that outlives it. Asked every two
  # seconds, which a key is answered within. The step is asked after
  # and signalled as the job bash holds it as, since bash lets go of
  # a step's number as the step ends, and the number may be another
  # program's by the next ask. How it ended is asked by its number,
  # though, which bash answers from its own record of its children and
  # never from the kernel: a job a signal killed is dropped from bash's
  # table as bash notes it, and asked for as a job is no job at all,
  # which read as a failure where the step was killed.
  while :; do
    running=$(jobs -pr)
    if [ -z "$running" ]; then
      break
    fi
    if [ "$yields" -eq 1 ]; then
      read_someone
      if [ "$there" -eq 1 ]; then
        yielded=1
        kill -TERM %% 2>/dev/null || true
        break
      fi
    fi
    sleep 2
  done
  wait "$step" || status=$?
  # A step ended for someone that takes over a minute to die of the
  # signal is one timeout says timed out, 124, as it says of 06:00:
  # in the foreground it keeps a status only for a step its own kill
  # ended, and one fated to die of the first signal dies of that
  # (read in coreutils' timeout.c; no kernel was made to hold a
  # step). Before 06:00 by the clock it was ended for them, and is
  # said so and run again once they have gone.
  if [ "$yielded" -eq 1 ] && [ "$status" -eq 124 ]; then
    read_clock
    if [ "$left" -gt 0 ]; then
      status=143
    fi
  fi
  said=$(<"$heard")
  if [ -n "$said" ]; then
    printf '%s\n' "$said"
  fi
  if [ "$status" -eq 0 ]; then
    # One that finished as someone came finished all the same.
    went=finished
    most_said="gave no count of the chunks it moved"
    if [[ $said =~ had\ to\ relocate\ ([0-9]+)\ out\ of ]]; then
      count=${BASH_REMATCH[1]}
      most_said="moved as many as it might"
      did="moved $count of them"
      if [ "$kind" = metadata ]; then
        did="moved $count chunks, counting any of the system's"
      fi
      if [ $((count - beside)) -lt "$most" ]; then
        spent=1
      fi
    else
      did="finished"
      if [ "$uncounted" -eq 0 ]; then
        echo "btrfs said no count of the chunks it moved, so each step is taken" \
          "to have moved as many as it might" >&2
        uncounted=1
      fi
    fi
  elif [ "$yielded" -eq 1 ] && { [ "$status" -eq 143 ] || [ "$status" -eq 137 ]; }; then
    # Ended by the signal, or killed the minute after it: a step that
    # failed by itself as someone came is said as failed, below.
    went=yielded
    echo "balancing $kind chunks up to $full% full was ended as someone came to the machine"
  elif [ "$status" -eq 124 ]; then
    went=ended
    echo "balancing $kind chunks up to $full% full was ended at 06:00"
  elif [ "$status" -eq 137 ]; then
    # Any SIGKILL gives 137: timeout's a minute after TERM, or the
    # kernel's OOM killer's at any hour, so only the clock says which.
    # A TERM from anything but timeout gives 143, said as a failure.
    read_clock
    if [ "$left" -eq 0 ]; then
      went=ended
      echo "balancing $kind chunks up to $full% full was killed after 06:00"
    else
      went=killed
      echo "balancing $kind chunks up to $full% full was killed$onward"
    fi
  elif [[ $said == *"No space left on device"* ]]; then
    went=room
    echo "balancing $kind chunks up to $full% full failed for want of room$onward"
  else
    went=failed
    echo "balancing $kind chunks up to $full% full failed$onward"
  fi
}

# Packs the metadata chunks while they hold empty more than half of what's
# in them, and more than 8 GiB, saying what it read where they hold no
# more than that, and ends the night: well once a quarter
# of it, 4 GiB at least, is empty (or the percentages and GiB its unit
# names in their place), the chunks left are 70% full or 06:00
# came, and failed when no step finished or the last didn't. The
# chunks left are 40% full instead where the unit names the GiB in no
# chunk under which fuller ones are packed and as much is there as a
# step up to 40% full is about to start, which the night says where
# it differs from the last such judging and as it ends. The room is
# read again after a wait or a step, every night's and before every
# step, and held to what packing wants either way.
# It comes back only where too little is left in no chunk: less than
# is wanted, as a wait for someone or a reading after a step
# found it, or under the floor with them still there, which data
# chunks don't wait under. Where the step it last ran failed otherwise
# than for want of room, or was killed by something else, it comes
# back having noted that step for the night's end, which is then a
# failed one: no fuller step is tried after it.
pack_metadata() {
  local empty spare keep full onward again before was reread ran=0 last=finished broke=""
  local fullest=70 judged="" far="which is as far as they're packed" stepped=0 judges reads
  local never
  read_metadata
  empty=$((held - filled))
  spare=$((filled * over_percent / 100))
  if [ "$spare" -lt $((over_gib * gib)) ]; then
    spare=$((over_gib * gib))
  fi
  if [ "$empty" -le "$spare" ]; then
    # Said, though nothing is done: a night that says nothing can't be
    # told from one that never read the disk, and these figures by day
    # show the next packing coming. To a tenth of a GiB, as the night
    # that packs says them: in whole ones the night before a packing
    # and the packing read alike, and a small disk's read 0.
    echo "metadata chunks hold $((empty / gib)).$((empty * 10 / gib % 10)) GiB empty beside" \
      "$((filled / gib)).$((filled * 10 / gib % 10)) GiB of metadata, within the" \
      "$((spare / gib)).$((spare * 10 / gib % 10)) GiB they may, with" \
      "$((free / gib)).$((free * 10 / gib % 10)) GiB of $mount in no chunk, not short of the" \
      "$((want / gib)).$((want * 10 / gib % 10)) wanted, so nothing is balanced or packed"
    exit 0
  fi
  keep=$((filled * to_percent / 100))
  if [ "$keep" -lt $((to_gib * gib)) ]; then
    keep=$((to_gib * gib))
  fi
  echo "metadata chunks hold $((empty / gib)).$((empty * 10 / gib % 10)) GiB empty beside" \
    "$((filled / gib)).$((filled * 10 / gib % 10)) GiB of metadata, over the" \
    "$((spare / gib)).$((spare * 10 / gib % 10)) GiB they may, so they are packed"
  took=$held
  for full in 10 25 40 55 70; do
    # Asked before any wait, so a night that packs no fuller chunk
    # waits for nobody to go before it says so.
    if [ "$full" -gt "$fullest" ]; then
      break
    fi
    # A step ended for someone who came is run again once they have
    # gone: it finished nothing a fuller step should follow. So is one
    # that moved its most and left less empty: more may be as full.
    again=1
    while [ "$again" -eq 1 ]; do
      again=0
      await_turn "$floor"
      if [ "$left" -eq 0 ]; then
        echo "$came with $((empty / gib)) GiB empty in metadata chunks," \
          "so the rest waits for the next night"
        exit 0
      fi
      if [ "$paced" -eq 1 ]; then
        unpacked=$broke
        return
      fi
      # A wait may be hours of someone's writes: packing goes on only
      # with enough still in no chunk, and else data chunks are balanced.
      # A step hands what it empties back into no chunk, and whatever
      # else wrote may have taken more: the room is read again once a
      # step has run, and held to the same, whether or not its unit
      # names a room to judge by and however full the next step's
      # chunks, so the same disk ends every unit's night the same way.
      # Read apart: a reading btrfs doesn't give ends the night here,
      # as it does after a wait, with the room left as last read.
      judges=0
      if [ -n "$fuller_under" ] && [ "$full" -le 40 ]; then
        judges=1
      fi
      reads=$waited
      if [ "$stepped" -eq 1 ]; then
        reads=1
      fi
      if [ "$reads" -eq 1 ]; then
        reread=$(usage "Device unallocated")
        free=$reread
        if [ "$free" -lt "$want" ]; then
          # Said where no wait's lines say why packing was left: the
          # night's last word of it may have been that it goes on.
          if [ "$waited" -eq 0 ]; then
            echo "$((free / gib)).$((free * 10 / gib % 10)) GiB is in no chunk after a step," \
              "under the $((want / gib)).$((want * 10 / gib % 10)) packing wants, so" \
              "packing gives way to the data chunks"
          fi
          unpacked=$broke
          return
        fi
      fi
      # Whether the fuller chunks are packed too: judged here and not
      # as packing begins, since the first wait may be the longest,
      # and before a step run again as before its first run, which
      # finished nothing. Not judged once a step of chunks over 40%
      # full has begun: the night goes on towards 70%.
      if [ "$judges" -eq 1 ]; then
        fullest=70
        if [ "$free" -ge $((fuller_under * gib)) ]; then
          fullest=40
        fi
        if [ "$fullest" != "$judged" ]; then
          judged=$fullest
          if [ "$fullest" -eq 40 ]; then
            # A room no larger than packing wants is never gone under
            # where the room is judged, each reading being held to
            # that: said, or the line would read as though a fuller
            # night might. To a tenth of a GiB, rounded down, as the
            # floor is: in whole ones a small disk's reads less than
            # it is. Not of 0, which names no room to go under.
            never=""
            if [ "$fuller_under" -gt 0 ] && [ $((fuller_under * gib)) -le "$want" ]; then
              never="; a night packs only with $((want / gib)).$((want * 10 / gib % 10)) GiB"
              never+=" or more in no chunk, so with $fuller_under named the fuller chunks"
              never+=" are never packed here"
            fi
            echo "$((free / gib)) GiB is in no chunk, not under the $fuller_under below" \
              "which metadata chunks over 40% full are packed too, so packing stops at" \
              "those up to 40% full$never"
          else
            echo "$((free / gib)) GiB is in no chunk, under the $fuller_under below which" \
              "metadata chunks over 40% full are packed too, so packing goes on to those" \
              "up to 70% full"
          fi
        fi
      fi
      onward=", so the next step is tried"
      if [ "$full" -eq "$fullest" ]; then
        onward=""
      fi
      before=$empty
      was=$held
      step_begins
      balance_step metadata "$full" "$onward" 4 1
      step_ends
      stepped=1
      # The last step alone: one that finished after it tried what a
      # fuller step can find.
      broke=""
      case "$went" in
      failed) broke="the step of metadata chunks up to $full% full failed" ;;
      killed) broke="the step of metadata chunks up to $full% full was killed" ;;
      *) ;;
      esac
      read_metadata
      empty=$((held - filled))
      if [ "$went" = finished ]; then
        ran=$((ran + 1))
        echo "balancing metadata chunks up to $full% full $did," \
          "leaving $((empty / gib)) GiB empty in metadata chunks"
      fi
      say_step "$full" "$was"
      if [ "$empty" -le "$keep" ]; then
        echo "$((empty / gib)) GiB is empty in metadata chunks now, after chunks up to" \
          "$full% full"
        exit 0
      fi
      if [ "$went" = yielded ]; then
        again=1
      elif [ "$went" = finished ] && [ "$spent" -eq 0 ] && [ "$empty" -lt "$before" ]; then
        again=1
      fi
    done
    last=$went
    if [ "$went" = ended ]; then
      echo "it's past 06:00 with $((empty / gib)) GiB empty in metadata chunks," \
        "so the rest waits for the next night"
      exit 0
    fi
  done
  if [ "$ran" -eq 0 ]; then
    echo "no balance step finished, so metadata chunks still hold" \
      "$((empty / gib)) GiB empty" >&2
    exit 1
  elif [ "$last" != finished ]; then
    echo "balancing metadata chunks up to $fullest% full didn't finish, so they" \
      "still hold $((empty / gib)) GiB empty" >&2
    exit 1
  fi
  if [ "$spent" -eq 0 ]; then
    # The last step ran out of no chunks that can be told.
    echo "$((empty / gib)) GiB is empty in metadata chunks after a step of chunks up to" \
      "$fullest% full that $most_said and left no less, so chunks as full" \
      "may be left for the next night"
    exit 0
  fi
  # The chunks left are at least 70% full, and packing fuller ones moves
  # most of the metadata to free little; or over 40% full on a disk
  # with the room in no chunk its unit names.
  # Not of a room no larger than packing wants: with less in no chunk
  # nothing is packed, so no night there goes further.
  if [ "$fullest" -eq 40 ] && [ $((fuller_under * gib)) -gt "$want" ]; then
    far+=" while $fuller_under GiB or more is in no chunk"
  fi
  echo "$((empty / gib)) GiB is empty in metadata chunks after chunks up to $fullest% full," \
    "$far"
  exit 0
}

read_clock
if [ "$left" -eq 0 ]; then
  echo "it's outside 01:00 to 06:00, so nothing is balanced until the night"
  exit 0
fi

size=$(usage "Device size")
cap=$((50 * gib))
want=$((size / 10))
if [ "$want" -gt "$cap" ]; then
  want=$cap
fi

# Under a fifth of it, data chunks don't wait for someone to go.
floor=$((want / 5))

free=$(usage "Device unallocated")
if [ "$free" -ge "$want" ]; then
  pack_metadata
fi
echo "$((free / gib)) GiB of $mount is in no chunk, short of $((want / gib))," \
  "so data chunks are balanced"
ran=0
killed=0
failed=0
for full in 0 5 10 20 30 40 50; do
  killed=0
  failed=0
  onward=", so the next step is tried"
  if [ "$full" -eq 50 ]; then
    onward=""
  fi
  # A step ended for someone who came is run again once they have gone,
  # and one that moved its most and left more in no chunk is followed by
  # another as full, as a metadata step is.
  again=1
  while [ "$again" -eq 1 ]; do
    again=0
    # A stretch with someone there, once begun, runs to a GiB past the
    # floor: ended at the floor, room that hovers there would begin and
    # end one at every ask.
    reach=$floor
    if [ -n "$began" ]; then
      reach=$((floor + gib))
    fi
    await_turn "$reach"
    if [ "$left" -eq 0 ]; then
      last=""
      if [ "$stale" -eq 1 ]; then
        last=" when btrfs last said"
      fi
      echo "$came with $((free / gib)) GiB in no chunk$last," \
        "so the rest waits for the next night"
      exit 0
    fi
    most=10
    if [ "$paced" -eq 0 ]; then
      say_under
    else
      most=1
      if [ -z "$began" ]; then
        began=$free
        echo "someone is at the machine with $((free / gib)).$((free * 10 / gib % 10)) GiB in" \
          "no chunk, under the $((floor / gib)).$((floor * 10 / gib % 10)) that can't wait" \
          "for them, so data chunks are balanced a chunk at a time"
      fi
    fi
    before=$free
    balance_step data "$full" "$onward" "$most" $((1 - paced))
    # Read apart from what is in no chunk, so a reading btrfs doesn't
    # give leaves that as it was last read for what the night says.
    now=$(usage "Device unallocated")
    free=$now
    if [ "$went" = finished ]; then
      ran=$((ran + 1))
      echo "balancing data chunks up to $full% full $did," \
        "leaving $((free / gib)) GiB in no chunk"
    fi
    if [ "$free" -ge "$want" ]; then
      echo "$((free / gib)) GiB is in no chunk now, after chunks up to $full% full"
      exit 0
    fi
    if [ "$went" = yielded ]; then
      again=1
    elif [ "$went" = finished ] && [ "$spent" -eq 0 ] && [ "$free" -gt "$before" ]; then
      again=1
    fi
    if [ "$paced" -eq 1 ]; then
      if [ "$free" -ge $((floor + gib)) ]; then
        say_under
      fi
      # At most a chunk each ten seconds under someone's hands.
      if [ "$went" != ended ]; then
        sleep 10
      fi
    fi
  done
  case "$went" in
  killed) killed=1 ;;
  failed) failed=1 ;;
  *) ;;
  esac
  if [ "$went" = ended ]; then
    echo "it's past 06:00 with $((free / gib)) GiB in no chunk," \
      "so the rest waits for the next night"
    exit 0
  fi
done
if [ "$ran" -eq 0 ]; then
  echo "no balance step finished, so $((free / gib)) GiB is still in no chunk" >&2
  exit 1
elif [ "$killed" -eq 1 ]; then
  # Files gone would be guessing: the half-full step that would have
  # said so was killed part way. One that failed, as for want of room,
  # did say so.
  echo "balancing chunks up to half full didn't finish, so $((free / gib)) GiB" \
    "is still in no chunk" >&2
  exit 1
elif [ "$failed" -eq 1 ]; then
  # Only a failure for want of room says the chunks are full; any other
  # leaves it unknown, and may be a fault worth seeing.
  echo "balancing chunks up to half full failed, so $((free / gib)) GiB" \
    "is still in no chunk" >&2
  exit 1
elif [ "$went" = finished ] && [ "$spent" -eq 0 ]; then
  # The last step ran out of no chunks that can be told: it moved its
  # most and left no more room, as a chunk moved into a new one does, or
  # someone's writes beside a step of one chunk. Files gone would be
  # guessing here too.
  echo "$((free / gib)) GiB is in no chunk after a step of chunks up to half full that" \
    "$most_said and left no more, so chunks as full may be left for" \
    "the next night"
  exit 0
fi
# The chunks left are at least half full, so only deletes free more: the
# disk guard's work, which a failed unit here would only hide behind.
echo "$((free / gib)) GiB is in no chunk after chunks up to half full," \
  "so what's left needs files gone"
# The night ends here by these words' own answer: after an exit as the
# last line, shellcheck takes what only the trap calls for never called.
