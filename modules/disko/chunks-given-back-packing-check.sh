# shellcheck shell=bash # The check runs it with bash.
# Runs chunks-given-back.sh, the script named first, among the stand-ins
# of the file named second (chunks-given-back-stand-ins.sh), as
# chunks-given-back-check.sh does, for what its unit may name of
# packing and what a night of packing says it cost: the empty room
# that begins packing and the room it packs down to, each a
# percentage and GiB, with the script's own where neither is named;
# the pairs and the words it refuses, saying the numbers it read and
# a command to try that names the mount so a shell reads it back
# whole; and, as packing ends, what the chunks take less or more and
# what the device under the mount was written as its steps ran, a
# wait between them left out, each reading said for itself where the
# other can't be had.
set -euo pipefail

# The stand-ins, and what a case expects of a run after them, are
# handed in by their store paths; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/chunks-given-back-stand-ins.sh
source "$2" "$1"
# shellcheck source=SCRIPTDIR/chunks-given-back-expects.sh
source "$3"

# A locale whose letters reach past the plain ones, where bash finds
# one: glibc's own, which a machine the unit runs on holds, or the
# one most terminals are in. The script reads a mount byte by byte
# whatever its locale, which only a run in such a locale can show.
wide=""
letter=$'\303\251'
for named in C.UTF-8 en_US.UTF-8; do
  if LC_ALL=$named "$BASH" -c "[[ $letter == [[:alpha:]] ]]" 2>/dev/null; then
    wide=$named
    break
  fi
done
kernel=$(uname)
if [ -z "$wide" ] && [ "$kernel" = Linux ]; then
  echo "bash finds no locale with a letter past the plain ones, so nothing shows the" \
    "script reads a mount byte by byte"
  exit 1
fi

