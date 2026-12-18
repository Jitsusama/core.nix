# shellcheck shell=bash
# share-built's test: over a stand-in store it hands on, once, the outputs
# the store built itself of what another of a main's checks builds on,
# through a derivation between as well, and of what lies beneath them that
# the record doesn't name, a keeper's build making one of those, leaving
# out a download and, counted, one past its largest size, one that
# bears no signature and one whose closure holds either, each handed on
# once it is signed, and all of them where the store can't say what
# their closures hold; keeps, at every run, all that lies beneath
# its main and every output of that, each once at the last time named
# and none of over a day ago, with when it first and last ran for each
# main and once since when it keeps them, which a run that bounds a
# folder then reads and leaves what they name there, and keeps none
# where another run holds what was handed on; passes over a
# part its push fails and stops at its bound, ending 0 and handing the
# rest on at the next run; builds first, for a keeper, what the store
# lacks, and hands on what a failed build did build; and ends 0 with one
# line where no record is kept or the store can't be asked. Given
# derivations in place of a main, it hands on what they make and all
# that refers to, of what the store built itself, under the same sizes
# and once, keeps them as named for no main, and hands on nothing where
# the store lacks one of them or holds no output of theirs.
#
#   bash share-built-test.sh SHARE-BUILT
set -euo pipefail
script=$1
main=0123456789abcdef0123456789abcdef01234567
short=0123456789ab
# shellcheck source=tools/share-built/share-built-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/share-built-test-kit.sh"

# The stand-ins for nix-store, which the kit writes, and for nix and the
# push, which read how the store stands from the folder SHARE_BUILT_TEST
# names. Each is run by the bash that runs this, since a check's build
# holds no /usr/bin/env, and each fails as the real one does when asked
# of a path the store lacks.
mkdir bin
store_stands_in
printf '#!%s\n' "$BASH" | tee bin/nix > bin/push
cat >> bin/nix << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
case "$1 $2" in
'path-info --sigs' | 'path-info --size' | 'path-info --recursive')
  # Each path, then what was asked of it, as nix prints them: its bytes
  # set to the right in eleven columns, what a file under sizes says and
  # 1000 where none does, and then how it is signed, two signatures
  # where it was fetched and nothing where one fetched is unsigned;
  # one built here bears the mark of that and a signature, or the mark
  # alone where a file under keyless says the store held no key then.
  # Asked of their closures, it says each path and all it refers to,
  # itself or through another, as a file under refers says.
  sized=''
  signed=''
  closures=''
  shift
  while [[ ${1:-} == --* ]]; do
    if [ "$1" = --size ]; then sized=yes; fi
    if [ "$1" = --sigs ]; then signed=yes; fi
    if [ "$1" = --recursive ]; then closures=yes; fi
    shift
  done
  if [ -n "$closures" ]; then
    if [ -e "$at/closures-fail" ]; then exit 1; fi
    within() {
      local path
      printf '%s\n' "$1"
      if [ ! -e "$at/refers/${1##*/}" ]; then return; fi
      while IFS= read -r path; do within "$path"; done < "$at/refers/${1##*/}"
    }
    mapfile -t held < <(for path in "$@"; do within "$path"; done | sort -u)
    set -- "${held[@]}"
  fi
  for path in "$@"; do
    [ -e "$at/valid/${path##*/}" ]
    printf '%s' "$path"
    if [ -n "$sized" ]; then
      bytes=1000
      if [ -e "$at/sizes/${path##*/}" ]; then bytes=$(< "$at/sizes/${path##*/}"); fi
      printf '\t%11s' "$bytes"
    fi
    if [ -z "$signed" ] || [ -e "$at/unsigned/${path##*/}" ]; then
      printf '\n'
    elif [ -e "$at/keyless/${path##*/}" ]; then
      printf '\tultimate\n'
    elif [ -e "$at/built-here/${path##*/}" ]; then
      printf '\tultimate cache.example-1:signed\n'
    else
      printf '\tcache.example-1:signed other.example-1:signed\n'
    fi
  done
  ;;
