# shellcheck shell=bash
# The take's publisher (mycelium-taken-publish.sh, $1), run as it ships,
# with errexit, nounset and pipefail, over stand-ins for root's nix,
# systemctl and the processes' folder, writes the build a committed
# take's link leads to ($2, a mycelium in the store), through a chain of
# links as well, whole and 0644 into the published file, saying so to
# the journal, and writes it only on a change, once root reads it valid
# in the store and not content-addressed, signed under the take's key,
# the file the node's unit's main process runs and has run its time
# (HBZALA 38f0e344). It takes the file away, saying in one line which
# reading failed, said once as it comes and not again while it stands,
# where no link is kept, the take is on trial (mycelium.was, of either kind, beside its link, with a
# start counted, mycelium.started, or not), though not beside a
# mycelium.started left alone, which only a commit or a point-back cut
# off leaves (KP0L6A 4dca3e10); where the link moves while it is read,
# ending in error; where the link is gone or leads outside the store, to
# a store path holding no mycelium ($3), or to one whose mycelium can't
# be run ($5); and where the build isn't valid in root's store, is
# content-addressed (HBZALA e512defb), bears no signature under the
# key, the node's unit can't be read or runs no process beside any
# file but the take's own build, runs another
# file, or has run the build a minute short with no build published;
# though through a trial it
# keeps the file where it holds the build mycelium.was names, the one
# the node committed last (KP0L6A 9015f4d8), and through a build's
# first ten minutes whatever build the file holds, the same begun
# again or the one before a take ($7, another mycelium in the store),
# saying so once, but nothing that is no mycelium in the store that
# can be run, a folder among them ($6), and nothing once another
# reading of the take fails inside those minutes (SKSS47 258d1ef6). It
# looks a second time after its pause, so a take landing or committing
# during the first look is published by the same run; it runs on where
# the journal can't be told, saying the line at the next run that can,
# and takes away a staged copy a failed run left (KP0L6A 7db217c1;
# HBZALA 0cadda98; 1OGSE7 fe91bc62, 87942442).
set -o errexit
set -o nounset
set -o pipefail

source=$1
taken=$2
bare=$3
unrunnable=$5
folder=$6
other=$7
here=${PWD}
key=take-key-1:c3RhbmQtaW4=
fail() {
  echo "the take's publisher $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

cat >say <<STAND_IN
#!${BASH}
printf '%s\\n' "\$*" >>"${here}/journal"
STAND_IN
cat >broken <<STAND_IN
#!${BASH}
exit 1
STAND_IN
# Root's nix: a path is valid where ./valid names it, its info as nix
# writes it, with a ca where ./ca names it, and signed under the key
# where ./signed names it and the key and one signature are asked for.
cat >nix <<STAND_IN
#!${BASH}
path=\${!#}
case " \$* " in
  *" path-info --json -- "*)
    grep -q -x -F -- "\${path}" "${here}/valid" || exit 1
    ca=null
    ! grep -q -x -F -- "\${path}" "${here}/ca" || ca='"fixed:r:sha256:0p9ma6mnmxqx5ajgmyqbgfpvmlqv8wmj5jkr7j5pnhx4jjhkd4cz"'
    printf '{"%s":{"ca":%s,"signatures":[]}}\n' "\${path}" "\${ca}"
    ;;
  *" store verify --no-contents --sigs-needed 1 --option trusted-public-keys ${key} -- "*)
    grep -q -x -F -- "\${path}" "${here}/signed" ;;
  *) exit 2 ;;
esac
STAND_IN
# systemctl: what ./unit holds, asked of the node's account's manager
# for its unit alone, and an error where ./unit isn't there.
cat >systemctl <<STAND_IN
#!${BASH}
[[ " \$* " == *" --user --machine=mycelium@ show --timestamp=unix --property=MainPID,ExecMainStartTimestamp -- mycelium-node.service "* ]] || exit 2
cat -- "${here}/unit"
STAND_IN
chmod 0755 say broken nix systemctl
mkdir -p links published outside/bin proc
cp "${taken}/bin/mycelium" outside/bin/mycelium
: >journal
printf '%s\n' "${taken}" "${bare}" "${unrunnable}" "${other}" >valid
: >ca
printf '%s\n' "${taken}" "${bare}" "${unrunnable}" "${other}" >signed

# The node's unit runs $1 (a file), begun $2 seconds ago, as process 42.
runs() {
  local now
  now=$(date +%s)
  printf 'MainPID=42\nExecMainStartTimestamp=@%s\n' "$((now - $2))" >unit
  mkdir -p proc/42
  ln -sfn -- "$1" proc/42/exe
}
runs "${taken}/bin/mycelium" 700
# Root's nix reads the build as content-addressed.
addressed() { printf '%s\n' "${taken}" >ca; }

