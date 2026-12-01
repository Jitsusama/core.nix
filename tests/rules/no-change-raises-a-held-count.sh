#!/usr/bin/env bash
# Holds code-health's counts over the tree given at the figures given, each
# MEASURE=FIGURE, having first seen it refuse a planted tree whose count is
# above its figure, naming it, and pass one at its figure. So the check is
# seen to fail before it's trusted to pass.
set -euo pipefail

tree=$1
shift

# The planted tree: one file whose eight lines repeat in another, a run
# code-health counts as repeated; gone however this ends.
scratch=$(mktemp -d)
trap 'rm -rf "${scratch}"' EXIT
planted=${scratch}/tree
mkdir -p "${planted}/modules/a"
seq 1 8 | sed 's/^/let held_line_/; s/$/ = 1;/' >"${planted}/modules/a/one.rs"
cp "${planted}/modules/a/one.rs" "${planted}/modules/a/two.rs"

# The planted count, read from code-health itself, so the refusal below is
# held against what it counts rather than a guess at its rule.
said=$(code-health held "${planted}" duplicated-lines=0 2>&1) || true
count=$(sed -nE 's/^duplicated-lines: ([0-9]+) now, held at 0\..*/\1/p' <<<"${said}")
if [[ -z ${count} || ${count} -eq 0 ]]; then
  printf '%s\n' "${said}" >&2
  echo "code-health held counted no repeated lines in a planted tree repeating eight" >&2
  exit 1
fi

status=0
under=$((count - 1))
said=$(code-health held "${planted}" "duplicated-lines=${under}" 2>&1) || status=$?
if [[ ${status} -ne 77 || ${said} != *"duplicated-lines: ${count} now, held at ${under}."* ]]; then
  printf '%s\n' "${said}" >&2
  echo "code-health held exited ${status} on a count above its figure, not 77 naming it" >&2
  exit 1
fi
if ! said=$(code-health held "${planted}" "duplicated-lines=${count}" 2>&1); then
  printf '%s\n' "${said}" >&2
  echo "code-health held refused a count at its figure" >&2
  exit 1
fi

code-health held "${tree}" "$@"