# Runs the script on MOUNT with packing misnamed, in that locale, for
# what it says to try: a refusal reads nothing of the mount. Misnamed
# as MISNAMED, a name and what it is set to, where a case says which.
tries() {
  local status=0 but_mount=$((${#as_given[@]} - 1))
  local misnamed=${2:-CHUNKS_GIVEN_BACK_PACKED_OVER=half}
  disk 950 50
  LC_ALL=$wide env "$misnamed" "${as_given[@]:0:but_mount}" "$1" \
    >"$work/out" 2>"$work/err" || status=$?
  echo "$status" >"$work/status"
}

# The line the script said to try names MOUNT so that bash reads it
# back whole, as one word and nothing run: read here as a shell
# reads a line pasted into it.
expect_reads_back() {
  local line word
  line=$(grep -F "  try  " "$work/err")
  eval "word=(${line#*chunks-given-back })"
  if [ "${#word[@]}" -ne 1 ] || [ "${word[0]}" != "$1" ]; then
    echo "the line to try for '$1' reads back as '${word[*]}': $line"
    exit 1
  fi
}

# A mount a line can't hold is refused as any other, with no line to
# try.
expect_untried() {
  expect "" 64 "packing misnamed on a mount with $1 is refused"
  expect_said "two whole numbers each" "packing misnamed on a mount with $1 says why"
  expect_unsaid "try" "a mount with $1 is given no line to try"
}

# A unit may name the empty room packing begins over and the room it
# packs down to, each a percentage of the metadata and GiB at the
# least, and a unit that names neither packs as the cases of
# chunks-given-back-check.sh do.
disk 950 50 "m10 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_OVER="150 8" give
expect "" 0 "metadata chunks holding empty under the percentage their unit names are left alone"

disk 950 50 "m10 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_OVER="50 26" give
expect "" 0 "metadata chunks holding empty the GiB their unit names are left alone"

disk 950 50 "m10 6" "m25 20"
metadata 33 22
CHUNKS_GIVEN_BACK_PACKED_OVER="40 6" give
expect "m10 " 0 "metadata chunks holding empty over what their unit names are packed"

disk 950 50 "m10 6" "m25 14" "m40 4" "m55 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_TO="40 3" give
expect "m10 m25 " 0 "packing stops at the percentage its unit names, over its GiB"

disk 950 50 "m10 6" "m25 14" "m40 4"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_TO="0 6" give
expect "m10 m25 " 0 "packing stops at the GiB its unit names, with no percentage"

# The longest numbers a machine's setting may hold are taken, and
# their product with the metadata's bytes is one bash holds.
disk 950 50 "m10 20"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_OVER="9999 999999" give
expect "" 0 "packing over the longest numbers a setting holds is taken, and packs nothing"

# Packing that would stop at no less than it begins over, on a disk
# of any size, and numbers that aren't two whole ones, a line after
# them too, are refused before anything is read or balanced.
for named in "50 8|50 4" "50 8|25 8" "25 4|50 8" "50 8|60 4" "50 8|25 9"; do
  disk 950 50 "m10 20"
  metadata 48 22
  CHUNKS_GIVEN_BACK_PACKED_OVER=${named%|*} CHUNKS_GIVEN_BACK_PACKED_TO=${named#*|} give
  expect "" 64 "packing over '${named%|*}' down to '${named#*|}' is refused"
  expect_said "packs down to less than it packs over, in both numbers" \
    "packing over '${named%|*}' down to '${named#*|}' says why it is refused"
done
for named in "half 8" "50" "50 8 2" "-50 8" "50 8.5" "50000 8" "50 1000000" "050 8" "50 08" \
  " " "" $'50 8\n25 4'; do
  disk 950 50 "m10 20"
  metadata 48 22
  CHUNKS_GIVEN_BACK_PACKED_OVER=$named give
  expect "" 64 "packing over '$named' is refused"
  expect_said "packs by a percentage and GiB, two whole numbers each" \
    "packing over '$named' says what it is named by"
  CHUNKS_GIVEN_BACK_PACKED_TO=$named give
  expect "" 64 "packing down to '$named' is refused"
  expect_said "packs by a percentage and GiB, two whole numbers each" \
    "packing down to '$named' says what it is named by"
done
CHUNKS_GIVEN_BACK_PACKED_OVER="half 8" CLOCK=09:00:00 give
expect "" 64 "packing misnamed is refused by day too, where a unit's fault is seen at once"
expect_said "  CHUNKS_GIVEN_BACK_PACKED_OVER was 'half 8', not a percentage up to 9999 and GiB" \
  "packing misnamed says which was misnamed and what it was read as"
expect_unsaid "CHUNKS_GIVEN_BACK_PACKED_TO was" "packing misnamed over names only what was misnamed"
expect_said 'OVER="50 8" CHUNKS_GIVEN_BACK_PACKED_TO="25 4" chunks-given-back /' \
  "packing misnamed says a command to try, with both as they are unnamed"

# A refusal names each of the two that was misnamed, on a line of its
# own, with what it was read as: nothing where it was nothing, bash's
# own escapes where a terminal couldn't draw it or quotes wouldn't
# hold it, and only its first 40 bytes where it is longer; and it
# says what is taken, since a number too long reads as two whole ones.
taken="not a percentage up to 9999 and GiB up to 999999, each written with no zero before it"
CHUNKS_GIVEN_BACK_PACKED_TO="" give
expect_said "  CHUNKS_GIVEN_BACK_PACKED_TO was '', $taken" \
  "packing down to nothing says it was nothing"
expect_unsaid "CHUNKS_GIVEN_BACK_PACKED_OVER was" \
  "packing misnamed down to names only what was misnamed"
CHUNKS_GIVEN_BACK_PACKED_OVER="50000 8" CHUNKS_GIVEN_BACK_PACKED_TO="25 04" give
expect_said "  CHUNKS_GIVEN_BACK_PACKED_OVER was '50000 8', $taken" \
  "packing over a number too long says how long one may be"
expect_said "  CHUNKS_GIVEN_BACK_PACKED_TO was '25 04', $taken" \
  "packing misnamed twice names the second on a line of its own"
CHUNKS_GIVEN_BACK_PACKED_OVER=$'50 8\n25 4' give
expect_said "CHUNKS_GIVEN_BACK_PACKED_OVER was \$'50 8\\n25 4', not" \
  "packing over two lines says them on one, as bash escapes them"
CHUNKS_GIVEN_BACK_PACKED_OVER="it's 8" give
expect_said "CHUNKS_GIVEN_BACK_PACKED_OVER was it\\'s\\ 8, not" \
  "packing over a quote says it as bash escapes it"
CHUNKS_GIVEN_BACK_PACKED_OVER="a\\b 8" give
expect_said "CHUNKS_GIVEN_BACK_PACKED_OVER was a\\\\b\\ 8, not" \
  "packing over a backslash says it as bash escapes it"
LC_ALL=$wide CHUNKS_GIVEN_BACK_PACKED_OVER="caf$letter 8" give
expect_said "CHUNKS_GIVEN_BACK_PACKED_OVER was \$'caf\\303\\251 8', not" \
  "packing over a letter past the plain ones says its bytes, whatever the locale"
CHUNKS_GIVEN_BACK_PACKED_OVER="0123456789012345678901234567890123456789 and so on" give
expect_said "OVER was '0123456789012345678901234567890123456789' and 10 bytes more, not" \
  "packing over a long value says its first 40 bytes and how many more there were"
CHUNKS_GIVEN_BACK_PACKED_OVER="0123456789012345678901234567890123456789" give
expect_said "OVER was '0123456789012345678901234567890123456789', not" \
  "packing over a value of 40 bytes says it whole"
CHUNKS_GIVEN_BACK_PACKED_OVER="01234567890123456789012345678901234567890" give
expect_said "OVER was '0123456789012345678901234567890123456789' and 1 byte more, not" \
  "packing over a value of 41 bytes says the one byte more"
LC_ALL=$wide CHUNKS_GIVEN_BACK_PACKED_OVER="012345678901234567890123456789012345678$letter 8" give
expect_said "OVER was \$'012345678901234567890123456789012345678\\303' and 3 bytes more, not" \
  "packing over a long value is cut by the byte, inside a wide letter too"

# One number named alone is refused beside the other's as it stands
# unnamed, so the refusal says all four as it read them.
CHUNKS_GIVEN_BACK_PACKED_OVER="20 8" give
expect "" 64 "packing over a percentage under what it packs down to unnamed is refused"
expect_said "it was named over 20% and 8 GiB, down to 25% and 4 GiB" \
  "packing refused says the numbers it read, the unnamed ones too"
expect_said 'OVER="50 8" CHUNKS_GIVEN_BACK_PACKED_TO="25 4" chunks-given-back /' \
  "packing refused for its numbers says a command to try as well"

# The command to try names the mount as it was given where that is
# plain, in single quotes where it isn't, a quote or a backslash of
# its own outside them, so that pasted it reads back whole and runs
# nothing, in fish too, which reads a backslash inside them; and not
# at all where a line can't hold it.
tries "/mnt/a-b_c.d"
expect_said "chunks-given-back /mnt/a-b_c.d" "a plain mount is tried as it was given"
expect_reads_back "/mnt/a-b_c.d"
tries "/mnt/a b"
expect "" 64 "packing misnamed on a mount with a blank in its name is refused"
expect_said "chunks-given-back '/mnt/a b'" "a mount with a blank is tried in single quotes"
expect_reads_back "/mnt/a b"
tries "/mnt/\$(id)'s"
expect_said "chunks-given-back '/mnt/\$(id)'\\''s'" \
  "a mount with a quote and a substitution is tried with neither read by a shell"
expect_reads_back "/mnt/\$(id)'s"
tries "/mnt/x\\';id #"
expect_said "chunks-given-back '/mnt/x'\\\\''\\'';id #'" \
  "a mount with a backslash before a quote is tried with each outside the quotes"
expect_reads_back "/mnt/x\\';id #"
tries $'/mnt/a\n  try  b'
expect_untried "a line break in its name"
tries "/mnt/a  b"
expect_untried "a run of blanks in its name"
tries "/mnt/caf$letter"
expect_untried "a letter past the plain ones in its name"
tries ""
expect_untried "no name"

# A night that packs says what the device the disk is mounted from
# was written during its steps, a GiB and 100 MiB a step here, beside
# what the chunks take less, and a night that packs nothing says
# neither. The device was written 3 GiB and 300 MiB before the night,
# which is none of it.
disk 950 50 "m10 6" "m25 15" "m40 5"
metadata 48 22
give
expect "m10 m25 " 0 "a night that packs and says its cost packs as any other"
expect_said "packing left metadata chunks taking 21.0 GiB less a copy, and the device" \
  "a night that packs says what the chunks take less"
expect_said "under / was written 2.1 GiB during its steps, by the packing and by whatever" \
  "a night that packs says what the chunks take less and what its device was written"

disk 950 50 "m10 1"
metadata 48 22
give
expect_said "taking 1.0 GiB less a copy, and the device under / was written 5.4 GiB" \
  "a night that packs as far as it goes says what all five steps cost"

disk 950 50 "m10 fails" "m25 fails" "m40 fails" "m55 fails" "m70 fails"
metadata 48 22
give
expect_said "taking 0.0 GiB less a copy, and the device under / was written 5.4 GiB" \
  "a night whose every step fails says what they cost all the same"

disk 950 50
metadata 33 22
give
expect_unsaid "was written" "a night that packs nothing says nothing of what was written"

# Packing whose first step has nowhere to keep its words started no
# btrfs, so it cost nothing and says nothing of cost. An account's
# case to try and not root's, which the stand-ins refuse.
disk 950 50 "m10 20"
metadata 48 22
chmod 555 "$work/kept"
give
expect "" 1 "packing with nowhere to keep a step's words runs no step and fails"
expect_unsaid "was written" "packing whose first step never started says no cost"
expect_unsaid "a copy" "packing whose first step never started says nothing of the chunks"
expect_unsaid "waits for the step" "packing whose first step never started waits for no step"

disk 950 0 "0 50" "m10 20"
metadata 48 22
give
expect_unsaid "was written" "a night that balances data alone says nothing of what was written"

# Packing that ran no step cost nothing and says nothing: one that
# gives way to data chunks before its first, and one someone stays
# through until 06:00, whatever they wrote as it waited.
disk 950 50 "m10 21" "0 50"
metadata 48 22
someone 1
: >"$work/takes"
give
expect "0 " 0 "packing that gives way to data chunks balances them"
expect_unsaid "was written" "packing that gave way before its first step says no cost"

disk 950 50 "m10 21"
metadata 48 22
someone 100000
CLOCK=05:59:00 give
expect "" 0 "packing someone stays through until 06:00 runs no step"
expect_unsaid "was written" "packing that waited the night out says no cost"
expect_unsaid "a copy" "packing that waited the night out says nothing of what chunks take"

# A wait for someone between two steps is none of the cost: the step
# ended as they came and the one run once they went are, and the
# 3 GiB a half minute they wrote meanwhile isn't.
disk 950 50 "m10 21"
metadata 48 22
hold 2
give
expect "m10 m10 " 0 "a metadata step ended for someone is run again once they have gone"
expect_said_once "taking 21.0 GiB less a copy, and the device under / was written 2.1 GiB" \
  "packing that waited between two steps says what the steps cost, and not the wait"

# Each reading is said for itself. Chunks that take more after
# packing are said as more, beside the writes that were read, and
# chunks whose size can't be read after a step are said so.
disk 950 50 "m10 -1"
metadata 48 22
give
expect_said "taking 1.0 GiB more a copy, and the device under / was written 5.4 GiB" \
  "packing that left the chunks taking more says so, and what it was written"
expect_unsaid "couldn't be read" "packing that left the chunks taking more read both"

disk 950 50 "m10 6"
metadata 48 22
: >"$work/step-garbles"
give
expect "m10 " 65 "a night that can't read the chunks after a step fails"
expect_said "what packing left metadata chunks taking couldn't be read, and the device" \
  "a night that can't read the chunks after a step says so of the chunks"
expect_said "under / was written 1.0 GiB during its steps" \
  "a night that can't read the chunks after a step says the writes it read"
expect_unsaid "the step of metadata chunks" \
  "a step whose chunks can't be read after it says no line of its own"

# Btrfs failing outright after a step, and a night ended with a step
# under way, leave the chunks unread as well: the reading before the
# step is never said as what packing left, and the step's writes are
# counted, once.
disk 950 50 "m10 6"
metadata 48 22
: >"$work/step-breaks"
give
expect "m10 " 1 "a night whose btrfs fails after a step fails"
expect_said_once "what packing left metadata chunks taking couldn't be read, and the device" \
  "a night whose btrfs fails after a step says the chunks weren't read"
expect_said "under / was written 1.0 GiB during its steps" \
  "a night whose btrfs fails after a step says the writes it read"
expect_unsaid "a copy" "a night whose btrfs fails after a step says no figure of the chunks"

disk 950 50 "m10 lasts"
metadata 48 22
give_ended
expect_ended "m10 " "a night ended with a metadata step under way ends the step"
expect "m10 " 143 "a night ended with a metadata step under way ends by the signal"
expect_said_once "what packing left metadata chunks taking couldn't be read, and the device" \
  "a night ended with a metadata step under way says the chunks weren't read"
expect_said "under / was written 1.0 GiB during its steps" \
  "a night ended with a metadata step under way counts the step it ended"
expect_unsaid "a copy" "a night ended with a metadata step under way says no figure of the chunks"
expect_said_once "and waits for the step to die so that what it writes until then is counted" \
  "a night ended with a metadata step under way says that it waits for the step"

# A step the signal ends may write on until it dies: the night waits
# for it, so what it wrote to its end is counted. Under the real
# timeout, which the script's signal passes through on a machine and
# which is what the script waits for there. The step is held until
# the night is seen to wait, so no night that didn't wait reads the
# same by being slow.
disk 950 50 "m10 lasts"
metadata 48 22
: >"$work/writes-on"
: >"$work/real-timeout"
echo forgotten >"$work/dies-slowly"
give_ended
expect_released "a night ended with a step that writes on waits for it under the real timeout"
expect "m10 " 143 "a night ended with a step that writes on as it dies ends by the signal"
expect_said "under / was written 2.1 GiB during its steps" \
  "a night ended with a step that writes on as it dies counts what it wrote to its end"
expect_unsaid "was cut short" "a night that waited its step out says no wait was cut short"

# The word of a night before is forgotten while the step is still
# dying, since a unit killed in the wait for it does nothing more.
# The night before is seen to leave one: the case waits for it to go.
disk 950 0 "0 0xmost"
give
expect_kept '{"ended":864010800,"free":0,"floor":10737418240}' \
  "a night that ended short leaves the word a night slow to die is to forget"
KEPT=1 disk 950 50 "m10 lasts"
metadata 48 22
: >"$work/writes-on"
echo forgotten >"$work/dies-slowly"
give_ended
expect_released "a night ended with a step slow to die forgets the earlier word before it dies"
expect "m10 " 143 "a night ended with a step slow to die ends by the signal"
expect_kept "" "a night ended with a step slow to die keeps no word of the night before"
expect_said "under / was written 2.1 GiB during its steps" \
  "a night ended with a step slow to die counts what it wrote to its end"

# Signalled again as it waits, by a stop's signal, a hang-up or an
# interrupt, the night waits no longer and says what was written by
# then, with the step still dying, and that the wait was cut short.
# The wait once said is how the case knows the trap is past where a
# second signal would end bash. Killed there, as a unit is whose
# time to stop is up, it says no more, having forgotten the word and
# taken away what the step said already. Ended by an interrupt, as
# a hand at a terminal ends it, the night does the same and ends as
# one interrupted does. An interrupt after a stop's signal isn't
# tried: bash was seen to let it end the wait in four runs of five,
# and a case that passes four times in five proves nothing.
for signals in "TERM TERM" "TERM HUP" "TERM KILL" "INT INT" "INT TERM" "INT HUP"; do
  read -r first again <<<"$signals"
  ends=143
  if [ "$first" = INT ]; then
    ends=130
  fi
  disk 950 0 "0 0xmost"
  give
  expect_kept '{"ended":864010800,"free":0,"floor":10737418240}' \
    "a night that ended short leaves the word a night signalled again is to forget"
  KEPT=1 disk 950 50 "m10 lasts"
  metadata 48 22
  : >"$work/writes-on"
  echo "hurried $again" >"$work/dies-slowly"
  ENDED_BY=$first give_ended
  expect_released "a night signalled again ($signals) as it waits ends before the step dies"
  expect_kept "" "a night signalled again ($signals) as it waits keeps no word of the night before"
  if [ "$again" = KILL ]; then
    expect "m10 " 137 "a night killed as it waits ends by the kill"
    expect_unsaid "during its steps" "a night killed as it waits says nothing of what was written"
    continue
  fi
  expect "m10 " "$ends" "a night signalled again ($signals) as it waits ends by the first signal"
  expect_said "under / was written 1.0 GiB during its steps" \
    "a night signalled again ($signals) as it waits for a step says what was written by then"
  expect_said_once "the wait for the last step was cut short, so what it wrote after that" \
    "a night signalled again ($signals) as it waits says the figure is short"
done

# The mount's device is found however a hand names the mount, as
# btrfs takes it: with a blank, a tab, a line break or a backslash in
# its name, which the kernel writes in octal, one before three digits
# of the name's own too, by a folder under it, a slash after it or
# a link to it, and under another mount, whose device isn't its own.
# The table names each mount point resolved, as the kernel's does,
# and its device's name in octal too. It holds a mount this one was
# mounted over, the mounts around it after it, which is the order
# that asks most of the reading, and one whose name only starts as a
# folder's under it does. A name that ends in a line break is among
# them, which a shell drops from what a command says.
real=$(readlink -f "$work")
mkdir -p "$work/mnt/a b/sub" "$work/mnt/a"$'\t'"b" "$work/mnt/a\\b"
mkdir -p "$work/mnt/a"$'\n'"b" "$work/mnt/a\\040b" "$work/mnt/a"$'\n'
ln -s "a b" "$work/mnt/link"
for named in "a b|a\\040b" "a b/sub|a\\040b" "a b/|a\\040b" "link|a\\040b" \
  "a"$'\t'"b|a\\011b" "a\\b|a\\134b" "a"$'\n'"b|a\\012b" "a\\040b|a\\134040b" \
  "a"$'\n'"|a\\012"; do
  disk 950 50 "m10 6" "m25 15"
  metadata 48 22
  ln -s ../dm-3 "$work/devices/mapper/my root"
  printf '%s\n' "40 33 8:1 / $real/mnt/${named#*|} rw shared:4 - ext4 /dev/sda1 rw" \
    "41 40 0:27 /root $real/mnt/${named#*|} rw - btrfs $work/devices/mapper/my\\040root rw" \
    "29 21 8:1 / / rw,noatime shared:2 - ext4 /dev/sda1 rw" \
    "33 29 8:2 / $real/mnt rw,relatime shared:3 - ext4 /dev/sda2 rw" \
    "45 41 8:2 / $real/mnt/${named#*|}/su rw shared:5 - ext4 /dev/sda2 rw" \
    >"$work/mounts"
  AT="$work/mnt/${named%|*}" give
  expect "m10 m25 " 0 "a night on a mount named '${named%|*}' packs as any other"
  expect_said "was written 2.1 GiB during its steps" \
    "a night on a mount named '${named%|*}' says what its own device was written"
done

# A device whose sectors can't be read, named by no line, no device
# at all, gone as a step ran or come again as one did, is said so with
# what the chunks take less, and the night packs the same.
for lost in stat-gone stat-garbled unnamed deviceless went came-again; do
  disk 950 50 "m10 6" "m25 15"
  metadata 48 22
  case "$lost" in
  stat-gone) rm "$work/blocks/dm-3/stat" ;;
  stat-garbled) echo "9 0 72 3 5 0 many 7" >"$work/blocks/dm-3/stat" ;;
  unnamed) echo "33 29 8:2 / /home rw - ext4 /dev/sda2 rw" >"$work/mounts" ;;
  deviceless) echo "29 21 0:27 / / rw - tmpfs none rw" >"$work/mounts" ;;
  went) : >"$work/goes-unread" ;;
  *) : >"$work/came-again" ;;
  esac
  give
  expect "m10 m25 " 0 "a night whose device's sectors are lost ($lost) packs the same"
  expect_said "taking 21.0 GiB less a copy, and what the device under / was written during" \
    "a night whose device's sectors are lost ($lost) says what the chunks take less"
  expect_said "its steps couldn't be read from" \
    "a night whose device's sectors are lost ($lost) says so"
  expect_unsaid "GiB during" "a night whose device's sectors are lost ($lost) gives no figure"
  expect_said "up to 10% full left them taking 6144 MiB less a copy, and what the device" \
    "a night whose device's sectors are lost ($lost) says what its first step handed back"
  expect_said "under / was written during it couldn't be read" \
    "a night whose device's sectors are lost ($lost) says so of its first step"
  expect_unsaid "10% full left them taking 6144 MiB less a copy, and the device" \
    "a night whose device's sectors are lost ($lost) gives its first step no figure"
