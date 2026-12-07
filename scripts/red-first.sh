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
# commit adds are pins where the commit touches tests alone: files under
# a `tests` folder or named `tests.rs`, and in any other Rust file only
# lines under its `#[cfg(test)]` `mod tests`, from the line after the
# one it opens on to the one before the `}` it closes on, or the whole
# of a tests module the commit gives a file that had none. The close is
# the first line after the opening that starts with `}` at the margin
# outside any `r#"` raw string, or the opening line itself where the
# module closes on it: a `}` at the margin in a raw string of no `#`,
# or in a plain string, would still be read as the close. One that
# touches more could carry the change that makes its pin pass, so its
# tests are judged as any are, the check saying which file kept them
# in. So is a name another commit adds too, since results are read by a
# test's last part, and a pin whose words at HEAD, the attributes
# straight above its `#[test]` among them, aren't as its commit left
# them, since a later commit could rewrite one to pass. And so is
# every pin where any `test` commit in the range touches a Rust file
# other than as a test's alone: no `test` commit is reverted, so main's
# code here would hold what that one carries. A commit that says it
# pins and adds no test this can name, as one pinning a script's cases
# or tightening a test already there, is said, and nothing of it is
# counted.
#
# A pin is run on main's code with the rest and must pass there: it is
# said as `pin:` and counted apart. One that fails there held nothing
# and fails the check (exit 1); one ignored or never named can't be
# judged (exit 2). Until 7 December 2026 a pin failed the check beside
# the red test it came with, and until the change after that one a pin
# was left out on its commit's word and never run. The last line of a
# run that ends 0 says both counts.
#
# It reads the repository from its top, wherever it is asked from: git
# reads a path given it as from the folder it is run in.
#
# RED_FIRST_CARGO names the cargo to run, for this script's own tests.
set -euo pipefail

usage="red-first.sh BASE HEAD"
base=$(git rev-parse --verify "${1:?Name the base: ${usage}}^{commit}")
head=$(git rev-parse --verify "${2:?Name the head: ${usage}}^{commit}")
cargo=${RED_FIRST_CARGO:-cargo}
top=$(git rev-parse --show-toplevel)
cd "${top}"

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

