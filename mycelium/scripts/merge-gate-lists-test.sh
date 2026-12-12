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
into "${work}/tree"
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

# A gate whose crate lies in a larger repository, its checks standing
# among that repository's own: the word that goes ahead of a check's
# name there is said with every name but one that begins with it
# already, in each list asked for, in what a head is held to and in
# what a writer is told to build, at the address the gate names.
worded=${work}/worded-gate.sh
sed -e "s|^ahead=\$|ahead='mycelium-'|" -e "s|^flake=.*\$|flake='github:someone/larger'|" \
  "${gate}" > "${worded}"
changed=$(diff "${gate}" "${worded}" | grep -c '^>' || true)
if ((changed != 2)); then
  echo "FAIL the gate has ${changed} lines saying the word ahead of a check's name and its" \
    "flake, where two are looked for, so the cases below judge nothing" >&2
  exit 1
fi
# The names given as that flake has them, a line each.
ahead_of() {
  local name
  for name in "$@"; do
    [[ ${name} == mycelium || ${name} == mycelium-* ]] || name=mycelium-${name}
    echo "${name}"
  done
}
# Whether the gate `$1`, asked for a list as the words after `$2`
# say, names the checks `$2` holds, a line each, and nothing more.
names() {
  local asked=$1 wanted=$2 why=$3 said code=0
  shift 3
  said=$(bash "${asked}" "$@" 2>&1) || code=$?
  [[ -z ${wanted} ]] || wanted=checks.x86_64-linux.${wanted//$'\n'/$'\n'checks.x86_64-linux.}
  if ((code != 0)) || [[ ${said} != "${wanted}" ]]; then
    echo "FAIL ${why}: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
}
larger_waits=$(ahead_of "${waited_for[@]}")
names "${worded}" "${larger_waits}" \
  "a gate with a word ahead of its checks' names says each a merge waits for with it" --asks
larger_left=$(ahead_of "${left_for_main[@]}")
names "${worded}" "${larger_left}" \
  "and each left for main, one that begins with the word left as it is" --asks --after
cp "${gate}" scripts/merge-gate.sh
git add scripts
larger=$(commit "a head in a larger repository")
pass "${larger}"
gate=${worded} expect refuses "${larger}" \
  "as nix-offload there github:someone/larger/${larger} checks.x86_64-linux.mycelium-agents-cargo-goes-through-nix-offload" \
  "a head whose checks passed under their bare names is held to the names the flake has, and told where to build them"
mapfile -t larger_names <<< "${larger_waits}"
keep "${larger}" "" "${larger_names[@]}"
gate=${worded} expect merges "${larger}" "holds main" \
  "and merges once each passed there under the name the flake has"

# The larger repository's own checks that read the crate's folder are
# a list of their own, named as its flake has them, with no word laid
# ahead: a merge waits for each as for the crate's own, and the gate
# says them alone where asked, and nothing where it names none.
around=${work}/around-gate.sh
sed 's/^around=()$/around=(\n  reads-the-crate\n  reads-it-too\n)/' "${worded}" > "${around}"
changed=$(diff "${worded}" "${around}" | grep -c '^>' || true)
if ((changed != 4)); then
  echo "FAIL the gate has no list of a larger repository's checks to add two to, so the" \
    "cases below judge nothing" >&2
  exit 1
fi
both=reads-the-crate$'\n'reads-it-too
names "${around}" "${larger_waits}"$'\n'"${both}" \
  "a gate that names checks of the repository around the crate says them after the crate's own" \
  --asks
names "${around}" "${both}" "and alone where asked for them, as the flake has them" \
  --asks --around
names "${gate}" "" "a gate that names none says nothing where asked for them, and ends well" \
  --asks --around
gate=${around} expect refuses "${larger}" \
  "passed at ${larger:0:12}: checks.x86_64-linux.reads-the-crate checks.x86_64-linux.reads-it-too. Build" \
  "a head is held to the checks around the crate, each named where it lacks them"
keep "${larger}" "" "${larger_names[@]}" reads-the-crate
gate=${around} expect refuses "${larger}" \
  "passed at ${larger:0:12}: checks.x86_64-linux.reads-it-too. Build" \
  "and to each of them, not to the first alone"
keep "${larger}" "" "${larger_names[@]}" reads-the-crate reads-it-too
gate=${around} expect merges "${larger}" "holds main" "and merges once they passed at it too"
for more in --after --around; do
  for first in --around --after; do
    [[ ${first}${more} != --after--after ]] || continue
    said=$(bash "${around}" --asks "${first}" "${more}" 2>&1) && {
      echo "FAIL the checks around the crate are asked for by one word, and --asks ${first}" \
        "${more} is refused: ${said}" >&2
      failed=1
    }
  done
done

# Every suite tries a copy of its script made of what the script
# does alone: a gate whose every word is a larger repository's own
# reads, copied so, letter for letter as the one tried here does.
elsewhere=${work}/a-larger-gate.sh
sed -e "s|^crate=.*\$|crate='some/where else'|" -e "s|^ahead=\$|ahead='mycelium-'|" \
  -e "s|^flake=.*\$|flake='github:someone/larger'|" \
  -e 's/^around=()$/around=(\n  reads-the-crate\n  reads-it-too\n)/' "${gate}" > "${elsewhere}"
changed=$(diff "${gate}" "${elsewhere}" | grep -c '^>' || true)
copied=$(tried_copy "${elsewhere}")
if ((changed != 7)) || ! cmp -s "${copied}" "${gate}"; then
  differs=$(diff "${gate}" "${copied}" || true)
  echo "FAIL a gate with ${changed} lines of a larger repository's words, where seven were" \
    "laid, is tried as the gate without them is: ${differs:0:600}" >&2
  failed=1
fi
# And it makes no copy of a script that sets one of those words where
# a copy would hide it, by a word of the shell's, a second time or
# further in: every suite would pass on a gate no repository runs.
# The kit's function is asked in a shell of its own, since it ends
# the shell that asks it where it refuses.
copies=$(declare -f tried_copy)
doored=${work}/a-doored-gate.sh
no_copy() {
  local why=$1 wanted=$2 told ended=0
  told=$(work="${work}" crate_under="" bash -c "${copies}"'; tried_copy "$1"' kit "${doored}" 2>&1) ||
    ended=$?
  if ((ended != 1)) || [[ ${told} != "FAIL "*"${wanted}"* ]]; then
    echo "FAIL a gate ${why} is tried by a copy that hides it, or is refused in other" \
      "words than «${wanted}»: the kit ended ${ended}, saying: ${told:0:600}" >&2
    failed=1
  fi
}
sed "s|^flake=.*\$|flake=\${MERGE_GATE_FLAKE:-github:Jitsusama/mycelium}|" "${gate}" > "${doored}"
no_copy "whose flake a shell may name" "sets flake by a \$ or a backtick"
sed "s|^ahead=\$|ahead=\`cat ahead\`|" "${gate}" > "${doored}"
no_copy "whose word ahead a command says" "sets ahead by a \$ or a backtick"
cp "${gate}" "${doored}"
echo 'ahead=later-' >> "${doored}"
no_copy "that sets the word ahead a second time" "sets ahead a second time"
cp "${gate}" "${doored}"
echo "[[ -z \${ELSEWHERE:-} ]] || crate=\${ELSEWHERE}" >> "${doored}"
no_copy "that sets the crate's folder further in" "sets crate where the copy writes over nothing"
sed "s/^around=()\$/around=(\n  \$(cat around)\n)/" "${gate}" > "${doored}"
no_copy "whose list of checks around the crate a command fills" \
  "of its list of checks around the crate holds a \$ or a backtick"

finish
