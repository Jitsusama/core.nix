#!/usr/bin/env bash
# Whether a swap of the harness is held by a line somebody wrote, as a
# `waitsWhile` command of its guard (../../pi-packages/src/guard.rs): 0
# while a hold stands for the version built, 1 while none does, and 2
# where it can't tell, which its asker waits on.
#
# Through 17 December a session that found a merged change unfit for
# the person's machine said so in a message to the session that armed
# each swap by hand: «no record holding 4e1dcaaf until it also holds
# its cure». The file is that message's place. Each line is a hold:
#
#   HELD UNTIL BY WHY...
#
# HELD is a commit, whole, or the word `every`; UNTIL a commit, whole,
# or `-`; BY who holds it, one word; WHY the rest. A line holds the
# version built where HELD is `every` or the version's commit holds
# HELD, until the version's commit holds UNTIL too, so a hold on a
# change lifts itself with its cure, and one with `-` stands until its
# line is taken out. Where the harness is a folder of its repository
# (PI_PACKAGES_FOLDER), its version is named by the last commit that
# moved the folder, which is older than the head somebody saw and
# wrote down: so the version holds a commit past its own too, where
# nothing in the folder differs between the two, being that commit's
# own harness. A blank line or one opening with `#` says nothing.
# A file that isn't there holds nothing; one that can't be read, a line
# in any other shape, and a HELD git can't place all hold, since a swap
# not made loses nothing.
#
#   held.sh FILE GIT [REF]
#
# REF, where given, is a ref of the harness's repository that holds for
# every machine at once: while it names a commit, a version that holds
# that commit is held, as whoever pushes it found the commit bad on the
# machines that took it first. The mirror fetches every ref at each
# update, so the ref is read there. A ref that names nothing holds
# nothing; one git can't read, one that names no commit git can place,
# and a mirror this update couldn't fetch (PI_PACKAGES_FETCHED says no)
# all hold, since a version built at an earlier update may have been
# stopped since.
#
# The version built is read from PI_PACKAGES_TO_COMMIT, and its history
# from PI_PACKAGES_MIRROR, the package's mirror.
set -euo pipefail
shopt -s inherit_errexit

# Only free() answers 1: any other ending but 0, such as a command
# failing under errexit, is made 2.
going=
ended=0
trap 'ended=$?
  if [[ ${ended} != 0 && -z ${going} ]]; then exit 2; fi' EXIT
free() {
  going=1
  exit 1
}
holds() {
  echo "$1" >&2
  exit 0
}

file=$1
git=$2
built=${PI_PACKAGES_TO_COMMIT:?"the version built isn't named"}
mirror=${PI_PACKAGES_MIRROR:?"the package's mirror isn't named"}

ref=${3:-}

whole='^[0-9a-f]{40}$'
# Whether the version built holds a commit, left in `placed`: 0 that it
# does, 1 that it doesn't, and git's own ending where it can't place
# the commit.
placed=0
folder=${PI_PACKAGES_FOLDER:-}
# git over the mirror, as its objects are and no replacement says.
asked=(env GIT_NO_REPLACE_OBJECTS=1 "${git}" --git-dir="${mirror}")
place() {
  placed=0
  "${asked[@]}" merge-base --is-ancestor "$1" "${built}" 2> /dev/null || placed=$?
  [[ ${placed} == 1 && -n ${folder} ]] || return 0
  # Not under the version: it may lie past it with the folder as the
  # version has it, and then the version is that commit's own.
  local past=0
  "${asked[@]}" merge-base --is-ancestor "${built}" "$1" 2> /dev/null || past=$?
  if [[ ${past} == 0 ]]; then
    placed=0
    "${asked[@]}" diff --quiet "${built}" "$1" -- "${folder}" 2> /dev/null || placed=$?
  elif [[ ${past} != 1 ]]; then
    placed=${past}
  fi
}

if [[ -n ${ref} ]]; then
  [[ ${PI_PACKAGES_FETCHED:-yes} == yes ]] \
    || holds "the mirror wasn't fetched at this update, so ${ref} may stop this version unseen"
  # for-each-ref ends 0 and says nothing of a ref that isn't there, and
  # fails only where it can't read the mirror, which show-ref's ending
  # doesn't tell apart.
  named=$("${git}" --git-dir="${mirror}" for-each-ref --format='%(objectname)' "${ref}" \
    2> /dev/null) || holds "git can't read ${ref} in ${mirror}"
  if [[ -n ${named} ]]; then
    place "${named}"
    case ${placed} in
      0) holds "${ref} stops ${named:0:12}, which this version holds" ;;
      1) ;;
      *) holds "${ref} names ${named:0:12}, which git can't place" ;;
    esac
  fi
fi

# A link that leads nowhere is a file that can't be read, not none.
[[ -e ${file} || -L ${file} ]] || free
[[ -f ${file} && -r ${file} ]] || holds "${file} can't be read"

number=0
while IFS= read -r line || [[ -n ${line} ]]; do
  number=$((number + 1))
  [[ -n ${line//[[:space:]]/} && ${line} != \#* ]] || continue
  read -r held until by why <<< "${line}"
  if [[ ! (${held} == every || ${held} =~ ${whole}) ]] \
    || [[ ! (${until} == - || ${until} =~ ${whole}) ]] \
    || [[ -z ${by} || -z ${why} ]]; then
    holds "line ${number} of ${file} is no hold: a commit or every, a commit or -, who, and why"
  fi
  if [[ ${held} != every ]]; then
    place "${held}"
    case ${placed} in
      0) ;;
      1) continue ;;
      *) holds "line ${number} of ${file} holds ${held}, which git can't place: ${by}: ${why}" ;;
    esac
  fi
  # A cure git can't place yet hasn't landed, so the hold stands.
  if [[ ${until} != - ]]; then
    place "${until}"
    [[ ${placed} != 0 ]] || continue
  fi
  holds "held by ${by}: ${why} (line ${number} of ${file})"
done < "${file}"
free