run=(env -i PATH="${PATH}" links="${here}/links" published="${here}/published/build" look=0
  say="${here}/say" nix="${here}/nix" systemctl="${here}/systemctl" account=mycelium
  unit=mycelium-node.service proc="${here}/proc" key="${key}" settle=600)
shipped=(timeout 20 "${BASH}" -o errexit -o nounset -o pipefail "${source}")
point() { ln -sfn -- "$1" links/mycelium; }
publishes() {
  local said holds mode staged
  said=$("${run[@]}" "${@:3}" "${shipped[@]}" 2>&1) || fail "ends in error $2" "${said}"
  if [[ -z "$1" ]]; then
    [[ ! -e published/build && ! -L published/build ]] || fail "leaves a build published $2"
  else
    [[ -f published/build && ! -L published/build ]] || fail "publishes nothing $2"
    holds=$(cat published/build)
    [[ "${holds}" == "$1" ]] || fail "publishes other than it should $2" "${holds}"
    mode=$(stat -c %a published/build)
    [[ "${mode}" == 644 ]] || fail "publishes a file of another mode $2" "${mode}"
  fi
  staged=$(find published -name 'staged.*')
  [[ -z "${staged}" ]] || fail "leaves a staged file $2"
}
journaled() {
  local last
  last=$(tail -n 1 journal)
  [[ "${last}" == "-t mycelium-taken-publish -- $1" ]] || fail "says other than it should to the journal $2" "${last}"
}
withdrawn() {
  journaled "publishes no build, so every account runs the image's own: $1" "$2"
}
# Takes the file away, saying $1 once, for a reading that fails ($2).
refuses() {
  local before said
  point "${taken}"
  publishes "${taken}" "before ${2}"
  "${@:3}"
  publishes "" "${2}"
  withdrawn "$1" "${2}"
  before=$(wc -l <journal)
  publishes "" "a second time ${2}"
  said=$(wc -l <journal)
  [[ "${said}" == "${before}" ]] || fail "says its reason again ${2}"
}

publishes "" "with no link kept"
withdrawn "the take's link leads to no mycelium in the store" "with no link kept"
before=$(wc -l <journal)
publishes "" "a second time with no link kept"
said=$(wc -l <journal)
[[ "${said}" == "${before}" ]] || fail "says its reason again with no link kept"
point "${taken}"
publishes "${taken}" "where the take has committed"
journaled "publishes ${taken} for every account but root" "where it publishes"
touch -d '2000-01-01' published/build
before=$(wc -l <journal)
publishes "${taken}" "a second time"
written=$(stat -c %Y published/build)
touched=$(date -d '2000-01-01' +%s)
[[ "${written}" == "${touched}" ]] || fail "writes the file again where nothing changed"
said=$(wc -l <journal)
[[ "${said}" == "${before}" ]] || fail "says something where nothing changed"
point "${bare}"
: >links/mycelium.was
publishes "" "while the take is on trial, mycelium.was beside it"
withdrawn "the take is on trial" "while the take is on trial"
rm links/mycelium.was
ln -s -- "${here}/gone" links/mycelium.was
publishes "" "while the take is on trial, mycelium.was a link to nothing beside it"
rm links/mycelium.was
: >links/mycelium.started
publishes "" "where the link leads to a store path holding no mycelium, a mycelium.started left alone beside it"
withdrawn "the take's link leads to no mycelium in the store" "where a mycelium.started is left alone beside no mycelium"
point "${taken}"
publishes "${taken}" "where the take has committed, a mycelium.started left alone beside it"
journaled "publishes ${taken} for every account but root" "where a mycelium.started is left alone"
: >links/mycelium.was
point "${bare}"
publishes "" "while the take is on trial with a start counted, mycelium.was and mycelium.started beside it"
rm links/mycelium.was
point "${taken}"
rm links/mycelium.started
publishes "${taken}" "where the take commits after its trial"
# A take on trial keeps published the build its node committed last,
# which mycelium.was names and the file holds, so a seat isn't set back
# past it to the image's own, saying so once (KP0L6A 9015f4d8).
ln -s -- "${taken}" links/mycelium.was
point "${bare}"
publishes "${taken}" "while the take is on trial, mycelium.was naming the build published"
journaled "keeps ${taken}, the build its node committed last, published while the take is on trial" "while the take is on trial beside the build published"
before=$(wc -l <journal)
: >links/mycelium.started
publishes "${taken}" "while the take is on trial with a start counted, mycelium.was naming the build published"
said=$(wc -l <journal)
[[ "${said}" == "${before}" ]] || fail "says again that it keeps the build through a trial"
rm links/mycelium.was links/mycelium.started
point "${taken}"
publishes "${taken}" "where the take points back to the build published"
# Where mycelium.was names another build than the file holds, the trial
# publishes nothing.
ln -s -- "${bare}" links/mycelium.was
publishes "" "while the take is on trial, mycelium.was naming another build than the one published"
withdrawn "the take is on trial" "while the take is on trial beside another build"
rm links/mycelium.was
publishes "${taken}" "where the take commits after a trial beside another build"
# A take landing while the link is read: the link moved to another build
# once the first read is done.
mkdir race
real=$(command -v realpath)
cat >race/realpath <<STAND_IN
#!${BASH}
"${real}" "\$@" || exit
[[ ! -e "${here}/race/done" ]] || exit 0
: >"${here}/race/done"
ln -sfn -- "${bare}" "${here}/links/mycelium"
STAND_IN
chmod 0755 race/realpath
point "${unrunnable}"
status=0
"${run[@]}" PATH="${here}/race:${PATH}" "${shipped[@]}" >/dev/null 2>&1 || status=$?
[[ "${status}" != 0 ]] || fail "ends well where the link moves while it is read"
[[ ! -e published/build ]] || fail "leaves a build published where the link moves while it is read"
withdrawn "the take's link moved while it was read" "where the link moves while it is read"
point "${taken}"
ln -s -- "${taken}" links/inner
point "${here}/links/inner"
publishes "${taken}" "through a chain of links"
for wrong in "${bare}" "${unrunnable}" "${here}/outside" "${here}/gone"; do
  point "${taken}"
  publishes "${taken}" "before the link leads to ${wrong}"
  point "${wrong}"
  publishes "" "where the link leads to ${wrong}"
  withdrawn "the take's link leads to no mycelium in the store" "where the link leads to ${wrong}"
