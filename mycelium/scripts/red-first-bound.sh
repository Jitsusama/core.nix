# shellcheck shell=bash
# The red-first check's run of cargo and the bound it keeps on a test.
# A test that never ends on main's code says nothing more, and with
# nothing to end it the run stood, and its machine's cores with it,
# until a hand ended it: one stood 2,491 seconds so, at no work, in a
# writers' gate that said nothing of it. A test that hangs there did
# not fail there either, so it is no red: it is said as `hung`, the
# run is ended and nothing is judged (exit 2).
#
# Cargo runs in a process group of its own, its words kept in a file
# a watch reads as they come. Only a test program that stands open is
# bounded, from the line libtest says it runs its tests on to the line
# it says their result on: a build says nothing for minutes and is no
# test. Within one, a test cargo says has been running for over 60
# seconds is hung where it says no result in the bound after that; and
# a program that says nothing at all for the bound is hung too, since
# libtest on one thread says no such line, where the test it had begun
# is named by the line it left open. The group is then asked to end,
# and killed where it stands yet two seconds on. A process a test
# started in a group of its own is not ended and stays on the machine.
# A signal that ends this check while cargo runs ends cargo's group
# with it, since a group of its own is ended by none sent to this one.
#
# The bound is ten minutes, the writers' gate's own of a step of tests
# that says nothing. RED_FIRST_BOUND names a shorter one, in seconds,
# for this script's own tests.
#
# red-first.sh sources this from beside itself, as it does its reader
# of Rust, and judges nothing where it isn't there whole. `run` reads
# what red-first.sh holds as it is called: the cargo to run, the tests
# asked, the folder its files go with and the tree main's code is laid
# at; it leaves cargo's words in `ran`. The tests asked are none until
# red-first.sh names them.

# red-first.sh's own setting, said to a reader of this file alone.
set -euo pipefail
asked=() stood_asked=()
hung_after=600
if [[ ${RED_FIRST_BOUND-} =~ ^[1-9][0-9]{0,2}$ ]] && ((RED_FIRST_BOUND < hung_after)); then
  hung_after=${RED_FIRST_BOUND}
fi

# What stands open in cargo's words, the file named, read as far as
# the size named after it: nothing where no
# test program is between its `running N tests` and its `test result:`,
# and else a line `open` and each test cargo said had run for over 60
# seconds that said no result since, as the line that said so and its
# name, and the test a program on one thread had begun, as `0` and its
# name. A program that died said no result, so cargo's own next word,
# of the program it runs next or of that one's failing, closes it too:
# the doc tests are built after it, saying nothing. A name is all
# libtest says between `test` and what follows it, a doc test's blanks
# with it.
standing() {
  head -c "$(($2))" "$1" | awk '
    function named(line) {
      sub(/^test /, "", line)
      sub(/ has been running for over 60 seconds$/, "", line)
      sub(/ \.\.\. .*$/, "", line)
      sub(/ - should panic$/, "", line)
      return line
    }
    /^running [0-9]+ tests?$/ { open = 1; split("", slow); begun = ""; next }
    /^test result: / || /^ *(Running|Doc-tests) / || /^error: / { open = 0; next }
    !open { next }
    { begun = "" }
    /^test .* has been running for over 60 seconds$/ { slow[named($0)] = NR; next }
    /^test .* \.\.\. $/ { begun = named($0); next }
    /^test .* \.\.\. / { delete slow[named($0)] }
    END {
      if (!open) exit
      print "open"
      for (name in slow) print slow[name] " " name
      if (begun != "") print "0 " begun
    }
  ' | sort -n
}
# Ends a process group: it is asked to end, and killed where any of
# it stands yet two seconds on.
ended() {
  local group=$1 tries
  kill -TERM -- "-${group}" 2> /dev/null || return 0
  for tries in 1 2 3 4 5 6 7 8 9 10; do
    kill -0 -- "-${group}" 2> /dev/null || return 0
    sleep 0.2
  done
  : "${tries}"
  kill -KILL -- "-${group}" 2> /dev/null || true
}
# The watch of one run of cargo, its group and its words named: where
# a test is hung it writes why and each name into the file named last,
# `late` for a test past the bound after cargo's word of it and
# `silent` for a program that said nothing for the bound, and ends the
# group. It looks each second where the bound is under a minute.
#
# A look is one reading: it reads the clock once, as it opens, and
# cargo's words only as far as the size it counted them at. Read
# twice, a second that turned within a look, or words that landed
# between its count and its reading of them, had the silence before
# cargo's word of a test reach the bound in the look that first saw
# that word, and the test was said as one its program had begun. A
# look that comes before cargo's words have a file is none: the watch
# would end on it and bound nothing.
watch() {
  local group=$1 words=$2 hung=$3 size=-1 now at since=${SECONDS} open line name late
  local -A seen=()
  while sleep "$((hung_after < 60 ? 1 : 15))"; do
    [[ -e ${words} ]] || continue
    at=${SECONDS}
    now=$(wc -c < "${words}")
    [[ ${now} == "${size}" ]] || size=${now} since=${at}
    open=$(standing "${words}" "${now}")
    if [[ -z ${open} ]]; then
      since=${at}
      continue
    fi
    late=""
    while read -r line name; do
      [[ ${line} =~ ^[1-9][0-9]*$ ]] || continue
      [[ -n ${seen[${line}]:-} ]] || seen[${line}]=${at}
      ((at - seen[${line}] < hung_after)) || late+=${name}$'\n'
    done <<< "${open}"
    if [[ -n ${late} ]]; then
      printf 'late\n%s' "${late}" > "${hung}"
    elif ((at - since >= hung_after)); then
      {
        echo silent
        sed -n 's/^[0-9][0-9]* //p' <<< "${open}"
      } > "${hung}"
    else
      continue
    fi
    ended "${group}"
    return 0
  done
}
# What a signal that ends this check does first: the watch named
# second goes, gone already or not, and the group named first is
# ended, and then this ends as that signal's number says.
quit() {
  kill -- "-$2" 2> /dev/null || true
  ended "$1"
  exit "$3"
}
# One command, watched, in a group of its own: its words go to the
# file named first, and the file named second is there once it has
# ended only where the watch ended it.
bounded() {
  local words=$1 hung=$2 job eye
  shift 2
  rm -f "${hung}"
  set -m
  "$@" > "${words}" 2>&1 < /dev/null &
  job=$!
  watch "${job}" "${words}" "${hung}" > /dev/null 2>&1 &
  eye=$!
  set +m
  trap 'quit "${job}" "${eye}" 129' HUP
  trap 'quit "${job}" "${eye}" 130' INT
  trap 'quit "${job}" "${eye}" 143' TERM
  wait "${job}" 2> /dev/null || true
  trap - HUP INT TERM
  if [[ -e ${hung} ]]; then
    wait "${eye}" 2> /dev/null || true
  else
    kill -- "-${eye}" 2> /dev/null || true
    wait "${eye}" 2> /dev/null || true
  fi
}
# What a run the watch ended says, and how it ends: each test named
# on a line of its own, and a last line that opens with the word and
# the names, since the writers' gate keeps a run's last line in the
# log a writer and a reader are sent. Nothing where no run was ended.
hung_ends() {
  local hung=$1 words=$2 why names="" name
  [[ -e ${hung} ]] || return 0
  {
    read -r why || true
    while IFS= read -r name; do
      [[ -n ${name} ]] || continue
      echo "hung: ${name}"
      names+="${names:+ }${name}"
    done
  } < "${hung}"
  case ${why}:${names} in
    late:*)
      why="Cargo said each had run for over 60 seconds, and none said a result in the"
      why+=" ${hung_after} seconds after"
      ;;
    silent:)
      echo "The run said last:"
      tail -n 20 "${words}"
      names="no test cargo names"
      why="A test program said nothing for ${hung_after} seconds, and no line of it says which"
      why+=" test it stood in"
      ;;
    *)
      why="Its test program had begun it and said nothing more for ${hung_after} seconds"
      ;;
  esac
  echo "Hung on main's code: ${names}. ${why}, so the run was ended, its process group with" \
    "it, and nothing is judged: a test that never ends on main's code has not failed on it." \
    "A process a test started in a group of its own stays on this machine. Next: a test" \
    "HEAD adds or changes is to end where it can't pass, so bound what it waits for and" \
    "what it stops as it ends, and run this again. A test HEAD doesn't touch hangs on main" \
    "too, which is main's fault: say it to whoever keeps main's merge rules."
  exit 2
}

