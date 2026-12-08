#!/usr/bin/env bash
# The test of takes-each-receptor-s-say.sh, against a stand-in mycelium
# that keeps a receptor's saying in the two files the script reads. One
# that keeps who put a change up whole passes, for a login and for an
# address. One that keeps none, an address's host alone, its name
# alone, the author with a letter more at either end, or with another
# letter where a `.` stands, fails naming the item, and says where else
# to look only where an item by an address failed: a login's failure
# beside an address kept whole says none. One that refuses an address's
# item outright, as a mycelium from before addresses would, fails
# naming the saying and how it ended, and says where else to look. One
# that keeps another state than was said, or other counts than the
# table gives every line, fails naming the saying and showing what was
# kept, each of the three counts apart, and one that keeps no file
# fails saying so. The cases of two sources run in both orders, so
# what a line that passed leaves behind is held off the line after
# it, and one source said twice, where the second saying is kept in no
# file, fails saying so, so the files a line that passed kept aren't
# read as the next line's. A table whose last line ends in no newline
# has that line asked as any other, alone or after a line that ends.
# A table of no line fails, saying it asked nothing, and one that
# isn't there fails without the script saying so, by no exit it
# names. Every saying is run with its home,
# state and runtime folders under the folder `TMPDIR` names to the
# script, each holding nothing a saying before it left, and at each end
# made here, a pass, a failure, a table of no line and one that isn't
# there, the script leaves none of its own work in that folder. The
# stand-in's own marks are held too: it leaves three in each folder,
# ends 65 in one holding any of them, and ends 66, writing nothing,
# where any of its folders is outside the one it is told. The stand-in can't show whether the locked
# mycelium parts a say where the script does: the rows in checks.nix
# passing on the lock show that.
#
#   tests/takes-each-receptor-s-say.sh TAKES-EACH-RECEPTOR-S-SAY
set -euo pipefail
# The shell's own words for a file that isn't there are held below, so
# they are asked in the one tongue every machine has.
export LC_ALL=C

script=$1
work=$(mktemp -d)
readonly work
trap 'rm -rf "${work}"' EXIT
# Each thing found wrong, so one run says them all.
wrong=()

# The stand-in takes `receptors say SOURCE --state STATE --item ITEM`
# among its words, and keeps of who put the change up what KEEPS says:
# `refuses` ends 64 on an address's item and keeps a login whole,
# `no-login` keeps an address whole and no login, `restates` keeps
# each author whole under another state than was said,
# `recounts-hour`, `recounts-today` and `recounts-addressed` each
# under another count of that name than the table's, `forgets` keeps
# each author whole and no file of the state said, and
# `forgets-later` keeps a change numbered 1 whole and no file at all
# of any other. It writes where each saying's home, state and
# runtime were to go on a line of the file SEEN names, and ends 66,
# writing nothing, where one of them isn't under the folder UNDER
# names. In each of the three it leaves a file, a hidden file and a
# folder of its own, and ends 65 where any is there already, as a
# saying before it would have left it: a wipe that keeps what a
# glob misses, or a folder, is caught as one that keeps all.
printf '#!%s\n' "${BASH}" >"${work}/mycelium"
cat >>"${work}/mycelium" <<'EOF_STAND_IN'
set -euo pipefail
source='' state='' item=''
while [ $# -gt 0 ]; do
  case $1 in
    say) source=$2 ;;
    --state) state=$2 ;;
    --item) item=$2 ;;
    *) ;;
  esac
  shift
