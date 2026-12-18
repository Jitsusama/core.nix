# shellcheck shell=bash
# pbcopy's stand-in for copies-text-on-a-mac.sh: it keeps what it is fed in
# the file HELD names and, beside it, the locale it was told to read it by.
cat > "${HELD:?}"
printf '%s\n' "${LC_CTYPE:-}" > "$HELD.read-as"