done

# Each step of packing's that started says what it handed back and
# what the device was written as it ran, in MiB, so what a GiB handed
# back costs in writes is known for each fullness: a step that
# failed, one ended for someone and the one run again after them
# too, and a step that left the chunks taking more says more.
disk 950 50 "m10 6" "m25 15" "m40 5"
metadata 48 22
give
of_step="the step of metadata chunks up to"
expect_said_once "$of_step 10% full left them taking 6144 MiB less a copy, and the device under /" \
  "a step of packing's says what it handed back"
expect_said_once "$of_step 25% full left them taking 15360 MiB less a copy, and the device under" \
  "each step of packing's says what it handed back"
expect_said_times 2 "and the device under / was written 1124 MiB during it" \
  "each step of packing's says what the device was written as it ran"
expect_unsaid "$of_step 40% full" "a step packing never reached says nothing"

disk 950 50 "m10 fails" "m25 -1" "m40 22"
metadata 48 22
give
expect_said_once "$of_step 10% full left them taking 0 MiB less a copy, and the device under /" \
  "a step of packing's that failed says it handed nothing back"
expect_said_once "$of_step 25% full left them taking 1024 MiB more a copy, and the device under" \
  "a step of packing's that left the chunks taking more says more"
expect_said_times 3 "was written 1124 MiB during it" \
  "a step of packing's that failed says what the device was written all the same"