done
author=${item#*@}
keeps=${KEEPS}
hour=1 today=2 addressed=0
for given in "${HOME}" "${XDG_STATE_HOME}" "${XDG_RUNTIME_DIR}"; do
  echo "${given}" >>"${SEEN}"
  case ${given} in
    "${UNDER}"/*) ;;
    *)
      echo "${given} isn't under ${UNDER}" >&2
      exit 66
      ;;
  esac
done
for given in "${HOME}" "${XDG_STATE_HOME}" "${XDG_RUNTIME_DIR}"; do
  for mark in stood-in .stood-in stood-in.d; do
    if [ -e "${given}/${mark}" ]; then
      echo "${given} holds what a saying before this one left" >&2
      exit 65
    fi
  done
  : >"${given}/stood-in"
  : >"${given}/.stood-in"
  mkdir "${given}/stood-in.d"
  : >"${given}/stood-in.d/kept"
done
case ${KEEPS}:${author} in
  refuses:*@*)
    echo "an item's author is a login" >&2
    exit 64
    ;;
  refuses:* | no-login:*@*) keeps=whole ;;
  no-login:*) keeps=none ;;
  restates:*)
    keeps=whole
    state=quiet
    ;;
  recounts-hour:*)
    keeps=whole
    hour=3
    ;;
  recounts-today:*)
    keeps=whole
    today=3
    ;;
  recounts-addressed:*)
    keeps=whole
    addressed=3
    ;;
  forgets:*) keeps=whole ;;
  forgets-later:*)
    keeps=whole
    case ${item} in
      *'#1@'*) ;;
      *) exit 0 ;;
    esac
    ;;
  *) ;;
esac
kept=${XDG_STATE_HOME}/mycelium/receptors
mkdir -p "${kept}"
if [ "${KEEPS}" != forgets ]; then
  printf '{"state":"%s","counts":{"hour":%s,"today":%s,"addressed":%s}}\n' \
    "${state}" "${hour}" "${today}" "${addressed}" >"${kept}/${source}.json"
fi
case ${keeps} in
  whole) by=${author} ;;
  none) by='' ;;
  host) by=${author##*@} ;;
  name) by=${author%%@*} ;;
  longer) by=${author}x ;;
  later) by=x${author} ;;
  dotless) by=${author//./x} ;;
  *) exit 64 ;;
esac
if [ -n "${by}" ]; then
  printf '[{"change":"%s","by":"%s"}]\n' "${item%%@*}" "${by}" >"${kept}/${source}.items.json"
else
  printf '[{"change":"%s"}]\n' "${item%%@*}" >"${kept}/${source}.items.json"
fi
EOF_STAND_IN
chmod +x "${work}/mycelium"

# A line of a table: the source, the state, then the words, by tabs.
line() {
  printf '%s\t%s\treceptors\tsay\t%s\t--state\t%s\t--item\t%s\n' "$1" "$2" "$1" "$2" "$3"
}
login='someone/thing#1@Some-one7'
address='someone/thing#1@Grey.Heron@harbour.example'
line github reading "${login}" >"${work}/logins"
{
  line github reading "${login}"
  line reviews reading "${address}"
} >"${work}/both"
# The same two, the address's first.
{
  line reviews reading "${address}"
  line github reading "${login}"
} >"${work}/turned"
# One source said twice, of two changes by the one login.
second='someone/thing#2@Some-one7'
{
  line github reading "${login}"
  line github reading "${second}"
} >"${work}/twice"
elsewhere='how this script reads who wrote it'

# Runs the script on the table named, the stand-in keeping what is
# named, and keeps what it said and how it ended. The script's own
# work goes under this test's: each saying's home, state and runtime
# must have gone there, and it must hold none of it once the script
# ends, however it ended.
runs() {
  ended=0
  : >"${work}/seen"
  said=$(KEEPS=$1 SEEN=${work}/seen UNDER=${work}/given TMPDIR=${work}/given \
    "${BASH}" "${script}" "${work}/mycelium" "${work}/$2" 2>&1) || ended=$?
  while read -r went; do
    [[ ${went} == "${work}/given/"* ]] ||
      wrong+=("run on $2 keeping $1, a saying's folder was ${went}, outside what was given")
  done <"${work}/seen"
  left=$(find "${work}/given" -mindepth 1 -maxdepth 1)
  [[ -z ${left} ]] || wrong+=("run on $2 keeping $1, the script left its own behind: ${left}")
  rm -rf "${work}/given"
  mkdir "${work}/given"
}
mkdir "${work}/given"

runs whole both
[[ ${ended} == 0 ]] || wrong+=("a mycelium that keeps each author whole failed: ${said}")
folders=$(wc -l <"${work}/seen")
were=$(cat "${work}/seen")
[[ ${folders} -eq 6 ]] ||
  wrong+=("of two sayings, the stand-in wasn't run twice, with three folders each: ${were}")

for keeps in none host name longer later dotless; do
  runs "${keeps}" both
  [[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps ${keeps} of who put a change up passed")
  [[ ${said} == *"took ${address} and didn't keep who wrote it"* ]] ||
    wrong+=("kept as ${keeps}, the address's item isn't named: ${said}")
  [[ ${said} == *"${elsewhere}"* ]] ||
    wrong+=("kept as ${keeps}, an address's failure doesn't say where else to look")
done

# A login holds no `@`, so only what drops or adds to it misreads one.
for keeps in none longer later; do
  runs "${keeps}" logins
  [[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps ${keeps} of a login passed")
  [[ ${said} == *"took ${login} and didn't keep who wrote it"* ]] ||
    wrong+=("kept as ${keeps}, the login's item isn't named: ${said}")
  [[ ${said} != *"${elsewhere}"* ]] || wrong+=("a login's failure was told as an address's")
done

# The address's line passes here, so only the line that failed counts,
# whichever of the two is asked first.
for table in both turned; do
  runs no-login "${table}"
  [[ ${ended} != 0 ]] ||
    wrong+=("${table}: a mycelium that keeps no login beside an address passed")
  [[ ${said} == *"took ${login} and didn't keep who wrote it"* ]] ||
    wrong+=("${table}: beside an address kept whole, the login's item isn't named: ${said}")
  [[ ${said} != *"took ${address} and"* ]] ||
    wrong+=("${table}: an address kept whole was told as not kept: ${said}")
  [[ ${said} != *"${elsewhere}"* ]] ||
    wrong+=("${table}: a login's failure beside an address kept whole was told as the address's")
done

# A mycelium from before addresses refuses one, and keeps nothing. The
# login's saying is taken, before the refusal and after it.
for table in both turned; do
  runs refuses "${table}"
  [[ ${ended} != 0 ]] || wrong+=("${table}: a mycelium that refuses an address's item passed")
  [[ ${said} == *"ended 64 on a receptor's saying:"*"--item ${address}"* ]] ||
    wrong+=("${table}: a refused saying isn't named with how it ended: ${said}")
  [[ ${said} == *"an item's author is a login"* ]] ||
    wrong+=("${table}: what a refusing mycelium said isn't passed on: ${said}")
  [[ ${said} == *"${elsewhere}"* ]] ||
    wrong+=("${table}: a refused address's failure doesn't say where else to look")
  [[ ${said} != *"--item ${login}"* ]] ||
    wrong+=("${table}: a login's saying that was taken was told as failed: ${said}")
  [[ ${said} != *"took ${login} and"* ]] ||
    wrong+=("${table}: a login kept whole was told as not kept: ${said}")
done

runs restates logins
[[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps another state than was said passed")
[[ ${said} == *"took a receptor's saying and kept another:"*"--item ${login}"* ]] ||
  wrong+=("a saying kept under another state isn't named: ${said}")
[[ ${said} == *'"state":"quiet"'* ]] ||
  wrong+=("what was kept in place of the state said isn't shown: ${said}")

for count in hour today addressed; do
  runs "recounts-${count}" logins
  [[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps another ${count} than the table's passed")
  [[ ${said} == *"took a receptor's saying and kept another:"*"--item ${login}"* ]] ||
    wrong+=("a saying kept under another ${count} isn't named: ${said}")
  [[ ${said} == *'"state":"reading","counts":{'*"\"${count}\":3"* ]] ||
    wrong+=("what was kept in place of the ${count} isn't shown: ${said}")
done

runs forgets logins
[[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps no file of the state said passed")
[[ ${said} == *"took a receptor's saying and kept another:"*"--item ${login}"* ]] ||
  wrong+=("a saying of which no file was kept isn't named: ${said}")
[[ ${said} == *"it kept no "*"/state/mycelium/receptors/github.json"* ]] ||
  wrong+=("that no file was kept isn't said: ${said}")

# A second saying of a source, kept in no file, is told so. The
# first saying's files would stand in for it, of the same source,
# state and login, were they still there; the stand-in's marks end a
# saying in a folder left unwiped before this is reached, in every
# case of two lines.
runs forgets-later twice
[[ ${ended} != 0 ]] || wrong+=("a second saying of a source, kept in no file, passed")
[[ ${said} == *"took a receptor's saying and kept another:"*"--item ${second}"* ]] ||
  wrong+=("a second saying of a source, kept in no file, isn't named: ${said}")
[[ ${said} == *"it kept no "*"/state/mycelium/receptors/github.json"* ]] ||
  wrong+=("that no file was kept of a source's second saying isn't said: ${said}")
[[ ${said} != *"--item ${login}"* ]] ||
  wrong+=("a source's first saying, kept whole, was told as failed: ${said}")

runs whole twice
[[ ${ended} == 0 ]] || wrong+=("a mycelium that keeps a source's two sayings whole failed: ${said}")

# A last line that ends in no newline is a saying all the same.
unended=$(line github reading "${login}")
printf '%s' "${unended}" >"${work}/unended"
runs whole unended
[[ ${ended} == 0 ]] || wrong+=("a table whose last line ends in no newline failed: ${said}")
folders=$(wc -l <"${work}/seen")
[[ ${folders} -eq 3 ]] ||
  wrong+=("a table's last line that ends in no newline wasn't asked: ${said}")
runs none unended
[[ ${ended} != 0 ]] ||
  wrong+=("an unended last line of which nothing is kept of who wrote it passed")
[[ ${said} == *"took ${login} and didn't keep who wrote it"* ]] ||
  wrong+=("an unended last line's item isn't named: ${said}")
# So is one that follows a line that ends: the first passing must not
# pass for the table.
{
  line reviews reading "${address}"
  printf '%s' "${unended}"
} >"${work}/unended-last"
runs whole unended-last
[[ ${ended} == 0 ]] || wrong+=("a table of two whose last line is unended failed: ${said}")
folders=$(wc -l <"${work}/seen")
[[ ${folders} -eq 6 ]] ||
  wrong+=("the unended last line of a table of two wasn't asked: ${said}")

: >"${work}/empty"
runs whole empty
[[ ${ended} != 0 ]] || wrong+=("a table that asks nothing passed")
[[ ${said} == *"no receptor's saying was given"* ]] ||
  wrong+=("a table that asks nothing failed for another reason: ${said}")

# No exit of the script's own names this end: the shell ends it.
runs whole missing
[[ ${ended} != 0 ]] || wrong+=("a table that isn't there passed")
[[ ${said} != *"no receptor's saying was given"* && ${said} != *"Move core's mycelium lock"* ]] ||
  wrong+=("a table that isn't there ended by an exit the script names: ${said}")
[[ ${said} == *"${work}/missing: No such file or directory"* ]] ||
  wrong+=("a table that isn't there isn't named by the shell that ended it: ${said}")

# The stand-in's own marks, which every case above leans on. Run in
# three empty folders it leaves each of its three marks in each; run
# in three of which one holds a mark, it ends 65, whichever mark and
# whichever folder; run with any one of the three outside the folder
# it is told, it ends 66 and writes nothing, in that one or the rest.
stands() {
  ended=0
  KEEPS=whole SEEN=/dev/null UNDER=${work}/trip HOME=$1 \
    XDG_STATE_HOME=$2 XDG_RUNTIME_DIR=$3 \
    "${work}/mycelium" receptors say github --state reading --item "${login}" \
    >/dev/null 2>&1 || ended=$?
}
inside=("${work}/trip/home" "${work}/trip/state" "${work}/trip/runtime")
laid() {
  rm -rf "${work}/trip"
  mkdir -p "${work}/trip/home" "${work}/trip/state" "${work}/trip/runtime"
}
laid
stands "${inside[@]}"
[[ ${ended} == 0 ]] || wrong+=("the stand-in, run in three empty folders, ended ${ended}")
for mark in stood-in .stood-in stood-in.d; do
  for folder in home state runtime; do
    [[ -e ${work}/trip/${folder}/${mark} ]] ||
      wrong+=("the stand-in left no ${mark} in the ${folder} it ran in")
    laid
    mkdir "${work}/trip/${folder}/${mark}"
    stands "${inside[@]}"
    [[ ${ended} == 65 ]] ||
      wrong+=("the stand-in ran in a ${folder} holding ${mark}: it ended ${ended}")
    laid
    stands "${inside[@]}"
  done
done
mkdir "${work}/elsewhere"
for outside in 0 1 2; do
  laid
  given=("${inside[@]}")
  given[outside]=${work}/elsewhere
  stands "${given[@]}"
  [[ ${ended} == 66 ]] ||
    wrong+=("the stand-in ran with ${inside[outside]} outside the folder it was told: ${ended}")
  left=$(find "${work}/trip" -mindepth 2)
  strayed=$(find "${work}/elsewhere" -mindepth 1)
  [[ -z ${left}${strayed} ]] ||
    wrong+=("the stand-in wrote before it judged where its folders were: ${left} ${strayed}")
done

if [[ ${#wrong[@]} -gt 0 ]]; then
  printf 'FAIL: %s\n' "${wrong[@]}" >&2
  exit 1
fi
