#!/usr/bin/env bash
# The merge gate's cases for how it ends, in a repository of its own
# made here: 0 with its yes, 1 with a refusal it chose, and with
# neither where it judged nothing, since whatever asked reads
# the end as the gate's answer.
#
#   merge-gate-ends-test.sh GATE COUNTS
set -euo pipefail

usage="merge-gate-ends-test.sh GATE COUNTS"
gate=$(realpath "${1:?Name the gate: ${usage}}")
counts=$(realpath "${2:?Name the counts: ${usage}}")
# shellcheck source=scripts/gate-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/gate-test-kit.sh"

git init -q --bare -b main "${work}/origin.git"
git clone -q "${work}/origin.git" "${work}/tree" 2> /dev/null
into "${work}/tree"
mkdir nix
cp "${counts}" nix/counts.sh
git add nix
first=$(commit first)
git push -q origin HEAD:main
head=$(commit head)

# Whether the gate, asked with what follows `why`, ended `want` and
# said `words`.
ends() {
  local want=$1 words=$2 why=$3 said code=0
  shift 3
  said=$(bash "${gate}" "$@" 2>&1) || code=$?
  said_last=${said}
  if ((code != want)) || [[ ${said} != *"${words}"* ]]; then
    echo "FAIL ${why}: it ended ${code}, saying: ${said}" >&2
    failed=1
  fi
  why_last "${code}" "${said}" "${why}"
}
# What the gate said when last asked so.
said_last=""

# Its yes ends 0, of a head's counts and of a main, and so does the
# naming of its checks.
ends 0 "holds main, ${first:0:12}, and keeps the counts that only fall" \
  "the gate's yes of a head's counts ends 0, naming the main it judged by" --lists "${head}"
pass_as_main "${first}"
ends 0 "passed every Linux check" "its yes to a main ends 0" --after "${first}"
ends 0 "checks.x86_64-linux.merge-gate-holds" "naming its checks ends 0" --asks
# With no folder named, or one named as nothing, the gate reads the
# keeper's folder where this machine runs a keeper, which holds
# nothing of a commit made here and so refuses, else the account's
# own, and either way its words name the folder it read.
mkdir -p "${work}/state/nix-offload/passed"
cp "${MERGE_GATE_PASSED}/${first}" "${work}/state/nix-offload/passed/${first}"
unnamed=(0 "by what ${work}/state/nix-offload/passed keeps, so a lock")
if [[ -e /etc/systemd/system/nix-offload-keep.socket ]]; then
  unnamed=(1 "nothing kept in /var/lib/nix-offload-passed says these passed at")
fi
cat > "${work}/no-folder.sh" << EOF
unset MERGE_GATE_PASSED
exec bash "${gate}" "\$@"
EOF
XDG_STATE_HOME="${work}/state" gate="${work}/no-folder.sh" ends "${unnamed[@]}" \
  "with no folder named the gate reads the machine's own, and says which" --after "${first}"
unsaid=${said_last}
XDG_STATE_HOME="${work}/state" MERGE_GATE_PASSED="" ends "${unnamed[@]}" \
  "a folder named as nothing is no folder named" --after "${first}"
if [[ ${unsaid}${said_last} == *"MERGE_GATE_PASSED names"* ]]; then
  echo "FAIL a folder not named is said to be named: ${unsaid} ${said_last}" >&2
  failed=1
fi
# A folder named is said to be named, beside a yes and beside a
# refusal, since one left named from an earlier carry is read too.
named="merge-gate: MERGE_GATE_PASSED names ${kept_said}, so every pass is read there"
named+=" and nowhere else. Unset it where no pass was carried."
ends 0 "${named}" "a folder named is said to be named, beside a yes" --after "${first}"
# It is said to stderr alone, first and on a line of its own, so a yes
# read from stdout holds none of it, and a gate whose stderr is shut,
# so can't say it, says its yes all the same.
heard=$(bash "${gate}" --after "${first}" 2>&1 > /dev/null) || true
shown=$(bash "${gate}" --after "${first}" 2> /dev/null) || true
if [[ ${heard%%$'\n'*} != "${named}" || ${shown} == *"MERGE_GATE_PASSED names"* ]]; then
  echo "FAIL a folder named is said first, on a line of stderr's: ${heard} / ${shown}" >&2
  failed=1
