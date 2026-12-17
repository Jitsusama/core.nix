# shellcheck shell=bash
# xdg-open's stand-in for opens-a-page-on-niri.sh: it says how many words it
# was given and each of them, a line each, in the file OPENED names, which
# the niri that starts it holds.
# shellcheck disable=SC2154 # The check sets OPENED before niri starts.
printf '%s\n' "$#" "$@" >> "$OPENED"
