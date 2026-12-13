# shellcheck shell=bash
# What a test of a script that knows the crate's folder needs to ask
# its every case of a crate that lies under a folder of its
# repository, sourced once the test has made ${work}. Where
# GATE_TEST_UNDER names no folder the crate is the repository's top.
#
# A test asks `tried_copy` for the script it tries: a copy whose
# words a repository sets for itself say what the cases are written
# by, and whose word for the crate's folder names the folder asked
# of. So a suite judges what a script does, whatever the words of
# the repository it stands in, and can ask it of the top and of a
# folder there alike. It enters each repository it makes by `into`,
# at that folder, so a case's own paths and the script's words of
# them stay as they are where the crate is the top.

: "${work:?Make the folder a test works in before sourcing crate-under-kit.sh}"
crate_under=${GATE_TEST_UNDER:-}
# What leads from that folder back to the repository's top, a `../`
# for each folder on the way, and nothing where the crate is the top.
crate_ups=""
on_the_way=${crate_under}
while [[ -n ${on_the_way} ]]; do
  crate_ups+=../
  [[ ${on_the_way} == */* ]] || break
  on_the_way=${on_the_way#*/}
done

# A copy of the script `$1`, said as the copy's path, with each word
# a repository sets for itself as the cases here take it: the crate's
# folder the one asked of, no word ahead of a check's name, the
# flake mycelium's own, the dev shell the flake's only one, and no
# check of a larger repository's around the crate. A script with no
# word for the crate's folder, or with more than one, ends the test:
# its cases would pass asking of the top and prove nothing of a
# folder. So does one that sets any of the five words anywhere but
# on the one line the copy writes over, or sets it there by a `$` or
# a backtick, a line of the list of checks around the crate among
# them: the copy would hide a word the file itself takes from a
# shell or sets twice, and every case would pass on what no
# repository runs. A file the script sources from beside itself is
# laid beside the copy, which reads it from there as the script does.
tried_copy() {
  local script=$1 copy="${work}/tried-${1##*/}" worded faults beside line
  worded=$(grep -c '^crate=' "${script}" || true)
  if ((worded != 1)); then
    echo "FAIL ${script##*/} has ${worded} lines saying its crate's folder, where one is" \
      "looked for, so no copy of it reads a folder" >&2
    exit 1
  fi
  faults=$(awk '
    BEGIN { words = split("crate ahead flake shell around", word, " ") }
    listed {
      if (/[$`]/) print "line " NR " of its list of checks around the crate holds a $ or a backtick"
      if (/\)[ \t]*$/) listed = 0
      next
    }
    /^[ \t]*#/ { next }
    {
      for (i = 1; i <= words; i++) {
        if ($0 ~ ("^" word[i] "=")) {
          if (++set[word[i]] > 1) print "line " NR " sets " word[i] " a second time"
          if (/[$`]/) print "line " NR " sets " word[i] " by a $ or a backtick"
          if (word[i] == "around" && $0 !~ /^around=\(/) print "line " NR " sets around as no list"
          if (word[i] == "around" && $0 !~ /\)[ \t]*$/) listed = 1
        } else if ($0 ~ ("(^|[^A-Za-z0-9_])" word[i] "\\+?=")) {
          print "line " NR " sets " word[i] " where the copy writes over nothing"
        }
      }
    }
  ' "${script}")
  if [[ -n ${faults} ]]; then
    echo "FAIL ${script##*/} sets a word a repository sets for itself where no copy of it" \
      "would show: ${faults//$'\n'/; }" >&2
    exit 1
  fi
  awk -v folder="${crate_under}" -v quote="'" '
    listed { if (/\)[ \t]*$/) listed = 0; next }
    /^crate=/ { print (folder == "" ? "crate=" : "crate=" quote folder quote); next }
    /^ahead=/ { print "ahead="; next }
    /^flake=/ { print "flake=github:Jitsusama/mycelium"; next }
    /^shell=/ { print "shell="; next }
    /^around=\(/ { print "around=()"; listed = ($0 !~ /\)[ \t]*$/); next }
    { print }
  ' "${script}" > "${copy}"
  beside='^source ".*BASH_SOURCE\[0\][^/]*/([^"/]+)"$'
  while IFS= read -r line; do
    [[ ${line} =~ ${beside} ]] || continue
    cp "${script%/*}/${BASH_REMATCH[1]}" "${work}/${BASH_REMATCH[1]}"
  done < "${script}"
  printf '%s\n' "${copy}"
}

# Into the repository at `$1`, at the folder its crate lies in: the
# top, or the folder named, made where the repository hasn't it yet.
# A folder the way up doesn't lead back from ends the test, since a
# case that reaches for the top by it would reach somewhere else.
into() {
  local top
  cd "$1" || exit
  [[ -n ${crate_under} ]] || return 0
  top=${PWD}
  mkdir -p "${crate_under}"
  cd "${crate_under}" || exit
  if [[ ! ${crate_ups} -ef ${top} ]]; then
    echo "FAIL ${crate_ups} leads from ${crate_under} to no top of $1" >&2
    exit 1
  fi
}

# One more line in a file beside the crate's folder, staged for the
# commit a case is about to make, so each commit changes what lies
# outside the crate too; nothing where the crate is the top.
beside_crate() {
  local top
  [[ -n ${crate_under} ]] || return 0
  top=$(git rev-parse --show-toplevel)
  echo "$1" >> "${top}/beside the crate"
  git add "${top}/beside the crate"
}
