#!/usr/bin/env bash
# Holds each kit to what its file `made` says, given as pairs KIT WANT:
# WANT is a count of seconds, which the kit must say as its node reads
# it, a plain file at its root whose one line is those digits alone,
# or `none`, for a kit that must lay no such file. Before any kit it
# says what its caller judged as it was evaluated, each `true` or
# `false` in the environment: millisecondsRefused, whether a machine
# saying a count in milliseconds was refused, and lockedReaderStands,
# whether the locked mycelium's src/facts/kit.rs holds each line of the
# reader the caller names.
set -euo pipefail

[[ ${millisecondsRefused:-} == true ]] || {
  echo "a machine that says its sources were made at a count of milliseconds was taken"
  exit 1
}
[[ ${lockedReaderStands:-} == true ]] || {
  echo "the locked mycelium's src/facts/kit.rs lacks a line this check holds its reader of a"
  echo "kit's file made to: read made_at again, then the five lines the check names"
  exit 1
}

while [[ $# -ge 2 ]]; do
  kit=$1
  want=$2
  shift 2
  if [[ $want == none ]]; then
    [[ ! -e "$kit/made" ]] || {
      echo "the kit at $kit lays a file made, though none of its sources says a date"
      exit 1
    }
    continue
  fi
  [[ -f "$kit/made" && ! -L "$kit/made" ]] || {
    echo "the kit at $kit lays no plain file made, though its sources were made at $want"
    exit 1
  }
  mapfile -t lines <"$kit/made"
  [[ ${#lines[@]} -eq 1 ]] || {
    echo "the kit at $kit lays a file made of ${#lines[@]} lines, not the one its node reads"
    exit 1
  }
  IFS= read -r said <"$kit/made" || {
    echo "the kit at $kit lays a file made with no whole first line"
    exit 1
  }
  [[ $said == "$want" ]] || {
    echo "the kit at $kit says it was made at '$said', not at $want"
    exit 1
  }
done
[[ $# -eq 0 ]] || {
  echo "a kit was given with nothing to hold it to: $1"
  exit 2
}
