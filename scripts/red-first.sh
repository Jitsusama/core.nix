#!/usr/bin/env bash
# Whether each test a change adds fails on the code it changes: on 29
# November a test of a reply passed with the reply's handling deleted, and
# six of a tracker's cases of a test that can't fail were this
# repository's. A test that passes without its change proves nothing of it.
#
#   red-first.sh BASE HEAD
#
# The tests HEAD adds over BASE are named from the diff: a function added
# under an added `#[test]` or `#[tokio::test]`, other added attributes,
# however many lines each spans, between them. Main's code alone is HEAD
# with every commit in BASE..HEAD reverted but its tests' own, each a
# `test` commit (`test(scope): ...`), as a change here lands its test
# first. That tree is laid in a clone of its own and the named tests run
# there; each must fail. A test that passes is named and the script fails.
# Where it can't judge, it fails saying why: a BASE that isn't HEAD's own,
# a test attribute over no function it can name, a merge in the range, a
# commit that won't revert cleanly, a tree that doesn't compile, a test
# ignored or never named, or results of one name that disagree.
#
# Where CARGO_TARGET_DIR names a build folder, main's code is built into
# a folder under it of this tree's own, `red-first-` and a sum of the
# tree's path: cargo keys the crate alike in every tree, so a tree whose
# sources read older than a build of main's code made in a shared folder
# would run that build as its own, as one did on 5 December. A tree's
# runs share theirs, so only the first builds what the crate needs.
#
# A test that pins what already held passes on main's code by its
# nature, and is wanted: it goes in a `test` commit of its own whose
# subject says it pins (`test(scope): pin that ...`). The tests such a
# commit adds are left out, named and counted, where the commit touches
# tests alone: files under a `tests` folder or named `tests.rs`, and in
# any other Rust file only lines under its `#[cfg(test)]` `mod tests`.
# One that touches more could carry the change that makes its pin pass,
# so its tests are judged as any are, the check saying which file kept
# them in; and a name another commit adds too is judged, since results
# are read by a test's last part. Until 7 December 2026 a pin failed the
# check beside the red test it came with.
#
# RED_FIRST_CARGO names the cargo to run, for this script's own tests.
set -euo pipefail

usage="red-first.sh BASE HEAD"
base=$(git rev-parse --verify "${1:?Name the base: ${usage}}^{commit}")
head=$(git rev-parse --verify "${2:?Name the head: ${usage}}^{commit}")
cargo=${RED_FIRST_CARGO:-cargo}

if ! git merge-base --is-ancestor "${base}" "${head}"; then
  echo "Can't judge: BASE isn't an ancestor of HEAD, so the diff and the commits to revert disagree; rebase HEAD onto BASE."
  exit 2
fi

# A function added under an added test attribute, the added lines between
# them (more attributes, each over as many lines as it takes) skipped. A
# test attribute reaching an unchanged line, another test attribute or the
# end before any function is printed as `?`, as no test can be named.
named() {
  awk '
  /^\+[[:space:]]*#\[(tokio::)?test([](]|$)/ {
    if (armed) print "?"
    armed = 1
    next
  }
  armed && /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    line = $0
    sub(/^\+[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    print line
    armed = 0
    next
  }
  armed && /^\+/ { next }
  armed { print "?"; armed = 0 }
  END { if (armed) print "?" }
'
}
found=$(git diff --no-color --unified=0 "${base}" "${head}" -- '*.rs' | named)
if grep -qx '?' <<< "${found}"; then
  echo "Can't judge: HEAD adds a test attribute over no function this can name."
  exit 2
fi
names=$(sort -u <<< "${found}" | sed '/^$/d')
if [[ -z ${names} ]]; then
  echo "HEAD adds no test over BASE, so there's nothing to judge."
  exit 0
fi

# The line a file's own tests module opens on, as commit `$1` holds file
# `$2`: its `#[cfg(test)]` over `mod tests {`, or nothing.
tests_from() {
  git show "$1:$2" 2> /dev/null | awk '
    /^#\[cfg\(test\)\]$/ { at = NR; next }
    at && /^(pub(\([a-z]+\))? )?mod tests \{/ { print at; exit }
    { at = 0 }
  ' || true
}

# The first file commit `$1` touches other than as a test's alone, or
# nothing: any file under a `tests` folder or a Rust file named
# `tests.rs` is a test's, and so is a Rust file's change wholly under
# its tests module, before the commit and after it.
not_tests_alone() {
  local sha=$1 file before after hunks outside
  local touched
  touched=$(git diff --no-renames --name-only "${sha}^" "${sha}")
  while read -r file; do
    [[ -n ${file} ]] || continue
    case ${file} in
      tests/* | */tests/*) continue ;;
      tests.rs | */tests.rs) continue ;;
      *.rs) ;;
      *)
        echo "${file}"
        return
        ;;
    esac
    before=$(tests_from "${sha}^" "${file}")
    after=$(tests_from "${sha}" "${file}")
    if [[ -z ${before} || -z ${after} ]]; then
      echo "${file}"
      return
    fi
    hunks=$(git diff --no-color --no-renames --unified=0 "${sha}^" "${sha}" -- "${file}")
    outside=$(awk -v before="${before}" -v after="${after}" '
      # A side of no lines names the line it comes after, which may be
      # the one the module opens on; a side of some names its first.
      function under(side, opens,    at, none) {
        none = side ~ /,0$/
        at = side
        sub(/^[-+]/, "", at)
        sub(/,.*/, "", at)
        return none ? at + 0 >= opens + 1 : at + 0 > opens + 1
      }
      /^@@ / && !(under($2, before) && under($3, after)) { print "outside"; exit }
    ' <<< "${hunks}")
    if [[ -n ${outside} ]]; then
      echo "${file}"
      return
    fi
  done <<< "${touched}"
}