'build --no-link')
  shift 3
  printf '%s\n' "$@" >> "$at/asked-built"
  for word in "$@"; do
    output=${word%.drv^\*}-out
    if [ -e "$at/build-fails" ] && [[ $output == *c-lacking-out ]]; then continue; fi
    if [ ! -e "$at/valid/${output##*/}" ]; then
      touch "$at/valid/${output##*/}" "$at/built-here/${output##*/}"
    fi
    # A build makes first what its derivation refers to and the store
    # lacks.
    refers=$at/references/${word##*/}
    refers=${refers%^\*}
    if [ ! -e "$refers" ]; then continue; fi
    while IFS= read -r path; do
      made=${path%.drv}-out
      if [[ $path == *.drv ]] && [ ! -e "$at/valid/${made##*/}" ]; then
        touch "$at/valid/${made##*/}" "$at/built-here/${made##*/}"
      fi
    done < "$refers"
  done
  if [ -e "$at/build-fails" ]; then exit 1; fi
  ;;
*) exit 2 ;;
esac
EOF
cat >> bin/push << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
# A push slower than the 1 s its case bounds it to, ended at the bound:
# the 5 s only has to outlast that, and no run waits them out.
if [ -e "$at/push-sleeps" ]; then sleep 5; fi
if [ -e "$at/push-fails" ]; then exit 3; fi
if [ -e "$at/push-refuses" ]; then
  for path in "$@"; do
    if [[ $path == *"$(< "$at/push-refuses")" ]]; then exit 3; fi
  done
fi
printf '%s\n' "$@" >> "$at/pushed"
EOF
chmod +x bin/nix bin/push
PATH=$PWD/bin:$PATH
store=$PWD/store

# Lays the store anew: a check, built here, that builds on three packages,
# one built here, one fetched and one the store lacks, and on a derivation
# the record doesn't name that builds on a fourth, built here; nothing
# builds on the check. The record names a sixth whose file is gone. The
# fourth package makes a second output, which the store lacks and which
# opens as nothing else does, as every output of a real store does.
lay() {
  rm -rf at state cache store folder
  mkdir -p at/references at/valid at/built-here at/makes "cache/changed-checks" store
  printf '%s\n' "$store/s-deep-dev" > at/makes/g-deep.drv
  touch store/a-package.drv store/b-fetched.drv store/c-lacking.drv store/d-uses.drv \
    store/g-deep.drv store/h-between.drv
  printf '%s\n' "$store/a-package.drv" "$store/b-fetched.drv" "$store/c-lacking.drv" \
    "$store/h-between.drv" "$store/e-source" > at/references/d-uses.drv
  printf '%s\n' "$store/g-deep.drv" > at/references/h-between.drv
  touch at/valid/a-package-out at/valid/b-fetched-out at/valid/d-uses-out at/valid/g-deep-out
  touch at/built-here/a-package-out at/built-here/d-uses-out at/built-here/g-deep-out
  printf '{"a":"%s","b":"%s","c":"%s","d":"%s","f":"%s","g":"%s"}\n' "$store/a-package.drv" \
    "$store/b-fetched.drv" "$store/c-lacking.drv" "$store/d-uses.drv" \
    "$store/f-gone.drv" "$store/g-deep.drv" > "cache/changed-checks/$main-x86_64-linux.json"
}

# Lays beneath the derivation between, which the record doesn't name,
# five more it doesn't name: one built here of 256 MiB to the byte, one
# fetched and unsigned, one built here of a byte more, a download this
# store made, which names the hash of what it makes, and a source; and
# beneath the package the store lacks one more that it lacks. The first
# package is nine bytes, which read as words lie past any size.
deeper() {
  mkdir -p at/sizes at/unsigned
  touch store/i-unnamed.drv store/j-large.drv store/k-unnamed-fetched.drv store/m-made.drv
  printf 'Derive([("out","%s","r:sha256","0abc")],[],[])' "$store/n-download-out" \
    > store/n-download.drv
  printf '%s\n' "$store/g-deep.drv" "$store/i-unnamed.drv" "$store/j-large.drv" \
    "$store/k-unnamed-fetched.drv" "$store/n-download.drv" "$store/o-source" \
    > at/references/h-between.drv
  printf '%s\n' "$store/m-made.drv" > at/references/c-lacking.drv
  touch at/valid/i-unnamed-out at/valid/j-large-out at/valid/k-unnamed-fetched-out \
    at/valid/n-download-out at/unsigned/k-unnamed-fetched-out
  touch at/built-here/i-unnamed-out at/built-here/j-large-out at/built-here/n-download-out
  printf '268435457\n' > at/sizes/j-large-out
  printf '268435456\n' > at/sizes/i-unnamed-out
  printf '9\n' > at/sizes/a-package-out
}