done
rm links/mycelium
publishes "" "where the link is gone"
# Root's own readings, each failing alone.
refuses "${taken} isn't valid in root's store" "where the build isn't valid in root's store" \
  sed -i "\\|^${taken}\$|d" valid
printf '%s\n' "${taken}" >>valid
refuses "${taken} is content-addressed, so no signature vouches for it" "where the build is content-addressed" \
  addressed
: >ca
refuses "${taken} bears no signature under the take's key" "where the build bears no signature under the key" \
  sed -i "\\|^${taken}\$|d" signed
printf '%s\n' "${taken}" >>signed
# Where the node's unit runs no process root can read, as between two
# runs of it, the file stays where it holds the take's own build, said
# once, so the ten minutes after have a build to keep; any other
# build, and no file, is left none.
unread() { rm unit; }
idle() { sed -i 's/^MainPID=42$/MainPID=0/' unit; }
between="root can't read the process the node's unit runs now"
for gap in unread idle; do
  point "${taken}"
  runs "${taken}/bin/mycelium" 700
  publishes "${taken}" "before the node's unit is ${gap}"
  "${gap}"
  publishes "${taken}" "where the node's unit is ${gap} beside the take's own build"
  journaled "keeps ${taken} published while ${between}" "where the node's unit is ${gap} beside the take's own build"
  before=$(wc -l <journal)
  publishes "${taken}" "a second time where the node's unit is ${gap}"
  said=$(wc -l <journal)
  [[ "${said}" == "${before}" ]] || fail "says again that it keeps the build where the node's unit is ${gap}"
  for wrong in "" "${other}"; do
    rm -f published/build
    [[ -z "${wrong}" ]] || printf '%s\n' "${wrong}" >published/build
    publishes "" "where the node's unit is ${gap} beside ${wrong:-no file}"
    withdrawn "${between}" "where the node's unit is ${gap} beside ${wrong:-no file}"
  done
  runs "${taken}/bin/mycelium" 700
done
refuses "the node's unit runs another file than ${taken}" "where the node's unit runs another file" \
  runs "${here}/outside/bin/mycelium" 700
runs "${taken}/bin/mycelium" 700
refuses "the node's unit runs another file than ${taken}" "where the node's process is gone" \
  rm proc/42/exe
# A build that hasn't run its time is published by no run: where the
# file holds nothing, or what is no mycelium in the store that can be
# run, none is left.
settling="the node's unit has run ${taken} under 600 s"
for wrong in "" "${bare}" "${unrunnable}" "${folder}" "${here}/outside"; do
  point "${taken}"
  runs "${taken}/bin/mycelium" 700
  publishes "${taken}" "before the build has run nine minutes beside ${wrong:-no file}"
  rm published/build
  [[ -z "${wrong}" ]] || printf '%s\n' "${wrong}" >published/build
  runs "${taken}/bin/mycelium" 540
  publishes "" "where the build has run nine minutes beside ${wrong:-no file}"
  withdrawn "${settling}" "where the build has run nine minutes beside ${wrong:-no file}"
  before=$(wc -l <journal)
  publishes "" "a second time where the build has run nine minutes beside ${wrong:-no file}"
  said=$(wc -l <journal)
  [[ "${said}" == "${before}" ]] || fail "says its reason again where the build has run nine minutes"
