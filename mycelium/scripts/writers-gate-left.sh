# shellcheck shell=bash
# The writers' gate's leave of a head that moves nothing compiled:
# whether the library's tests and the command's are built and run
# here, or left to the run on the main that holds the merge. The
# gate reads it from origin's main, as the gate itself is read, once
# it holds the head, its base, its log, the folder that lies in, its
# target folders, the crate's folder, the Rust it read the head as
# moving and how a half of the tests is built and run, and
# `left_judged`, which the last line here tells the head: so what a
# head is let off is main's to say and never the head's own copy.

: "${H:?writers-gate.sh reads this once it holds a head}" "${L:?}" "${out:?}" "${base:?}"
: "${K:?}" "${crate_at:?}" "${rust?}" "${dev[0]:?}"
# The gate's own setting, said to a reader of this file alone.
set -uo pipefail
# A head that moves pages, notes, lists or scripts alone had the
# crate built three times over to run tests none of its files can
# alter: twenty-eight such runs in seven hours of 17 December 2026,
# some 696 seconds each on 32 cores. So where nothing the head moves
# under the crate's folder is compiled, the two halves of the tests
# and the doc tests are neither built nor run here, and the run on
# the merge speaks for them: a red there is one revert by the head's
# writer.
#
# The whole gate runs where the head moves, under the crate's folder:
# a Rust file, a `Cargo.toml`, a `Cargo.lock`, a `build.rs`, a
# toolchain file, a file under a `.cargo` folder, a Nix file or a
# file of `nix/`; a file the head's Rust takes in by `include_str!`,
# `include_bytes!` or `include!`; or a file the dep-info of a build
# kept under the target folders lists, which is what cargo itself
# read as it compiled. It runs whole too where git can't say what
# the head moves, and where the head moves nothing under the crate's
# folder, which no leave is for.
#
# An include macro is read by its line: `include_str!("PATH")` with
# the path whole on that line names PATH from its file's folder. A
# use no line here reads so, as one over several lines or one that
# builds its path, has its file taken as naming every moved file
# whose name stands in it. A macro's name with no bracket after it,
# or with a backslash first inside the bracket, is a string's words
# and no use.
#
# What is left is not all a head's files are read by. The test
# programs that read files by their path still run here where one
# of theirs moved: `sources`, for a file under `src/`, `tests/` or
# `benches/`, and the three that read the pages, for `PROTOCOL.md`,
# `RETRIES.md` or a file under `protocol/` or `retries/`. They are
# built over the folder the command's tests are, by the gate's own
# `half`, so a build that compiled nothing of this tree is red there
# as it is in a whole run.
#
# It sets `leaves`, empty where the gate runs whole and else what the
# run's last lines say was left, and `still`, cargo's words for the
# test programs that run here all the same.
leaves=
still=()
tab=$'\t'
left_whole() {
  leaves=
  still=()
  echo "left: nothing: $*, so the library's tests and the command's are built and run" \
    "here" >> "${L}"
}
# The uses of an include macro in the head's Rust, a line each: `E`,
# a tab and the path one names, from the crate's folder; or `U`, a
# tab and the Rust file that holds a use no line here could read.
left_takes() {
  git grep -I -E -e 'include(_str|_bytes)?!' "${H}" -- '*.rs' 2>> "${out}/said.git" |
    awk -v rev="${H}:" '
      function named(folder, path,    parts, count, kept, depth, at, whole) {
        count = split((folder == "" ? "" : folder "/") path, parts, "/")
        depth = 0
        for (at = 1; at <= count; at++) {
          if (parts[at] == "" || parts[at] == ".") continue
          if (parts[at] == "..") {
            if (depth > 0) depth--
            continue
          }
          kept[++depth] = parts[at]
        }
        whole = ""
        for (at = 1; at <= depth; at++) whole = whole (at > 1 ? "/" : "") kept[at]
        return whole
      }
      {
        line = substr($0, length(rev) + 1)
        cut = index(line, ":")
        file = substr(line, 1, cut - 1)
        text = substr(line, cut + 1)
        folder = file
        if (!sub(/\/[^\/]*$/, "", folder)) folder = ""
        while (match(text, /include(_str|_bytes)?!/)) {
          text = substr(text, RSTART + RLENGTH)
          rest = text
          if (!sub(/^[ \t]*[(\[{][ \t]*/, "", rest)) continue
          if (rest ~ /^\\/) continue
          if (match(rest, /^"[^"\\]+"[ \t]*[)\]}]/)) {
            path = substr(rest, 2)
            sub(/".*$/, "", path)
            print "E\t" named(folder, path)
          } else {
            print "U\t" file
          }
        }
      }' | LC_ALL=C sort -u
}
# Whether the head is let off, said in the log either way.
left_first() {
  local moved file takes one listed pages=0 read=0
  [[ -z ${rust} ]] || {
    left_whole "the head moves Rust in the crate, or git couldn't say which it moves"
    return 0
  }
  moved=$(git diff --name-only --no-renames --relative "${base}" "${H}" -- . \
    2>> "${out}/said.git") || {
    left_whole "git couldn't say what ${H:0:12} moves from its base"
    return 0
  }
  [[ -n ${moved} ]] || {
    left_whole "${H:0:12} moves nothing under the crate's folder"
    return 0
  }
  while IFS= read -r file; do
    case ${file} in
      *.rs | *.nix | nix/* | Cargo.toml | */Cargo.toml | Cargo.lock | */Cargo.lock | \
        rust-toolchain* | */rust-toolchain* | .cargo/* | */.cargo/*)
        left_whole "the head moves ${file:0:200}, which is compiled or says how the crate is"
        return 0
        ;;
      *) ;;
    esac
  done <<< "${moved}"
  takes=$(left_takes) || takes=
  while IFS= read -r file; do
    [[ -n ${file} ]] || continue
    if grep -q -F -x -e "E${tab}${file}" <<< "${takes}"; then
      left_whole "the head moves ${file:0:200}, which its Rust takes in by an include macro"
      return 0
    fi
    while IFS= read -r one; do
      [[ ${one} == "U${tab}"* ]] || continue
      one=${one#"U${tab}"}
      if git grep -q -F -e "${file##*/}" "${H}" -- "${one}" 2>> "${out}/said.git"; then
        left_whole "the head moves ${file:0:200}, whose name stands in ${one:0:200} beside an" \
          "include macro no line here could read"
        return 0
      fi
    done <<< "${takes}"
    case ${file} in
      PROTOCOL.md | RETRIES.md | protocol/* | retries/*) pages=1 ;;
      src/* | tests/* | benches/*) read=1 ;;
      *) ;;
    esac
  done <<< "${moved}"
  # Dep-info ends on a line for each file read, the path and a colon,
  # each space under a backslash: from the crate's folder for the
  # crate's own, as rustc was asked, and whole where cargo wrote it.
  listed=$(while IFS= read -r file; do
    [[ -z ${file} ]] || printf '%s:\n' "${file// /\\ }" "${crate_at// /\\ }/${file// /\\ }"
  done <<< "${moved}" |
    grep -r -s -h -x -F -f /dev/stdin --include='*.d' "${K}/lib" "${K}/rest" 2> /dev/null |
    sed -n '1s/:$//p')
  if [[ -n ${listed} ]]; then
    left_whole "the head moves ${listed:0:300}, which the dep-info of a build kept under" \
      "${K} lists"
    return 0
  fi
  leaves="the library's tests, the command's and the doc tests"
  if ((read)) && [[ -f tests/sources/main.rs ]]; then
    still+=(--test sources)
  fi
  for one in written mission_written idle_written; do
    ((!pages)) || [[ ! -f tests/${one}.rs ]] || still+=(--test "${one}")
  done
  echo "left: ${leaves}, neither built nor run here: ${H:0:12} moves under the crate's" \
    "folder no Rust, manifest, lock, build script, toolchain file or Nix file, nothing its" \
    "Rust takes in by an include macro and nothing the dep-info of a build kept under ${K}" \
    "lists. Still run here, as programs that read by its path a file the head moves:" \
    "${still[*]:-none}" >> "${L}"
}
# Every test program a run asked for said a result, or the run is
# red: `counted OF WORD RED FILES`, OF how many were asked, WORD and
# RED how the two lines say so, FILES the words of the steps.
counted() {
  local of=$1 word=$2 red=$3 said
  shift 3
  said=$(cat "$@" | grep -c '^test result:')
  awk -v said="${said}" -v of="${of}" -v word="${word}" '/^test result:/ { p += $4; f += $6 }
    END { printf "tests: programs %d of %d %s, passed %d, failed %d\n", said, of, word, p, f }' \
    "$@" >> "${L}"
  [[ ${said} != "${of}" ]] || return 0
  echo "COUNT IS RED: ${said} test programs said a result and ${red} ${of}" >> "${L}"
  return 1
}
# The steps of a head so left, in the whole run's place, and the
# run's end: red-first over what the head adds, as of any head, and
# beside it the test programs that still run, each of which said a
# result or the run is red. The line before the run's end is the one
# a pass that built no library is read by: what was left to the
# landed run.
left_run() {
  local bad=0 rp sp=''
  rm -f "${out}/left.out" "${out}/left-build.out"
  step red-first "${K}/rf" "${dev[@]}" -c bash scripts/red-first.sh "${base}" "${H}" &
  rp=$!
  if ((${#still[@]} > 0)); then
    anew left "${K}/rest" half left "${K}/rest" "${still[@]}" &
    sp=$!
  fi
  wait "${rp}" || bad=1
  [[ -z ${sp} ]] || wait "${sp}" || bad=1
  grep -v '^warning\|Compiling\|Finished\|Running\|^$' "${out}/red-first.out" |
    tail -n 1 | cut -c1-300 >> "${L}"
  if [[ -n ${sp} ]]; then
    grep -hE ' \.\.\. FAILED$|panicked at' "${out}/left.out" | cut -c1-300 |
      sed -n '1,40p' >> "${L}"
    counted "$((${#still[@]} / 2))" asked "the leave asks" "${out}/left.out" || bad=1
  fi
  heard
  echo "left to the landed run: ${leaves}, neither built nor run at ${H:0:12}: the main that" \
    "holds the merge builds and runs them, and a red there is one revert by the head's" \
    "writer. Run here: red-first${still[*]:+ and cargo test ${still[*]}}." | tee -a "${L}"
  end "${bad}"
  exit "${bad}"
}
left_first
# The last line: a copy that ends before it has judged nothing.
left_judged "${H}"
