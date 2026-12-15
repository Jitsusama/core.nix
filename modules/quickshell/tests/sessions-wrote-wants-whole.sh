#!/usr/bin/env bash
# Holds the reader of the sessions' own lines (sessions-wrote.sh, given as $1) to what it is for:
# it once took a wanted line by its start, so a line that had lost its why was wanted by no
# check (a council, 2026-12-15). Run by each check that reads through it, before it is trusted
# with what the shell said.
set -euo pipefail
reader=$1
said=$(mktemp)
trap 'rm -f "$said"' EXIT
printf '%s\n' 'INFO qml: sessions: opened no ostiole for those: none is installed' > "$said"

if bash "$reader" "$said" 'opened no ostiole for those' > /dev/null; then
  echo "the sessions' reader took a line by its start: it wants each to its end"
  exit 1
fi
if ! bash "$reader" "$said" 'opened no ostiole for those: none is installed' > /dev/null; then
  echo "the sessions' reader refused a line given whole: it wants each as the shell wrote it"
  exit 1
fi
if ! bash "$reader" "$said" 'opened no ostiole for those: none ...' > /dev/null; then
  echo "the sessions' reader refused a start marked as one: three dots end a line that goes on"
  exit 1
fi