done
runs "${taken}/bin/mycelium" 601
publishes "${taken}" "once the node's unit has run the build its time"
journaled "publishes ${taken} for every account but root" "once the build has run its time"
# The build the file holds stays through another's first ten minutes,
# said once: the same build begun again, and the one before a take
# that committed, until that take has run its time.
runs "${taken}/bin/mycelium" 540
publishes "${taken}" "where the build published began again nine minutes ago"
journaled "keeps ${taken} published while ${settling}" "where the build published began again"
before=$(wc -l <journal)
publishes "${taken}" "a second time where the build published began again"
said=$(wc -l <journal)
[[ "${said}" == "${before}" ]] || fail "says again that it keeps the build that began again"
point "${other}"
runs "${other}/bin/mycelium" 540
publishes "${taken}" "where a take committed nine minutes ago"
journaled "keeps ${taken} published while the node's unit has run ${other} under 600 s" "where a take committed nine minutes ago"
# Root's other readings of the take hold inside those ten minutes as
# after them: each failing alone takes away the build the file holds.
addressed_other() { printf '%s\n' "${other}" >ca; }
inside() {
  point "${other}"
  runs "${other}/bin/mycelium" 540
  printf '%s\n' "${taken}" >published/build
  chmod 0644 published/build
  publishes "${taken}" "before, nine minutes after a take, ${2}"
  "${@:3}"
  publishes "" "where, nine minutes after a take, ${2}"
  withdrawn "$1" "where, nine minutes after a take, ${2}"
}
inside "${other} isn't valid in root's store" "the build isn't valid in root's store" \
  sed -i "\\|^${other}\$|d" valid
printf '%s\n' "${other}" >>valid
inside "${other} is content-addressed, so no signature vouches for it" "the build is content-addressed" \
  addressed_other
: >ca
inside "${other} bears no signature under the take's key" "the build bears no signature under the key" \
  sed -i "\\|^${other}\$|d" signed
printf '%s\n' "${other}" >>signed
inside "the node's unit runs another file than ${other}" "the node's unit runs another file" \
  runs "${here}/outside/bin/mycelium" 540
inside "the take is on trial" "another take is on trial" \
  ln -s -- "${other}" links/mycelium.was
rm links/mycelium.was
point "${other}"
runs "${other}/bin/mycelium" 601
publishes "${other}" "once the take that committed has run its time"
journaled "publishes ${other} for every account but root" "once the take that committed has run its time"
point "${taken}"
runs "${taken}/bin/mycelium" 601
publishes "${taken}" "where the node is back on the build before"
# The journal refusing a line: published all the same, and the line said
# by the next run the journal takes.
point "${bare}"
before=$(wc -l <journal)
publishes "" "where the journal can't be told" say="${here}/broken"
publishes "" "once the journal can be told again"
said=$(wc -l <journal)
[[ "${said}" == $((before + 1)) ]] || fail "doesn't say once, by the next run, a line the journal refused"
withdrawn "the take's link leads to no mycelium in the store" "once the journal can be told again"
point "${taken}"
before=$(wc -l <journal)
publishes "${taken}" "where the journal can't be told" say="${here}/broken"
publishes "${taken}" "once the journal can be told"
said=$(wc -l <journal)
[[ "${said}" == $((before + 1)) ]] || fail "doesn't say once, by the next run, a build it published while the journal refused"
journaled "publishes ${taken} for every account but root" "once the journal can be told"
# A staged copy a failed run left is taken away by the next, which
# publishes checks for (1OGSE7 87942442).
: >published/staged.left
publishes "${taken}" "where a failed run left a staged copy"
# A take landing while the first look runs: the link moves to another
# build in the pause between the looks.
mkdir -p later
cat >later/sleep <<STAND_IN
#!${BASH}
ln -sfn -- "${bare}" "${here}/links/mycelium"
STAND_IN
chmod 0755 later/sleep
publishes "" "where the take moves between its looks" PATH="${here}/later:${PATH}"
# A take committing between the looks: on trial at the first, so it
# publishes nothing, and committed at the second, so it is published by
# the same run (1OGSE7 87942442).
point "${taken}"
: >links/mycelium.was
mkdir -p commits
cat >commits/sleep <<STAND_IN
#!${BASH}
rm -f -- "${here}/links/mycelium.was"
STAND_IN
chmod 0755 commits/sleep
publishes "${taken}" "where the take commits between its looks" PATH="${here}/commits:${PATH}"