# Lays beneath the derivation between two more the record doesn't name,
# both built here and small: one that refers to the output of a byte past
# 256 MiB, and one that refers to that one.
dragging() {
  mkdir -p at/refers
  touch store/p-points.drv store/q-through.drv
  printf '%s\n' "$store/p-points.drv" "$store/q-through.drv" >> at/references/h-between.drv
  touch at/valid/p-points-out at/valid/q-through-out
  touch at/built-here/p-points-out at/built-here/q-through-out
  printf '%s\n' "$store/j-large-out" > at/refers/p-points-out
  printf '%s\n' "$store/p-points-out" "$store/g-deep-out" > at/refers/q-through-out
}

# Lays beneath the derivation between two more the record doesn't name,
# both built here and small: one built while the store held no key, which
# so bears no signature, and one that refers to it.
keyless() {
  mkdir -p at/refers at/keyless
  touch store/t-bare.drv store/u-leans.drv
  printf '%s\n' "$store/t-bare.drv" "$store/u-leans.drv" >> at/references/h-between.drv
  touch at/valid/t-bare-out at/valid/u-leans-out at/keyless/t-bare-out
  touch at/built-here/t-bare-out at/built-here/u-leans-out
  printf '%s\n' "$store/t-bare-out" > at/refers/u-leans-out
}

# Runs share-built with the words given, keeping what it said, its exit,
# what the stand-ins were handed and what the runs so far kept as named
# by a main: what each path's name opens with, as it stands in the file.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at XDG_CACHE_HOME=$PWD/cache XDG_STATE_HOME=$PWD/state \
    "$BASH" "$script" "$@" > said 2> errors || status=$?
  pushed=''
  if [ -e at/pushed ]; then pushed=$(tr '\n' ' ' < at/pushed); fi
  asked=''
  if [ -e at/asked-built ]; then asked=$(sort at/asked-built | tr '\n' ' '); fi
  names=''
  kept=state/share-built/named
  if [ -e "$kept" ]; then names=$(cut -d ' ' -f 2 "$kept" | tr '\n' ' '); fi
}

# What ends each line of a run that asked the store what the closures of
# the outputs it would hand on hold: the seconds both asks took.
tail='; closures asked in [0-9]* s'

# The run finds kept a name of long ago, as one a main last named more
# than a day before is, and one its own main named two hours ago, at a
# run for it then: a run that kept the older time of the two would have
# a run that bounds take what a main named a minute ago.
lay
mkdir -p state/share-built
earlier=$(date +%s)
earlier=$((earlier - 7200))
printf '%s\n' '1 z' "$earlier a" > state/share-built/named
printf '%s\n' "$earlier $main $earlier" > state/share-built/named-for
run "$main" -- push carried
says 0 "handed on 2 of $short's outputs this store built$tail$" \
  "share-built didn't say the two outputs it handed on"
[ "$pushed" = "carried $store/a-package-out $store/g-deep-out " ] ||
  fail "the push wasn't given its own words, then the two packages built here: $pushed"
[ -z "$asked" ] || fail "share-built built something where --build wasn't asked: $asked"
[ "$names" = 'a b c g h s ' ] ||
  fail "the run didn't keep, each once, the five derivations beneath its main and the one \
output that opens as none of them does: $names"
now=$(date +%s)
stale=$(awk -v now="$now" '$1 > now || $1 < now - 60' "$kept")
[ -z "$stale" ] || fail "what the run's main names wasn't kept as named now: $stale"
ran_for=$(awk -v now="$now" '$1 <= now && $1 >= now - 60 { print $2, $3 }' "$kept-for")
was_kept=$(tr '\n' ' ' < "$kept-for")
[ "$ran_for" = "$main $earlier" ] ||
  fail "the run didn't keep its main once, last run for now and first two hours ago: $was_kept"
since=$(awk -v now="$now" '$1 <= now && $1 >= now - 60' "$kept-since" || true)
[ -n "$since" ] ||
  fail "the first run to keep names didn't keep that names are kept since now, in $kept-since"

# Names are kept since long ago, as a keeper's of some days are, and a
# later run leaves that as it found it.
printf '5\n' > "$kept-since"
rm "$kept"
run "$main" -- push carried
since=$(tr '\n' ' ' < "$kept-since")
[ "$since" = '5 ' ] || fail "a later run moved since when names are kept: $since"
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on$" \
  "share-built didn't say it had nothing new"