disk 950 50 "m10 21"
metadata 48 22
hold 2
give
expect_said_once "$of_step 10% full left them taking 0 MiB less a copy, and the device under /" \
  "a step ended for someone says it handed nothing back"
expect_said_once "$of_step 10% full left them taking 21504 MiB less a copy, and the device" \
  "the step run after someone went says what it handed back"
expect_said_times 2 "was written 1124 MiB during it" \
  "a step ended for someone and the one run after them say their own writes, not the wait's"

# A step that hands back part of a GiB says it to the MiB.
disk 950 50
metadata 48 22
echo "m10 $((gib + gib / 2)) 1 -" >>"$work/gives"
give
expect_said_once "$of_step 10% full left them taking 1536 MiB less a copy, and the device under" \
  "a step that hands back a GiB and a half says so to the MiB"

disk 950 50 "m10 20"
metadata 48 22
chmod 555 "$work/kept"
give
expect_unsaid "$of_step" "a step of packing's that never started says nothing of itself"

# A device that goes as a later step runs leaves that step's count
# unread: the step says so with no figure, and never the figure of
# the step before it, which was read and says whose writes it holds.
disk 950 50 "m10 6" "m25 15"
metadata 48 22
echo m25 >"$work/goes-unread"
give
expect "m10 m25 " 0 "a night whose device goes as its second step runs packs the same"
expect_said_once "under / was written 1124 MiB during it, by the step and by whatever else wrote" \
  "a step run before the device went says what it was written, and by whom"
