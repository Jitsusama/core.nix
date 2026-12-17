# shellcheck shell=bash
# What each program of commands-agree-planted.nix's family opens with: it
# answers its help under the name it's run by, as a script keeps
# docs/commands.md by hand. The wrapper ends it with how any other line
# exits, which is where the check is to pass it or fail it.
if [[ ${1-} == --help ]]; then
  printf '%s\n\n  Does nothing, for commands-agree to read.\n' "${0##*/}"
  exit 0
fi
