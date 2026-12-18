# shellcheck shell=bash
# Quickshell's stand-in for copies-text-on-niri.sh: asked anything, as
# copy-text asks the shell to show a sign of a copy, it writes in
# `sign.asked` of the runtime folder it was asked under the words it was
# asked with, that folder, the home and the locale, a line each, and
# answers what `sign.says` there holds. `waits` answers nothing for longer
# than copy-text waits, and `shown and fails` says the sign is shown and
# ends as a call that failed. With no such file it fails, as a call does
# where no shell runs.
runtime=${XDG_RUNTIME_DIR:?}
printf '%s\n' "$*" "$runtime" "${HOME:-}" "${LANG:-}" > "$runtime/sign.asked"
if [ ! -r "$runtime/sign.says" ]; then
  echo "the shell's stand-in has no answer to give" >&2
  exit 1
fi
says=$(< "$runtime/sign.says")
case "$says" in
waits)
  # copy-text ends the call at its five seconds, which is the case.
  exec sleep 60
  ;;
"shown and fails")
  echo shown
  exit 1
  ;;
*) printf '%s\n' "$says" ;;
esac
