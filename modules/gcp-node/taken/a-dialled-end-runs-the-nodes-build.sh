# shellcheck shell=bash
# The system's mycelium (mycelium-as-taken.sh, $1), which every link
# dialled into a made machine's node runs, run as it ships, with errexit,
# nounset and pipefail, runs the build the take's link leads to, the
# stand-in $2, with the words it was given, for the account owning the
# links alone, once the take has committed, through a chain of links as
# well, and beside a mycelium.started left alone, which only a commit or
# a point-back cut off leaves (KP0L6A 4dca3e10), saying the mark alone
# to the journal; and the image's own, with those words
# and ending as it ends, where the links' folder is missing, under a
# folder the caller can't enter or another account's ($4, a folder in the
# store), where no link is kept, where the take is on trial (mycelium.was,
# of either kind, beside it), even one landing while
# it reads the link, where a point-back moves the link while it is read,
# where the hand's file stands, a regular file of its
# folder's owner's, where the link leads nowhere, inside the store or
# out, outside the store, to a store path holding no mycelium ($3), one
# whose mycelium can't be run ($5) or is a folder ($6), or to one that
# runs this program again ($7), once and no more, saying why to the
# journal, each run one line, where the take is on trial, the link moved
# or leads nowhere or the build runs this again, and nothing where no
# link is kept, states that last, as a committed take is, asked once a
# minute by each far end (VTE40Q 280d817a); the hand's file is said
# once as it comes and once as it goes, two dials at once saying it
# once, and a line the journal won't take is said by the next dial
# (HBZALA 1d6a15de; 1OGSE7 da928d57); and it runs on where the journal
# can't be told (KP0L6A
# 626fe12b, 15278c21, 713dc23b; 1OGSE7 d26a3343, f0bfdb9e, 0849ba20; PUR3W9
# 0d4cf6b3). Whichever it runs finds itself, links resolved, first on its
# PATH, or a served end would end each minute (KP0L6A 95e7a873): each
# stand-in says so when it doesn't, save that while a take is on trial,
# mycelium.was beside its link, or its link moves, the image's own finds
# the link's build first, so its end ends and redials onto the take once
# it commits (1OGSE7 e9f5e09d); where no link is kept, a link a take lays
# while it runs comes first, so its end ends and redials onto the first
# take (KP0L6A 4db70067), even one laid after the link's second read,
# and so does one laid where the link named a store path the store
# lacked, as a swapped boot disk's carried state leaves it, saying so
# to the journal (KP0L6A c96960c0, 34eed4bc), though one laid where the
# link led nowhere else doesn't; a mycelium.started
# left alone changes none of these (1OGSE7 c46d9ffa). For another
# account, links missing or another's, it runs the build root published
# ($published, as the account $publisher writes it, with a line end or
# none), its folder first
# on its PATH, and the image's own where nothing is published, where the
# hand's file stands, where the published file is a link or another
# account's, empty, or names a build outside the store, a path below one,
# a store path holding no mycelium, one that can't be run or is a
# folder, or one that runs this program again (KP0L6A 7db217c1; HBZALA
# 0cadda98), saying so on stderr where it can't be read, as a fence may
# refuse it, or its first line names no mycelium save one that runs
# this again (1OGSE7 1246d28c, HBZALA 77a56e66), running on where stderr
# is closed (1OGSE7 63e9a8ef); and root, the test's own account given
# as root ($root), runs the image's own whatever root
# published. A hand's file or a published file of root's isn't laid
# here, since the test can't make one, nor a published folder owned
# apart from its file.
set -o errexit
set -o nounset
set -o pipefail