fi
shut=$(bash "${gate}" --after "${first}" 2>&-) || shut="ended $?"
whole="passed every Linux check, those left for main among them, by what ${kept_said} keeps,"
if [[ ${shut} != "merge-gate: ${first:0:12} is on main's line, and it, with all it held, ${whole} so"* ]]; then
  echo "FAIL the gate's yes opens stdout, folder named, with its stderr shut: ${shut}" >&2
  failed=1
fi
mkdir "${work}/no pass"
MERGE_GATE_PASSED="${work}/no pass" ends 1 "MERGE_GATE_PASSED names ${work}/no\\ pass, so" \
  "and beside a refusal, its name said so a space in it shows" --after "${first}"
# And it is said first: a refusal's own words come on a later line.
refused=$(MERGE_GATE_PASSED="${work}/no pass" bash "${gate}" --after "${first}" 2>&1 > /dev/null) ||
  true
ordered="merge-gate: MERGE_GATE_PASSED names ${work}/no\\ pass, so"
if [[ ${refused} != "${ordered}"*$'\n'"merge-gate: nothing kept in "* ]]; then
  echo "FAIL a folder named is said ahead of a refusal's words: ${refused}" >&2
  failed=1
fi
# Ahead of the first end past it too: asked outside any checkout the
# gate ends 128 in git's words, and those stand on a later line. The
# gate is run as C so git says them so, and the folder is spelled as C.
as_c=$(LC_ALL=C bash -c 'printf %q "$1"' _ "${work}/no pass")
code=0
outside=$(cd "${work}/no pass" && GIT_CEILING_DIRECTORIES="${work}" LC_ALL=C \
  MERGE_GATE_PASSED="${work}/no pass" bash "${gate}" --after "${first}" 2>&1 > /dev/null) || code=$?
gits=$'\n'"fatal: not a git repository"
named_c="merge-gate: MERGE_GATE_PASSED names ${as_c}, so"
if ((code != 128)) || [[ ${outside} != "${named_c}"*"${gits}"* ]]; then
  echo "FAIL a folder named is said ahead of git's words, ending 128: ${code}, ${outside}" >&2
  failed=1
fi
# And a refusal whose stderr is shut is no yes: it says none, and ends
# 4, its words unsaid, by no choice of its own.
code=0
shut=$(MERGE_GATE_PASSED="${work}/no pass" bash "${gate}" --after "${first}" 2>&-) || code=$?
if ((code != 4)) || [[ ${shut} == *"may take it"* ]]; then
  echo "FAIL a refusal with its stderr shut is no yes: it ended ${code}, saying: ${shut}" >&2
  failed=1
fi
# A folder's name is said on one line, however it is spelled, in a
# yes and in a refusal, so none of it passes for the gate's words.
MERGE_GATE_PASSED="${work}/no pass" ends 1 "nothing kept in ${work}/no\\ pass says these" \
  "a refusal says a folder's name with its space marked" --after "${first}"
if mkdir "${work}/"$'two\nlines'; then
  cp "${MERGE_GATE_PASSED}/${first}" "${work}/"$'two\nlines'"/${first}"
  MERGE_GATE_PASSED="${work}/"$'two\nlines' ends 0 "by what \$'${work}/two\\nlines' keeps, so a lock" \
    "a yes says a folder's name on one line, though the name holds two" --after "${first}"
else
  echo "FAIL no folder here takes a name of two lines, so a yes naming one is unasked" >&2
  failed=1
fi
# A refusal it chose ends 1.
ends 1 "Name the commit by its whole sha" "a commit not named whole ends 1" --lists "${head:0:12}"
ends 1 "a commit named alone asks nothing the gate answers: AGENTS.md tells the road a head" \
  "a commit named with no word of what is asked of it ends 1" "${head}"
