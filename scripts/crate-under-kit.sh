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
# folder.
tried_copy() {
  local script=$1 copy="${work}/tried-${1##*/}" worded
  worded=$(grep -c '^crate=' "${script}" || true)
  if ((worded != 1)); then
    echo "FAIL ${script##*/} has ${worded} lines saying its crate's folder, where one is" \
      "looked for, so no copy of it reads a folder" >&2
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
