#!/usr/bin/env bash
# Code health and core's every-long-file-says-why name the same folders
# crowded and the same files long, and the ones expected. Each planted
# folder sits at or past the limit of 40 entries beside a note that gives
# its reason in one way, or fails to; each planted code file runs past 800
# lines, or to it, with an opening comment that gives its reason in one way,
# or fails to. Both are run over the planted tree. Takes core's rule;
# code-health, git and python3 come from PATH.
set -euo pipefail

rule=${1:?usage: reasons-as-core-does.sh RULE}
tree=$(mktemp -d)
into=$(mktemp -d)
said=$(mktemp)
trap 'rm -rf "${tree}" "${into}" "${said}"' EXIT
# The planted repository is read with no one's git config, run by hand too.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1

# plant FOLDER FILES NOTE TEXT: FILES files and the note.
plant() {
  local folder=${1} files=${2} note=${3} text=${4} n
  mkdir -p "${tree}/${folder}"
  for ((n = 0; n < files; n++)); do
    : >"${tree}/${folder}/${n}.txt"
  done
  printf '%s\n' "${text}" >"${tree}/${folder}/${note}"
}

# repeat COUNT LINE: LINE, COUNT times.
repeat() {
  local n
  for ((n = 0; n < ${1}; n++)); do
    printf '%s\n' "${2}"
  done
}
# Each run of lines is made once, so a failed repeat fails the script.
lines45=$(repeat 45 'A line.')
lines60=$(repeat 60 'A line.')
stars60=$(repeat 60 ' * A line.')
docs60=$(repeat 60 '//! A line.')
hashes60=$(repeat 60 '# A line.')

# How each note gives its reason, each folder past the limit.
plant silent 41 README.md "Each file is a case."
plant opening 41 README.md "Many entries because each is a case."
# The reason past the 40 lines a code file's opening was once read in.
plant late 41 README.md "${lines45}"$'\n'"Many entries because each is a case."
plant wrapped 41 README.md "$(printf -- '- Many entries\n  because each is one.')"
plant agents 41 AGENTS.md "(Many entries because each is one.)"
plant after 41 README.md "Too Many entries becausewords."
plant before 41 README.md "TooMany entries because each is one."
plant under 41 README.md "_Many entries because_ each is one."
# How entries are counted, none giving a reason: the note counts, and so
# does a folder in the folder.
plant full 39 README.md "At the limit."
plant over 40 README.md "One past it."
plant nested/deep 41 README.md "Deeper down."
for n in $(seq 0 40); do
  plant "folders/${n}" 1 README.md "One of many."
done
printf '%s\n' "Folders only." >"${tree}/folders/README.md"
crowded=$(printf '%s\n' after before folders nested/deep over silent under)

# long FILE OPENING LINES: a code file of OPENING, then LINES lines of code.
long() {
  mkdir -p "${tree}/long"
  {
    printf '%s\n' "${2}"
    repeat "${3}" 'x = 1'
  } >"${tree}/long/${1}"
}
# How each opening comment gives its reason, each file past the limit. On
# 30 November code health read only a file's first 40 lines, and counted
# long 32 files core's rule passed, necromass.py's reason on its 60th.
long silent.py '"""A program."""' 800
long opening.rs '// Long because a table.' 800
long late.py "\"\"\"A program.
${lines60}
Long because one file.
\"\"\"" 800
long block.qml "pragma Singleton
/*
${stars60}
 * Long because one.
 */" 800
long wrapped.rs "${docs60}
/// It grew. Long because
/// one." 800
long shebang.sh "#!/usr/bin/env bash

# A script.
${hashes60}
# Long because one." 800
long after-code.rs '//! A crate.
use x;
// Long because one.' 800
long after-blank.rs '//! A crate.

// It grew. Long because one.' 800
long after-docstring.py '"""A program."""
x = 1
# It grew. Long because one.' 800
long after-banner.rs '/*━━━ A crate ━━━*/
use x;
/* It grew. Long because one. */' 800
long joined.sh '# Long becausewords.' 800
long unopened.rs '// It grew
// Long because one.' 800
# How lines are counted: one at the limit is short.
long full.py '"""A program."""' 799
lengthy=$(printf 'long/%s\n' after-banner.rs after-blank.rs after-code.rs after-docstring.py \
  joined.sh silent.py unopened.rs)

status=0
python3 "${rule}" "${tree}" /dev/null 2>"${said}" >/dev/null || status=$?
if ((status > 1)) || grep -q Traceback "${said}"; then
  cat "${said}" >&2
  echo "core's rule failed to run" >&2
  exit 1
fi
core_crowded=$(sed -n 's/ holds more than .*//p' "${said}" | LC_ALL=C sort)
core_long=$(sed -n 's/ is past 800 lines.*//p' "${said}" | LC_ALL=C sort)

git -C "${tree}" init -q
git -C "${tree}" add -A
git -C "${tree}" -c user.name=planted -c user.email=planted@example.com \
  commit -q -m planted
code-health --repo "planted=${tree}" --ref planted=HEAD --into "${into}" >/dev/null
# named MEASURE: what code health's day names for MEASURE, sorted.
named() {
  python3 -c '
import json, sys
from pathlib import Path
named = json.loads(next(Path(sys.argv[1]).glob("*-named.json")).read_text())
print("\n".join(sorted(named["planted"][sys.argv[2]])))
' "${into}" "${1}"
}
health_crowded=$(named crowded-folders)
health_long=$(named long-files)

failed=0
# agree WHAT EXPECTED CORE HEALTH: say whether both named what was expected.
agree() {
  if [[ "${3}" != "${2}" || "${4}" != "${2}" ]]; then
    printf 'expected these %s:\n%s\n' "${1}" "${2}" >&2
    printf 'core'\''s rule names these:\n%s\n' "${3}" >&2
    printf 'code health names these:\n%s\n' "${4}" >&2
    failed=1
  else
    printf 'both name these %s:\n%s\n' "${1}" "${4}"
  fi
}
agree "folders crowded" "${crowded}" "${core_crowded}" "${health_crowded}"
agree "files long" "${lengthy}" "${core_long}" "${health_long}"
exit "${failed}"