if [[ ${said_last} != *"merge-gate.sh --after ${head}, or merge-gate.sh --lists ${head}" ]]; then
  echo "FAIL and it closes on the two questions a commit is asked: ${said_last}" >&2
  failed=1
fi
ends 1 "isn't on main" "a head asked of as a landing ends 1" --after "${head}"
ends 1 "and no commit" "the checks asked for with a commit ends 1" --asks "${head}"
# A list left empty names nothing, and that ends 1 too.
sed '/^after=(/,/^)/{/^  /d;}' "${gate}" > "${work}/emptied.sh"
gate="${work}/emptied.sh" ends 1 "the gate names no check there" \
  "a list with nothing in it ends 1" --asks --after
git checkout -q -b aside "${first}^{commit}"
git commit -q --allow-empty -m "main moves"
git push -q origin HEAD:main
# A head that doesn't hold main as it is now is no refusal of the
# head: its lists can't be read against main's, so nothing was judged.
onto=$(git rev-parse HEAD)
ends 4 "doesn't hold main as it is now, ${onto:0:12}, so its lists can't be read against" \
  "a head that doesn't hold main ends 4, nothing having been judged of it" --lists "${head}"
git checkout -q -b again "${onto}"
remade=$(commit remade)

# A git that fails under the gate with an end of its own stops the gate
# with that end and git's words: 2 is no answer of the gate's.
real_git=$(command -v git)
mkdir "${work}/failing-git"
# The stand-in fails where its words hold the one GIT_FAILS_AT names,
# the listing of a tree where it names none, ending as GIT_ENDS says:
# every time, or the first alone where GIT_FAILS_ONCE names a file not
# yet there. Where GIT_KILLS names a process, it kills that instead.
cat > "${work}/failing-git/git" << EOF_GIT
#!${BASH}
if [[ " \$* " == *" \${GIT_FAILS_AT:-ls-tree} "* ]]; then
  if [[ -n \${GIT_KILLS:-} ]]; then
    kill -TERM "\${GIT_KILLS}"
    exit 0
  fi
  if [[ -z \${GIT_FAILS_ONCE:-} || ! -e \${GIT_FAILS_ONCE} ]]; then
    [[ -z \${GIT_FAILS_ONCE:-} ]] || : > "\${GIT_FAILS_ONCE}"
    echo "fatal: the tree can't be listed" >&2
    exit "\${GIT_ENDS}"
  fi
fi
exec "${real_git}" "\$@"
EOF_GIT
chmod +x "${work}/failing-git/git"
PATH="${work}/failing-git:${PATH}" GIT_ENDS=2 ends 2 "the tree can't be listed" \
  "a git that ends 2 under the gate stops it with 2 and git's words" --lists "${remade}"

# One that ends as the gate's own refusal does is no answer of the
# gate's: it ends 4, saying it judged nothing, under git's words.
# The gate's scratch folder is made under the folder named here, so a
# case can see that none is left.
mkdir "${work}/scratch"
TMPDIR="${work}/scratch" PATH="${work}/failing-git:${PATH}" GIT_ENDS=1 \
  ends 4 "so it judged nothing" \
  "a git that ends 1 under the gate is no refusal of the gate's" --lists "${remade}"
# In that one run, and above: what failed is read before the gate's
# word that something did.
above=${said_last%%merge-gate: the gate ended*}
if [[ ${above} == "${said_last}" || ${above} != *"the tree can't be listed"* ]]; then
  echo "FAIL and git's own words stand above the gate's, not: ${said_last}" >&2
  failed=1
fi
left=$(ls -A "${work}/scratch")
if [[ -n ${left} ]]; then
  echo "FAIL and the gate's scratch folder is gone after an end it didn't" \
    "choose, not left as ${left}" >&2
  failed=1
fi
# The same after an end it chose, a head refused once its tree was
# written out.
git checkout -q --detach
git rm -q nix/counts.sh
unruled=$(commit unruled)
git checkout -q again
TMPDIR="${work}/scratch" ends 1 "doesn't keep nix/counts.sh as a file" \
  "a head that keeps no rule is refused, its tree written out" --lists "${unruled}"