# One run of the tests asked, over the targets given, or over every
# target given none. A run that says a result but not that cargo
# compiled the tree laid here read another build's, so it isn't judged.
broke='^ *error: (internal compiler error|the compiler unexpectedly panicked)'
broke+='|^ *error: (the option .Z. is only accepted|unknown (unstable|debugging) option)'
died='^ *process didn.t exit successfully: .*\(signal: '
asks() {
  local -x CARGO_TERM_QUIET=false CARGO_TERM_COLOR=never
  bounded "${red:?}/ran" "${red}/hung" "${cargo:?}" test --no-fail-fast "$@" \
    -- ${asked[@]+"${asked[@]}"} ${stood_asked[@]+"${stood_asked[@]}"}
  ran=$(< "${red}/ran")
}
run() {
  anothers
  asks "$@"
  # A compiler that broke on its threads, or wouldn't take them, has
  # said nothing of the code: it is run once more as it comes. What
  # it says of code it can't compile never opens as these lines do.
  # One that takes no threads is refused before any crate is built,
  # so cargo never says it couldn't compile one; a signal is the
  # compiler's only where cargo does say so, since a test that dies
  # by one is said in the same words.
  if [[ ! -e ${red}/hung && -n ${through?} ]] && { grep -qE "${broke}" <<< "${ran}" ||
    { [[ ${ran} == *"error: could not compile"* ]] && grep -qE "${died}" <<< "${ran}"; }; }; then
    echo "red-first: the compiler broke building main's code on ${threads:?} threads, saying:" >&2
    grep -E "${broke}|${died}" <<< "${ran}" | sed -n '1,3p' >&2
    echo "red-first: so it is built once more on one, which takes some minutes longer;" \
      "where it breaks so every time, RED_FIRST_THREADS=1 asks for one from the start." >&2
    through=""
    unset RUSTC_WORKSPACE_WRAPPER
    asks "$@"
  fi
  hung_ends "${red}/hung" "${red}/ran"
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
    ! at="(${tree_at:?})" awk '$1 == "Compiling" && index($0, ENVIRON["at"]) { built = 1 }
      END { exit !built }' <<< "${ran}"; then
    echo "Can't judge: cargo said results without saying it compiled main's code as laid" \
      "here, ${tree_at}, so they may be of a build another tree left in" \
      "${CARGO_TARGET_DIR:-its build folder}."
    echo "Next: run this again; where it says this twice, take that folder away and run" \
      "it once more."
    exit 2
  fi
}