source=$1
taken=$2
bare=$3
theirs=$4
unrunnable=$5
folder=$6
again=$7
here=${PWD}
fail() {
  echo "the system's mycelium $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

cat >own <<STAND_IN
#!${BASH}
[[ -z "\${LAY-}" ]] || ln -sfn -- "\${LAY}" "${here}/links/mycelium"
first=\$(command -v mycelium) && [[ "\$(readlink -f -- "\${first}")" == "\$(readlink -f -- "\$0")" ]] || printf 'not first on its PATH: '
printf 'own'
printf ' [%s]' "\$@"
printf '\n'
exit \${ENDS:-0}
STAND_IN
chmod 0755 own
cat >say <<STAND_IN
#!${BASH}
printf '%s\\n' "\$*" >>"${here}/journal"
STAND_IN
cat >broken <<STAND_IN
#!${BASH}
echo "the journal is closed" >&2
exit 1
STAND_IN
chmod 0755 say broken
mkdir -p outside/bin links closed/links own-bin
cp own own-bin/mycelium
sed 's/^printf .own.$/printf outside/' own >outside/bin/mycelium
chmod 0755 outside/bin/mycelium
words=(--realm work ssh --from 'two words')

# The program as writeShellApplication ships it, given the image's own,
# the hand's file, what says to the journal and, for the stand-in that
# runs it again, itself; what else a case sets, links= and the words
# follow. A run that never ends is ended after 20 s.
run=(env -i PATH="${PATH}" own="${here}/own-bin/mycelium" under="${source}" hand="${here}/hand/own-end"
  published="${here}/published/build" publisher="$(id -u)" root=0 say="${here}/say")
shipped=(timeout 20 "${BASH}" -o errexit -o nounset -o pipefail "${source}")
ranOwn='own [--realm] [work] [ssh] [--from] [two words]'
ranTaken='taken [--realm] [work] [ssh] [--from] [two words]'
ranOwnToMove="not first on its PATH: ${ranOwn}"
point() { ln -sfn -- "$1" links/mycelium; }
expect() {
  local said
  said=$("${run[@]}" "${@:4}" links="$1" "${shipped[@]}" "${words[@]}" 2>&1) || fail "ends in error $2" "${said}"
  [[ "${said}" == "$3" ]] || fail "runs other than it should $2" "${said}"
}
# A run that says why says it once, the journal cleared first so a line
# an earlier case wrote passes for none (1OGSE7 da928d57): the line
# wanted, then what expect takes.
loudly() {
  local line=$1 said
  shift
  : >journal
  expect "$@"
  said=$(<journal)
  [[ "${said}" == "-t mycelium-as-taken -- ${line}" ]] || fail "says other than the one line to the journal $2" "${said}"
}
# A run of a state that lasts says nothing to the journal, since each
# far end asks once a minute (VTE40Q 280d817a).
quietly() {
  : >journal
  expect "$@"
  [[ ! -s journal ]] || fail "says to the journal $2" "$(<journal)"
}

expect "${here}/missing" "with no links' folder" "${ranOwn}"
quietly "${here}/links" "with no link kept" "${ranOwn}"
# The first take laying its link while the end runs: the link's build
# now first on its PATH, so the end ends and redials onto it.
expect "${here}/links" "where the first take lays its link as it runs" "${ranOwnToMove}" LAY="${taken}"
rm links/mycelium
point "${taken}"
quietly "${here}/links" "for the account owning the links" "${ranTaken}"
# The hand's file is said once as it comes and once as it goes, since a
# fenced session may lay it (HBZALA 1d6a15de); a line the journal won't
# take is said by the next dial.
mkdir hand
: >hand/own-end
came="a dialled end runs the image's own: the hand's file ${here}/hand/own-end stands, so every one does until it goes"
went="the hand's file ${here}/hand/own-end is gone, so a dialled end runs the take where one has committed"
expect "${here}/links" "where the hand's file comes and the journal can't be told" "${ranOwn}" say="${here}/broken"
loudly "${came}" "${here}/links" "where the hand's file comes" "${ranOwn}"
quietly "${here}/links" "where the hand's file stands, once said" "${ranOwn}"
rm hand/own-end
expect "${here}/links" "where the hand's file goes and the journal can't be told" "${ranTaken}" say="${here}/broken"
loudly "${went}" "${here}/links" "where the hand's file goes" "${ranTaken}"
quietly "${here}/links" "once the hand's file's going is said" "${ranTaken}"
# Two dials at once as the file comes say it once.
: >hand/own-end
: >journal
"${run[@]}" links="${here}/links" "${shipped[@]}" "${words[@]}" >/dev/null 2>&1 &
one=$!
"${run[@]}" links="${here}/links" "${shipped[@]}" "${words[@]}" >/dev/null 2>&1 &
two=$!
wait "${one}" || fail "ends in error where two dial as the hand's file comes"
wait "${two}" || fail "ends in error where two dial as the hand's file comes"
said=$(<journal)
[[ "${said}" == "-t mycelium-as-taken -- ${came}" ]] || fail "says other than once that the hand's file came, for two dials" "${said}"
rm hand/own-end
loudly "${went}" "${here}/links" "where the hand's file goes after two dials" "${ranTaken}"
: >hand/laid
ln -s -- "${here}/hand/laid" hand/own-end
expect "${here}/links" "where the hand's file is a link" "${ranTaken}"
rm hand/own-end hand/laid
expect "${theirs}" "where another account owns the links" "${ranOwn}"
mkdir published
expect "${theirs}" "for another account, where the published folder is empty" "${ranOwn}"
printf '%s\n' "${taken}" >published/build
expect "${theirs}" "for another account, where root published the take's build" "${ranTaken}"
expect "${here}/missing" "for another account with no links' folder, where root published the take's build" "${ranTaken}"
me=$(id -u)
expect "${theirs}" "for root, where root published the take's build" "${ranOwn}" root="${me}"
: >hand/own-end
expect "${theirs}" "for another account, where the hand's file stands" "${ranOwn}"
rm hand/own-end
expect "${theirs}" "for another account, where another account than the publisher wrote the published file" "${ranOwn}" publisher=0
mv published/build published/kept
ln -s -- "${here}/published/kept" published/build
expect "${theirs}" "for another account, where the published file is a link" "${ranOwn}"
rm published/build published/kept
: >published/build
expect "${theirs}" "for another account, where the published file is empty" "${ranOwn}"
# One it can't read, as a fence refuses it, or whose words name no
# mycelium, says so and runs the image's own (1OGSE7 1246d28c, HBZALA
# 77a56e66); one naming a build that runs this again says nothing, as
# that build runs it.
said="mycelium: no mycelium to run came of the node's take in ${here}/published/build, so this is the image's own"
printf '%s\n' "${taken}" >published/build
chmod 0000 published/build
[[ ! -r published/build ]] || fail "reads a file of mode 0000, so the case proves nothing"
expect "${theirs}" "for another account, where the published file can't be read" "${said}"$'\n'"${ranOwn}"
# Saying so where stderr is closed fails, which stops nothing: the
# image's own runs all the same (1OGSE7 63e9a8ef).
closed="for another account, where the published file can't be read and stderr is closed"
ran=$("${run[@]}" links="${theirs}" "${shipped[@]}" "${words[@]}" 2>&-) || fail "ends in error ${closed}" "${ran}"
[[ "${ran}" == "${ranOwn}" ]] || fail "runs other than it should ${closed}" "${ran}"
chmod 0644 published/build
# A first line with no words names no build, so it says nothing.
printf '\n' >published/build
expect "${theirs}" "for another account, where the published file holds a line with no words" "${ranOwn}"
# The same with no line end: read, not unreadable, so nothing is said
# (1OGSE7 da928d57); and the take's build with no line end is run.
printf '  ' >published/build
expect "${theirs}" "for another account, where the published file holds blanks with no line end" "${ranOwn}"
printf '%s' "${taken}" >published/build
expect "${theirs}" "for another account, where root published the take's build with no line end" "${ranTaken}"
for wrong in "${here}/outside" "${taken}/bin" "${bare}" "${unrunnable}" "${folder}"; do
  printf '%s\n' "${wrong}" >published/build
  expect "${theirs}" "for another account, where the published file names ${wrong}" "${said}"$'\n'"${ranOwn}"
done
printf '%s\n' "${again}" >published/build
expect "${theirs}" "for another account, where the published file names ${again}" "${ranOwn}"
rm published/build
ln -s -- "${taken}" closed/links/mycelium
chmod 0 closed
expect "${here}/closed/links" "where the links sit under a folder the caller can't enter" "${ranOwn}"
chmod 0700 closed
: >links/mycelium.was
loudly "a dialled end runs the image's own: the take is on trial" "${here}/links" "where the take is on trial, mycelium.was beside it" "${ranOwnToMove}"
expect "${here}/links" "where the take is on trial and the journal can't be told" "${ranOwnToMove}" say="${here}/broken"
rm links/mycelium.was
ln -s -- "${here}/gone" links/mycelium.was
expect "${here}/links" "where the take is on trial, mycelium.was a link to nothing beside it" "${ranOwnToMove}"
rm links/mycelium.was
lone="a dialled end runs the take's ${taken}, a mycelium.started left alone beside it, as a commit or a point-back cut off leaves it"
: >links/mycelium.started
loudly "${lone}" "${here}/links" "where mycelium.started is left alone beside it" "${ranTaken}"
rm links/mycelium.started
ln -s -- "${here}/gone" links/mycelium.started
loudly "${lone}" "${here}/links" "where mycelium.started is a link to nothing left alone beside it" "${ranTaken}"
rm links/mycelium.started
: >links/mycelium.started
rm links/mycelium
quietly "${here}/links" "where no link is kept, a mycelium.started left alone beside it" "${ranOwn}"
expect "${here}/links" "where the first take lays its link as it runs, a mycelium.started left alone beside it" "${ranOwnToMove}" LAY="${taken}"
rm links/mycelium
nowhere="a dialled end runs the image's own: the take's link leads to no mycelium in the store"
point "${bare}"
loudly "${nowhere}" "${here}/links" "where the link leads to a store path holding no mycelium, a mycelium.started left alone beside it" "${ranOwn}"
point "${here}/outside"
loudly "${nowhere}" "${here}/links" "where the link leads outside the store, a mycelium.started left alone beside it" "${ranOwn}"
point "${taken}"
: >links/mycelium.was
rm links/mycelium
expect "${here}/links" "where the take is on trial and no link is kept" "${ranOwn}"
point "${taken}"
rm links/mycelium.started links/mycelium.was
# A take landing while the link is read: mycelium.was laid and the link
# moved to the build on trial before it is resolved (node-starts.sh).
mkdir race
real=$(command -v realpath)
cat >race/realpath <<STAND_IN
#!${BASH}
: >"${here}/links/mycelium.was"
ln -sfn -- "${taken}" "${here}/links/mycelium"
exec "${real}" "\$@"
STAND_IN
chmod 0755 race/realpath
point "${here}/outside"
expect "${here}/links" "where a take lands between reading its link and its marks" "${ranOwnToMove}" PATH="${here}/race:${PATH}"
rm -f links/mycelium.was
# A point-back landing while the link is read: the link moved back from
# the build that failed its trial, and then both marks removed, once the
# trial's link is resolved (node-starts.sh).
mkdir back
cat >back/realpath <<STAND_IN
#!${BASH}
"${real}" "\$@" || exit
[[ ! -e "${here}/back/done" ]] || exit 0
: >"${here}/back/done"
ln -sfn -- "${here}/outside" "${here}/links/mycelium"
rm -f -- "${here}/links/mycelium.was" "${here}/links/mycelium.started"
STAND_IN
chmod 0755 back/realpath
point "${taken}"
: >links/mycelium.was
: >links/mycelium.started
loudly "a dialled end runs the image's own: the take's link moved while it was read" "${here}/links" "where a point-back lands between reading its link and its marks" "${ranOwnToMove}" PATH="${here}/back:${PATH}"
# A point-back landing after the link's second read: the marks, read
# between the two, already said the take is on trial, so the build that
# failed it is never run (1OGSE7 e9f5e09d).
mkdir late
cat >late/realpath <<STAND_IN
#!${BASH}
"${real}" "\$@" || exit
[[ -e "${here}/late/once" ]] || { : >"${here}/late/once"; exit 0; }
ln -sfn -- "${here}/outside" "${here}/links/mycelium"
rm -f -- "${here}/links/mycelium.was" "${here}/links/mycelium.started"
STAND_IN
chmod 0755 late/realpath
point "${taken}"
: >links/mycelium.was
: >links/mycelium.started
expect "${here}/links" "where a point-back lands after its link's second read" "${ranOwnToMove}" PATH="${here}/late:${PATH}"
rm -f links/mycelium.was links/mycelium.started
# The first take laying its link after the link's second read: no link
# was kept at the first, so the link's build comes first all the same.
rm links/mycelium
mkdir first
cat >first/realpath <<STAND_IN
#!${BASH}
status=0
"${real}" "\$@" || status=\$?
[[ -e "${here}/first/once" ]] || { : >"${here}/first/once"; exit "\${status}"; }
ln -sfn -- "${taken}" "${here}/links/mycelium"
exit "\${status}"
STAND_IN
chmod 0755 first/realpath
quietly "${here}/links" "where the first take lays its link after its second read" "${ranOwnToMove}" PATH="${here}/first:${PATH}"
point "${taken}"
ln -s -- "${taken}" links/inner
point "${here}/links/inner"
expect "${here}/links" "through a chain of links" "${ranTaken}"
point "${bare}"
expect "${here}/links" "where the link leads to a store path holding no mycelium" "${ranOwn}"
point "${unrunnable}"
expect "${here}/links" "where the link leads to a store path whose mycelium can't be run" "${ranOwn}"
point "${folder}"
expect "${here}/links" "where the link leads to a store path whose mycelium is a folder" "${ranOwn}"
point "${again}"
loudly "a dialled end runs the image's own: the build it followed runs this again" "${here}/links" "where the link leads to a build that runs it again" "${ranOwn}"
point "${here}/outside"
expect "${here}/links" "where the link leads outside the store" "${ranOwn}"
point "${here}/gone"
loudly "${nowhere}" "${here}/links" "where the link leads nowhere" "${ranOwn}"
point "${here}/gone"
expect "${here}/links" "where a take lays a link where one led nowhere" "${ranOwn}" LAY="${taken}"
gone=/nix/store/00000000000000000000000000000000-gone
lacked="a dialled end runs the image's own: the take's link names ${gone}, which the store lacks, so it comes first"
point "${gone}"
loudly "${lacked}" "${here}/links" "where the link leads nowhere in the store" "${ranOwn}"
point "${gone}"
expect "${here}/links" "where a take lays a link where one named a store path the store lacked" "${ranOwnToMove}" LAY="${taken}"
point "${gone}/bin"
expect "${here}/links" "where a take lays a link where one named below a store path the store lacked" "${ranOwnToMove}" LAY="${taken}"

status=0
"${run[@]}" links="${here}/missing" ENDS=3 "${shipped[@]}" >/dev/null 2>&1 || status=$?
[[ "${status}" == 3 ]] || fail "ends other than the image's own does" "${status}"
