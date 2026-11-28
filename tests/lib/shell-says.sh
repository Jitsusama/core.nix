# shellcheck shell=bash
# Sourced by a check that starts the shell with its output in a log, `said`,
# and gives it `saying` tenths of a second to say each thing.

# Waits until the shell has said something, or fails saying what it never
# said.
says() {
  local tries
  for tries in $(seq "${saying:?}"); do
    grep -qF "$1" "${said:?}" && return 0
    sleep 0.1
  done
  echo "The shell never said '$1' in $((tries / 10)) s." >&2
  exit 1
}

# Waits until the shell has said something more times than `before`, the
# count taken before what should make it say so, or fails saying so. A line
# the shell said earlier, as a surface it hid once already, would otherwise
# answer `says` at once for one still to come.
says_again() {
  local tries times
  for tries in $(seq "${saying:?}"); do
    times=$(grep -c -F "$1" "${said:?}" || true)
    [[ $times -gt $2 ]] && return 0
    sleep 0.1
  done
  echo "The shell said '$1' no more than its $2 times before, in $((tries / 10)) s." >&2
  exit 1
}