left=$(ls -A "${work}/scratch")
if [[ -n ${left} ]]; then
  echo "FAIL and the gate's scratch folder is gone after a refusal, not left" \
    "as ${left}" >&2
  failed=1
fi
# Nor is the end of a copy cut short, which runs out having said
# nothing and, until that change, ended well.
sed '/^# The lists themselves, asked for by name/q' "${gate}" > "${work}/cut-short.sh"
if cmp -s "${gate}" "${work}/cut-short.sh"; then
  echo "FAIL the gate holds no line to cut its copy short at, so the case" \
    "below shows nothing" >&2
  failed=1
fi
gate="${work}/cut-short.sh" ends 4 "so it judged nothing" \
  "a copy of the gate cut short ends 4, not well" --asks
# The same read off a pipe.
code=0
said=$(bash -s -- --asks < "${work}/cut-short.sh" 2>&1) || code=$?
if ((code != 4)) || [[ ${said} != *"so it judged nothing"* ]]; then
  echo "FAIL a copy cut short and read off a pipe ends 4, not well: it ended" \
    "${code}, saying: ${said}" >&2
  failed=1
fi
# A name never set stops the gate as bash stops it, which ends 1 and is
# no refusal either.
sed "/^# The lists themselves, asked for by name/i\\
: \"\${never_named}\"" "${gate}" > "${work}/unnamed.sh"
gate="${work}/unnamed.sh" ends 4 "so it judged nothing" \
  "a name never set under the gate ends 4, not as a refusal does" --asks
if [[ ${said_last} != *"never_named"* ]]; then
  echo "FAIL and bash's own words name it above the gate's, not: ${said_last}" >&2
  failed=1
fi
# A gate that is killed ends as whatever killed it left it, which is no
# answer of its own, and leaves no scratch folder. The stand-in git
# kills the gate that runs it, where the gate lists a tree. It says
# what stopped it, where until the change after 7 December 2026 it
# said it had ended 0.
code=0
said=$(TMPDIR="${work}/scratch" PATH="${work}/failing-git:${PATH}" \
  bash -c 'GIT_KILLS=$$ exec bash "$@"' killed "${gate}" --lists "${remade}" 2>&1) || code=$?
if ((code == 0 || code == 1)); then
  echo "FAIL a gate that is killed ends as no answer of its own: it ended" \
    "${code}, saying: ${said}" >&2
  failed=1
fi
if ((code != 143)) || [[ ${said} != *"stopped by SIGTERM, having judged nothing"* \
  || ${said} == *"by no choice of its own"* ]]; then
  echo "FAIL and it says the signal that stopped it and ends as that one" \
    "does: it ended ${code}, saying: ${said}" >&2
  failed=1
fi
left=$(ls -A "${work}/scratch")
if [[ -n ${left} ]]; then
  echo "FAIL and a gate that is killed leaves no scratch folder, not ${left}" >&2
  failed=1
fi
# A copy cut short in its opening comment ends 4 too: until that
# change the trap was set below the comment, and such a copy ended
# well having said nothing.
sed -n '1,60p' "${gate}" > "${work}/cut-early.sh"
gate="${work}/cut-early.sh" ends 4 "so it judged nothing" \
  "a copy of the gate cut short in its opening comment ends 4, not well" --asks
# Asking again is said once, since an end that comes twice is no chance.
gate="${work}/cut-short.sh" ends 4 "Ask once more" \
  "an end not chosen says to ask once more, not without end" --asks
# What the trap itself runs can fail, and under `set -e` that ended the
# gate 1 before it said anything: a remover that fails leaves an end
# not chosen 4, and a yes a yes.
mkdir "${work}/no-rm" "${work}/unremoved"
printf '#!%s\nexit 1\n' "${BASH}" > "${work}/no-rm/rm"
chmod +x "${work}/no-rm/rm"
TMPDIR="${work}/unremoved" PATH="${work}/no-rm:${work}/failing-git:${PATH}" GIT_ENDS=1 \
  ends 4 "so it judged nothing" \
  "an end not chosen is 4 though the scratch folder can't be removed" --lists "${remade}"
