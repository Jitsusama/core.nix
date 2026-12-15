#!/usr/bin/env bash
# Reads what the shell said running a case of the sessions', given as $1, for each line a check
# wants the shell itself to have written, given after it without the "sessions: " each opens
# with: on a person's own machine the reports are off, so an end said only through them was
# said nowhere there (2026-12-15). A wanted line may be the start of the shell's, which goes on
# to say why. A check that wants none passes.
set -euo pipefail
said=$1
shift
failed=0

for line in "$@"; do
  if ! grep -aqF -- "sessions: $line" "$said"; then
    echo "the shell wrote no line, wanted: sessions: $line"
    failed=1
  fi
done

if [ "$failed" -ne 0 ]; then
  echo "what the sessions said:"
  grep -a 'sessions:' "$said" || true
fi
exit "$failed"
