#!/usr/bin/env bash
# Code health's hour holds a repository to the figures it holds itself
# at, as the ref read says them in the file `--held-in` names, ahead of
# the targets its machine gives: the figure merged, though the working
# tree holds another since, while a measure the file gives no figure
# keeps its machine's. Once the ref holds a file that can't be read, the
# machine's target holds again and the read warns of the file. Takes
# nothing; code-health, git and python3 come from PATH.
set -euo pipefail

repo=$(mktemp -d)
day=$(mktemp -d)
warned=$(mktemp)
trap 'rm -rf "${repo}" "${day}" "${warned}"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null

# holds FIGURE: the repository's own file, holding its suppressions at
# FIGURE.
holds() {
  mkdir -p "${repo}/rules"
  printf '{\n  held = {\n    suppressions = %s;\n  };\n' "${1}" >"${repo}/rules/held.nix"
  printf '  setOn = {\n    suppressions = "2026-12-05";\n  };\n}\n' >>"${repo}/rules/held.nix"
}

# merged: what the working tree holds, as the ref read holds it.
merged() {
  git -C "${repo}" add -A
  git -C "${repo}" -c user.name=someone -c user.email=someone@example.com \
    commit -q -m "its own figures"
}

# target MEASURE: what the hour holds the repository's MEASURE to, its
# machine holding its suppressions at 3 and its long files at 2.
target() {
  code-health --repo "own=${repo}" --ref own=HEAD --held-in own=rules/held.nix \
    --target own/suppressions=3 --target own/long-files=2 --into "${day}" \
    >/dev/null 2>"${warned}"
  python3 -c '
import json, sys
from pathlib import Path
hour = json.loads(Path(sys.argv[1]).read_text())
print(next(m["target"] for m in hour["measures"] if m["measure"] == sys.argv[2]))
' "${day}/hour.json" "${1}"
}

failed=0
# expect WHAT WANTED GOT: say WHAT where GOT isn't WANTED.
expect() {
  if [[ "${3}" != "${2}" ]]; then
    printf '%s: held to %s, not %s\n' "${1}" "${3}" "${2}" >&2
    failed=1
  fi
}

git -C "${repo}" init -q
holds 7
merged
holds 9
got=$(target suppressions)
expect "the figure its ref holds, not its machine's or its working tree's" 7.0 "${got}"
if grep -q 'held\.nix' "${warned}"; then
  cat "${warned}" >&2
  echo "a file read whole was warned of" >&2
  failed=1
fi
got=$(target long-files)
expect "a measure it gives no figure of its own" 2.0 "${got}"

holds some
merged
got=$(target suppressions)
expect "a figure in a file that can't be read" 3.0 "${got}"
if ! grep -q 'held\.nix' "${warned}"; then
  cat "${warned}" >&2
  echo "a file that can't be read wasn't warned of" >&2
  failed=1
fi
exit "${failed}"