[ "$pushed" = "carried $store/a-package-out $store/g-deep-out " ] ||
  fail "an output handed on before was handed on again: $pushed"
[ "$names" = 'a b c g h s ' ] ||
  fail "a run with nothing new to hand on didn't keep what its main names: $names"

# This shell holds what was handed on, as a run that bounds or another
# that hands on does, so the run keeps nothing for its main either.
rm "$kept"
exec 7> state/share-built/lock
flock 7
run "$main" -- push carried
exec 7>&-
says 0 "handed on nothing: another share-built hands on or bounds this store's outputs now$" \
  "share-built handed on while another run held what was handed on"
[ "$pushed" = "carried $store/a-package-out $store/g-deep-out " ] ||
  fail "something was handed on while another run held what was handed on: $pushed"
[ ! -e "$kept" ] || fail "a run that didn't hold what was handed on kept names: $names"
run "$main" -- push carried

# The folder a push filled holds the package handed on and one no main
# names, and a run that bounds it reads what those two runs kept.
mkdir -p folder/nar
printf 'StorePath: %s\nURL: nar/a1.nar.xz\n' "$store/a-package-out" > folder/a.narinfo
printf 'StorePath: %s\nURL: nar/x1.nar.xz\n' "$store/x-old-out" > folder/x.narinfo
truncate -s 1M folder/nar/a1.nar.xz folder/nar/x1.nar.xz
run --bound "$PWD/folder"
says 0 "would take 1 narinfos and 1 nars of $PWD/folder, 1 MiB, written .*; 1 narinfos and \
1 MiB would stay, named within 12 h by a main of the 1 this handed on for$" \
  "a run that bounds didn't leave what a run that handed on had just named, and that alone"

lay
deeper
run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built, leaving out 1 past 256 MiB$tail$" \
  "share-built didn't say the three it handed on, one unnamed, and the one it left out"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/i-unnamed-out " ] ||
  fail "what lies beneath unnamed and built here wasn't handed on with the two named: $pushed"
run "$main" -- push
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on, \
leaving out 1 past 256 MiB$" \
  "share-built didn't say again the one it leaves out, with nothing new to hand on"
SHARE_BUILT_LARGEST=257 run "$main" -- push
says 0 "handed on 1 of $short's outputs this store built$tail$" \
  "an output no larger than the size a caller set wasn't handed on"
[ "$names" = 'a b c g h i j k m n o s ' ] ||
  fail "three runs didn't keep, each once, a download, a source and one left out: $names"

lay
deeper
dragging
run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built, leaving out 1 past 256 MiB and 2 \
whose closure holds an output past 256 MiB$tail$" \
  "share-built didn't leave out, counted, the two whose closures hold the one past its size"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/i-unnamed-out " ] ||
  fail "an output that refers to one past the size, or to one that does, was handed on: $pushed"
run "$main" -- push
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on, \
leaving out 1 past 256 MiB and 2 whose closure holds an output past 256 MiB$tail$" \
  "share-built didn't say again the two it leaves out for their closures, with nothing new"
SHARE_BUILT_LARGEST=257 run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built$tail$" \
  "the two weren't handed on, with the third, once a caller's size took in what they refer to"

lay
deeper
dragging
touch at/closures-fail
run "$main" -- push
says 0 "handed on nothing: the store didn't say what the closures of $short's 5 outputs hold, \
so none is handed on, leaving out 1 past 256 MiB$" \
  "a store that failed asked of their closures didn't leave every output out, and say so"
[ -z "$pushed" ] || fail "an output was handed on though the store never said its closure: $pushed"
rm at/closures-fail
run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built, leaving out 1 past 256 MiB and 2 \
whose closure holds an output past 256 MiB$tail$" \
  "the outputs a failed ask left out weren't handed on once the store answered"

# An output built while the store held no key bears no signature, and a
# push that packs it, or one that refers to it, is refused for the lot.
# Both are left out and counted, each run, and handed on once the first
# is signed.
bare='1 with no signature'
leans='1 whose closure holds an output with no signature'
lay
keyless
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built, leaving out $bare and $leans$tail$" \
  "share-built didn't leave out, counted, an output with no signature and the one that refers to it"
[ "$pushed" = "$store/a-package-out $store/g-deep-out " ] ||
  fail "an output with no signature, or one that refers to it, was handed on: $pushed"
