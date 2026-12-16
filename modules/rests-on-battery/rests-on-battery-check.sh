# shellcheck shell=bash # The check runs it with bash.
# Runs rests-on-battery.sh, the script named first, in a scratch folder
# with a stand-in for systemd-ac-power and supplies of its own, and holds
# it to when it lets a unit start and what it says: always on the
# charger; off it only once the file is as old as the bound or missing,
# on batteries over half between them, or over the charge it is given,
# a device's own left out; a start
# let go rests the bound again where the file is the look's, and every
# start goes until the unit writes its own; a look that can't tell lets
# the start go, naming the unit: one asked wrongly, one told nothing of
# the power, one past its bound reading no battery, and one that can't
# keep its file; and it answers its help. It runs the script with
# errexit, nounset and pipefail set, as its package does.
set -euo pipefail

script=$1
work=$(mktemp -d)
cd "$work"
mkdir bin supplies
export POWER_SUPPLIES=$work/supplies
# Three hours, the bound every case is asked with.
bound=10800

fail() {
  echo "✕ $1" >&2
  exit 1
}

# systemd-ac-power as it answers --verbose: it says the word the file
# `charger` holds and ends 0 only for yes, so a read that failed says
# nothing and ends as a no does. It is run by the bash running this,
# since a build has no /usr/bin/env.
printf '#!%s\n' "$BASH" >bin/systemd-ac-power
cat >>bin/systemd-ac-power <<'EOF'
word=$(<"${0%/*}/../charger")
[[ -z $word ]] || echo "$word"
[[ $word == yes ]]
EOF
chmod +x bin/systemd-ac-power
PATH=$work/bin:$PATH

on_charger() { echo yes >charger; }
on_battery() { echo no >charger; }
unsaid() { : >charger; }