expect_said_once "$of_step 25% full left them taking 15360 MiB less a copy, and what the device" \
  "a step the device went under says its count couldn't be read"
expect_unsaid "25% full left them taking 15360 MiB less a copy, and the device" \
  "a step the device went under says no figure, the step before's least of all"

# A unit may name the GiB in no chunk under which the fuller metadata
# chunks are packed too, those past 40% full, whose packing writes
# many times what it hands back: with that much or more in no chunk
# as packing begins a night packs up to 40% full, says why it goes no
# further and ends as a night at 70% does. With less it packs as far
# as any, and a unit that names none packs so whatever is in no
# chunk, saying nothing of it. The room is judged as each step up to
# 40% full is about to start, read again after any wait for someone,
# whose writes may have taken it, and after any step, which hands
# what it empties back; once the step at 40% has started the night
# packs on, and one that stops at 40% waits for nobody before it ends.
# A room no larger than packing wants before it runs is said as one
# that never packs the fuller chunks.
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "with the room its unit names in no chunk, packing stops at chunks 40% full"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing that stops at chunks 40% full says the room that stops it"
expect_said_once "metadata chunks over 40% full are packed too, so packing stops at those" \
  "packing that stops at chunks 40% full says so as it begins"
expect_said_once "25 GiB is empty in metadata chunks after chunks up to 40% full, which is as" \
  "packing that stops at chunks 40% full says how far it went"
