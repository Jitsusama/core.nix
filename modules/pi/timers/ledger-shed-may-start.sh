# shellcheck shell=bash # Its unit runs it with bash.
# Whether the night's shedding of pi's spend ledger may start, the
# condition its unit starts with: only from 06:00 until 11:00 by UTC,
# only while no call is on, and only while no call's summary is being
# made. The disk's owner set all three on 17 December 2026. The hours
# are the night of the machine the shedding was asked for, said by UTC
# so that the unit reads the same whatever a machine's own clock says;
# a shedding has its drives write several times the ledger's size,
# which a call would hear and a summary's model would wait behind.
#
# A_CALL_IS_ON is the calls module's test: it exits 0 while a call is on
# here or on another of the account's machines, 1 while none is, and
# anything else where it can't tell. Only 1 lets a shedding start, and
# it has 30 seconds to answer, so a machine whose test can't tell sheds
# on no night, and its unit's journal says so each night. A summary is
# being made while a process of the account's runs `call-transcripts
# ask`, as the summarizer's does for one summary.
#
# It ends 0 where a shedding may start and 1 where it may not, saying
# why, which systemd reads as a condition unmet: the unit is skipped
# unfailed. The look only stops a start: a call or a summary that begins
# under a shedding isn't seen, and the shedding goes on beside it.
#
# Usage: pi-ledger-shed-may-start A_CALL_IS_ON

hour=$(date -u +%-H)
if [ "$hour" -lt 6 ] || [ "$hour" -ge 11 ]; then
  echo "No shedding starts: it is hour $hour by UTC, outside 06:00 to 11:00."
  exit 1
fi

on=0
timeout 30 "$1" || on=$?
if [ "$on" -eq 0 ]; then
  echo "No shedding starts: a call is on."
  exit 1
fi
if [ "$on" -ne 1 ]; then
  echo "No shedding starts: $1 ended $on, so whether a call is on can't be told."
  exit 1
fi

account=$(id -u)
if pgrep -u "$account" -f '/call-transcripts ask ' >/dev/null; then
  echo "No shedding starts: a call's summary is being made."
  exit 1
fi
