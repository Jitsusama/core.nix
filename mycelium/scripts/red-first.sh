#!/usr/bin/env bash
# Whether each test a change adds fails on the code it changes: on 29
# November a test of a reply passed with the reply's handling deleted, and
# six of a tracker's cases of a test that can't fail were this
# repository's. A test that passes without its change proves nothing of it.
# Long because each way a `test` commit could carry code past a pin, and
# each way a file of Rust misleads a reader of its lines, is told apart
# here.
#
#   red-first.sh BASE HEAD
#
# The tests HEAD adds over BASE are named from the diff: a function added
# under an added `#[test]` or `#[tokio::test]`, other added attributes,
# however many lines each spans, between them; and a function whose
# line is added under such an attribute that stands, where no function
# of its name is cut from the file. Main's code alone is HEAD
# with every commit in BASE..HEAD reverted but its tests' own, each a
# `test` commit (`test(scope): ...`), as a change here lands its test
# first. That tree is laid in a clone of its own and the named tests run
# there; each must fail. A test that passes is named and the script fails.
# Where it can't judge, it fails saying why: a BASE that isn't HEAD's own,
# a test attribute over no function it can name, a merge in the range, a
# commit that won't revert cleanly, a tree that doesn't compile, a test
# ignored or never named, or results of one name that disagree. A HEAD
# that only takes main back, each commit git's own taking back of a
# merge on main's own line, adds no test of its own and is judged of
# none.
#
#   red-first.sh --reads COMMIT
#
# Asked so, it runs no test and judges no change: it reads COMMIT's
# Rust as it reads main's code for the files Rust names for the
# compiler, and says each line that names one with no string where it
# looks for one. Such a line sets every pin of every change aside for
# as long as main holds it, and on 9 December 2026 one landed unseen:
# a change that adds no pin ends before the reader is reached, so
# nothing its writer ran said so. It ends 1 where there is such a
# line, and 0, saying so, where there is none. A check a merge waits
# for asks it of the tree it builds (nix/checks.nix).
#
# Where CARGO_TARGET_DIR names a build folder, main's code is laid and
# built in a place kept under it, `red-first-kept` and a number: the
# tree at its `tree`, the build in its `built`. The compiler keeps its
# work by the path a tree is built at, so main's code laid at a path
# that stays is built on what the last run left, where the same code
# laid at a new one is built cold. Until the change after 8 December 2026 the
# folder was named for the tree asked in and main's code laid under
# TMPDIR, so every run built it cold. One run holds a place at a time,
# by a lock on its `lock` that ends with the run however it ends. A
# run that finds a place held takes the next, of four; one that finds
# all four held, or no `flock` to hold one by, builds as before: main's
# code laid under TMPDIR, built into a folder of the asking tree's own,
# `red-first-` and a sum of its path. With no CARGO_TARGET_DIR the
# build lies in the clone and goes with it, and the run says so.
#
# Cargo keys the crate alike in every tree, so a tree whose sources
# read older than a build of main's code made in a shared folder would
# run that build as its own, as one did on 5 December. So no folder
# named here is one a tree builds its own code into; main's code is
# laid anew for every run, after its place is held; and a run in which
# cargo doesn't say it compiled the tree laid here is not judged (exit
# 2), since its results may be another build's.
#
# Only the targets its `test` commits touch are built: the library's
# tests for a file under `src`, `tests/NAME.rs` for that file, whether a
# test was added there or an old one changed, since an old test changed
# to ask what only the change adds doesn't build on main's code. For a
# file anywhere else, as `src/main.rs`, one under `src/main`, a folder
# under `tests` or `Cargo.toml`, for one under `src` or `tests` that is
# no Rust (a folder's README.md that no Rust names for the compiler
# aside), for a name git quotes, for a program the commits remove, and
# where the targets built name no result for a test, every target is
# built, as all were for every run until that change; so a test of the
# same name in a target the change touches nothing of is no longer run,
# and can't disagree. Nor is a program said not to compile that the
# commits don't touch and break all the same, by changing the library's
# own code: the suite at HEAD builds every target.
#
# Main's code is judged by a compiler run as no build that ships is:
# its checking on threads, which the compiler takes only where told
# it may. One that built main's code wrongly so would say a test red
# that the compiler as it comes says green, and a change is never
# landed on this build: the suite at HEAD is the plain compiler's.
#
# A test that pins what already held passes on main's code by its
# nature, and is wanted: it goes in a `test` commit of its own whose
# subject says it pins (`test(scope): pin that ...`). The tests such a
# commit adds are pins where the commit touches tests alone: files under
# a `tests` folder or named `tests.rs`, and in any other Rust file only
# lines under its `#[cfg(test)]` `mod tests`, from the line after the
# one it opens on to the one before the `}` it closes on, or the whole
# of a tests module the commit gives a file that had none, with the
# blank lines straight above it. The close is the first line after the
# opening that starts with `}` at the margin, or the opening line itself
# where the module closes on it. The file is read as Rust reads it, so a
# `}` at the margin in a string, raw or plain, or in a comment closes
# nothing, and a raw string's opening in a comment opens none. A Rust
# file its parent declares at the margin straight under `#[cfg(test)]`,
# as a stand-in a folder's tests share, is a test's whole, and so is a
# file under it: the parent is read as main's code here holds it, which
# is the tree a pin runs in, since a commit reverted there can't lend a
# file its `#[cfg(test)]`. One that touches more could carry the change
# that makes its pin pass, so its tests are judged as any are, the check
# saying which file kept them in. So is a name another commit adds too,
# since results are read by a test's last part, and a pin whose words at
# HEAD, all that stands above its `#[test]` from the first attribute
# there among them, aren't as its commit left them, since a later commit
# could rewrite one to pass. And so is every pin where any `test` commit
# in the range touches a Rust file other than as a test's alone, or a
# file of another kind a build could read: cargo's own, one Rust in
# main's code here names for the compiler to read, or anything under
# `src` or `benches` but a folder's `README.md`. No `test` commit is
# reverted, so main's code here would hold what that one carries; the
# line that says so says how the pins can be pins yet. So is every pin
# where main's code here, read whole against BASE, differs other than as
# a test's alone though no `test` commit is named so, as where a commit
# reverted here moved a file one of them changed; and where a `test`
# commit touches a file whose name git quotes whatever it is told (one
# that holds a quote, a backslash or a control character), wherever it
# lies, since it can't be asked by name. A git that can't list or show
# what the change or a commit touched, or say whether a commit holds a
# file, has said nothing, so nothing is judged (exit 2). What the shell
# holds for git that bends a path asked for, or the lines a patch keeps,
# is set aside, and so is every name git lists as one repository's own:
# the check reads the repository it is asked in and works in a clone of
# its own, made with no template, naming no folder of hooks and no
# program to watch its files, and reads no object in the stead of one
# the repository has replaced. Cargo reads a config, and a `Cargo.toml`
# that may name a workspace, from every folder above the one it runs in,
# and the clone lies under a folder for temporary files: one laid above
# the clone and not above the repository, a config in cargo's own home
# apart, may be another's, so nothing is judged (exit 2). They are
# looked for as the clone is made and again as cargo is about to run.
# Not covered: one laid between that second look and cargo's read; a
# build cargo hands to another machine, whose folders this can't see; a
# merge driver or a `merge` attribute, which decides what a revert here
# leaves; a link under `src` to a file under `tests`; a shell whose one
# way to have git trust the folder was a setting it handed, which git
# then refuses in its own words; and what else a writer's own settings
# have git run in the clone, as a filter. A commit that says it pins and
# adds no test this can name, as one pinning a script's cases or
# tightening a test already there, is said, and nothing of it is
# counted. Still read as code: an item under `#[cfg(test)]` outside
# `mod tests`, as a fake kept beside what it stands in for, so a `test`
# commit that grows one sets every pin aside.
#
# A pin is run on main's code with the rest and must pass there: it is
# said as `pin:` and counted apart. One that fails there held nothing
# and fails the check (exit 1); one ignored or never named can't be
# judged (exit 2). Until 7 December 2026 a pin failed the check beside
# the red test it came with, and until the change after that one a pin
# was left out on its commit's word and never run. A pin that fails is
# told what the run said under its name, twelve lines of it from the one
# it panicked on. The last line of a run that ends 0 says both counts.
#
# A change of tests alone is built no second time. Where no commit of
# the range is other than a `test` commit none is reverted, so main's
# code here is HEAD's own tree, which the suite at HEAD builds and
# runs. Where every test added is a pin besides, and the range, read
# whole, touches no file of any kind other than as a test's alone, no
# cargo is run: each pin is said as `pin, not run here:` and the last
# line says nothing was judged and why (exit 0). A change that touches
# any line a node runs is never one of these. Nor is one that adds a
# Rust file, or a line holding `#[ignore` or a `#[cfg` other than
# `#[cfg(test)]`: those are built as before, the check saying why,
# since the build alone says a pin was ignored or never named. A pin
# that fails, in a change passed so, is not said here: the suite at
# HEAD says it, and its writer owes that run before the change merges.
#
# It reads the repository from its top, wherever it is asked from: git
# reads a path given it as from the folder it is run in.
#
# RED_FIRST_MAIN names main where it isn't `refs/remotes/origin/main`,
# asked of only for a head that takes main back. RED_FIRST_CARGO names
# the cargo to run, and RED_FIRST_FLOCK the flock,
# for this script's own tests. RED_FIRST_THREADS says how many threads
# the compiler checks the crate on, where the build's jobs shouldn't.
set -euo pipefail
# What a writer's shell may hold that bends what git reads here: how
# a path asked for is matched, which left `*.rs` matching no file,
# and how many lines a patch keeps either side of a change, which
# outranks what git is told as it is asked.
unset GIT_LITERAL_PATHSPECS GIT_GLOB_PATHSPECS GIT_NOGLOB_PATHSPECS
unset GIT_ICASE_PATHSPECS GIT_DIFF_OPTS
# And what it may hold of where a repository lies, as git gives a hook:
# the reverts that make main's code are made in a clone, and with a
# repository named by the shell the clone's checkout moved the writer's
# own HEAD and index instead, or wrote its index where the shell said,
# or was refused; with other objects or a common folder named, nothing
# the writer asked of could be read. Every name git itself lists as one
# repository's own is set aside, so a name git learns later is as well:
# with five set aside by name, as they were earlier on 7 December 2026,
# a shell's grafts, its shallow file, its replaced objects, or settings
# handed git as to a hook's child still bent what was read here or ended
# the run. A shell that named a repository is told that this reads the
# one it is asked in, before anything is read of it, and one that handed
# git settings that they were set aside: until the change after that one
# the first came after three things were read, so never where they
# failed, and the second not at all, which left git's advice to set what
# the shell had set. One that names the very repository it asks in, as
# git does for a hook of it, is told nothing, and is that whatever its
# CDPATH holds and where the name begins with a dash or is one: until
# the change after 7 December 2026's fourth the shell's `cd` read both,
# and until the one after that a dash alone as the folder it was last
# in, so such a shell was told of a repository set aside that was the
# one read. Among git's names is the one that has it replace no object,
# which is set here whatever the shell held: the clone below holds none
# of the repository's words of what replaces what, so with them read the
# head was one commit where it was asked and another where it was run.
shell_names=${GIT_DIR:-} shell_hands="" named_at=""
if [[ -n ${shell_names} ]]; then
  named_at=${shell_names}
  [[ ${named_at} == /* ]] || named_at=./${named_at}
  named_at=$(CDPATH="" cd -- "${named_at}" 2> /dev/null && pwd -P) || named_at=""
fi
if [[ ${GIT_CONFIG_COUNT:-0} != 0 ]]; then
  shell_hands=GIT_CONFIG_COUNT
fi
if [[ -n ${GIT_CONFIG_PARAMETERS:-} ]]; then
  shell_hands+=${shell_hands:+ and }GIT_CONFIG_PARAMETERS
fi
locals=$(git rev-parse --local-env-vars)
while IFS= read -r git_name; do
  [[ -z ${git_name} ]] || unset -v "${git_name}"
done <<< "${locals}"
export GIT_NO_REPLACE_OBJECTS=1
if [[ -n ${shell_hands} ]]; then
  echo "red-first: the shell hands git settings by ${shell_hands}, which are set aside:" \
    "git reads the settings its files hold." >&2
fi

usage="red-first.sh BASE HEAD | red-first.sh --reads COMMIT"
# The crate's folder, said from the checkout's top with no slash at
# either end: nothing while the crate is the whole repository, and the
# one word here that changes when it lies under a folder of a larger
# one. This works from that folder, here and in the clone main's code
# is laid in, so every path below is said from it: git lists what a
# change touches as from there, shows a file there as `SHA:./PATH`,
# and cargo is asked there.
crate=mycelium
asked_in=${PWD}
no_top=0
top=$(git rev-parse --show-toplevel) || no_top=$?
if ((no_top)); then
  if [[ -n ${shell_names} ]]; then
    echo "red-first: the shell names a repository, ${shell_names}, which is set aside," \
      "and git reads no repository's files from where this is asked, as it says above." >&2
  fi
  exit "${no_top}"
fi
if ! cd "${top}${crate:+/${crate}}"; then
  echo "Can't judge: this checkout holds no ${crate} to read the crate in."
  exit 2
fi
read_at=$(git rev-parse --absolute-git-dir)
if [[ -n ${shell_names} && ${named_at} != "${read_at}" ]]; then
  echo "red-first: the shell names a repository, ${shell_names}, which is set aside:" \
    "this reads the one it is asked in, ${top}." >&2
fi
# Asked only what a commit's Rust names, it is both BASE and HEAD: no
# test is added between them, and none is looked for.
reads=""
if [[ ${1:-} == --reads ]]; then
  reads=$(git rev-parse --verify "${2:?Name the commit: ${usage}}^{commit}")
  base=${reads}
  head=${reads}
else
  base=$(git rev-parse --verify "${1:?Name the base: ${usage}}^{commit}")
  head=$(git rev-parse --verify "${2:?Name the head: ${usage}}^{commit}")
fi
cargo=${RED_FIRST_CARGO:-cargo}

if ! git merge-base --is-ancestor "${base}" "${head}"; then
  echo "Can't judge: BASE isn't an ancestor of HEAD, so the diff and the commits to revert disagree; rebase HEAD onto BASE."
  exit 2
fi

# A head that only takes main back owes this nothing: each commit of it
# has one parent, says `This reverts commit` and a whole sha, that sha a
# merge on main's own line, under BASE, that brought no taking back
# itself, and holds the tree git makes taking that merge back to its
# first parent over the commit's parent. It adds no test of its own:
# what it lays down again stood on main and was judged where it landed.
# Main's line is the first parents of RED_FIRST_MAIN, or of
# `refs/remotes/origin/main`, which the writers' gate fetches, and not
# BASE's: a head cut on a commit that reached main inside another's
# branch has for its first parents that branch's own, and until the
# change after 10 December 2026's second the taking back of a merge of
# main into that branch, which lays down again tests main had since cut,
# was passed here. Where neither names a commit the head is judged as
# any is, and so is one in a repository cut short of its history, where
# what a merge brought can't all be read. The taking back of a merge
# that brought a taking back lays a change down again, and that is a
# change, judged as any is. From 10 December 2026, when a test laid over
# a cut one was first named, until the change after, the taking back of
# a merge of that shape named the test it laid down again and ended 2,
# as the taking back of a merge that cut a test whole always had: the
# way back from a break waited on a check of tests it doesn't add. A
# commit that says less, a merge taken back by hand, a clash mended in
# it or anything else beside it is judged as any change is; so is a head
# git can't be asked of. It leaves `taking` set where the head is such a
# one, and empty at the first thing that isn't so; a commit read alone
# is its own base and takes nothing back.
# `short_of` holds what the head fell short by, said below to a head
# with a commit that says it reverts, so a way back that isn't read
# as one is told why before it is told of tests.
# `read_as` holds the name asked for main and the commit it gave,
# said with either line: RED_FIRST_MAIN is the word of whoever runs
# this, and until the change after 10 December 2026's third neither
# line said which main it had read, so a run that named a line of
# its own as main showed nothing of it.
taking=""
short_of=""
read_as=""
only_takes_back() {
  local line revs rev said taken brought made tree short main
  revs=$(git rev-list --parents "${base}..${head}") || return 0
  [[ -n ${revs} ]] || return 0
  short_of="the repository is cut short of its history, or git can't say whether it is"
  short=$(git rev-parse --is-shallow-repository) || return 0
  [[ ${short} == false ]] || return 0
  short_of="${RED_FIRST_MAIN:-refs/remotes/origin/main} names no commit to read as main"
  main=$(git rev-parse --verify --quiet \
    "${RED_FIRST_MAIN:-refs/remotes/origin/main}^{commit}") || return 0
  read_as="${RED_FIRST_MAIN:-refs/remotes/origin/main} at ${main:0:12}"
  line=$(git rev-list --first-parent --parents "${main}") || return 0
  while read -r rev said; do
    short_of="${rev:0:12} has more than one parent"
    [[ ${said} =~ ^[0-9a-f]+$ ]] || return 0
    short_of="${rev:0:12} doesn't say \`This reverts commit\` and a whole sha"
    said=$(git log -1 --no-show-signature --format=%B "${rev}") || return 0
    [[ ${said} =~ This\ reverts\ commit\ ([0-9a-f]{40})([^0-9a-f]|$) ]] || return 0
    taken=${BASH_REMATCH[1]}
    short_of="${taken:0:12}, which ${rev:0:12} says it reverts, is no merge on main's own line"
    grep -qE "^${taken} [0-9a-f]+ [0-9a-f]+\$" <<< "${line}" || return 0
    short_of="${taken:0:12}, which ${rev:0:12} says it reverts, isn't under BASE"
    git merge-base --is-ancestor "${taken}" "${base}" || return 0
    short_of="the merge ${taken:0:12} brought a commit that says it reverts, or git can't say"
    brought=$(git rev-list -E --grep='This reverts commit [0-9a-f]{4}' \
      "${taken}^1..${taken}^2") || return 0
    [[ -z ${brought} ]] || return 0
    short_of="${rev:0:12} doesn't hold the tree git makes taking ${taken:0:12} back"
    made=$(git merge-tree --write-tree --no-messages --merge-base="${taken}" \
      "${rev}^" "${taken}^1" 2> /dev/null) || return 0
    tree=$(git rev-parse --verify "${rev}^{tree}") || return 0
    [[ ${made} == "${tree}" ]] || return 0
  done <<< "${revs}"
  short_of=""
  taking=1
}
only_takes_back
if [[ -n ${short_of} ]]; then
  says=$(git rev-list -E --grep='This reverts commit [0-9a-f]{4}' "${base}..${head}") || says=""
  if [[ -n ${says} ]]; then
    echo "red-first: HEAD isn't read as one that only takes main back, since ${short_of};" \
      "it is judged as any change is.${read_as:+ Main was read as ${read_as}.}" >&2
  fi
fi
if [[ -n ${taking} ]]; then
  echo "HEAD only takes back what main held, main read as ${read_as}:" \
    "each of its commits is git's own taking back" \
    "of a merge on main's line that brought no taking back, so it adds no test of its own" \
    "and there's nothing to judge."
  exit 0
fi

# What a line of Rust leaves open for the next, in awk: nothing where it
# ends in code, `s` in a plain string, `c` and how deep in block
# comments, which nest, or the mark that closes the raw string it ends
# in. A `//` comment runs to the line's end, a `'` opens a character
# only where its close stands two or more along, or as far along as the
# bytes of one character outside ASCII run under an awk that counts
# bytes, which read such a character's close as another's opening until
# a council of 7 December 2026; and a string is raw where `r`, after `b`
# or `c` or no letter, and any `#` come before its quote: after a `'` it
# is a lifetime's name, and opens none, and where it stands straight
# after a string's close or a character's, on the line that closed it,
# it is that one's suffix, as a macro may be handed one, and the string
# after it is plain. Until the change after 10 December 2026's fourth
# that one was read raw, so `"a"r"\"/*"` left a comment open that Rust
# never opened. An `r` that a raw name opens with, `r#r` or `r#br`, is a
# name's and the string after it plain, and so is one that follows a
# letter outside ASCII, which is a name's or a suffix's letter: only a
# space parts it from what came before, one of ASCII's six or of Rust's
# five outside it. A raw name opens only where its own `r` is parted so:
# after a letter outside ASCII that `r` ends a name or a suffix, and the
# `#r` after it opens a raw string. Until the change after 10 December
# 2026's sixth that `r#` was read as a raw name's opening, so a raw
# string after a suffix that ends outside ASCII and `r#` was read plain
# and left a comment open that Rust never opened. Nor does one open
# where its `r` is the name a raw name before it opens: in `r#r#r"` the
# `#` after that name stands alone and the `r"` after it opens a raw
# string, which until the change after 10 December 2026's seventh was
# read plain too. A `'` with a character outside ASCII after it opens a
# character only where its close stands straight after that one
# character, counted as its bytes under an awk that counts bytes. Until
# the change after 10 December 2026's fifth each of those read as a raw
# string's opening, or as a character's, and left open a comment or a
# string that Rust never opened.
# What of the line stands outside every comment is left in `bare`, a
# space where a block comment stood, with its strings as they are. A
# file's first line is read by `opens_file`: Rust drops one that opens
# `#!` unless the first thing after it is `[`, spaces and comments
# apart, a block comment that documents being a thing and no comment
# there (`/**` or `/*!`, but neither `/**/` nor `/***`). The spaces are
# Rust's own, ASCII's that a line may hold and the five outside it,
# whatever a locale calls a space: until the change after 10 December
# 2026's sixth the five were no spaces there where awk counts bytes, and
# a space that is none of Rust's was one where it counts characters.
# Such a line is read as empty, whatever it holds; where it ends inside
# a comment with nothing before that but spaces and comments, what Rust
# makes of it lies further down than a line is read, and `unplaced` says
# the reader can't tell. Each reader of a whole file reads its first
# line so, as the reader of a change does: until the change after 10
# December 2026's seventh the four below that read a file whole took
# that line as code, and all under a comment it seemed to open as the
# comment's. They ask nothing of `unplaced`: where the reader can't
# tell, the line is read as it stands, as it was before. The characters
# outside ASCII are made here from their bytes, so this file holds none:
# one of two bytes, by whose length an awk says whether it counts bytes;
# Rust's five spaces; and the mark of bytes' order a file may open with,
# which Rust drops first.
wide=$'\303\251'
wide_spaces=$'\302\205|\342\200\216|\342\200\217|\342\200\250|\342\200\251'
order_mark=$'\357\273\277'
reads_rust='
  function byted(    k) {
    if (length("'"${wide}"'") < 2) return 0
    if (!trails_made) {
      for (k = 128; k < 192; k++) trails[sprintf("%c", k)] = 1
      trails_made = 1
    }
    return 1
  }
  function spaced(text,    n, k, known, long) {
    n = split("'"${wide_spaces}"'", known, "|")
    for (k = 1; k <= n; k++) {
      long = length(known[k])
      if (length(text) >= long && substr(text, length(text) - long + 1) == known[k]) return 1
    }
    return 0
  }
  function names_raw(text, shut,    last, lead) {
    if (text !~ /(^|[^A-Za-z0-9_])r#$/ || shut == length(text) - 1) return 0
    lead = substr(text, 1, length(text) - 2)
    if (lead == "") return 1
    last = substr(lead, length(lead), 1)
    if (last ~ /[\t\n\v\f\r -~]/) return !names_raw(lead, shut)
    return spaced(lead)
  }
  function raw_before(text, shut,    last) {
    if (text !~ /r$/) return 0
    sub(/[bc]?r$/, "", text)
    if (text == "") return 1
    if (names_raw(text, shut)) return 0
    last = substr(text, length(text), 1)
    if (last ~ /[\t\n\v\f\r -~]/) return last !~ /[A-Za-z0-9_\047]/
    return spaced(text)
  }
  function opens_file(line,    mark, rest, depth) {
    unplaced = 0
    mark = "'"${order_mark}"'"
    if (substr(line, 1, length(mark)) == mark) line = substr(line, length(mark) + 1)
    if (substr(line, 1, 2) != "#!") return line
    rest = substr(line, 3)
    for (;;) {
      sub("^([\t\v\f\r ]|'"${wide_spaces}"')+", "", rest)
      if (rest !~ /^\/\*/) break
      if (rest ~ /^\/\*(!|\*([^*\/]|$))/) return ""
      depth = 0
      do {
        if (!match(rest, /\*\/|\/\*/)) {
          unplaced = 1
          return line
        }
        depth += substr(rest, RSTART, 2) == "/*" ? 1 : -1
        rest = substr(rest, RSTART + 2)
      } while (depth)
    }
    return rest ~ /^(\[|$)/ ? line : ""
  }
  function left_open(line, state,    i, j, c, depth, mark, kept, shut) {
    i = 1
    shut = 0
    bare = ""
    kept = state ~ /^c/ ? 0 : 1
    while (i <= length(line)) {
      if (state == "") {
        if (!match(substr(line, i), /["\047\/]/)) break
        i += RSTART - 1
        c = substr(line, i, 1)
        if (c == "/") {
          if (substr(line, i, 2) == "//") {
            bare = bare substr(line, kept, i - kept)
            return ""
          }
          if (substr(line, i, 2) == "/*") {
            bare = bare substr(line, kept, i - kept) " "
            kept = 0
            state = "c1"
            i++
          }
          i++
        } else if (c == "\"") {
          mark = ""
          for (j = i - 1; j >= 1 && substr(line, j, 1) == "#"; j--) mark = mark "#"
          if (shut && (shut == j || (shut == j - 1 && substr(line, shut, 1) ~ /[bc]/))) state = "s"
          else if (raw_before(substr(line, 1, j), shut)) state = "\"" mark
          else state = "s"
          i++
        } else if (substr(line, i + 1, 1) == "\\") {
          j = index(substr(line, i + 3), "\047")
          i += j ? j + 3 : 1
          if (j) shut = i
        } else {
          j = i + 2
          if (substr(line, i + 1, 1) !~ /[\t -~]/ && byted())
            while (substr(line, j, 1) in trails) j++
          if (substr(line, j, 1) == "\047") {
            i = j + 1
            shut = i
          } else i++
        }
      } else if (state == "s") {
        if (!match(substr(line, i), /["\\]/)) break
        i += RSTART - 1
        if (substr(line, i, 1) == "\\") i += 2
        else { state = ""; i++; shut = i }
      } else if (state ~ /^c/) {
        if (!match(substr(line, i), /\*\/|\/\*/)) return state
        i += RSTART + 1
        depth = substr(state, 2) + (substr(line, i - 2, 2) == "/*" ? 1 : -1)
        state = depth ? "c" depth : ""
        if (state == "") kept = i
      } else {
        j = index(substr(line, i), state)
        if (!j) break
        i += j - 1 + length(state)
        state = ""
        shut = i
      }
    }
    if (kept) bare = bare substr(line, kept)
    return state
  }
'

# A function added under an added test attribute, the added lines
# between them (more attributes, each over as many lines as it takes)
# skipped. A test attribute reaching an unchanged line, another test
# attribute or the end before any function is printed as `?`, as no test
# can be named. And the first function under a test attribute that
# stands unchanged, where that function's line is added and the file's
# patch cuts no function of its name: git lays a new test's lines over
# those of one cut beside it, so the attribute reads as unchanged and
# only the name as new. Until 10 December 2026 such a test was named by
# nothing and judged by nobody: 61 tests in 43 of main's last 500
# merges, one of seven in a change of that day. A name the file's patch
# cuts from under a test attribute, one that stands or is cut with it,
# is a test that stood, its line laid over a neighbour's, and is no test
# added; a function of the name cut from anywhere else is no test, and
# until the change after 10 December 2026's second it kept a new test of
# its name unnamed. A test given a new name under its attribute is added
# by that name, since results are read by name. Between the attribute
# and its function stand only what was cut, more attributes, each over
# as many lines as it takes, lines of comment and empty ones: any other
# line ends the wait, as the end of a file's patch does, so a line of a
# string that reads as a test attribute names no function further down.
# A line is read as what of it stands outside every comment, by what the
# lines before it left open on its own side of the patch: one inside a
# comment of many lines is an empty one whatever it opens with, an
# attribute or a function written inside one is neither, and a line of
# code that opens `*` is code. Until the change after 10 December 2026's
# fourth a line of comment was told by how it opened, so one inside
# `/* */` that opened no `*` ended the wait and let the bar below fall,
# and a function cut inside one read as a test cut, which kept a new
# test of its name unnamed. These are said once a file's patch ends,
# after the rest. Asked as `named barred` it says, of the tests added
# whole and of these, only the ones whose own attributes, those that
# stand straight over the function with the test attribute among them,
# hold an `#[ignore` or a `#[cfg` other than `#[cfg(test)]`: under one
# that stood such a test may never run, and no added line says so. Until
# the change after 10 December 2026's third it said so only of a test
# laid over a cut one's line, and a pin added whole straight under such
# an attribute that stood was passed unbuilt. `names_by` says each with
# its file before it and a tab between, and reads the patch one of two
# ways: less its comments, as above, or, asked as `plain`, as it was
# read until that change, each line whole and a line of comment told by
# how it opens. Read less its comments it says a file with `!` for a
# name where the reader can't have kept its place in it: its lines end
# inside a comment or a string on either side, which no file Rust builds
# does, or its first line left `unplaced` set.
names_by() {
  awk -v only="${1:-}" -v plain="${2:-}" "${reads_rust}"'
  function of(line) {
    line = substr(line, 2)
    sub(/^[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    return line
  }
  function told(  at) {
    for (at = 1; at <= laid; at++)
      if (!(over[at] in cut) && (only == "" || at in barred)) print file "\t" over[at]
    laid = 0
    split("", cut)
    split("", barred)
    if (lost || open_adds != "" || open_cuts != "") print file "\t!"
    lost = 0
  }
  function spans(line,  opened) {
    opened = gsub(/\[/, "", line)
    return opened - gsub(/\]/, "", line)
  }
  function quiet(line) {
    if (!plain) return line ~ /^.[[:space:]]*$/
    if (line ~ /^.[[:space:]]*(\/\/.*)?$/) return 1
    if (line !~ /^.[[:space:]]*(\/\*|\*([[:space:]\/]|$))/) return 0
    return line !~ /\*\/.*[^[:space:]]/
  }
  function side(line, open,    text) {
    text = substr(line, 2)
    if (first[open]) {
      text = opens_file(text)
      if (unplaced) lost = 1
      first[open] = 0
    }
    return left_open(text, open == "adds" ? open_adds : open_cuts)
  }
  # `adds` is the line as the head holds it and `cuts` as BASE did, each
  # less its comments; a line of one side alone is itself on the other,
  # where its mark matches nothing asked of that side. What a side left
  # open is dropped where a file is named, at its `diff` line, once it
  # is said whether the file before ended with anything open, so that a
  # file the patch holds no line of is never said to end as the one
  # before it did. It is dropped again where the lines of the file
  # begin, at its `@@`, the patch holding every line of the file as one
  # run of them: the lines that name the file stand between, and a path
  # may hold what opens a comment, as a folder named `*` does. A rule
  # one of those lines matches finds nothing set, the `diff` line having
  # cleared it. The first line of each side is read as a file is opened,
  # by `opens_file`. Read plain, a line is itself on both sides and
  # nothing is kept open.
  {
    adds = cuts = $0
    if (!plain && /^[+ ]/) {
      open_adds = side($0, "adds")
      adds = substr($0, 1, 1) bare
    }
    if (!plain && /^[- ]/) {
      open_cuts = side($0, "cuts")
      cuts = substr($0, 1, 1) bare
    }
  }
  /^@@/ {
    open_adds = open_cuts = ""
    first["adds"] = first["cuts"] = 1
  }
  adds ~ /^[+ ]/ {
    bars = guard
    if (within > 0 || adds ~ /^.[[:space:]]*#/) {
      line = adds
      gsub(/#\[cfg\(test\)\]/, "", line)
      if (line ~ /#!?\[[[:space:]]*(ignore|cfg)/) guard = 1
      within += spans(adds)
    } else if (!quiet(adds)) guard = 0
  }
  adds ~ /^\+[[:space:]]*#\[(tokio::)?test([](]|$)/ {
    if (armed && only == "") print file "\t?"
    armed = 1
    next
  }
  armed && adds ~ /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    line = adds
    sub(/^\+[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    if (only == "" || bars) print file "\t" line
    armed = 0
    next
  }
  armed && /^\+/ { next }
  armed {
    if (only == "") print file "\t?"
    armed = 0
  }
  /^diff / {
    told()
    open_adds = open_cuts = ""
    file = $0
    sub(/^diff --git .* b\//, "", file)
    held = 0
    stood = 0
    guard = 0
    within = 0
  }
  stood && cuts ~ /^-[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    cut[of(cuts)] = 1
    stood = 0
  }
  stood && cuts ~ /^[ -]/ {
    if (was > 0 || cuts ~ /^.[[:space:]]*#/) was += spans(cuts)
    else if (!quiet(cuts)) stood = 0
  }
  cuts ~ /^[ -][[:space:]]*#\[(tokio::)?test([](]|$)/ {
    stood = 1
    was = spans(cuts)
  }
  adds ~ /^ [[:space:]]*#\[(tokio::)?test([](]|$)/ {
    held = 1
    deep = spans(adds)
    next
  }
  held && adds ~ /^\+[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/ {
    over[++laid] = of(adds)
    if (bars) barred[laid] = 1
    held = 0
    next
  }
  held && adds ~ /^[+ ]/ {
    if (deep > 0 || adds ~ /^.[[:space:]]*#/) deep += spans(adds)
    else if (!quiet(adds)) held = 0
  }
  END {
    if (armed && only == "") print file "\t?"
    told()
  }
'
}
# Both readings of a patch weighed, a line each: `N` and a name the
# reading less its comments has, which is what is judged; `L` and a file
# that reader can't have kept its place in, each name the plain reading
# has there and it lacks said as `N` beside, so that no such file is
# named fewer than the plain reading named it; and `A`, a file and a
# name the plain reading alone has anywhere else: a test written inside
# a comment, or one below a line the reader misread and closed again,
# which no file's end shows. A name is weighed in its own file and as
# often as each reading has it there. Either reading failing fails this,
# so that a reader that died names nothing rather than leaving its names
# to be said as the plain reading's alone. Until the change after 10
# December 2026's fifth the reading less its comments was the only one,
# and a line it misread hid every test below it in that file with
# nothing said: three such lines were found the day it landed and three
# more the day after.
weighed() {
  local patch less whole died
  patch=$(cat)
  less=$(names_by "${1:-}" "" <<< "${patch}")
  died=$?
  ((died == 0)) || return 1
  whole=$(names_by "${1:-}" plain <<< "${patch}")
  died=$?
  ((died == 0)) || return 1
  printf '%s\n=\n%s\n' "${less}" "${whole}" | awk -F '\t' '
    $0 == "" { next }
    $0 == "=" { plain = 1; next }
    !plain && $2 == "!" { lost[$1] = 1; print "L\t" $1; next }
    !plain { got[$1, $2]++; print "N\t" $2; next }
    got[$1, $2] > 0 { got[$1, $2]--; next }
    $1 in lost { print "N\t" $2; next }
    { print "A\t" $1 "\t" $2 }
  '
}
# The tests a patch adds, a name a line, `?` for one no name can be read
# for; asked as `named barred`, those of them that either reading says
# are barred, the plain reading's own said too: a bar the reader of
# comments read its way past is one a pin may never run under all the
# same. Until the change after 10 December 2026's sixth a name the plain
# reading alone barred was dropped here with nothing said.
named() {
  weighed "${1:-}" | awk -F '\t' -v either="${1:-}" '
    $1 == "N" { print $2 }
    either != "" && $1 == "A" { print $3 }
  '
}
# The tests that stood and a patch changes, a file and a name a line
# with a tab between: a function under a test attribute that both sides
# of the patch hold under one name in one file, where the lines of the
# two differ. A test is read from its test attribute, and the attributes
# straight over it as said below, to the line that closes it, the first
# that is a `}` as far in as its function's line, or to that line where
# it ends in one; an empty line and one that is all comment are no lines
# of it. So a test given a new name, added whole or cut whole is none of
# these, and one moved within its file is one only where its lines
# changed. Read by layout alone, as rustfmt lays a function: a line of a
# string that reads as the closing one ends the test there on both
# sides, and what changed under it goes unsaid. Until the change after
# 11 December 2026's fifteenth nothing said such a test, added tests
# alone being named: a head changed an assert each in two tests that
# stood, both red on main's code, and the count said one red.
#
# A test whose end isn't found so ends where the next begins: at the
# next test attribute, however far in, or at its file's end; and one
# under an attribute whose brackets are open still at the next test
# attribute, or at its file's end, is named by the first function's line
# met under it and read to there. A function's line met while brackets
# are open is otherwise the attribute's own words, as it always was. A
# test so cut short keeps every line read after it on its side, those of
# the tests below it too, as its rest where the line that ended it was a
# string's: it reads as changed for a change anywhere below it in its
# file. The file is then told once more with `?` for a name: its tests
# are read, and not as surely, so a name only one side holds there is
# told as well, since a test cut whole or given another name can't be
# told there from one a misreading lost. A name a side holds more than
# once there is told too: its pieces are held as one text, and a
# string's copy of a test, read there as a test, would stand in that
# text for one of them cut or wrapped into the string. Until the change
# after the one of 11 December 2026 that ended a run in which cargo ran
# no test, a test with no such closing line ran on to the next closing
# line as far in, through each test between, which were then no tests of
# that side, and one under such an attribute or with its file's end
# inside it was never named.
#
# Between a test attribute and its function's line stand more
# attributes, `/* */` comments, on a line or over many and one within
# another, and the words a function opens with, laid on lines of their
# own: each such line is a line of the test, and the reading goes on
# under it. A function's line inside such a comment is the comment's,
# and one after a comment on its own line is the function's. Any other
# line ends the reading there, and what is under it is no test of that
# side; a comment left open ends at the next test attribute, as a
# string's lines may open one that nothing shuts. Until the change after
# the one of 11 December 2026 that cased a name one side holds twice, a
# comment's line or such a word's ended it as well: a test under one was
# no test of the side holding the line, so a `test` commit that asked
# less of it, laying the line or finding it there, was said to change no
# test that stood, and it never ran on main's code.
#
# Asked as `stood_by texts` it says none of that. It says each test only
# one side of a file holds, a line each: the file, `-` where BASE alone
# holds it there and `+` where the head alone does, its name, and its
# lines from its test attribute to its end as one word, read by Rust's
# tokens, since rustfmt lays a line again where the margin moves. A
# comma before what closes a bracket is out, and every blank but one
# that parts two names, a name from a `'` or a string, an `r` and its
# hashes from what they would open, a number's dot from a name or a raw
# string, a number no lone dot stands before from a dot that no letter,
# `_` or dot follows, or two marks that joined are one of Rust's or a
# comment's, or part of one; a digit is a name's there, and all outside
# ASCII but Rust's five blanks. So `(a,)` reads as `(a)` and `x.0 .1` as
# `x.0.1`, which Rust tells apart, and whether two other marks stood
# joined is not read. A `//` comment on a line of its own is out, as is
# `///`, which Rust keeps; one after code keeps its line's end, since a
# line joined onto it is a line the test lost, and like a `/* */`
# comment is read as code is, so one that documents reads the same with
# its words laid again. A string a backslash carries over a line feed is
# told by its value, the backslash, the feed and the blanks under it
# out, so one wrapped anew reads the same; no other escape is valued. A
# raw string is kept as written behind a byte of its own and a character
# as written, so a quote in one opens no string. A line's end or a tab
# so kept is told as a byte no source holds, as a comment's line's end
# is: a line of this is one test and a tab parts its fields. Asked so, a
# test keeps its empty lines and those that open `//`, which a string
# may hold as its own. One whose words end inside a string or a `/* */`
# comment, as one cut short by a line read as its closing one, is told
# in words no test of the other side has and moves as none. A file whose
# tests are read less surely says none, and a name a side holds twice
# there is said once, its tests one after another, each read by itself.
#
# The attributes that stand straight over a test attribute, with nothing
# between them and it but empty lines and comments, `//` and `/* */`
# alike, on a line, over lines or opened on an attribute's own line, are
# the test's lines too, each as far as its brackets run, and the `/* */`
# comments' lines with them: `#[ignore]`, `#[should_panic]` and
# `#[cfg(...)]` may be laid there, and a test that gains or loses one is
# another test asked. An attribute is one all the same where a `/* */`
# comment stands before it on its line, or shuts there with no `//`
# before the mark, and a line that opens with one, or stands in one laid
# over lines, is read whole and never from past a mark. The first
# reading of them, raw lines and raw brackets, is run beside this one,
# each run the lines since its reading last met one that is no
# attribute's, and a test's words are kept twice, once under each
# reading's run, each whole by itself: a test is in the same words only
# where both keepings are, on BASE's side as on the head's, so the two
# together let by nothing either refuses. This reading's brackets are
# counted on its lines less their comments and the strings a line holds
# whole, never below none, and anew in each file. A file a side of which
# holds one of the four bytes a test's words are told with is read less
# surely and says none: written into a comment, the byte a line's end is
# kept as would stand for one.
stood_by() {
  awk -v texts="${1:-}" "${reads_rust}"'
  function packed(words, next_up,  out, at, count, part, name, mark, digits, parted) {
    name = "[^\001-/:-@[-^`{-\177]"
    mark = "(^|[\001-/:-@[-^`{-\177])"
    digits = "[0-9][A-Za-z0-9_]*"
    parted = name " (" name "|\047)|" mark "r(#* #|#+ " name ")|" mark digits "[.] " name
    parted = parted "|(^|[\001-,/:-@[-^`{-\177-]|[.][.])" digits " [.]([\001-,/-@[-^`{-\177-]|$)"
    parted = parted "|[-=!<>+*/%^&|.] =|& &|[|] [|]|< <|[-=>] >|: :|[.] [.]|< -|[*/] [*/!]"
    gsub("([\t\n\v\f\r ]|'"${wide_spaces}"')+", " ", words)
    count = split(words, part, " ")
    out = (words ~ "^ " name ? " " : "") part[1]
    for (at = 2; at <= count; at++)
      out = out ((part[at - 1] " " part[at]) ~ parted ? " " : "") part[at]
    if (words ~ / $/ && (words ~ name " $" || (part[count] " " next_up) ~ parted)) out = out " "
    gsub(/,\)/, ")", out) + gsub(/,\]/, "]", out) + gsub(/,\}/, "}", out)
    return out
  }
  function uncarried(string,  out, carry) {
    while (match(string, /\\\n[ \t\n\r]*|\\./)) {
      carry = substr(string, RSTART, 2)
      out = out substr(string, 1, RSTART - 1) (carry == "\\\n" ? "" : carry)
      string = substr(string, RSTART + RLENGTH)
    }
    return out string
  }
  function squeezed(words, side,  out, code, lexeme, kept, at, deep, raw, inked) {
    inked = "^(\\\\.[^\047\n]*|[^\\\\]" (byted() ? "[\200-\277]*" : "") ")\047"
    words = "\n" words
    while (match(words, /\n[[:space:]]*\/\/[^\n]*|\/\/[^\n]*|\/\*|\047|r#*"|"/)) {
      code = code substr(words, 1, RSTART - 1)
      lexeme = substr(words, RSTART, RLENGTH)
      words = substr(words, RSTART + RLENGTH)
      if (lexeme ~ /^\n/) code = code "\n"
      else if (lexeme ~ /^\/\//) code = code lexeme "\036"
      else if (lexeme == "/*") {
        for (deep = 1; deep && match(words, /\/\*|\*\//); words = substr(words, RSTART + 2)) {
          deep += substr(words, RSTART, 1) == "/" ? 1 : -1
          lexeme = lexeme substr(words, 1, RSTART + 1)
        }
        if (deep) return "\037" side
        code = code lexeme
      } else if (lexeme == "\047" && !match(words, inked)) code = code lexeme
      else {
        raw = lexeme ~ /^r/ && (out == "" || code !~ /^[bc]?$/) && raw_before(code "r", out != "")
        if (lexeme == "\047") kept = lexeme substr(words, 1, at = RLENGTH)
        else if (raw) {
          at = index(words, "\"" substr(lexeme, 2, length(lexeme) - 2))
          if (!at) return "\037" side
          at += length(lexeme) - 2
          kept = "\037" lexeme substr(words, 1, at)
        } else {
          code = code substr(lexeme, 1, length(lexeme) - 1)
          if (!match(words, /^([^"\\]|\\.)*"/)) return "\037" side
          kept = "\"" uncarried(substr(words, 1, at = RLENGTH))
        }
        words = substr(words, at + 1)
        gsub(/\n/, "\034", kept)
        gsub(/\t/, "\035", kept)
        out = out packed(code, raw ? "r" : "") kept
        code = ""
      }
    }
    return out packed(code words)
  }
  function of(line) {
    sub(/^[[:space:]]*(pub[^ ]* )?(async )?fn /, "", line)
    sub(/[^A-Za-z0-9_].*$/, "", line)
    return line
  }
  function spans(line,  opened) {
    opened = gsub(/\[/, "", line)
    return opened - gsub(/\]/, "", line)
  }
  function ends(s) {
    held[s, named[s]] = held[s, named[s]] "\037" lead[s] text[s]
    held[s "0", named[s]] = held[s "0", named[s]] "\037" lead[s "0"] text[s]
    pieces[s, named[s]]++
    if (!seen[s, named[s]]++) order[s, ++count[s]] = named[s]
    text[s] = lead[s] = lead[s "0"] = ""
  }
  # The test being read on a side ends here, cut short by `line`:
  # where it truly ends is not known, so that line and every one
  # read after it on that side are kept with it.
  function cuts(s, line) {
    astray = 1
    ends(s)
    cut[s, ++short[s]] = named[s]
    held[s, named[s]] = held[s, named[s]] line "\n"
    held[s "0", named[s]] = held[s "0", named[s]] line "\n"
  }
  # A line under a test attribute less the `/* */` comments it opens or
  # stands in, each within another counted, and less what follows a `//`
  # outside them: what of it a function could open with. How deep a side
  # stands in such a comment is kept in `veil` from line to line.
  function bared(s, line,    out) {
    out = ""
    while (line != "") {
      if (veil[s] > 0) {
        if (!match(line, /\*\/|\/\*/)) return out
        veil[s] += substr(line, RSTART, 2) == "/*" ? 1 : -1
        line = substr(line, RSTART + 2)
        if (!veil[s]) out = out " "
        continue
      }
      if (!match(line, /\/\/|\/\*/)) return out line
      out = out substr(line, 1, RSTART - 1)
      if (substr(line, RSTART, 2) == "//") return out
      veil[s] = 1
      line = substr(line, RSTART + 2)
    }
    return out
  }
  # Whether a line holds nothing but words a function opens with
  # before its `fn`, as one laid over lines does.
  function opens(bare) {
    while (sub(/^[[:space:]]*(pub\([^()]*\)|pub|async|const|unsafe|extern[[:space:]]+"[^"]*"|extern)([[:space:]]+|$)/, "", bare)) continue
    return bare == ""
  }
  # A line over a test as the first reading of attributes took it,
  # the raw line asked whether it opens `#[` and its brackets
  # counted raw, under state of its own, `was`: the letter of the
  # side and `0`. What it kept over a test stays in that test.
  function firstly(was, line,    probe) {
    if (high[was] > 0 || (!veil[was] && line ~ /^[[:space:]]*#\[/)) {
      over[was] = over[was] line "\n"
      high[was] += spans(line)
      probe = line
      gsub(/"([^"\\]|\\.)*"/, "", probe)
      if (high[was] <= 0) bared(was, probe)
    } else if (over[was] != "" && bared(was, line) ~ /^[[:space:]]*$/) {
      over[was] = over[was] line "\n"
    } else {
      over[was] = ""
      veil[was] = 0
    }
  }
  # One line of a side, `b` as BASE held it and `h` as the head does.
  function reads(s, line,    probe, at, bare, plain) {
    if (line ~ /\034|\035|\036|\037/) astray = 1
    if (line ~ /^[[:space:]]*(\/\/.*)?$/) {
      if (!texts) return
      if (body[s] || armed[s]) text[s] = text[s] line "\n"
      else {
        if (over[s] != "") over[s] = over[s] line "\n"
        if (over[s "0"] != "") over[s "0"] = over[s "0"] line "\n"
      }
      return
    }
    for (at = 1; at <= short[s]; at++) {
      held[s, cut[s, at]] = held[s, cut[s, at]] line "\n"
      held[s "0", cut[s, at]] = held[s "0", cut[s, at]] line "\n"
    }
    if (body[s]) {
      if (line !~ /^[[:space:]]*#\[(tokio::)?test([](]|$)/) {
        text[s] = text[s] line "\n"
        if (line == shut[s]) {
          body[s] = 0
          ends(s)
        }
        return
      }
      body[s] = 0
      cuts(s, line)
    }
    if (line ~ /^[[:space:]]*#\[(tokio::)?test([](]|$)/) {
      if (armed[s] && deep[s] > 0) {
        astray = 1
        if (first[s] != "") {
          named[s] = first[s]
          cuts(s, line)
        }
      }
      armed[s] = 1
      veil[s] = 0
      deep[s] = spans(line)
      first[s] = ""
      lead[s] = over[s]
      lead[s "0"] = over[s "0"]
      text[s] = line "\n"
      over[s] = over[s "0"] = ""
      high[s] = high[s "0"] = veil[s "0"] = 0
      return
    }
    if (!armed[s]) {
      firstly(s "0", line)
      probe = line
      gsub(/"([^"\\]|\\.)*"/, "", probe)
      at = index(probe, "*/")
      plain = !veil[s] && line ~ /^[[:space:]]*#\[/
      if (!plain && high[s] <= 0 && !veil[s] && at && !index(substr(probe, 1, at), "/*") &&
        !index(substr(probe, 1, at), "//")) probe = substr(probe, at + 2)
      bare = bared(s, probe)
      if (high[s] > 0 || plain || bare ~ /^[[:space:]]*#\[/) {
        over[s] = over[s] line "\n"
        high[s] += spans(bare)
        if (high[s] < 0) high[s] = 0
      } else if (over[s] != "" && bare ~ /^[[:space:]]*$/) {
        over[s] = over[s] line "\n"
      } else {
        over[s] = ""
        veil[s] = 0
      }
      return
    }
    if (!veil[s] && (deep[s] > 0 || line ~ /^[[:space:]]*#/)) {
      if (deep[s] > 0 && first[s] == "" &&
        line ~ /^[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/) {
        first[s] = of(line)
      }
      deep[s] += spans(line)
      if (deep[s] <= 0) first[s] = ""
      text[s] = text[s] line "\n"
      return
    }
    bare = line
    if (veil[s] > 0 || line !~ /^[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/) {
      bare = bared(s, line)
      if (bare ~ /^[[:space:]]*$/ || opens(bare)) {
        text[s] = text[s] line "\n"
        return
      }
    }
    armed[s] = 0
    veil[s] = 0
    if (bare !~ /^[[:space:]]*(pub[^ ]* )?(async )?fn [A-Za-z_][A-Za-z0-9_]*/) return
    named[s] = of(bare)
    text[s] = text[s] line "\n"
    probe = line
    sub(/[[:space:]]*\/\/.*$/, "", probe)
    if (probe ~ /\}$/) {
      ends(s)
      return
    }
    shut[s] = line
    sub(/[^[:space:]].*$/, "", shut[s])
    shut[s] = shut[s] "}"
    body[s] = 1
  }
  # What a side holds open where its file ends.
  function left(s) {
    if (body[s]) {
      astray = 1
      ends(s)
    }
    if (armed[s] && deep[s] > 0) {
      astray = 1
      if (first[s] != "") {
        named[s] = first[s]
        ends(s)
      }
    }
  }
  # Each test side `s` of the file holds and `t` does not, under `mark`.
  function lone(s, t, mark,  at, name) {
    for (at = 1; !astray && at <= count[s]; at++) {
      name = order[s, at]
      if ((t, name) in seen) continue
      print file "\t" mark "\t" name pieced(held[s, name], mark) pieced(held[s "0", name], mark)
    }
  }
  function pieced(tests, mark,  at, most, part, out) {
    most = split(tests, part, "\037")
    for (at = 2; at <= most; at++) out = out squeezed(part[at], mark) "\037"
    return "\t" out
  }
  function told(  at, name) {
    left("b")
    left("h")
    if (texts) {
      lone("b", "h", "-")
      lone("h", "b", "+")
      astray = 0
      split("", count)
    }
    for (at = 1; at <= count["h"]; at++) {
      name = order["h", at]
      if (("b", name) in seen) {
        if (held["b", name] != held["h", name] || held["b0", name] != held["h0", name] ||
          (astray && (pieces["b", name] > 1 || pieces["h", name] > 1))) {
          print file "\t" name
        }
      } else if (astray) {
        print file "\t" name
      }
    }
    if (astray) {
      for (at = 1; at <= count["b"]; at++) {
        name = order["b", at]
        if (!(("h", name) in seen)) print file "\t" name
      }
      print file "\t?"
    }
    astray = 0
    split("", count)
    split("", held)
    split("", seen)
    split("", pieces)
    split("", order)
    split("", armed)
    split("", body)
    split("", text)
    split("", lead)
    split("", cut)
    split("", short)
    split("", first)
    split("", veil)
    split("", over)
    split("", high)
    lines = 0
  }
  /^diff / {
    told()
    file = $0
    sub(/^diff --git .* b\//, "", file)
    next
  }
  /^@@/ {
    lines = 1
    next
  }
  !lines { next }
  /^[ -]/ { reads("b", substr($0, 2)) }
  /^[ +]/ { reads("h", substr($0, 2)) }
  END { told() }
'
}
# How git is asked for a patch: its own, of a file's lines, whatever
# a writer's settings, the shell or an attribute in the tree would
# have it hand to a tool, read another way or call no text. Until
# the fifth change any of those left no line that adds a test, and
# the check said the change added none. A file is paired with one it
# was renamed from, as git does unasked, and never with one it
# copies, whatever a writer's settings say of either: a copy's tests
# are new by name. Each file is named as from the crate's folder,
# and one outside it is in no patch: a test in Rust there, which a
# crate may name by a path, is named by none and so judged by
# nothing here, though a change to such a file is read as code.
patch_as=(--no-color --no-ext-diff --no-textconv --text --find-renames --relative)
own_patch=("${patch_as[@]}" --unified=0)
# And for a patch tests are named from: the same with every line
# that stands kept, a million being more than any file here holds,
# so a test attribute that stands is seen however far above the
# function laid under it, and a comment that opened however far
# above a line is known where the line is read: `named` drops what
# is open at each `@@`, which is right only where a file is one.
names_patch=("${patch_as[@]}" --unified=1000000)
# The files git's diff names from the top, a line each, read on: one in
# the crate's folder named as from there, and one outside it by the
# shortest way there from the crate's folder, a `../` for each folder of
# the crate's way that the file is not under and then its own, so it
# reads as no file of the crate's and as Rust that names it by a path
# reads it. A name git quotes whatever it is told is left as git says
# it. Git is asked for those names from the top whatever a writer's
# settings say (`--no-relative`), and these words are awk's program,
# read in git's own pipe: a reading that fails ends as a git that failed
# does, and is never read as no file touched.
from_crate='
  BEGIN {
    folders = split(crate_at, folder, "/")
    while ((getline name) > 0) {
      if (name == "") continue
      if (crate_at == "" || substr(name, 1, 1) == "\"") {
        print name
        continue
      }
      parts = split(name, part, "/")
      same = 0
      while (same < folders && same < parts - 1 && part[same + 1] == folder[same + 1]) same++
      out = ""
      for (i = same; i < folders; i++) out = out "../"
      for (i = same + 1; i <= parts; i++) out = out part[i] (i < parts ? "/" : "")
      print out
    }
  }
'

# A git that failed listing or showing what changed from `$1` to `$2`
# has said nothing of it, so nothing is judged: the run ends 2 from
# inside the reading that asked, which is why this says so beside
# git's own words rather than among the check's.
unlisted() {
  echo "Can't judge: git couldn't list what changed from $1 to $2, failing as it says above." >&2
  exit 2
}
# Whether commit `$1` holds a file at path `$2`, left in `held` as
# the path or as nothing. A git that fails listing it has said
# neither, and nothing is judged: until 7 December 2026 a git
# that failed was read as the commit holding no such file, of the
# head or of main's code alike, so the question went unasked or
# was asked of a file nothing had moved. Asked from the crate's
# folder, git reads the path, and says the name, as from there.
held=""
held_in() {
  if ! held=$(git ls-tree --name-only "$1" -- ":(literal)$2"); then
    echo "Can't judge: git couldn't say whether ${1:0:12} holds $2, failing as it says above." >&2
    exit 2
  fi
}
shown=$(git diff "${names_patch[@]}" "${base}" "${head}" -- '*.rs') ||
  unlisted "${base}" "${head}"
found=$(named <<< "${shown}")
if grep -qx '?' <<< "${found}"; then
  echo "Can't judge: HEAD adds a test attribute over no function this can name."
  exit 2
fi
# What the plain reading alone names is said here, a line a name, and
# counted in the line this run ends on, 0 on almost every head: a name
# above 0 is read by the head's writer, as a test written inside a
# comment, which is none, or as one this reader lost, which is then
# judged by hand. A file the reader lost its place in is said beside,
# once, on standard error, by what the whole change holds of it: a
# commit of the range read by itself says none. A run that ends as a
# head only taking back what main held reads no names and says no count.
both=$(weighed <<< "${shown}")
awk -F '\t' '
  $1 == "L" {
    print "red-first: " $2 " is read here with no place kept in it: it ends inside a" \
      " comment or a string, or its first line opens `#!` into a comment. The tests" \
      " the plain reading names there are named as well."
  }
' <<< "${both}" >&2
lone=$(awk -F '\t' '$1 == "A" { print $2 ": " $3 " is named by the plain reading alone" }' \
  <<< "${both}")
lone_count=0
if [[ -n ${lone} ]]; then
  echo "${lone}"
  lone_count=$(grep -c '' <<< "${lone}")
fi
lone_said="Named by the plain reading alone: ${lone_count}."
names=$(sort -u <<< "${found}" | sed '/^$/d')
# The tests that stood and the head changes, by name: those a `test`
# commit of its own changed, each such commit read by itself, which
# main's code below holds as changed and so are asked of the run with
# the tests added; and those only a commit of another kind changed,
# which main's code holds as BASE did, so no run here says anything of
# their new words. Each is said, and counted in the line a run that ends
# 0 ends on, and nothing is refused by any, though those asked of the
# run ride it: one that kills its test program takes the results of the
# tests added in it too. A test that stood and fails on main's code was
# made red by the change as an added one is, and one that passes there
# may be one weakened, which is its reader's to say. Where nothing is
# built none is run, and the line says so; a head that adds no test is
# built for them alone, as is said where that is chosen below. One a
# `test` commit changed and a later commit laid back as BASE held it is
# none of them: the head leaves it as it stood. Until the change after
# 11 December 2026's sixteenth such a test was said and counted.
#
# The lines of the first list the second lacks, and those it holds.
# No `comm` tells them apart: until that same change three did,
# here, before main's code is cloned, and the suite's case of a
# config laid by the last program run before cargo lays it at the
# first `comm -23`, so it was laid before the look it is to be
# laid after and the case held nothing of the second look.
lacked() {
  awk 'NR == FNR { held[$0] = 1; next } $0 != "" && !($0 in held)' \
    <(printf '%s\n' "$2") <(printf '%s\n' "$1")
}
shared() {
  awk 'NR == FNR { held[$0] = 1; next } $0 != "" && ($0 in held)' \
    <(printf '%s\n' "$2") <(printf '%s\n' "$1")
}
# The cases that only changed file: a name the head adds, each time one
# file of the change holds it on the head's side alone, in the words a
# file of the change holds it in on BASE's side alone, as
# `stood_by texts` says both, one that left for each that arrives. Such
# a test is moved, not added: it is said, counted on the line a run ends
# on, and asked of no run, since on main's code it passes as it always
# did. A name that arrives anywhere in other words, or more often than
# it left, is a test added, as before. So is a name the head adds
# oftener than it arrives in its own words: one more test of that name,
# laid in a file that held the name already and so tells nothing of it,
# or in one read less surely, would ride the move unjudged. A test that
# left a file and arrives in none, under that name, or left more files
# than take it, is said and counted too, and nothing more: a case that
# lost its attribute as it moved is one. Until the change after the one
# of 11 December 2026 that read a test under a comment's line, a case
# moved to another file read as added there, so a `refactor` commit that
# moved one was refused for a test that proves nothing, and a test that
# left was said nowhere.
moved_read=$(stood_by texts <<< "${shown}" | awk -F '\t' '
  {
    side[NR] = $2
    name[NR] = $3
    text[NR] = $4 "\t" $5
    if ($2 == "-") {
      left[$3, text[NR]]++
      leaves[$3]++
    } else {
      arrives[$3]++
    }
  }
  END {
    for (at = 1; at <= NR; at++) {
      if (side[at] != "+") continue
      if (left[name[at], text[at]] > 0) {
        left[name[at], text[at]]--
        same[name[at]]++
      } else if (name[at] in leaves) {
        other[name[at]] = 1
      }
    }
    for (one in same) if (!(one in other)) print "M\t" one "\t" same[one]
    for (one in other) print "O\t" one
    for (one in leaves) if (leaves[one] > arrives[one]) print "G\t" one
  }
')
moved=$(awk -F '\t' '
  NR == FNR { if ($0 != "") added[$0]++; next }
  $1 == "M" && added[$2] <= $3 { print $2 }
' <(printf '%s\n' "${found}") <(printf '%s\n' "${moved_read}") | sort -u)
moved_other=$(awk -F '\t' '$1 == "O" { print $2 }' <<< "${moved_read}" | sort -u)
gone=$(awk -F '\t' '$1 == "G" { print $2 }' <<< "${moved_read}" | sort -u)
moved=$(shared "${moved}" "${names}")
moved_said=""
if [[ -n ${moved} ]]; then
  while read -r name; do
    echo "moved, the same words in another file: ${name}"
  done <<< "${moved}"
  moved_said=" Cases that only changed file: $(grep -c '' <<< "${moved}")."
  names=$(lacked "${names}" "${moved}")
fi
if [[ -n ${gone} ]]; then
  while read -r name; do
    echo "left its file, and no file of the change takes it: ${name}"
  done <<< "${gone}"
  moved_said+=" Tests that left: $(grep -c '' <<< "${gone}")."
fi
# A file told with `?` for a name is one a test's end wasn't found in,
# or an attribute's over one, over the whole range or in a `test` commit
# of it: a test a `test` commit changed there is asked of the run though
# the whole range doesn't name it, since one a later commit laid back
# can't be told there from one misread. So more is said and run for such
# a file, and nothing is refused that wasn't but where main's code can't
# then be built or run, as for any test that stood.
stood_files() {
  awk -F '\t' '$2 == "?" { print $1 }' | sort -u
}
stood_names() {
  awk -F '\t' '$2 != "?" { print $2 }' | sort -u | sed '/^$/d'
}
stood_shown=$(stood_by <<< "${shown}")
stood_whole=$(stood_names <<< "${stood_shown}")
stood_marked=${stood_shown}$'\n'
stood_tested=""
stood_commits=$(git rev-list --format='%H %s' --no-commit-header --no-merges \
  "${base}..${head}") || unlisted "${base}" "${head}"
while read -r sha subject; do
  [[ ${subject} == test\(* || ${subject} == test:* ]] || continue
  stood_shown=$(git diff "${names_patch[@]}" "${sha}^" "${sha}" -- '*.rs') ||
    unlisted "${sha}^" "${sha}"
  stood_shown=$(stood_by <<< "${stood_shown}")
  stood_tested+=${stood_shown}$'\n'
done <<< "${stood_commits}"
stood_marked=$(stood_files <<< "${stood_marked}${stood_tested}")
stood_kept=$(awk -F '\t' 'NR == FNR { marked[$0] = 1; next } $1 in marked' \
  <(printf '%s\n' "${stood_marked}") <(printf '%s\n' "${stood_tested}") | stood_names)
stood_tested=$(stood_names <<< "${stood_tested}")
stood_tested=$(shared "${stood_tested}" "${stood_whole}")
stood_tested=$(printf '%s\n' "${stood_tested}" "${stood_kept}" | sort -u | sed '/^$/d')
stood_tested=$(lacked "${stood_tested}" "${names}")
stood_loose=$(lacked "${stood_whole}" "${names}")
stood_loose=$(lacked "${stood_loose}" "${stood_tested}")
stood_said="Tests that stood, changed: 0."
# Those of them no run here says anything of, each on a line, and
# `stood_unrun` their count.
stood_unrun=0
stood_apart() {
  local name
  while IFS= read -r name; do
    [[ -n ${name} ]] || continue
    echo "stood: ${name} holds a test whose end wasn't found as rustfmt lays one, or" \
      "an attribute left open over one: such a test is read to where the next" \
      "begins and keeps every line under it in its file, so it reads as changed" \
      "for a change anywhere below it; and a test there that only one side holds," \
      "or whose name a side holds more than once, or that a \`test\` commit changed" \
      "though a later commit may have laid it back, counts as changed."
  done <<< "${stood_marked}"
  while read -r name; do
    [[ -n ${name} ]] || continue
    echo "stood, changed by no \`test\` commit, so not run in its new words: ${name}"
    stood_unrun=$((stood_unrun + 1))
  done <<< "${stood_loose}"
}
# And all of them, where nothing is built, which the line that
# ends such a run says before their count: the count says no more,
# since the gate's log keeps that line's first 300 characters.
stood_unbuilt() {
  local name
  while read -r name; do
    [[ -n ${name} ]] || continue
    echo "stood, changed, not run here: ${name}"
    stood_unrun=$((stood_unrun + 1))
  done <<< "${stood_tested}"
  stood_apart
  stood_said="Tests that stood, changed: ${stood_unrun}."
}
# A head that adds no test is built all the same for the tests that
# stood and a `test` commit of its changed, where a commit of
# another kind is in the range, so main's code isn't HEAD's own
# tree, and no merge is, which no run judges. Until the change after
# 11 December 2026's seventeenth such a head ended below with
# nothing built, so a test changed to pass whatever the fix does
# was never run on main's code. It is built as a head that adds a
# test is, and ends 2 wherever that can't be done.
stood_alone=""
if [[ -z ${names} && -z ${reads} && -n ${stood_tested} ]]; then
  stood_merges=$(git rev-list --merges "${base}..${head}") || unlisted "${base}" "${head}"
  while read -r sha subject; do
    [[ -n ${sha} && -z ${stood_merges} ]] || continue
    [[ ${subject} == test\(* || ${subject} == test:* ]] || stood_alone=1
  done <<< "${stood_commits}"
fi
if [[ -z ${names} && -z ${reads} && -z ${stood_alone} ]]; then
  # A commit that says it pins is said all the same: until the change
  # after 7 December 2026 a range of such commits alone ended here
  # with nothing said of them, and read as pins counted.
  git rev-list --format='%H %s' --no-commit-header "${base}..${head}" |
    while read -r sha subject; do
      if [[ ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
        echo "${sha:0:12} (${subject}) says it pins and adds no test this can name, so" \
          "nothing of it is counted here."
      fi
    done
  stood_unbuilt
  echo "HEAD adds no test over BASE, so there's nothing to judge. ${lone_said}" \
    "${stood_said}${moved_said}"
  exit 0
fi

# The lines a file's own tests module opens and closes on, as commit
# `$1` holds file `$2`: its `#[cfg(test)]` over `mod tests {`, and the
# first line after it that starts with `}` at the margin, or the line
# it opens on where it closes there too; then the first of the blank
# lines straight above it, or its own where none is. A line that
# starts inside a string or a comment is none of these. Nothing where
# it has no such module or the file can't be read.
tests_of() {
  git show "$1:./$2" 2> /dev/null | awk "${reads_rust}"'
    { was = open; open = left_open(NR == 1 ? opens_file($0) : $0, open) }
    was != "" || said { next }
    opens && /^\}/ { print opens, NR, lead; opens = 0; said = 1; next }
    opens { next }
    /^[[:space:]]*$/ { if (!blank) blank = NR; at = 0; next }
    /^#\[cfg\(test\)\]$/ { at = NR; lead = blank ? blank : NR; blank = 0; next }
    { blank = 0 }
    at && /^(pub(\([a-z]+\))? )?mod tests \{.*\}[[:space:]]*$/ { print at, NR, lead; said = 1; next }
    at && /^(pub(\([a-z]+\))? )?mod tests \{/ { opens = at; next }
    { at = 0 }
  ' || true
}

# Whether tree `$1` holds file `$2` as a module built for tests
# alone: `yes` where the file that declares it, or one that declares a
# module it sits under, does so at the margin straight under
# `#[cfg(test)]`, as a stand-in a file's tests share is; nothing where
# none does, or the declaring file can't be found. Straight under a
# crate's `src` the files asked are `lib.rs` and `main.rs`, which are
# what cargo builds there, and elsewhere the folder's `mod.rs` and the
# file of the folder's name: until the change after 7 December 2026 a
# `src/mod.rs` no build reads was asked first. A line inside the
# declaring file's own tests module declares nothing here, and a file
# any of them declares bare is code, whatever another says. The file
# is read to its end, as git ends in a broken pipe where its reader
# stops sooner, and the word found would be lost with it.
for_tests_alone() {
  local tree=$1 file=$2 dir name parent parents said word bounds
  while [[ ${file} == */* ]]; do
    dir=${file%/*}
    name=${file##*/}
    name=${name%.rs}
    if [[ ${name} == mod ]]; then
      [[ ${dir} == */* ]] || return 0
      name=${dir##*/}
      dir=${dir%/*}
    fi
    parents=("${dir}/mod.rs" "${dir}.rs")
    if [[ ${dir} == src || ${dir} == */src ]]; then
      parents=("${dir}/lib.rs" "${dir}/main.rs")
    fi
    said=""
    for parent in "${parents[@]}"; do
      bounds=$(tests_of "${tree}" "${parent}")
      word=$(git show "${tree}:./${parent}" 2> /dev/null |
        awk -v name="${name}" -v bounds="${bounds}" "${reads_rust}"'
        BEGIN { split(bounds, bound, " ") }
        { was = open; open = left_open(NR == 1 ? opens_file($0) : $0, open) }
        was != "" { next }
        bounds != "" && NR >= bound[1] + 0 && NR <= bound[2] + 0 { under = 0; next }
        $0 ~ "^(pub(\\([a-z]+\\))? )?mod " name ";" { if (under) tests = 1; else code = 1 }
        { under = /^#\[cfg\(test\)\]$/ }
        END { if (code) print "code"; else if (tests) print "tests" }
      ') || word=""
      if [[ ${word} == code ]]; then
        said=code
        break
      fi
      if [[ ${word} == tests ]]; then
        said=tests
      fi
    done
    if [[ ${said} == tests ]]; then
      echo yes
    fi
    if [[ ${said} != code ]]; then
      return 0
    fi
    file=${parent}
  done
}

# The code of file `$2` as tree `$1` holds it: every line but those
# of its tests module, from the blank lines straight above it to the
# line it closes on.
code_of() {
  local bounds
  bounds=$(tests_of "$1" "$2")
  git show "$1:./$2" 2> /dev/null | awk -v bounds="${bounds}" '
    BEGIN { split(bounds, bound, " ") }
    bounds == "" || NR < bound[3] + 0 || NR > bound[2] + 0
  ' || true
}

# The test `$3` as commit `$1` holds it in file `$2`: what stands above
# its test attribute from the first attribute there, back to a blank
# line or one whose code, a `//` comment after it set aside, ends in `}`
# or `;`, so an attribute over several lines, or with a comment under it
# or after it, is among them; and that attribute through the line its
# function closes on, or nothing. A line that ends inside a string or a
# comment ends no code, and a blank one inside either parts nothing, so
# an attribute whose string wraps is among them whole.
words_of() {
  git show "$1:./$2" 2> /dev/null | awk -v name="$3" "${reads_rust}"'
    # The line up to a `//` that stands outside a plain string.
    function code_in(line,    i, c, quoted) {
      for (i = 1; i <= length(line); i++) {
        c = substr(line, i, 1)
        if (quoted) {
          if (c == "\\") i++
          else if (c == "\"") quoted = 0
        } else if (c == "\"") quoted = 1
        else if (c == "/" && substr(line, i + 1, 1) == "/") return substr(line, 1, i - 1)
      }
      return line
    }
    { was = open; open = left_open(NR == 1 ? opens_file($0) : $0, open) }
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
    (was == "" && /^[[:space:]]*$/) ||
      (open == "" && (was == "" || was == "s") &&
        code_in(was == "s" ? "\"" $0 : $0) ~ /[};][[:space:]]*$/) { above = ""; next }
    above != "" { above = above "\n" $0; next }
    /^[[:space:]]*#\[/ { above = $0 }
  ' || true
}

# The first file the change from `$1` to `$2`, a commit and its parent
# or BASE and main's code here, touches other than as a test's alone, or
# nothing: any file under a `tests` folder or a Rust file named
# `tests.rs` is a test's, and so is a Rust file's change wholly inside
# its tests module, before the commit and after it, or wholly the tests
# module the commit gives a file that had none. A file changed in no
# line it can read, as in its mode alone, is no test's alone. A Rust
# file main's code here builds for tests alone is a test's. Where `$3`
# is `rust`, the commit is read as main's code here keeps it: a Rust
# file whose code there, its tests module set aside, isn't as BASE holds
# it is no test's alone, as where a commit reverted here had moved the
# module's opening over the lines this one changed; and a file that is
# no Rust is passed over unless a build could read it: cargo's own
# files, a file Rust in main's code here names for the compiler to read,
# and anything else under `src` or `benches` but a folder's `README.md`,
# which the tree's rules make each folder carry. A path the commit holds
# and main's code here doesn't is no test's alone: a commit reverted
# here moved the file, and what this one did to it lies in main's code
# under a name nobody judged. Not where every commit of the change that
# lays the path or takes it away is a `test` commit: no commit reverted
# here moved the file, and what those did to it is judged as any `test`
# commit's work is. Until the second change after 7 December 2026 a
# test's file that one `test` commit added and a later one renamed set
# every pin aside, blaming a revert nobody made; and until the third
# only the newest such commit was asked, so a file a reverted commit had
# moved was passed over, and its pins counted, where `test` commits laid
# and dropped a file of its name after. And a file that code in main's
# code here names for the compiler, out of any test's own lines, is read
# as code wherever it lies: under a `tests` folder, named `tests.rs`, or
# declared for tests alone beside. Until the fourth change a git set to
# follow a lone path read a reverted commit's rename as no laying, and a
# path git quotes whatever it is told, its name not one to ask git by,
# was taken for a file that is no Rust; such a path is no test's alone.
# Where git can't list what the change touches nothing is judged, which
# until the fifth change read as tests alone.
not_tests_alone() {
  local from=$1 to=$2 only=${3:-} file before after hunks outside
  local touched by_code moved here
  touched=$(git -c core.quotePath=false diff --no-renames --name-only --no-relative \
    "${from}" "${to}" | awk -v crate_at="${crate}" "${from_crate}") || unlisted "${from}" "${to}"
  while IFS= read -r file; do
    [[ -n ${file} ]] || continue
    if [[ ${file} == \"* ]]; then
      echo "${file}"
      return
    fi
    # A file outside the crate's folder is no test's: one cargo
    # reads from above the folder it runs in steers every build,
    # a Rust file there may be code the crate names by a path, and
    # so is one the crate's Rust names for the compiler by a way
    # up; any other is read as a file of the crate's that is no
    # Rust and lies in no folder of its code would be.
    if [[ ${file} == ../* ]]; then
      case ${file} in
        ../*Cargo.toml | ../*Cargo.lock | ../*.cargo/* | ../*rust-toolchain* | ../*.rs) ;;
        *)
          if [[ ${only} == rust ]] && ! grep -qxF -e "${file}" <<< "${read_by_rust}"; then
            continue
          fi
          ;;
      esac
      echo "${file}"
      return
    fi
    by_code=""
    if [[ ${only} == rust ]]; then
      held_in "${to}" "${file}"
      here=${held}
      held_in "${main_code}" "${file}"
      if [[ -n ${here} && -z ${held} ]]; then
        moved=$(git -c log.follow=false log --no-show-signature --no-renames \
          --diff-filter=AD --format=%s "${base}..${head}" -- ":(literal)${file}") ||
          unlisted "${base}" "${head}"
        if ! grep -qvE '^test[(:]' <<< "${moved}"; then
          continue
        fi
        echo "${file}"
        return
      fi
      if grep -qxF -e "${file}" <<< "${read_by_code}"; then
        by_code=yes
      fi
    fi
    case ${file} in
      tests/* | */tests/* | tests.rs | */tests.rs)
        [[ -n ${by_code} ]] || continue
        ;;
      *.rs) ;;
      Cargo.toml | Cargo.lock | .cargo/* | rust-toolchain | rust-toolchain.toml)
        echo "${file}"
        return
        ;;
      *)
        if [[ ${only} == rust ]] && ! grep -qxF -e "${file}" <<< "${read_by_rust}"; then
          case ${file} in
            src/* | benches/*) [[ ${file##*/} != README.md ]] || continue ;;
            *) continue ;;
          esac
        fi
        echo "${file}"
        return
        ;;
    esac
    if [[ -z ${by_code} ]]; then
      after=$(for_tests_alone "${main_code}" "${file}")
      if [[ -n ${after} ]]; then
        continue
      fi
    fi
    before=$(tests_of "${from}" "${file}")
    after=$(tests_of "${to}" "${file}")
    hunks=$(git diff "${own_patch[@]}" --no-renames "${from}" "${to}" \
      -- ":(literal)${file}") || unlisted "${from}" "${to}"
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
      # them the new module'"'"'s, its `#[cfg(test)]` to its close, or
      # a blank one straight above it.
      function its_module(old, new, bounds,    at, lines, bound) {
        split(bounds, bound, " ")
        if (old !~ /,0$/) return 0
        at = new
        sub(/^[-+]/, "", at)
        lines = at ~ /,/ ? at : at ",1"
        sub(/,.*/, "", at)
        sub(/.*,/, "", lines)
        return lines + 0 > 0 && at + 0 >= bound[3] && at + lines - 1 <= bound[2]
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
    if [[ ${only} == rust ]]; then
      before=$(code_of "${base}" "${file}")
      after=$(code_of "${main_code}" "${file}")
      if [[ ${before} != "${after}" ]]; then
        echo "${file}"
        return
      fi
    fi
  done <<< "${touched}"
}

# The tests commit `$1` adds whose words HEAD holds otherwise than the
# commit left them, a line each: a later commit that rewrote one could
# have made it pass, so it is no longer the pin its commit says. Where
# git can't list or show what the commit touched nothing is judged.
changed_since() {
  local sha=$1 file name files shown added was now
  files=$(git -c core.quotePath=false diff --no-renames --name-only --relative \
    "${sha}^" "${sha}" -- '*.rs') ||
    unlisted "${sha}^" "${sha}"
  while IFS= read -r file; do
    [[ -n ${file} ]] || continue
    shown=$(git diff "${names_patch[@]}" "${sha}^" "${sha}" -- ":(literal)${file}") ||
      unlisted "${sha}^" "${sha}"
    added=$(named <<< "${shown}")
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

# The files Rust in main's code names for the compiler to read, each by
# its path from the top: the string after `include_str!`,
# `include_bytes!`, `include!` or `#[path =`, on its line or one of the
# two under it, read from the naming file's folder, or from the top
# where it opens with `/`, as one after cargo's name for the crate's
# folder does. Until the change after 7 December 2026 any string at HEAD
# that began `../` was taken for one, which made a README a link names
# stand in every pin's way and missed a file named otherwise or in code
# HEAD dropped. Those that code names are kept apart from those a test's
# own lines name: a file under a `tests` folder or named `tests.rs`, one
# built for tests alone, a file's tests module, or the line straight
# under a `#[cfg(test)]` at the margin. A naming file git can't show
# stops the run, where all but the last were passed in silence until a
# council of that day; and a name with no string on its line or the two
# under it is said, and sets every pin aside, since the file it names
# could be one a `test` commit here touches. So is one whose file ends
# first, and one with another name under it before any string, which
# took the first name's place unsaid until the second change after that
# day, as one beside it on its own line did until the third; a string
# that stands before the second name on its line is the first's. A name
# in a comment names nothing, as the compiler reads none: until the
# third change after that day a mention in prose, with no string after
# it, set every pin aside, and a file only a comment named was taken for
# one code reads.
#
# Read of `main_code`, a tree or a commit, each naming file laid in
# the folder `red` to be read. What Rust names is left in
# `read_by_rust`, what code names in `read_by_code` as well, and each
# name with no string in `unread`, as its file and its line.
read_by_rust="" read_by_code="" unread=""
names_read() {
  local found=0 naming file whose for_tests its_tests named_here by path
  naming=$(git -c core.quotePath=false grep --no-color -l -E 'include(_str|_bytes)?!|#!?\[path' \
    "${main_code}" -- '*.rs') || found=$?
  if ((found > 1)); then
    echo "Can't judge: git couldn't search main's code for the files its Rust reads" \
      "(it ended ${found}), so a file a pin passes by could go unseen."
    exit 2
  fi
  read_by_rust="" read_by_code="" unread=""
  while IFS= read -r file; do
    [[ -n ${file} ]] || continue
    file=${file#"${main_code}":}
    if ! git show "${main_code}:./${file}" > "${red}/naming"; then
      echo "Can't judge: git couldn't read ${file} as main's code holds it, so a file it" \
        "names for the compiler could go unseen."
      exit 2
    fi
    whose=code
    case ${file} in
      tests/* | */tests/* | tests.rs | */tests.rs) whose=tests ;;
      *)
        for_tests=$(for_tests_alone "${main_code}" "${file}")
        [[ -z ${for_tests} ]] || whose=tests
        ;;
    esac
    its_tests=$(tests_of "${main_code}" "${file}")
    named_here=$(awk -v from="${file}" -v whose="${whose}" -v bounds="${its_tests}" \
      -v crate_at="${crate}" "${reads_rust}"'
      # The path as from the folder this works in. A way up that
      # leads above that folder is kept, a `../` for each step,
      # as a file outside it is said where a change touches one,
      # for as many steps as the crate lies under folders: no file
      # git holds lies above the top, so a step past it is dropped,
      # as every step up is where the crate is the top. A way that
      # climbs and comes back down by the same folders the crate
      # lies under names a file of the crate itself, and is said
      # as any file there is, with neither the climb nor those.
      function from_top(path,    part, kept, n, m, i, out, above, back, first) {
        if (path !~ /^\//) path = dir "/" path
        n = split(path, part, "/")
        m = 0
        above = 0
        for (i = 1; i <= n; i++) {
          if (part[i] == "" || part[i] == ".") continue
          if (part[i] == "..") {
            if (m) m--
            else if (above < depth) above++
            continue
          }
          kept[++m] = part[i]
        }
        first = 1
        if (above && m > above) {
          back = 1
          for (i = 1; i <= above; i++) {
            if (kept[i] != folder_above[depth - above + i]) back = 0
          }
          if (back) {
            first = above + 1
            above = 0
          }
        }
        out = ""
        for (i = 1; i <= above; i++) out = out "../"
        for (i = first; i <= m; i++) out = out (i > first ? "/" : "") kept[i]
        return out
      }
      BEGIN {
        dir = from
        if (!sub(/\/[^\/]*$/, "", dir)) dir = ""
        depth = split(crate_at, folder_above, "/")
        split(bounds, bound, " ")
      }
      {
        open = left_open(NR == 1 ? opens_file($0) : $0, open)
        line = bare
        while (line != "") {
          named = match(line, /include(_str|_bytes)?![[:space:]]*[[({]|#!?\[path[[:space:]]*=/)
          from_name = RSTART
          to_name = RSTART + RLENGTH
          if (waits && named && !(match(line, /"[^"]*"/) && RSTART < from_name)) {
            print "?\t" at
            waits = 0
          }
          if (!waits) {
            if (!named) break
            line = substr(line, to_name)
            waits = 3
            at = NR
            by = whose
            if (under || (bounds != "" && NR >= bound[1] + 0 && NR <= bound[2] + 0)) by = "tests"
            continue
          }
          if (!match(line, /"[^"]*"/)) break
          path = substr(line, RSTART + 1, RLENGTH - 2)
          line = substr(line, RSTART + RLENGTH)
          if (path == "CARGO_MANIFEST_DIR") continue
          print by "\t" from_top(path)
          waits = 0
        }
        if (waits && !--waits) print "?\t" at
        under = /^#\[cfg\(test\)\]$/
      }
      END { if (waits) print "?\t" at }
    ' "${red}/naming")
    while IFS=$'\t' read -r by path; do
      case ${by} in
        '') ;;
        '?') unread+="${file} line ${path}"$'\n' ;;
        code)
          read_by_code+="${path}"$'\n'
          read_by_rust+="${path}"$'\n'
          ;;
        *) read_by_rust+="${path}"$'\n' ;;
      esac
    done <<< "${named_here}"
  done <<< "${naming}"
}

# Asked only what a commit's Rust names: each line that names a file
# with no string is said, with what it costs every change for as long
# as main holds it, and nothing else is read, laid or run.
if [[ -n ${reads} ]]; then
  red=$(mktemp -d)
  trap 'rm -rf "${red}"' EXIT
  main_code=${reads}
  names_read
  if [[ -z ${unread} ]]; then
    echo "No line of Rust at ${reads:0:12} names a file for the compiler with no string on" \
      "that line or the two under it, so none sets a pin aside."
    exit 0
  fi
  while read -r where; do
    [[ -n ${where} ]] || continue
    echo "${where} names a file for the compiler with no string on that line or the" \
      "two under it, so this can't say which file, and for as long as main holds the" \
      "line every pin of every change is judged as any test is. Put the file's name" \
      "within those lines; or, where the line spells such a name and takes nothing" \
      "in, spell the name short of its bracket."
  done <<< "${unread}"
  exit 1
fi

# Main's code: HEAD with every commit in the range but its tests' own
# reverted, in a clone of its own, and the tree that makes, which is
# what a pin runs in. Until the change after 7 December 2026 what a
# `test` commit touched was read at that commit, so a commit reverted
# here could lend a file the `#[cfg(test)]` it was read under.
changes=$(git rev-list --format='%H %s' --no-commit-header "${base}..${head}")
merges=$(git rev-list --merges "${base}..${head}")
if [[ -n ${merges} ]]; then
  echo "Can't judge: BASE..HEAD holds merges, so no one set of commits is the change:"
  echo "${merges}"
  exit 2
fi

red=$(mktemp -d)
tree=${red}/tree
trap 'rm -rf "${red}" "${tree}"' EXIT
# A place kept for main's code, held by a lock for as long as this
# shell or anything it started lives: the lock is on a file this
# shell holds open, which cargo and what it runs hold open too.
flock=${RED_FIRST_FLOCK:-flock}
place=""
# A build folder named from where the run was asked is named whole,
# from that folder, as cargo asked there reads it: cargo runs in the
# clone, where the same words name another folder, one the compiler's
# program isn't in.
if [[ -n ${CARGO_TARGET_DIR:-} && ${CARGO_TARGET_DIR} != /* ]]; then
  export CARGO_TARGET_DIR="${asked_in}/${CARGO_TARGET_DIR}"
fi
if [[ -n ${CARGO_TARGET_DIR:-} ]]; then
  if command -v "${flock}" > /dev/null 2>&1; then
    for number in 1 2 3 4; do
      mkdir -p "${CARGO_TARGET_DIR}/red-first-kept/${number}" 2> /dev/null || break
      place=$(CDPATH="" cd -- "${CARGO_TARGET_DIR}/red-first-kept/${number}" && pwd)
      : 2> /dev/null >> "${place}/lock" || break
      exec {held}>> "${place}/lock"
      if "${flock}" -n "${held}" 2> /dev/null; then
        break
      fi
      exec {held}>&-
      place=""
    done
  fi
  if [[ -n ${place} && -w ${place}/lock ]]; then
    tree=${place}/tree
    rm -rf "${tree}"
    export CARGO_TARGET_DIR="${place}/built"
  else
    place=""
    sum=$(cksum <<< "${top}")
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR}/red-first-${sum%% *}"
    echo "red-first: no place under CARGO_TARGET_DIR could be held for main's code (four" \
      "runs hold theirs, or there is no flock here), so it is built as a tree's first" \
      "run builds it, in ${CARGO_TARGET_DIR}." >&2
  fi
else
  echo "red-first: CARGO_TARGET_DIR names no build folder, so main's code is built in a" \
    "folder that goes with this run; name one and the next run builds on this one's." >&2
fi
# How main's code is built here, which is this check's own build and no
# tree's: with no debug lines, which a test's result doesn't read and
# which took a third of a cold build; with the units of machine code
# left one to a module, since merged to the crate's own count they are
# merged anew by size and none is kept once main has moved; and with the
# compiler's own checking on as many threads as the build has jobs,
# sixteen at most. The last is a setting the compiler takes only where
# it is told it may, so it is told for the crate's own targets alone, by
# a program cargo runs the compiler through for those, kept beside the
# build so cargo sees the same one each run: what the crate depends on
# is built as ever. Measured on 8 December 2026, the library's tests
# built on sixteen cores, cold, then one main on, then five mains on:
# 511 s, 232 s and 383 s as the crate has it, 198 s, 82 s and 122 s so.
# A shell that names such a program itself keeps its own, and
# RED_FIRST_THREADS=1 builds on one thread.
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_DEV_CODEGEN_UNITS=10000 CARGO_PROFILE_TEST_CODEGEN_UNITS=10000
threads=${RED_FIRST_THREADS:-${CARGO_BUILD_JOBS:-}}
[[ ${threads} =~ ^[0-9]{1,4}$ ]] || threads=$(getconf _NPROCESSORS_ONLN 2> /dev/null) || threads=1
[[ ${threads} =~ ^[0-9]{1,4}$ ]] || threads=1
threads=$((10#${threads}))
((threads <= 16)) || threads=16
through=""
if ((threads > 1)) && [[ -z ${RUSTC_WORKSPACE_WRAPPER:-} ]]; then
  through=${red}/compiler
  if [[ -n ${CARGO_TARGET_DIR:-} ]] && mkdir -p "${CARGO_TARGET_DIR}" 2> /dev/null; then
    through=${CARGO_TARGET_DIR}/red-first-compiler
  fi
  printf '%s\n' '#!/bin/sh' \
    "# Written by red-first.sh: the compiler, for the crate's own targets, on ${threads} threads." \
    "RUSTC_BOOTSTRAP=1 exec \"\$@\" -Zthreads=${threads}" > "${through}.$$"
  chmod +x "${through}.$$"
  mv -f "${through}.$$" "${through}"
  export RUSTC_WORKSPACE_WRAPPER="${through}"
fi
# The clone takes no template and names no folder of hooks, so no
# hook of the shell's or of a writer's own settings runs in it:
# until the change after 7 December 2026's second a folder of
# templates, or of hooks those settings named, had a hook end the
# checkout below, and the run with it, saying nothing. Nor does
# it name a program to watch its files, which git runs as a hook
# wherever it reads an index, whatever folder of hooks is named.
git clone -q --shared --no-checkout --template= -c core.hooksPath=/dev/null \
  -c core.fsmonitor=false "${top}" "${tree}"
# Cargo reads `.cargo/config.toml`, and `.cargo/config` as it was named
# before, in every folder above the one it runs in, and a config names
# programs it runs; it reads a `Cargo.toml` there too, for a workspace
# the crate is of, which sets what is built and from where; and a cargo
# that is rustup's reads a toolchain file there, which may name a folder
# of programs to run. One above the repository too is the writer's own
# surroundings; one above the clone alone lies under a folder others may
# write. They are looked for here and again as cargo is about to run:
# until the change after 7 December 2026's fifth the one look came
# before the reverts, so one laid during them was read, and a
# `Cargo.toml` wasn't looked for.
#
# A config in cargo's home is the writer's own too, and it is known by
# the folder that home is named in, read through any link, with the name
# `.cargo` in it, whether that is a link or not. Until the change after
# 7 December 2026's sixth it was known by where a folder's `.cargo` led,
# so a link to the writer's cargo home that another laid above the clone
# had the config passed, which cargo then read as that folder's: a path
# such a config names is read from the folder its `.cargo` is in. A home
# named otherwise than `.cargo`, or by no path from the root, has no
# config that cargo finds by going up, so none is passed.
home_named=${CARGO_HOME:-${HOME:-}/.cargo}
while [[ ${home_named} == */ ]]; do
  home_named=${home_named%/}
done
homes_in=""
if [[ ${home_named} == /* && ${home_named##*/} == .cargo ]] &&
  homes_in=$(CDPATH="" cd -- "${home_named%.cargo}" 2> /dev/null && pwd -P); then
  [[ ${homes_in} == / ]] || homes_in+=/
fi
clone_at=$(CDPATH="" cd -- "${tree%/tree}" && pwd -P)
elsewhere="set TMPDIR to a folder of your own"
[[ -z ${place} ]] || elsewhere="name a build folder by CARGO_TARGET_DIR"
anothers() {
  local above=${clone_at}/tree file
  while [[ -n ${above} ]]; do
    above=${above%/*}
    [[ "${top}/" != "${above}/"* ]] || continue
    for file in "${above}/Cargo.toml" "${above}/rust-toolchain" \
      "${above}/rust-toolchain.toml" "${above}/.cargo/config.toml" \
      "${above}/.cargo/config"; do
      if [[ ${file} == "${above}/.cargo/"* && "${above}/" == "${homes_in}" ]]; then
        continue
      fi
      if [[ -e ${file} || -L ${file} ]]; then
        echo "Can't judge: cargo would read ${file}, which lies above the folder this check" \
          "clones into and not above the repository, so it may be another's;" \
          "${elsewhere} with none such above it and run this again."
        exit 2
      fi
    done
  done
}
anothers
cd "${tree}"
git -c advice.detachedHead=false checkout -q "${head}"
# Cargo is asked in the crate's folder of the clone, and names that
# folder as what it compiles.
if ! cd "${tree}${crate:+/${crate}}"; then
  echo "Can't judge: ${head:0:12} holds no ${crate} to build the crate in."
  exit 2
fi
tree_at=$(pwd -P)
# Newest first, so each revert meets the code as its commit left it.
reverted=0
while read -r sha subject; do
  if [[ ${subject} == test\(* || ${subject} == test:* ]]; then
    continue
  fi
  reverted=$((reverted + 1))
  if ! git -c core.editor=true revert --no-commit "${sha}" > /dev/null 2>&1; then
    echo "Can't judge: ${sha:0:12} (${subject}) doesn't revert cleanly over the commits after it."
    exit 2
  fi
done <<< "${changes}"
main_code=$(git write-tree)
# What Rust in main's code names for the compiler, read of that tree.
names_read

# The pins: tests a `test` commit that says it pins adds, where it
# touches tests alone, no other commit adds the name, and HEAD holds
# the test as the commit left it. A commit that says it pins and adds
# no Rust test has none to run, and is said. A `test` commit, pin or
# not, is left in main's code, so one that touches a Rust file other
# than as a test's alone stands in every pin's way, and is told how
# its pins can be pins yet.
pinned="" others="" stands=""
while read -r sha subject; do
  [[ -n ${sha} ]] || continue
  shown=$(git diff "${names_patch[@]}" "${sha}^" "${sha}" -- '*.rs') ||
    unlisted "${sha}^" "${sha}"
  adds=$(named <<< "${shown}")
  if [[ ${subject} == test\(* || ${subject} == test:* ]]; then
    code=$(not_tests_alone "${sha}^" "${sha}" rust)
    if [[ ${code} == \"* ]]; then
      stands+="${sha:0:12} (${subject}) is a \`test\` commit, so main's code here keeps it, but"
      stands+=" it touches ${code}, which isn't a test's alone as far as this can read: git"
      stands+=" quotes that name whatever it is told, so it can't be asked by it, and every pin"
      stands+=" is judged as any test is. For pins that count as pins, give the file a name"
      stands+=" that holds no quote, no backslash and no control character."
      stands+=$'\n'
    elif [[ -n ${code} ]]; then
      stands+="${sha:0:12} (${subject}) is a \`test\` commit, so main's code here keeps it, but"
      stands+=" it touches ${code}, which isn't a test's alone, so every pin is judged as any"
      stands+=" test is. For pins that count as pins, put what it does to ${code} in a commit"
      stands+=" that is no \`test\` commit, or land that, or the pins, in a change of its own."
      stands+=" It is read as main's code here holds it, every commit that is no \`test\`"
      stands+=" commit reverted, so what one of those lends ${code}, as a \`#[cfg(test)]\`"
      stands+=" over it or the name it goes by, isn't there."
      stands+=$'\n'
    fi
  fi
  if [[ -z ${adds} && ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
    echo "${sha:0:12} (${subject}) says it pins and adds no test this can name, so" \
      "nothing of it is counted here."
    continue
  fi
  if [[ ${subject} =~ ^test(\([^\)]*\))?:\ pin\  ]]; then
    kept_in=$(not_tests_alone "${sha}^" "${sha}")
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
    if [[ ${kept_in} == \"* ]]; then
      echo "${sha:0:12} (${subject}) says it pins, but touches ${kept_in}, which" \
        "isn't a test's alone as far as this can read: git quotes that name whatever" \
        "it is told, so it can't be asked by it, and its tests are judged as any are." \
        "For pins that count as pins, give the file a name that holds no quote, no" \
        "backslash and no control character."
    else
      echo "${sha:0:12} (${subject}) says it pins, but touches ${kept_in}," \
        "which isn't a test's alone, so its tests are judged as any are."
    fi
  fi
  others+="${adds}"$'\n'
done <<< "${changes}"
# What main's code here holds is BASE and the `test` commits' work,
# so it is judged whole as one of them is: where it differs from BASE
# other than as a test's alone and no `test` commit was named above,
# a commit reverted here carried one's work into a file none of them
# touched by that name.
if [[ -z ${stands} ]]; then
  code=$(not_tests_alone "${base}" "${main_code}" rust)
  if [[ -n ${code} ]]; then
    stands+="Main's code here, every commit that is no \`test\` commit reverted, holds"
    stands+=" ${code} other than BASE does and other than as a test's alone, though no"
    stands+=" \`test\` commit touches it so: a commit reverted here moved a file a \`test\`"
    stands+=" commit changed, and carried that work there. So every pin is judged as any"
    stands+=" test is. For pins that count as pins, land the move, or the pins, in a change"
    stands+=" of its own."$'\n'
  fi
fi
while read -r where; do
  [[ -n ${where} ]] || continue
  stands+="${where} of main's code here names a file for the compiler with no string on that"
  stands+=" line or the two under it, so this can't say which file, and every pin is judged"
  stands+=" as any test is. For pins that count as pins, put the file's name within those"
  stands+=" lines."$'\n'
done <<< "${unread}"
pinned=$(sort -u <<< "${pinned}")
others=$(sort -u <<< "${others}")
pins=$(comm -12 <(printf '%s\n' "${names}") <(printf '%s\n' "${pinned}"))
pins=$(comm -23 <(printf '%s\n' "${pins}") <(printf '%s\n' "${others}") | sed '/^$/d')
if [[ -n ${pins} && -n ${stands} ]]; then
  printf '%s' "${stands}"
  pins=""
fi
# A pin is taken on its commit's word that it passed before. One
# whose name left another file of the change in other words has no
# such word to give: it may be that case, asked less of as it
# moved, which no run here would tell from one that pins.
unkept=$(shared "${pins}" "${moved_other}")
if [[ -n ${unkept} ]]; then
  echo "These leave one file and arrive in another file in other words:" \
    "${unkept//$'\n'/ }. A commit that says it pins brings them, so nothing here" \
    "shows what they asked before: move a case in its own words, and give a" \
    "new one a name of its own."
  exit 1
fi
declare -A pin=()
while read -r name; do
  [[ -n ${name} ]] || continue
  pin[${name}]=1
done <<< "${pins}"

# A change of tests alone: no commit of the range was reverted, so
# main's code here is HEAD's own tree, which the suite at HEAD builds
# and runs, and every test added is a pin, which must do there what it
# does in that suite. Until the change after 7 December 2026's seventh
# that tree was built here a second time, some seven minutes of each
# such landing, to say what the suite had said. So it isn't built:
# nothing is judged, and the last line says so and why. It is built as
# before wherever the build could say what the suite doesn't, or the
# change is more than tests: a commit reverted, a test that is no pin,
# anything said above to stand in a pin's way, which leaves no pin a
# pin, a file the range touches, read whole and whatever its kind, other
# than as a test's alone, so that a change touching any line a node runs
# is never passed here; a Rust file the range adds, which nothing may
# name to be built; and an added line holding `#[ignore` or a `#[cfg`
# other than `#[cfg(test)]`, under which a pin may never run. What is no
# longer said of a change passed here: that a pin fails, which the suite
# at HEAD alone says and its writer owes before the change merges; that
# a pin in a file the build already left out, or under an attribute that
# stood before over the module or the file it is laid in, never ran; and
# that tests of its name elsewhere disagree. A pin laid over a cut
# test's line under an `#[ignore` or a `#[cfg` of that test's own, which
# stood, is built, and so is a pin added whole straight under one: until
# the change after 10 December 2026's second the first was named, its
# attributes all unchanged, and passed here as a pin that ran nowhere,
# and until the change after that the second.
if ((reverted == 0)) && [[ -n ${pins} && ${pins} == "${names}" ]]; then
  whole=$(git rev-parse --verify "${head}^{tree}")
  builds=""
  if [[ ${main_code} != "${whole}" ]]; then
    builds="the tree laid here isn't HEAD's own"
  fi
  if [[ -z ${builds} ]]; then
    code=$(not_tests_alone "${base}" "${head}")
    [[ -z ${code} ]] || builds="the change touches ${code}, which isn't a test's alone"
  fi
  if [[ -z ${builds} ]]; then
    laid=$(git -c core.quotePath=false diff --no-renames --diff-filter=A --relative \
      --name-only "${base}" "${head}" -- '*.rs') || unlisted "${base}" "${head}"
    laid=${laid%%$'\n'*}
    [[ -z ${laid} ]] || builds="the change adds ${laid}, which nothing may name to be built"
  fi
  if [[ -z ${builds} ]]; then
    shown=$(git diff "${own_patch[@]}" "${base}" "${head}" -- '*.rs') ||
      unlisted "${base}" "${head}"
    if grep -qE '^\+.*#!?\[[[:space:]]*(ignore|cfg)' <<< "${shown//'#[cfg(test)]'/}"; then
      builds="the change adds an \`#[ignore\` or a \`#[cfg\`, under which a pin may never run"
    fi
  fi
  if [[ -z ${builds} ]]; then
    shown=$(git diff "${names_patch[@]}" "${base}" "${head}" -- '*.rs') ||
      unlisted "${base}" "${head}"
    under=$(named barred <<< "${shown}")
    under=${under%%$'\n'*}
    if [[ -n ${under} ]]; then
      builds="${under} is laid under an \`#[ignore\` or a \`#[cfg\` that stood, under which a pin"
      builds+=" may never run"
    fi
  fi
  if [[ -z ${builds} ]]; then
    count=0
    while read -r name; do
      echo "pin, not run here: ${name}"
      count=$((count + 1))
    done <<< "${pins}"
    plural=pins
    ((count != 1)) || plural=pin
    stood_unbuilt
    echo "Nothing judged: no commit of BASE..HEAD is other than a \`test\` commit, and the" \
      "change, ${count} ${plural}, touches tests alone, so main's code here is HEAD's own tree," \
      "which the suite at HEAD builds and runs; it isn't built here a second time." \
      "${lone_said} ${stood_said}${moved_said}"
    exit 0
  fi
  echo "Every commit of BASE..HEAD is a \`test\` commit, so main's code here is HEAD's own" \
    "tree; it is built here all the same, since ${builds}."
fi

# Every name as a filter, pins among them, so one run builds once; a
# filter matches more than its own test, so only a result whose last
# part is the name counts.
asked=()
[[ -z ${names} ]] || mapfile -t asked <<< "${names}"
# And each test that stood and a `test` commit changed, asked of the
# same run and judged apart from those: none is a test added, so
# none is looked for among the tests main's code no longer holds or
# has a target built for it that the tests added don't.
stood_asked=()
[[ -z ${stood_tested} ]] || mapfile -t stood_asked <<< "${stood_tested}"

# The tests main's code here no longer holds: one added by a commit
# reverted here went with it, so no build names it. Until the change
# after 8 December 2026 every target was built to find that out, and
# the run ended saying no test's result, or none for that test.
gone=()
for name in ${asked[@]+"${asked[@]}"}; do
  found=0
  git grep -q -E "fn ${name}([^A-Za-z0-9_]|\$)" "${main_code}" -- '*.rs' || found=$?
  ((found != 1)) || gone+=("${name}")
done
if ((${#asked[@]})) && ((${#gone[@]} == ${#asked[@]})); then
  echo "Can't judge: main's code here holds none of the tests HEAD adds (${gone[*]}):" \
    "each was added by a commit reverted here and went with the code it tests, so" \
    "nothing was built."
  echo "Next: put the tests in a \`test\` commit of their own, before the code they hold" \
    "to (\`test(scope): ...\`), as a change here lands its test first; then run this again."
  exit 2
fi

# The targets that hold the tests added, by the file each was added
# in: the library's tests for a file under `src`, `tests/NAME.rs` for
# that file. A test added anywhere else, a file git can't show or
# names in quotes, or names that aren't the ones read above from the
# whole change leave `targets` empty, which builds every target.
targets=() programs=() library="" every="" held_names=""
holders=$(git -c core.quotePath=false diff --no-color --no-ext-diff --find-renames \
  --relative --name-only "${base}" "${head}" -- '*.rs') || every=1
while IFS= read -r file; do
  [[ -n ${file} && -z ${every} ]] || continue
  in_file=$(git diff "${names_patch[@]}" "${base}" "${head}" -- ":(literal)${file}") || every=1
  in_file=$(named <<< "${in_file}")
  [[ -n ${in_file} ]] || continue
  held_names+=${in_file}$'\n'
  case ${file} in
    src/main.rs | src/main/* | src/bin/* | tests/*/*) every=1 ;;
    src/*) library=1 ;;
    tests/*)
      program=${file#tests/}
      programs+=("${program%.rs}")
      ;;
    *) every=1 ;;
  esac
done <<< "${holders}"
held_names=$(sort -u <<< "${held_names}" | sed '/^$/d')
[[ ${held_names} == "${names}" ]] || every=1
# And the targets of what else main's code here holds over BASE,
# which is what the `test` commits touch: an old test one of them
# changed to ask what only the change adds doesn't build here, and
# until the change after 8 December 2026's second its target went
# unbuilt and the run ended well. What the crate is built by, and
# what tests share in a folder of their own, has every target built,
# as has what names no one target: a file under `src` or `tests`
# that is no Rust, which a test of any target may take in whole, a
# name git quotes, and a program main's code here no longer holds,
# which cargo can't be asked for by name. A folder's README.md that
# no Rust names for the compiler is read by no build, as the pins'
# reading has it, and asks for no target, unless Rust names a file
# in words this can't read, where none is passed by: until the change after
# 8 December 2026's fourth it had every target built, and it is
# what a `test` commit here most often touches beside its tests.
touched=$(git -c core.quotePath=false diff --no-color --no-ext-diff --no-renames --name-only \
  --no-relative "${base}" "${main_code}" | awk -v crate_at="${crate}" "${from_crate}") || every=1
while IFS= read -r file; do
  [[ -n ${file} && -z ${every} ]] || continue
  case ${file} in
    Cargo.toml | Cargo.lock | build.rs | .cargo/* | rust-toolchain*) every=1 ;;
    ../*Cargo.toml | ../*Cargo.lock | ../*.cargo/* | ../*rust-toolchain* | ../*.rs) every=1 ;;
    ../*) ! grep -qxF -e "${file}" <<< "${read_by_rust}" || every=1 ;;
    \"*) every=1 ;;
    *.rs)
      case ${file} in
        src/main.rs | src/main/* | src/bin/* | tests/*/*) every=1 ;;
        src/*) library=1 ;;
        tests/*)
          if git cat-file -e "${main_code}:./${file}" 2> /dev/null; then
            program=${file#tests/}
            programs+=("${program%.rs}")
          else
            every=1
          fi
          ;;
        *) every=1 ;;
      esac
      ;;
    src/* | tests/*)
      if [[ ${file##*/} != README.md || -n ${unread} ]] ||
        grep -qxF -e "${file}" <<< "${read_by_rust}"; then
        every=1
      fi
      ;;
    *) ;;
  esac
done <<< "${touched}"
if [[ -z ${every} ]]; then
  [[ -z ${library} ]] || targets+=(--lib)
  if ((${#programs[@]})); then
    asked_for=" "
    for program in "${programs[@]}"; do
      [[ ${asked_for} != *" ${program} "* ]] || continue
      asked_for+="${program} "
      targets+=(--test "${program}")
    done
  fi
fi

# One run of the tests asked, over the targets given, or over every
# target given none. A run that says a result but not that cargo
# compiled the tree laid here read another build's, as a tree did on
# 5 December, so it isn't judged.
broke='^ *error: (internal compiler error|the compiler unexpectedly panicked)'
broke+='|^ *error: (the option .Z. is only accepted|unknown (unstable|debugging) option)'
died='^ *process didn.t exit successfully: .*\(signal: '
run() {
  anothers
  ran=$(CARGO_TERM_QUIET=false CARGO_TERM_COLOR=never "${cargo}" test --no-fail-fast "$@" \
    -- ${asked[@]+"${asked[@]}"} ${stood_asked[@]+"${stood_asked[@]}"} 2>&1) || true
  # A compiler that broke on its threads, or wouldn't take them, has
  # said nothing of the code: it is run once more as it comes. What
  # it says of code it can't compile never opens as these lines do.
  # One that takes no threads is refused before any crate is built,
  # so cargo never says it couldn't compile one; a signal is the
  # compiler's only where cargo does say so, since a test that dies
  # by one is said in the same words.
  if [[ -n ${through} ]] && { grep -qE "${broke}" <<< "${ran}" ||
    { [[ ${ran} == *"error: could not compile"* ]] && grep -qE "${died}" <<< "${ran}"; }; }; then
    echo "red-first: the compiler broke building main's code on ${threads} threads, saying:" >&2
    grep -E "${broke}|${died}" <<< "${ran}" | sed -n '1,3p' >&2
    echo "red-first: so it is built once more on one, which takes some minutes longer;" \
      "where it breaks so every time, RED_FIRST_THREADS=1 asks for one from the start." >&2
    through=""
    unset RUSTC_WORKSPACE_WRAPPER
    ran=$(CARGO_TERM_QUIET=false CARGO_TERM_COLOR=never "${cargo}" test --no-fail-fast "$@" \
      -- ${asked[@]+"${asked[@]}"} ${stood_asked[@]+"${stood_asked[@]}"} 2>&1) || true
  fi
  if [[ ${ran} == *"error: could not compile"* || ${ran} == *$'\nerror['* ]]; then
    echo "Can't judge: main's code with HEAD's tests doesn't compile:"
    grep -E '^error' <<< "${ran}" || true
    echo "Next: a test must build on the code its change starts from. Where one names" \
      "what only the change adds, give its \`test\` commit a stand-in that compiles and" \
      "fails, as a function whose body is \`todo!()\`, so the test is red there for want" \
      "of the change; then run this again."
    exit 2
  fi
  if grep -qE '^test .* \.\.\. ' <<< "${ran}" &&
    ! at="(${tree_at})" awk '$1 == "Compiling" && index($0, ENVIRON["at"]) { built = 1 }
      END { exit !built }' <<< "${ran}"; then
    echo "Can't judge: cargo said results without saying it compiled main's code as laid" \
      "here, ${tree_at}, so they may be of a build another tree left in" \
      "${CARGO_TARGET_DIR:-its build folder}."
    echo "Next: run this again; where it says this twice, take that folder away and run" \
      "it once more."
    exit 2
  fi
}

# Each result whose last part is the name, as libtest says it: `ok`,
# `FAILED` or `ignored`, after a `- should panic` where the test has one.
verdicts_of() {
  awk -v name="$1" '
    $1 == "test" {
      for (i = 3; i < NF; i++) if ($i == "...") break
      if (i == NF) next
      n = split($2, part, "::")
      if (part[n] == name) { v = $(i + 1); sub(/,$/, "", v); print v }
    }
  ' <<< "${ran}" | sort -u
}
judge() {
  green=() unheld=() unnamed=() skipped=() unclear=() reds=0 held_pins=0 said=""
  for name in ${asked[@]+"${asked[@]}"}; do
    verdicts=$(verdicts_of "${name}")
    case ${verdicts} in
      '') unnamed+=("${name}") ;;
      ok)
        if [[ -n ${pin[${name}]:-} ]]; then
          said+="pin: ${name}"$'\n'
          held_pins=$((held_pins + 1))
        else
          green+=("${name}")
        fi
        ;;
      FAILED)
        if [[ -n ${pin[${name}]:-} ]]; then
          unheld+=("${name}")
        else
          said+="red: ${name}"$'\n'
          reds=$((reds + 1))
        fi
        ;;
      *ignored*) skipped+=("${name}") ;;
      *) unclear+=("${name}") ;;
    esac
  done
}
run ${targets[@]+"${targets[@]}"}
judge
# A test the targets built name no result for, other than one main's
# code no longer holds, may lie in a target this didn't take it for:
# every target is built, as all were until that change.
if ((${#targets[@]})) && ((${#unnamed[@]} > ${#gone[@]})); then
  echo "The targets the tests were added to (${targets[*]}) name no result for some of" \
    "them (${unnamed[*]}), so every target is built."
  run
  judge
fi
# A run made for tests that stood alone may say no result where
# cargo ran its tests, and is judged no less: each is said below as
# having none. One in which cargo ran no test at all says nothing
# of any, and ends here as a run for tests added does: the change
# of 11 December 2026 that built for them let it through as tests
# with no result, cargo's own words unsaid.
no_result=""
grep -qE '^test .* \.\.\. ' <<< "${ran}" || no_result=1
if [[ -n ${no_result} && -n ${stood_alone} ]] && grep -q '^test result:' <<< "${ran}"; then
  no_result=""
fi
if [[ -n ${no_result} ]]; then
  echo "Can't judge: the run said no test's result, ending:"
  tail -n 20 <<< "${ran}"
  if grep -q '^test result:' <<< "${ran}"; then
    echo "Next: cargo ran, and no test it built is one HEAD adds. See that each is a" \
      "function under \`#[test]\` the build doesn't leave out (a \`#[cfg]\` over it or its" \
      "module, a file no \`mod\` names), then run this again."
  else
    echo "Next: no test program said a result: cargo ran none, or one it ran ended" \
      "before any. Run \`${cargo} test --no-run\` from the repository's top in the dev" \
      "shell (\`nix develop\`) for cargo's own words, mend what it names, then run" \
      "this again."
  fi
  exit 2
fi
printf '%s' "${said}"
# How each test that stood and a `test` commit changed ended on
# main's code, said and counted and nothing more: no end of one
# changes how this run ends.
stood_fail=0 stood_pass=0 stood_split=0
for name in ${stood_asked[@]+"${stood_asked[@]}"}; do
  verdicts=$(verdicts_of "${name}")
  case ${verdicts} in
    ok)
      echo "stood, changed, passes on main's code: ${name}"
      stood_pass=$((stood_pass + 1))
      ;;
    FAILED)
      echo "stood, changed, fails on main's code: ${name}"
      stood_fail=$((stood_fail + 1))
      ;;
    *)
      echo "stood, changed, no one result on main's code: ${name}"
      stood_unrun=$((stood_unrun + 1))
      # One whose name ran more than once and disagreed ran; one
      # the run left out, or names nowhere, didn't.
      case ${verdicts} in
        *ok* | *FAILED*) stood_split=$((stood_split + 1)) ;;
        *) ;;
      esac
      ;;
  esac
done
stood_apart
stood_count=$((stood_fail + stood_pass + stood_unrun))
if ((stood_count)); then
  stood_said="Tests that stood, changed: ${stood_count}. On main's code ${stood_fail} fail,"
  stood_said+=" ${stood_pass} pass, ${stood_unrun} not run."
fi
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
  # On 7 December 2026 a pin failed twice for where it ran: its
  # folders lay under a TMPDIR others may write, which the code it
  # tests refuses whatever else it holds.
  # The run's own words for each settle why, and went with the tree
  # until the change after that one: what libtest says under a
  # failed test's name, its first lines.
  # Twelve lines of it, and where it said more, the twelve from the
  # line it panicked on, which settles why, or the last twelve where
  # fewer stand from there: the first twelve were said, with no word
  # that more was cut, until a council of that day.
  for name in "${unheld[@]}"; do
    awk -v name="${name}" '
      function tell(    from, which, i) {
        if (!taking) return
        print "The run said of " name ":"
        from = 1
        if (lines > 12) {
          which = "The first 12"
          if (panicked > lines - 11) {
            from = lines - 11
            which = "The last 12"
          } else if (panicked) {
            from = panicked
            which = "From the one it panicked on, 12"
          }
        }
        for (i = from; i < from + 12 && i <= lines; i++) print "  " said[i]
        if (lines > 12) print "  (" which " of the " lines " lines the run said under it.)"
        taking = 0
      }
      /^---- .* stdout ----$/ {
        tell()
        n = split($2, part, "::")
        taking = part[n] == name
        lines = 0
        panicked = 0
        next
      }
      /^failures:$/ { tell() }
      taking && !/^[[:space:]]*$/ {
        said[++lines] = $0
        if (!panicked && / panicked( at |:)/) panicked = lines
      }
      END { tell() }
    ' <<< "${ran}"
  done
  echo "They ran under ${TMPDIR:-/tmp}: where a test fails for the folder it ran in," \
    "as one that seals a file does under a folder others may write, set TMPDIR" \
    "to a folder of your own and run this again."
fi
if ((${#green[@]} + ${#unheld[@]})); then
  exit 1
fi
if ((${#unnamed[@]} + ${#skipped[@]} + ${#unclear[@]})); then
  exit 2
fi
# Tests were asked for here, so the line doesn't say nothing is
# judged, as it did until the change after the one that built for
# them. It says they ran only where a result of one was read, and
# that none ran only where no name of them ran at all.
if [[ -n ${stood_alone} ]]; then
  stood_ran="ran on main's code."
  if ! ((stood_fail + stood_pass)); then
    stood_ran="were asked of main's code, and none ran."
    ((stood_split == 0)) ||
      stood_ran="were asked of main's code, and none said one result."
  fi
  echo "HEAD adds no test over BASE, so none is judged red first: those that stood" \
    "and a \`test\` commit changed ${stood_ran} ${lone_said} ${stood_said}${moved_said}"
  exit 0
fi
plural=pins
((held_pins != 1)) || plural=pin
echo "${reds} red first, ${held_pins} ${plural} that passed before. ${lone_said} ${stood_said}${moved_said}"