expect_said_once "far as they're packed while 100 GiB or more is in no chunk" \
  "packing that stops at chunks 40% full says why that is as far as it goes"
expect_unsaid "70% full" "packing that stops at chunks 40% full says nothing of 70%"

disk 950 100 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "with just the room its unit names in no chunk, packing stops at 40% too"

disk 950 99 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "with under the room its unit names in no chunk, packing goes to 70%"
expect_said_once "99 GiB is in no chunk, under the 100 below which metadata chunks over 40%" \
  "packing that goes on to the fuller chunks says the room that has it do so"
expect_said "which is as far as they're packed" \
  "packing that goes on to the fuller chunks ends as one whose unit names no room"
expect_unsaid "or more is in no chunk" "packing that went to 70% says no room kept it from more"

disk 950 136 "m10 1"
metadata 48 22
someone 1
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait before the first step that leaves under the room named has packing go to 70%"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "the room is judged as it is read after a wait before the first step"
expect_unsaid "136 GiB is in no chunk" "the room as the night began is judged by no step"

disk 950 99 "m10 1"
metadata 48 22
someone 1
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 \
  "a wait before the first step that leaves the room named has packing stop at 40%"
expect_said_once "120 GiB is in no chunk, not under the 100 below which" \
  "the room a wait left is the one that stops packing at 40%"