# The lines a file's own tests module opens and closes on, as commit
# `$1` holds file `$2`: its `#[cfg(test)]` over `mod tests {`, and the
# first line after it that starts with `}` at the margin, or the line
# it opens on where it closes there too. A line that starts inside a
# raw string (`r#"` to its `"#`, of however many `#`) is none of
# these. Nothing where it has no such module or the file can't be read.
tests_of() {
  git show "$1:$2" 2> /dev/null | awk '
    # The mark that closes the raw string `line` ends inside, or
    # nothing, where it starts inside the one `mark` closes, if any.
    function left_open(line, mark,    i) {
      while (1) {
        if (mark != "") {
          i = index(line, mark)
          if (!i) return mark
          line = substr(line, i + length(mark))
          mark = ""
        } else {
          if (!match(line, /(^|[^A-Za-z0-9_])b?r#+"/)) return ""
          mark = substr(line, RSTART, RLENGTH)
          line = substr(line, RSTART + RLENGTH)
          gsub(/[^#]/, "", mark)
          mark = "\"" mark
        }
      }
    }
    { was = raw; raw = left_open($0, raw) }
    was != "" || said { next }
    opens && /^\}/ { print opens, NR; opens = 0; said = 1; next }
    opens { next }
    /^#\[cfg\(test\)\]$/ { at = NR; next }
    at && /^(pub(\([a-z]+\))? )?mod tests \{.*\}[[:space:]]*$/ { print at, NR; said = 1; next }
    at && /^(pub(\([a-z]+\))? )?mod tests \{/ { opens = at; next }
    { at = 0 }
  ' || true
}

# The test `$3` as commit `$1` holds it in file `$2`: the attributes
# straight above its test attribute, a line each, and that attribute
# through the line its function closes on, or nothing.
words_of() {
  git show "$1:$2" 2> /dev/null | awk -v name="$3" '
    said { next }
    taking {
      print
      if (substr($0, 1, length(margin) + 1) == margin "}") said = 1
      next
    }
    /^[[:space:]]*#\[(tokio::)?test([](]|$)/ {
      held = above == "" ? $0 : above "\n" $0
      above = ""
      holding = 1
      next
    }
    holding && /^[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
      holding = 0
      line = $0
      sub(/^[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
      sub(/[^A-Za-z0-9_].*$/, "", line)
      if (line != name) next
      print held
      print
      if ($0 ~ /\}[[:space:]]*$/) { said = 1; next }
      margin = $0
      sub(/[^[:space:]].*$/, "", margin)
      taking = 1
      next
    }
    holding { held = held "\n" $0; next }
    /^[[:space:]]*#\[/ { above = above == "" ? $0 : above "\n" $0; next }
    { above = "" }
  ' || true
}

# The first file commit `$1` touches other than as a test's alone, or
# nothing: any file under a `tests` folder or a Rust file named
# `tests.rs` is a test's, and so is a Rust file's change wholly inside
# its tests module, before the commit and after it, or wholly the tests
# module the commit gives a file that had none. A file changed in no
# line it can read, as in its mode alone, is no test's alone. Where
# `$2` is `rust`, a file that is no Rust is passed over.
not_tests_alone() {
  local sha=$1 only=${2:-} file before after hunks outside
  local touched
  touched=$(git -c core.quotePath=false diff --no-renames --name-only "${sha}^" "${sha}")
  while read -r file; do
    [[ -n ${file} ]] || continue
    case ${file} in
      tests/* | */tests/*) continue ;;
      tests.rs | */tests.rs) continue ;;
      *.rs) ;;
      *)
        if [[ ${only} == rust ]]; then
          continue
        fi
        echo "${file}"
        return
        ;;
    esac
    before=$(tests_of "${sha}^" "${file}")
    after=$(tests_of "${sha}" "${file}")
    hunks=$(git diff --no-color --no-renames --unified=0 "${sha}^" "${sha}" \
      -- ":(literal)${file}")
    if [[ -z ${after} ]] || ! grep -q '^@@ ' <<< "${hunks}"; then
      echo "${file}"
      return
    fi
    outside=$(awk -v before="${before}" -v after="${after}" '
      # A side of no lines names the line it comes after; a side of
      # some names its first and how many. Inside is after the line the
      # module opens on, the one under its `#[cfg(test)]`, and before
      # the one it closes on.
      function inside(side, bounds,    at, lines, bound) {
        split(bounds, bound, " ")
        at = side
        sub(/^[-+]/, "", at)
        lines = at ~ /,/ ? at : at ",1"
        sub(/,.*/, "", at)
        sub(/.*,/, "", lines)
        if (lines + 0 == 0) return at + 0 >= bound[1] + 1 && at + 0 < bound[2]
        return at + 0 > bound[1] + 1 && at + lines - 1 < bound[2]
      }
      # A file that had no tests module: lines added alone, each of
      # them the new module'"'"'s, its `#[cfg(test)]` to its close.
      function its_module(old, new, bounds,    at, lines, bound) {
        split(bounds, bound, " ")
        if (old !~ /,0$/) return 0
        at = new
        sub(/^[-+]/, "", at)
        lines = at ~ /,/ ? at : at ",1"
        sub(/,.*/, "", at)
        sub(/.*,/, "", lines)
        return lines + 0 > 0 && at + 0 >= bound[1] && at + lines - 1 <= bound[2]
      }
      /^@@ / {
        if (before == "" ? its_module($2, $3, after) : inside($2, before) && inside($3, after)) next
        print "outside"
        exit
      }
    ' <<< "${hunks}")
    if [[ -n ${outside} ]]; then
      echo "${file}"
      return
    fi
  done <<< "${touched}"
}

# The tests commit `$1` adds whose words HEAD holds otherwise than the
# commit left them, a line each: a later commit that rewrote one could
# have made it pass, so it is no longer the pin its commit says.
changed_since() {
  local sha=$1 file name files added was now
  files=$(git -c core.quotePath=false diff --no-renames --name-only "${sha}^" "${sha}" -- '*.rs')
  while read -r file; do
    [[ -n ${file} ]] || continue
    added=$(git diff --no-color --unified=0 "${sha}^" "${sha}" -- ":(literal)${file}" | named)
    while read -r name; do
      [[ -n ${name} && ${name} != '?' ]] || continue
      was=$(words_of "${sha}" "${file}" "${name}")
      now=$(words_of "${head}" "${file}" "${name}")
      if [[ -z ${was} || ${was} != "${now}" ]]; then
        echo "${name}"
      fi
    done <<< "${added}"
  done <<< "${files}"
}

# The pins: tests a `test` commit that says it pins adds, where it
# touches tests alone, no other commit adds the name, and HEAD holds
# the test as the commit left it. A commit that says it pins and adds
# no Rust test has none to run, and is said. A `test` commit, pin or
# not, is left in main's code below, so one that touches a Rust file
# other than as a test's alone stands in every pin's way.
changes=$(git rev-list --format='%H %s' --no-commit-header "${base}..${head}")
pinned="" others="" stands=""
while read -r sha subject; do
  [[ -n ${sha} ]] || continue
  adds=$(git diff --no-color --unified=0 "${sha}^" "${sha}" -- '*.rs' | named)
  if [[ ${subject} == test\(* || ${subject} == test:* ]]; then
    code=$(not_tests_alone "${sha}" rust)
    if [[ -n ${code} ]]; then
      stands+="${sha:0:12} (${subject}) is a \`test\` commit, so main's code here keeps it, but"
      stands+=" it touches ${code}, which isn't a test's alone, so every pin is judged as any"
      stands+=" test is."$'\n'
    fi
  fi
  if [[ -z ${adds} && ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
    echo "${sha:0:12} (${subject}) says it pins and adds no test this can name, so" \
      "nothing of it is counted here."
    continue
  fi
  if [[ ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
    kept_in=$(not_tests_alone "${sha}")
    if [[ -z ${kept_in} ]]; then
      changed=$(changed_since "${sha}")
      while read -r name; do
        [[ -n ${name} ]] || continue
        echo "${sha:0:12} (${subject}) pins ${name}, but HEAD's ${name} isn't as that" \
          "commit left it, so it is judged as any test is."
        others+="${name}"$'\n'
      done <<< "${changed}"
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
if [[ -n ${pins} && -n ${stands} ]]; then
  printf '%s' "${stands}"
  pins=""
fi
declare -A pin=()
while read -r name; do
  [[ -n ${name} ]] || continue
  pin[${name}]=1
done <<< "${pins}"

merges=$(git rev-list --merges "${base}..${head}")
if [[ -n ${merges} ]]; then
  echo "Can't judge: BASE..HEAD holds merges, so no one set of commits is the change:"
  echo "${merges}"
  exit 2
fi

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

# Every name as a filter, pins among them, so one run builds once; a
# filter matches more than its own test, so only a result whose last
# part is the name counts.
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
green=() unheld=() unnamed=() skipped=() unclear=() reds=0 held=0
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
    ok)
      if [[ -n ${pin[${name}]:-} ]]; then
        echo "pin: ${name}"
        held=$((held + 1))
      else
        green+=("${name}")
      fi
      ;;
    FAILED)
      if [[ -n ${pin[${name}]:-} ]]; then
        unheld+=("${name}")
      else
        echo "red: ${name}"
        reds=$((reds + 1))
      fi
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
fi
if ((${#unheld[@]})); then
  echo "These a \`test\` commit says it pins, but they fail on main's code alone," \
    "so they pin nothing that held there: ${unheld[*]}"
fi
if ((${#green[@]} + ${#unheld[@]})); then
  exit 1
fi
if ((${#unnamed[@]} + ${#skipped[@]} + ${#unclear[@]})); then
  exit 2
fi
plural=pins
((held != 1)) || plural=pin
echo "${reds} red first, ${held} ${plural} that passed before."
