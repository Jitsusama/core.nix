# shellcheck shell=bash
# A foreground program for slices-vm-test.py, run with bash in app.slice, and
# a stand-in session for hosts-vm-test.py, in agents.slice: it
# waits a tenth of a second, the given number of times, and writes to the
# given file how late its worst wake was, in microseconds. Every wait is a
# builtin read on a pipe nothing writes to, so no process it starts adds to
# the lateness it measures; a machine short of memory or CPU shows in it.
# Its arguments are sleep's path, the count and the file.
#
# A wake is late by what the machine kept it waiting, not by what the host
# beneath took: on a host running dozens of other machines, it can hold a
# processor of this one for longer than a tenth of a second, and nothing
# this machine does can wake on time through that. So each wake's lateness
# is less what the host took, while it waited, from the processor it woke
# on, as the kernel counts it in /proc/stat's steal, in ticks of a
# hundredth of a second (Linux's USER_HZ on every machine that runs these
# tests), and never by more than it was late.
set -u
# The sleep only holds the pipe open; it never ends, so its status is moot.
exec 3< <("$1" infinity || true)
# Each processor's steal, read into the named array by its number, with
# builtins alone, so reading it starts nothing either.
stolen() {
  local -n into=$1
  local name steal _
  while read -r name _ _ _ _ _ _ _ steal _; do
    if [[ ${name} == cpu[0-9]* ]]; then
      # shellcheck disable=SC2034 # A name for the caller's array, which this fills.
      into[${name#cpu}]=${steal}
    fi
  done < /proc/stat
}
declare -a was=() now=()
worst=0
for ((i = 0; i < $2; i++)); do
  stolen was
  before=${EPOCHREALTIME/./}
  read -r -t 0.1 -u 3 || true
  late=$((${EPOCHREALTIME/./} - before - 100000))
  stolen now
  # The processor it woke on is its stat's thirty-ninth figure; bash's
  # name, its second, holds no space.
  read -r -a own < /proc/$$/stat
  took=$(((now[own[38]] - was[own[38]]) * 10000))
  ((took > late)) && took=${late}
  ((took > 0)) && late=$((late - took))
  if ((late > worst)); then
    worst=${late}
  fi
done
echo "${worst}" > "$3.tmp"
mv "$3.tmp" "$3"