# A supply of the machine's by name, a battery at the charge given, which
# says no scope, as a laptop's own often doesn't, unless a third word
# gives one.
battery() {
  mkdir -p "supplies/$1"
  echo Battery >"supplies/$1/type"
  echo "$2" >"supplies/$1/capacity"
  rm -f "supplies/$1/scope"
  [[ -z ${3:-} ]] || echo "$3" >"supplies/$1/scope"
}
no_batteries() { rm -rf supplies/*; }

# Makes the file as old as the hours given.
aged() { touch -d "$2 hours ago" "$1"; }
# Fails, saying the words given last, unless the file was written at
# least, or under, so many seconds ago.
written() {
  local now at
  now=$(date +%s)
  at=$(stat -c %Y "$1")
  case $2 in
  at-least) ((now - at >= $3)) || fail "$4" ;;
  under) ((now - at < $3)) || fail "$4" ;;
  *) fail "written takes at-least or under, not $2" ;;
  esac
}

# Asks the look of a unit, keeping how it ended and what it said.
look() {
  status=0
  said=$(bash -euo pipefail "$script" "$@" 2>&1) || status=$?
}
ends() {
  ((status == $1)) || fail "$2: ended $status, not $1, saying: $said"
}
says() {
  [[ $said == *"$1"* ]] || fail "$2: said «$said», not «$1»"
}

# On the charger every start goes, and the look's own file is touched,
# the unit's own never.
on_charger
battery BAT0 20
look tidy "$bound" --let-go state/tidy
ends 0 "on the charger"
[[ -e state/tidy ]] || fail "on the charger: the start let go wasn't kept"
look repack "$bound" --ran repack.done
ends 0 "on the charger, by the unit's own file"
[[ ! -e repack.done ]] || fail "on the charger: the unit's own file was written"

# Off the charger a unit that ran an hour ago rests, whatever the charge,
# and its file is left as it was.
on_battery
battery BAT0 80
aged state/tidy 1
look tidy "$bound" --let-go state/tidy
ends 1 "an hour off the charger"
says "tidy rests off the charger, rested 1 hours of 3 hours at most" "an hour off the charger"
written state/tidy at-least 3600 "an hour off the charger: the rest was started over"

# Past its bound on a battery over half it starts, and rests again.
aged state/tidy 4
look tidy "$bound" --let-go state/tidy
ends 0 "past its bound"
says "tidy starts off the charger, rested 4 hours of 3 hours at most, the battery at 80%" "past its bound"
written state/tidy under 60 "past its bound: the start let go wasn't kept"
look tidy "$bound" --let-go state/tidy
ends 1 "just let go"

# At half it waits for the charger, and at one over it starts.
aged state/tidy 4
battery BAT0 50
look tidy "$bound" --let-go state/tidy
ends 1 "at half"
says "tidy waits for the charger, rested 4 hours of 3 hours at most, since the battery is at 50%" "at half"
written state/tidy at-least 14400 "at half: the rest was started over"
battery BAT0 51
look tidy "$bound" --let-go state/tidy
ends 0 "one over half"

# A unit never seen to run has rested long enough.
look fresh "$bound" --let-go state/fresh
ends 0 "never seen to run"
says "never seen to run" "never seen to run"
[[ -e state/fresh ]] || fail "never seen to run: the start let go wasn't kept"

# By the unit's own file every start goes until the unit writes it.
aged repack.done 4
look repack "$bound" --ran repack.done
ends 0 "past the unit's own file"
look repack "$bound" --ran repack.done
ends 0 "past the unit's own file, again"
written repack.done at-least 14400 "the unit's own file was touched"
touch repack.done
look repack "$bound" --ran repack.done
ends 1 "the unit's own file written"

# A device's battery says nothing of the machine's, and two of the
# machine's are read as their mean.
aged state/tidy 4
battery BAT0 20
battery mouse 100 Device
look tidy "$bound" --let-go state/tidy
ends 1 "a full mouse beside a low battery"
battery BAT1 70 System
look tidy "$bound" --let-go state/tidy
ends 1 "two batteries at 45% between them"
says "the battery is at 45%" "two batteries at 45% between them"
battery BAT1 90
look tidy "$bound" --let-go state/tidy
ends 0 "two batteries at 55% between them"

# A unit rested exactly its bound starts, and one a second short rests.
battery BAT0 80
now=$(date +%s)
touch -d "@$((now - bound - 1))" state/tidy
look tidy "$bound" --let-go state/tidy
ends 0 "rested its bound"
touch -d "@$((now - bound + 60))" state/tidy
look tidy "$bound" --let-go state/tidy
ends 1 "a minute short of its bound"

# A file dated ahead of the clock says nothing of when the unit ran.
touch -d "2 hours" state/tidy
look tidy "$bound" --let-go state/tidy
ends 0 "a file dated ahead of the clock"
says "tidy starts off the charger, its file dated ahead of the clock" "a file dated ahead of the clock"
written state/tidy under 60 "a file dated ahead of the clock: the start let go wasn't kept"

# Past its bound a unit that can read no battery starts, saying so: with
# no battery, and with one that says no charge. Within its bound it
# rests all the same.
aged state/tidy 4
no_batteries
look tidy "$bound" --let-go state/tidy
ends 0 "no battery"
says "tidy starts off the charger, rested 4 hours of 3 hours at most, since no battery could be read" "no battery"
aged state/tidy 4
battery BAT0 80
rm supplies/BAT0/capacity
look tidy "$bound" --let-go state/tidy
ends 0 "a battery that says no charge"
says "no battery could be read" "a battery that says no charge"
aged state/tidy 1
look tidy "$bound" --let-go state/tidy
ends 1 "no battery read, an hour off the charger"

# Told nothing of the power, the start goes, whatever its rest.
unsaid
battery BAT0 20
aged state/tidy 1
look tidy "$bound" --let-go state/tidy
ends 0 "told nothing of the power"
says "tidy starts, since nothing says where the power comes from" "told nothing of the power"

# A look that can't keep its file lets the start go, naming the unit:
# the folder it would make is a file.
on_battery
battery BAT0 80
touch blocked
look tidy "$bound" --let-go blocked/tidy
ends 0 "a file that can't be kept"
says "tidy starts, since its look failed at line" "a file that can't be kept"

# A unit naming the charge it needs is held to that in place of half,
# however the number is written, and one naming none at all starts on
# a battery nearly spent and on one read as empty. A charge no battery
# can be over, or an empty word, is a look asked wrongly.
aged state/tidy 4
battery BAT0 20
look tidy "$bound" --let-go state/tidy 20
ends 1 "at the charge it names"
says "since the battery is at 20%, not over 20%" "at the charge it names"
battery BAT0 21
look tidy "$bound" --let-go state/tidy 20
ends 0 "one over the charge it names"
aged state/tidy 4
look tidy "$bound" --let-go state/tidy
ends 1 "at 21% with no charge named"
says "not over 50%" "at 21% with no charge named"
battery BAT0 1
look tidy "$bound" --let-go state/tidy 0
ends 0 "needing no charge at all"
says "the battery at 1%" "needing no charge at all"
aged state/tidy 4
battery BAT0 0
look tidy "$bound" --let-go state/tidy 0
ends 0 "needing no charge, on a battery read as empty"
says "the battery at 0%" "needing no charge, on a battery read as empty"
aged state/tidy 4
battery BAT0 8
look tidy "$bound" --let-go state/tidy 08
ends 1 "at a charge written with a nought before it"
says "since the battery is at 8%, not over 8%" "at a charge written with a nought before it"
battery BAT0 9
look tidy "$bound" --let-go state/tidy 08
ends 0 "one over a charge written with a nought before it"
aged state/tidy 4
battery BAT0 80
for charge in half 100 ""; do
  look tidy "$bound" --let-go state/tidy "$charge"
  ends 0 "asked the charge «$charge»"
  says "its look was asked wrongly" "asked the charge «$charge»"
  written state/tidy at-least 14400 "asked the charge «$charge»: the rest was started over"
done

# A look asked wrongly lets the start go and says so.
look tidy "$bound" state/tidy
ends 0 "asked wrongly"
says "its look was asked wrongly" "asked wrongly"
look tidy soon --let-go state/tidy
ends 0 "asked a bound that is no number"

# Its help opens with its name and starts nothing.
look --help
ends 0 "asked its help"
opening=${said%%$'\n'*}
[[ $opening == "rests-on-battery  "* ]] || fail "asked its help: it opens «$opening»"