# The tests left out as pins: those a `test` commit that says it pins
# adds, where it touches tests alone and no other commit adds the name.
changes=$(git rev-list --format='%H %s' --no-commit-header "${base}..${head}")
pinned="" others=""
while read -r sha subject; do
  [[ -n ${sha} ]] || continue
  adds=$(git diff --no-color --unified=0 "${sha}^" "${sha}" -- '*.rs' | named)
  if [[ ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
    kept_in=$(not_tests_alone "${sha}")
    if [[ -z ${kept_in} ]]; then
      pinned+="${adds}"$'\n'
      continue
    fi
    echo "${sha:0:12} (${subject}) says it pins, but touches ${kept_in}," \
      "which isn't a test's alone, so its tests are judged as any are."
  fi
  others+="${adds}"$'\n'
done <<< "${changes}"
pinned=$(sort -u <<< "${pinned}")
others=$(sort -u <<< "${others}")
pins=$(comm -12 <(printf '%s\n' "${names}") <(printf '%s\n' "${pinned}"))
pins=$(comm -23 <(printf '%s\n' "${pins}") <(printf '%s\n' "${others}") | sed '/^$/d')
left=0
if [[ -n ${pins} ]]; then
  left=$(wc -l <<< "${pins}")
  left=${left//[[:space:]]/}
  names=$(comm -23 <(printf '%s\n' "${names}") <(printf '%s\n' "${pins}"))
fi
plural=pins
((left != 1)) || plural=pin
if ((left > 0)); then
  echo "Left out ${left} ${plural}, which a \`test\` commit that says it pins" \
    "added: ${pins//$'\n'/ }"
fi
if [[ -z ${names} ]]; then
  echo "HEAD adds no test over BASE but ${left} ${plural}, so there's nothing to judge."
  exit 0
fi

merges=$(git rev-list --merges "${base}..${head}")
if [[ -n ${merges} ]]; then
  echo "Can't judge: BASE..HEAD holds merges, so no one set of commits is the change:"
  echo "${merges}"
  exit 2
fi

top=$(git rev-parse --show-toplevel)
if [[ -n ${CARGO_TARGET_DIR:-} ]]; then
  sum=$(cksum <<< "${top}")
  export CARGO_TARGET_DIR="${CARGO_TARGET_DIR}/red-first-${sum%% *}"
fi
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

# Each result whose last part is the name, as libtest says it: `ok`,
# `FAILED` or `ignored`, after a `- should panic` where the test has one.
green=() unnamed=() skipped=() unclear=() reds=0
for name in "${asked[@]}"; do
  verdicts=$(awk -v name="${name}" '
    $1 == "test" {
      for (i = 3; i < NF; i++) if ($i == "...") break
      if (i == NF) next
      n = split($2, part, "::")
      if (part[n] == name) { v = $(i + 1); sub(/,$/, "", v); print v }
    }
  ' <<< "${ran}" | sort -u)
  case ${verdicts} in
    '') unnamed+=("${name}") ;;
    ok) green+=("${name}") ;;
    FAILED)
      echo "red: ${name}"
      reds=$((reds + 1))
      ;;
    *ignored*) skipped+=("${name}") ;;
    *) unclear+=("${name}") ;;
  esac
done
if ((${#unnamed[@]})); then
  echo "Can't judge: the run named no result for ${unnamed[*]}, so it may not be built."
fi
if ((${#skipped[@]})); then
  echo "Can't judge: ${skipped[*]} is ignored, so it never ran."
fi
if ((${#unclear[@]})); then
  echo "Can't judge: tests of the same name elsewhere disagree with ${unclear[*]}."
fi
if ((${#green[@]})); then
  echo "These pass on main's code alone, so they prove nothing of HEAD's change: ${green[*]}"
  exit 1
fi
if ((${#unnamed[@]} + ${#skipped[@]} + ${#unclear[@]})); then
  exit 2
fi
echo "${reds} red first, ${left} ${plural} left out."
