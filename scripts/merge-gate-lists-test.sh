#!/usr/bin/env bash
# The merge gate's cases for the lists a landing is judged by, in a
# repository of its own made here: asked whether a main may be taken,
# the gate holds it to the checks the gate in that main's own tree
# names, where that gate can say them, and to its own lists, whole,
# where it can't; and a head arriving to merge is held to main's lists
# whatever gate it brings. A main from before a check joined the lists
# holds a gate that doesn't name it and a flake that doesn't hold it,
# so nothing can be built there to pass it: from the merge that made a
# twelfth check wait, on 10 December 2026, until the change after,
# main's gate gave no main before that one a yes.
#
#   merge-gate-lists-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-lists-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
cd "${work}/tree"
mkdir nix scripts src
cp "${counts}" nix/counts.sh
echo '#[allow(dead_code)]' > src/old.rs
printf '%s\n' "# Waiting." "src/old.rs 1" > nix/suppressions-waiting.txt
joined=mycelium-type-checks-for-a-mac
sed "/^  ${joined}\$/d" "${gate}" > scripts/merge-gate.sh
if cmp -s "${gate}" scripts/merge-gate.sh; then
  echo "FAIL the gate names no ${joined} to take out, so the cases below judge nothing" >&2
  exit 1
fi
git add nix scripts src
before=$(commit "a gate from before the check joined")
# One that names a check the gate here doesn't, as a main would whose
# check was since taken out of the lists.
sed 's/^  toml-is-clean$/&\n  told-apart/' "${gate}" > scripts/merge-gate.sh
git add scripts
wider=$(commit "a gate naming one more")
# Gates that can't say their lists. One whose answer holds a line that
# is no check named whole.
cat > scripts/merge-gate.sh << 'LOOSE'
[[ ${1-} == --asks ]] && echo checks.x86_64-linux.mycelium
echo any check at all
LOOSE
git add scripts
loose=$(commit "a gate answering with more than checks")
# One that names a check and ends 1.
cat > scripts/merge-gate.sh << 'FAILING'
[[ ${1-} == --asks ]] && echo checks.x86_64-linux.mycelium
exit 1
FAILING
git add scripts
failing=$(commit "a gate that names a check and fails")
# One that names nothing left for main.
cat > scripts/merge-gate.sh << 'HALVED'
[[ $* == --asks ]] && echo checks.x86_64-linux.mycelium
exit 0
HALVED
git add scripts
halved=$(commit "a gate naming nothing left for main")
# One that answers alike whichever list it is asked for, so the checks
# left for main would be held to by none.
cat > scripts/merge-gate.sh << 'ALIKE'
[[ ${1-} == --asks ]] && echo checks.x86_64-linux.mycelium
exit 0
ALIKE
git add scripts
alike=$(commit "a gate naming one list for both")
# And one whose words never ask whether it was asked for its lists, as
# a gate from before one answered --asks: it is not run at all, since
# such a gate would read `--asks` as the commit to judge. Run, this one
# would name one check for both lists and end 0.
echo 'echo checks.x86_64-linux.mycelium' > scripts/merge-gate.sh
git add scripts
unasked=$(commit "a gate that knows no lists to be asked for")
cp "${gate}" scripts/merge-gate.sh
git add scripts
since=$(commit "the gate as it is")
git push -q origin HEAD:main

own=$((${#waited_for[@]} + ${#left_for_main[@]} - 1))
pass_as_main "${before}" "${joined}"
gate_flag=--after expect merges "${before}" \
  "passed each of the ${own} Linux checks its own gate names (not held to ${joined}, which that gate doesn't name), those left for main among them, by what ${kept_said} keeps" \
  "a main from before a check joined the lists may be taken on the checks its own gate names, the one it isn't held to said"
pass_as_main "${before}" "${joined} mycelium-passes-clippy"
gate_flag=--after expect refuses "${before}" \
  "passed at ${before:0:12}: checks.x86_64-linux.mycelium-passes-clippy. Build" \
  "such a main lacking a check its own gate names isn't to be taken, naming that check and no other"
pass_as_main "${before}" "${joined} mycelium-as-shipped"
gate_flag=--after expect refuses "${before}" \
  "passed at ${before:0:12}: checks.x86_64-linux.mycelium-as-shipped. Build" \
  "nor lacking one its own gate leaves for main"
pass_as_main "${since}" "${joined}"
gate_flag=--after expect refuses "${since}" \
  "passed at ${since:0:12}: checks.x86_64-linux.${joined}. Build" \
  "a main whose own gate names the check isn't to be taken without it"
pass_as_main "${since}"
gate_flag=--after expect merges "${since}" \
  "passed every Linux check, those left for main among them" \
  "and with it that main may be taken, said as where the lists are the gate's own"
pass_as_main "${wider}"
gate_flag=--after expect refuses "${wider}" \
  "passed at ${wider:0:12}: checks.x86_64-linux.told-apart. Build" \
  "a main whose own gate names a check the gate here doesn't is held to it"
keep "${wider}" "" "${waited_for[@]}" "${left_for_main[@]}" told-apart
gate_flag=--after expect merges "${wider}" \
  "passed each of the $((own + 2)) Linux checks its own gate names, those left for main among them" \
  "and may be taken with it, nothing said of a check it isn't held to where there is none"
for unsaid in "${loose}" "${failing}" "${halved}" "${alike}" "${unasked}"; do
  pass_as_main "${unsaid}" "${joined}"
  gate_flag=--after expect refuses "${unsaid}" \
    "passed at ${unsaid:0:12}: checks.x86_64-linux.${joined}. Build" \
    "a main whose gate can't say its lists is judged by the lists here, whole"
  pass_as_main "${unsaid}"
  gate_flag=--after expect merges "${unsaid}" \
    "passed every Linux check, those left for main among them" \
    "and may be taken once every check here passed at it"
done
# A head is never judged so: one bringing a gate that names fewer is
# held to main's lists, whole.
sed "/^  ${joined}\$/d" "${gate}" > scripts/merge-gate.sh
git add scripts
fewer=$(commit "a head whose gate names fewer")
pass "${fewer}" "${joined}"
expect refuses "${fewer}" "checks.x86_64-linux.${joined}. Build" \
  "a head bringing a gate that names fewer is still held to main's lists"
pass "${fewer}"
expect merges "${fewer}" "holds main" "and merges once every check main names passed at it"

finish