TMPDIR="${work}/unremoved" PATH="${work}/no-rm:${PATH}" \
  ends 0 "and keeps the counts that only fall" \
  "a yes stays a yes though the scratch folder can't be removed" --lists "${remade}"
# A git that can't say whether one commit holds another has said
# neither yes nor no: until that change its failing was read as a no,
# and the head told it didn't hold main.
PATH="${work}/failing-git:${PATH}" GIT_FAILS_AT=--is-ancestor GIT_ENDS=128 \
  ends 4 "git couldn't say whether ${remade:0:12} holds" \
  "a git that fails asked whether a head holds main is no refusal" --lists "${remade}"
PATH="${work}/failing-git:${PATH}" GIT_FAILS_AT=--is-ancestor GIT_ENDS=128 \
  ends 4 "holds ${first:0:12}" \
  "nor is one that fails asked whether main holds a landing" --after "${first}"
# A head whose tree git can't write out is refused, as no asking again
# would change it: until that change the gate ended as git did, and
# the train told its writer to land it again, each time.
long=$(printf 'x%.0s' {1..300})
GIT_INDEX_FILE="${work}/long-index" git read-tree "${remade}"
blob=$(git hash-object -w said)
GIT_INDEX_FILE="${work}/long-index" git update-index --add \
  --cacheinfo "100644,${blob},${crate_under:+${crate_under}/}${long}"
tree=$(GIT_INDEX_FILE="${work}/long-index" git write-tree)
unwritable=$(git commit-tree "${tree}" -p "${remade}" -m "a name too long to write")
ends 1 "git can't write ${unwritable:0:12}'s tree out" \
  "a head whose tree can't be written out is refused by the gate itself" --lists "${unwritable}"
# That is the head's only where main's own tree writes out beside it:
# a git that can write neither, on a full disk or a scratch folder
# gone, says nothing of the head. Until the change after 7 December
# 2026 the gate refused the head there, which the train reads as one
# no asking again would change.
for stage in read-tree checkout-index; do
  PATH="${work}/failing-git:${PATH}" GIT_FAILS_AT=${stage} GIT_ENDS=1 \
    ends 4 "nor main's own" \
    "a git that fails at ${stage} for main's tree too is no refusal of the head" \
    --lists "${remade}"
done
# Nor is a git stopped by a signal as it wrote the head's, though it
# would write main's.
PATH="${work}/failing-git:${PATH}" GIT_FAILS_AT=checkout-index GIT_ENDS=137 \
  GIT_FAILS_ONCE="${work}/stopped-once" ends 4 "git was stopped writing" \
  "a git killed as it wrote the head's tree out is no refusal of the head" --lists "${remade}"
# One that fails for the head's alone, by a path of the head's, is.
rm "${work}/stopped-once"
PATH="${work}/failing-git:${PATH}" GIT_FAILS_AT=checkout-index GIT_ENDS=1 \
  GIT_FAILS_ONCE="${work}/stopped-once" ends 1 "where it wrote main's own" \
  "a git that fails for the head's tree alone refuses the head" --lists "${remade}"

# A checkout cut short of its history can't say what two commits
# share, so the gate judges nothing in one, of a head's counts or of
# a main that landed, and says that asked again as it is the answer
# is the same.
git clone -q --depth 1 "file://${work}/origin.git" "${work}/short"
into "${work}/short"
for asked in --lists --after; do
  ends 4 "this checkout holds only part of the history" \
    "a checkout cut short of its history judges nothing, asked ${asked}" "${asked}" "${remade}"
  if [[ ${said_last} != *"Asked again as it is, the gate says the same"* ]]; then
    echo "FAIL and says that asked again as it is the answer is the same: ${said_last}" >&2
    failed=1
  fi
done
into "${work}/tree"

finish