run "$main" -- push
says 0 "handed on nothing: this store built nothing of $short's that it hasn't handed on, \
leaving out $bare and $leans$tail$" \
  "share-built didn't say again the two it leaves out for a signature, with nothing new"
rm at/keyless/t-bare-out
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$tail$" \
  "the two left out for a signature weren't handed on once the store had signed the first"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/t-bare-out $store/u-leans-out " ] ||
  fail "the output since signed and the one that refers to it weren't handed on, once: $pushed"

# Each of the four ways an output is left out, said in the one sentence.
lay
deeper
dragging
keyless
run "$main" -- push
says 0 "handed on 3 of $short's outputs this store built, leaving out 1 past 256 MiB, $bare, 2 \
whose closure holds an output past 256 MiB and $leans$tail$" \
  "share-built didn't say in one sentence the four ways it left an output out, each counted"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/i-unnamed-out " ] ||
  fail "more than the three outputs signed, within the size and clear of the rest went: $pushed"
touch at/closures-fail
rm at/pushed state/share-built/handed-on
run "$main" -- push
says 0 "handed on nothing: the store didn't say what the closures of $short's 6 outputs hold, \
so none is handed on, leaving out 1 past 256 MiB and $bare$" \
  "a store that failed asked of their closures didn't say the one left out for a signature"
[ -z "$pushed" ] || fail "an output was handed on though the store never said its closure: $pushed"

# A named derivation's output with no signature is left out, counted,
# as a main's is, with the one that refers to it.
lay
keyless
run --derived "$store/t-bare.drv" "$store/u-leans.drv" -- push
says 0 "handed on nothing: this store built nothing of the named derivations' that it hasn't \
handed on, leaving out $bare and $leans$tail$" \
  "a named derivation's output with no signature wasn't left out with what refers to it"
[ -z "$pushed" ] || fail "a named derivation's output with no signature was handed on: $pushed"

lay
deeper
run --build "$main" -- push
says 0 "handed on 5 of $short's outputs this store built, leaving out 1 past 256 MiB$tail$" \
  "a keeper didn't hand on what its build of a named one made beneath it"
wanted="$store/a-package.drv^* $store/b-fetched.drv^* $store/c-lacking.drv^* "
[ "$asked" = "$wanted$store/g-deep.drv^* " ] ||
  fail "--build asked nix for more than the four the record names: $asked"
wanted="$store/a-package-out $store/c-lacking-out $store/g-deep-out $store/i-unnamed-out "
[ "$pushed" = "$wanted$store/m-made-out " ] ||
  fail "a keeper's five weren't the three, the one it built and the one that made: $pushed"

lay
deeper
touch at/push-fails
run "$main" -- push
says 0 "handed on 0 of $short's 3 outputs this store built; push ended 3, so the rest are \
dropped until a later run, leaving out 1 past 256 MiB$tail$" \
  "share-built didn't say, of a push that failed, the one it leaves out as well"

lay
deeper
touch at/requisites-fail
run "$main" -- push
says 0 "handed on nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "a store that failed asked what lies beneath was read as one with nothing beneath"
[ -z "$pushed" ] || fail "something was handed on though the store failed: $pushed"

lay
touch at/push-fails
run "$main" -- push
says 0 "handed on 0 of $short's 2 outputs this store built; push ended 3, so the rest are dropped" \
  "share-built didn't say the push failed and what was dropped"
rm at/push-fails
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$tail$" \
  "the outputs a failed push dropped weren't handed on by the next run"

lay
touch at/push-sleeps
SHARE_BUILT_WITHIN=1 run "$main" -- push
says 0 "handed on 0 of $short's 2 outputs this store built; push didn't end within 1 s, so the" \
  "share-built didn't say the push ran past its bound"
[ -z "$pushed" ] || fail "a push ended at its bound still carried: $pushed"
rm at/push-sleeps
run "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$tail$" \
  "the outputs a push dropped at its bound weren't handed on by the next run"

lay
printf 'c-lacking-out\n' > at/push-refuses
SHARE_BUILT_AT_ONCE=1 run --build "$main" -- push
says 0 "handed on 2 of $short's 3 outputs this store built; push ended 3, so the rest are dropped" \
  "share-built didn't say the parts it handed on and the part it dropped"
wanted="$store/a-package.drv^* $store/b-fetched.drv^* $store/c-lacking.drv^* "
[ "$asked" = "$wanted$store/g-deep.drv^* " ] ||
  fail "--build didn't ask nix for the four another builds on, and those alone: $asked"