disk 950 136 "m10 1"
metadata 48 22
hold 2
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m10 m25 m40 m55 m70 " 0 \
  "a wait between two steps that leaves under the room named has packing go on to 70%"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing judged before a wait says what it found then"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "packing judged again after a wait says what differs"
expect_unsaid "or more is in no chunk" \
  "packing that went on to 70% after a wait says no room kept it from more"

disk 950 99 "m10 1" "m55 comes+1"
metadata 48 22
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait once a fuller step has begun leaves packing to go on to 70%"
expect_unsaid "120 GiB is in no chunk" "the room isn't judged once a fuller step has begun"

# The judging runs before the steps at 25% and 40% as before the
# first, and before none after: a wait before the step at 40% is
# judged by, and one after it isn't.
disk 950 136 "m10 1" "m25 comes+1"
metadata 48 22
echo $((60 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait before the step at 40% that leaves under the room named has packing go on to 70%"
expect_said_once "136 GiB is in no chunk, not under the 100 below which" \
  "packing judged before its first step says what it found then"
expect_said_once "60 GiB is in no chunk, under the 100 below which" \
  "packing judged again before the step at 40% says what differs"

disk 950 99 "m10 1" "m40 comes+1"
metadata 48 22
echo $((120 * gib)) >"$work/takes"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 m55 m70 " 0 \
  "a wait once the step at 40% has run leaves packing to go on to 70%"
expect_unsaid "120 GiB is in no chunk" "the room isn't judged once the step at 40% has started"

# What the steps before handed back is in no chunk as the next is
# judged, with nobody come: 3 GiB a copy off the chunks is 6 GiB more
# in no chunk, which here is the room named.
disk 950 95 "m10 3" "m25 1"
metadata 48 22
: >"$work/hands-back"
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "room a step handed back that reaches the room named stops packing at 40%"
expect_said_once "95 GiB is in no chunk, under the 100 below which" \
  "packing judged before its first step says the room it began with"
expect_said_once "101 GiB is in no chunk, not under the 100 below which" \
  "packing judged after a step says the room with what the step handed back"
expect_unsaid "103 GiB is in no chunk" "a judging that finds the same says nothing again"

disk 950 136 "m10 1" "m40 comes+1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "packing that stops at 40% as someone comes ends all the same"
expect_unsaid "balancing waits for them to go" \
  "packing that stops at 40% waits for nobody before it ends"

disk 950 136 "m10 1"
metadata 48 22
give
expect "m10 m25 m40 m55 m70 " 0 "a unit that names no room packs to 70% whatever is in no chunk"
expect_unsaid "below which" "a unit that names no room says nothing of one"

disk 950 50 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=0 give
expect "m10 m25 m40 " 0 "a unit that names no GiB at all never packs the fuller chunks"

# A room no larger than a night wants in no chunk before it packs, 50
# GiB of this disk, is never gone under by a night that packs, and
# the night says so; a larger one says nothing of the kind.
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=50 give
expect "m10 m25 m40 " 0 "a room no larger than packing wants never packs the fuller chunks"
expect_said_once "up to 40% full; a night packs only with 50 GiB or more in no chunk, so with 50" \
  "a room no larger than packing wants is said as one a night never goes under"
expect_said_once "with 50 named the fuller chunks are never packed here" \
  "a room no larger than packing wants says the fuller chunks are never packed"
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=51 give
expect_unsaid "never packed here" "a room larger than packing wants says nothing of never"

# A night that stops at 40% ends and fails by its last step as one at
# 70% does by its own: the step at 40% says no next is tried, and one
# that didn't finish, or none that did, fails the night.
disk 950 136 "m10 1" "m25 1" "m40 fails"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 1 "a night that stops at 40% whose last step fails fails"
expect_said "balancing metadata chunks up to 40% full didn't finish" \
  "a night that stops at 40% whose last step fails says which didn't finish"
expect_said "balancing metadata chunks up to 25% full moved" \
  "a night that stops at 40% says its earlier steps as any night does"
expect_unsaid "up to 40% full failed, so the next step is tried" \
  "a last step at 40% says no next step is tried"

disk 950 136 "m10 fails" "m25 fails" "m40 fails"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 1 "a night that stops at 40% whose every step fails fails"
expect_said "no balance step finished, so metadata chunks still hold 26 GiB empty" \
  "a night that stops at 40% whose every step fails says none finished"

disk 950 136 "m10 1" "m40 0xmost"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 give
expect "m10 m25 m40 " 0 "a last step at 40% that moved its most for nothing ends well"
expect_said "25 GiB is empty in metadata chunks after a step of chunks up to 40% full that moved" \
  "a last step at 40% that moved its most for nothing says chunks as full may be left"

# The room named is GiB, one whole number: anything else is refused
# before anything is read or balanced, by day as by night, with what
# it was read as and a command to try that names one.
for named in ten "100 4" 0100 -1 1.5 1000000 " " "" $'100\n'; do
  disk 950 136 "m10 1"
  metadata 48 22
  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=$named CLOCK=09:00:00 give
  expect "" 64 "fuller chunks packed under '$named' GiB is refused"
  expect_said "packs the fuller metadata chunks under a whole number of GiB in no chunk" \
    "fuller chunks packed under '$named' GiB says what the room is named by"
done
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=ten give
expect "" 64 "fuller chunks packed under a word is refused by night too"
expect_said "  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER was 'ten', not GiB up to 999999, written" \
  "fuller chunks packed under a word says what it was read as and what is taken"
expect_said "  try  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 chunks-given-back /" \
  "fuller chunks packed under a word says a command to try"
# Digits of another alphabet are no number: 100 as Arabic writes it,
# in a locale of wider letters. Bash was seen to match none of them
# to a range or a class of digits in the locales a build has, so the
# case shows the refusal, and not that each digit must be named.
disk 950 136 "m10 1"
metadata 48 22
LC_ALL=$wide CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=$'\331\241\331\240\331\240' give
expect "" 64 "fuller chunks packed under another alphabet's digits is refused"
# Its line to try names the mount as the other refusal's does, and is
# left out where a line can't hold the mount.
tries "/mnt/\$(id)'s" CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=ten
expect "" 64 "fuller chunks packed under a word is refused on a mount with marks in its name"
expect_said "  try  CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=100 chunks-given-back " \
  "fuller chunks packed under a word says its own command to try on such a mount"
expect_reads_back "/mnt/\$(id)'s"
tries $'/mnt/a\n  try  b' CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=ten
expect "" 64 "fuller chunks packed under a word is refused on a mount no line holds"
expect_unsaid "  try  " "a mount no line holds is given no command to try by this refusal either"
disk 950 136 "m10 1"
metadata 48 22
CHUNKS_GIVEN_BACK_PACKED_FULLER_UNDER=999999 give
expect "m10 m25 m40 m55 m70 " 0 "the longest number a setting holds is taken"
