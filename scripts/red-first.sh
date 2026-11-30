#!/usr/bin/env bash
# Whether each test a change adds fails on the code it changes: on 29
# November a test of a reply passed with the reply's handling deleted, and
# six of a tracker's cases of a test that can't fail were this
# repository's. A test that passes without its change proves nothing of it.
#
#   red-first.sh BASE HEAD
#
# The tests HEAD adds over BASE are named from the diff: a function added
# under an added `#[test]` or `#[tokio::test]`. Main's code alone is HEAD
# with every commit in BASE..HEAD reverted but its tests' own, each a
# `test` commit (`test(scope): ...`), as a change here lands its test
# first. That tree is laid in a clone of its own and the named tests run
# there; each must fail. A test that passes is named and the script fails.
# Where it can't judge, it fails saying why: a merge in the range, a commit
# that won't revert cleanly, a tree that doesn't compile, or a test the run
# never names.
#
# RED_FIRST_CARGO names the cargo to run, for this script's own tests.
set -euo pipefail

usage="red-first.sh BASE HEAD"
base=$(git rev-parse --verify "${1:?Name the base: ${usage}}^{commit}")
head=$(git rev-parse --verify "${2:?Name the head: ${usage}}^{commit}")
cargo=${RED_FIRST_CARGO:-cargo}

# A function added right under an added test attribute, other attributes
# between them allowed; an unchanged line between them breaks it off.
names=$(git diff --no-color --unified=0 "${base}" "${head}" -- '*.rs' | awk '
  /^\+[[:space:]]*#\[(tokio::)?test([](]|$)/ { armed = 1; next }
  armed && /^\+[[:space:]]*#\[/ { next }
  armed && /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    line = $0
    sub(/^\+[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    print line
  }
  { armed = 0 }
' | sort -u)
if [[ -z ${names} ]]; then
  echo "HEAD adds no test over BASE, so there's nothing to judge."
  exit 0
fi

merges=$(git rev-list --merges "${base}..${head}")
if [[ -n ${merges} ]]; then
  echo "Can't judge: BASE..HEAD holds merges, so no one set of commits is the change:"
  echo "${merges}"
  exit 2
fi

top=$(git rev-parse --show-toplevel)
changes=$(git rev-list --format='%H %s' --no-commit-header "${base}..${head}")
red=$(mktemp -d)
trap 'rm -rf "${red}"' EXIT
git clone -q --shared --no-checkout "${top}" "${red}/tree"
cd "${red}/tree"
git -c advice.detachedHead=false checkout -q "${head}"
# Newest first, so each revert meets the code as its commit left it.
while read -r sha subject; do
  if [[ ${subject} == test\(* || ${subject} == test:* ]]; then
    continue
  fi
  if ! git -c core.editor=true revert --no-commit "${sha}" > /dev/null 2>&1; then
    echo "Can't judge: ${sha:0:12} (${subject}) doesn't revert cleanly over the commits after it."
    exit 2
  fi
done <<< "${changes}"

# Every name as a filter, so one run builds once; a filter matches more
# than its own test, so only a result whose last part is the name counts.
mapfile -t asked <<< "${names}"
ran=$("${cargo}" test --no-fail-fast -- "${asked[@]}" 2>&1) || true
if [[ ${ran} == *"error: could not compile"* || ${ran} == *$'\nerror['* ]]; then
  echo "Can't judge: main's code with HEAD's tests doesn't compile:"
  grep -E '^error' <<< "${ran}" || true
  exit 2
fi
if ! grep -qE '^test .* \.\.\. ' <<< "${ran}"; then
  echo "Can't judge: the run said no test's result, ending:"
  tail -n 20 <<< "${ran}"
  exit 2
fi

green=() unnamed=()
for name in "${asked[@]}"; do
  verdicts=$(awk -v name="${name}" '
    $1 == "test" && $3 == "..." {
      n = split($2, part, "::")
      if (part[n] == name) print $4
    }
  ' <<< "${ran}")
  if [[ -z ${verdicts} ]]; then
    unnamed+=("${name}")
  elif [[ ${verdicts} == *ok* ]]; then
    green+=("${name}")
  else
    echo "red: ${name}"
  fi
done
if ((${#unnamed[@]})); then
  echo "Can't judge: the run named no result for ${unnamed[*]}, so it may be ignored or not built."
fi
if ((${#green[@]})); then
  echo "These pass on main's code alone, so they prove nothing of HEAD's change: ${green[*]}"
  exit 1
fi
if ((${#unnamed[@]})); then
  exit 2
fi