[ "$pushed" = "$store/a-package-out $store/g-deep-out " ] ||
  fail "the parts beside the one the push failed weren't each carried alone: $pushed"
rm at/push-refuses
run "$main" -- push
says 0 "handed on 1 of $short's outputs this store built$tail$" \
  "the part a failed push dropped wasn't handed on, alone, by the next run"
[ "$pushed" = "$store/a-package-out $store/g-deep-out $store/c-lacking-out " ] ||
  fail "a part carried before was handed on again, or the dropped part wasn't: $pushed"

lay
touch at/build-fails
run --build "$main" -- push
says 0 "handed on 2 of $short's outputs this store built$tail$" \
  "share-built didn't hand on what a build that failed in part did build"
grep -q "^share-built: not all of $short built (nix build ended 1)" errors ||
  fail "share-built didn't say, beside its line, that the build failed"

lay
run 89abcdef0123456789abcdef0123456789abcdef -- push
says 0 "handed on nothing: no record of 89abcdef0123's x86_64-linux checks" \
  "share-built didn't say no record is kept"

# Two derivations a caller names, with no record kept: one built here,
# whose output refers to a path built here that no derivation named
# makes and to the other's output, which was fetched.
lay
mkdir -p at/refers
touch at/valid/r-runtime-out at/built-here/r-runtime-out
printf '%s\n' "$store/r-runtime-out" "$store/b-fetched-out" > at/refers/a-package-out
rm -r cache
run --derived "$store/a-package.drv" "$store/b-fetched.drv" -- push carried
says 0 "handed on 2 of the named derivations' outputs this store built$tail$" \
  "share-built didn't hand on what a named derivation made and what that refers to"
[ "$pushed" = "carried $store/a-package-out $store/r-runtime-out " ] ||
  fail "the push wasn't given the output built here and the path it refers to: $pushed"
[ "$names" = 'a b r ' ] ||
  fail "what the named derivations make and refer to wasn't kept as named: $names"
[ ! -s "$kept-for" ] || fail "a run for derivations kept a main in $kept-for"
[ ! -e "$kept-since" ] ||
  fail "a run for derivations kept since when all a main names is kept, which it can't say"
run --derived "$store/a-package.drv" "$store/b-fetched.drv" -- push carried
says 0 "handed on nothing: this store built nothing of the named derivations' that it hasn't" \
  "what a named derivation made was handed on twice"

# One of the two is gone from the store, as one never built here is, and
# another's one output the store lacks.
run --derived "$store/d-uses.drv" "$store/f-gone.drv" -- push
says 0 "handed on nothing: this store holds 1 of the 2 derivations named$" \
  "share-built handed on for a derivation the store lacks"
run --derived "$store/f-gone.drv" -- push
says 0 "handed on nothing: this store holds 0 of the 1 derivations named$" \
  "share-built didn't say the store holds none of the derivations named"
run --derived "$store/c-lacking.drv" -- push
says 0 "handed on nothing: this store holds no output of the derivations named$" \
  "share-built handed on for a derivation whose output the store lacks"
[ "$pushed" = "carried $store/a-package-out $store/r-runtime-out " ] ||
  fail "something was handed on for derivations the store lacks or never built: $pushed"

# A named derivation's output past the largest size is left out, counted,
# as a main's is.
lay
deeper
run --derived "$store/i-unnamed.drv" "$store/j-large.drv" -- push
says 0 "handed on 1 of the named derivations' outputs this store built, leaving out 1 past \
256 MiB$tail$" \
  "a named derivation's output past the largest size wasn't left out and counted"
[ "$pushed" = "$store/i-unnamed-out " ] ||
  fail "the one output within the size wasn't handed on alone: $pushed"

touch at/store-fails
run "$main" -- push
says 0 "handed on nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "share-built didn't say a step of its own failed"

run "$main" push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no -- before the command"
run main -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, for a commit not named whole"
SHARE_BUILT_AT_ONCE=0 run "$main" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, asked to hand on none at once"
SHARE_BUILT_LARGEST=large run "$main" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, given a largest size no number"
run --derived -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, given no derivation to hand on for"
run --derived "$store/a-package-out" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, given a path that is no derivation"
run --derived "$store/a-package.drv"
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no command after derivations"
SHARE_BUILT_LARGEST=8796093022208 run "$main" -- push
[ "$status" = 64 ] || fail "share-built exited $status, not 64, given a size its sums can't hold"
