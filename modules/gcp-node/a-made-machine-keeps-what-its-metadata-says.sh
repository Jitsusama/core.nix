# shellcheck shell=bash # run by the check with nixpkgs' bash.
# The check that a made machine keeps what its metadata says, once, as
# the node reads it (node-said.sh, checks.nix). Given node-said as
# node-said.nix builds it, over a stand-in metadata server
# (metadata-stands-in.sh), a stand-in for the drop to worker that
# answers for the machine's pi-carry (setpriv-stands-in.sh) and a
# declaration of no agents, the locale the machine gives its units,
# node-said built over a system that declares otherwise, and node-said
# built giving the pi-carry three seconds, it keeps what that server
# says, as root does at boot, over metadata of each kind and over
# folders kept before, and beside it the one line the pi-carry says its
# arrival takes; all of it in that locale, whose [a-z] takes in more
# than a to z.
set -euo pipefail

keeps=${1:?node-said}
# node-said as it is built over a system that declares otherwise, as a
# machine switched in place to a newer system runs it.
following=${3:?node-said over a system that declares otherwise}
# node-said as it is built giving the machine's pi-carry three seconds
# to say what its arrival takes.
hurried=${4:?node-said giving the pi-carry three seconds}
# As LANG, which is how the machine gives it its units, from its
# locale.conf, so what node-said runs is in it too unless it says
# otherwise, as it does for itself alone.
unset LC_ALL LC_COLLATE LC_CTYPE
export LANG=${2:?the locale the machine gives its units}
work=$(mktemp -d)
fail() {
  printf 'a-made-machine-keeps-what-its-metadata-says: %s\n' "$1" >&2
  exit 1
}
# Without it in force, as when the archive is missing, the shapes below
# would be tried only in C's order, where every guard already holds. It's
# in force when ö is one letter, not C's two bytes; and it tries the
# guards only while its [a-z] takes in ö, as glibc's en_US.UTF-8 does by
# its collation, and would no longer were glibc to make ranges ASCII.
accented=ö
((${#accented} == 1)) || fail "the machine's locale, ${LANG}, isn't in force"
[[ ${accented} =~ ^[a-z]$ ]] ||
  fail "under ${LANG}, [a-z] no longer takes in ö, so nothing here tries the C guards"

# With roomKept given, the metadata's room-kept says it.
# asked NAME FROM [REALM [END [CARRIES [STARTS]]]]: node-said run over
# metadata naming FROM as the maker, or naming none when FROM is "-",
# REALM, else work, as the realm, END, else a plain one, as the end,
# CARRIES, else none, as what it carries, and STARTS, where given, as
# whether it starts carried sessions, keeping into the folder NAME; what
# it says in says and how it ended in ended. The room's pi-carry, asked
# what its arrival takes, prints takesSaid's bytes where given, else
# carrySays and a line's end, ends as takesEnds says where given, with
# takesStays given never answers, with takesDeaf given never answers
# and stays through a TERM, and with takesLingers given leaves a
# process holding its output, and with takesMeanwhile given lays a
# file in what's kept while it is asked, as a room's bar does; with
# only given, node-said is asked by that word. Its lock is lockAt where
# given, else a file of this test's. A run is given a minute and a half,
# far past every limit of
# its own, and what it says is kept in a file, so one whose limits
# broke fails here, whatever it left running, rather than holding the
# build.
carrySays='{"takes":1,"roomTrees":false,"standsIn":true}'
asked() {
  local answers=${work}/metadata-$1
  rm -rf -- "${answers}"
  mkdir -p "${answers}/attributes"
  [[ $# -lt 6 ]] || printf '%s' "$6" >"${answers}/attributes/mycelium-starts-carried"
  printf '%s' "${3-work}" >"${answers}/attributes/mycelium-realm"
  printf '%s' made-gcp-machine-a >"${answers}/name"
  printf '%s' "${4-2026-11-23T04:00:00Z}" >"${answers}/attributes/mycelium-leaves-at"
  [[ $2 == - ]] || printf '%s' "$2" >"${answers}/attributes/mycelium-from"
  printf '%s' "${5-none}" >"${answers}/attributes/mycelium-carries"
  [[ -z ${roomKept+said} ]] || printf '%s' "${roomKept}" >"${answers}/attributes/room-kept"
  printf '%s' "${takesSaid-${carrySays}$'\n'}" >"${answers}/pi-carry-takes"
  [[ -z ${takesEnds+said} ]] || printf '%s' "${takesEnds}" >"${answers}/pi-carry-ends"
  [[ -z ${takesStays+said} ]] || : >"${answers}/pi-carry-stays"
  [[ -z ${takesDeaf+said} ]] || : >"${answers}/pi-carry-deaf"
  [[ -z ${takesMeanwhile+said} ]] || : >"${answers}/pi-carry-meanwhile"
  [[ -z ${takesLingers+said} ]] || : >"${answers}/pi-carry-lingers"
  : >"${work}/restarted"
  set +e
  answers=${answers} said=${work}/$1 said_lock=${lockAt-${work}/node-said.lock} \
    restarted=${work}/restarted \
    timeout -k 5 90 "${keeps}" ${only:+"${only}"} >"${work}/says" 2>&1
  ended=$?
  set -e
  says=$(<"${work}/says")
}
# again TIMES WHEN: the run before started the node again TIMES times,
# by the lines its stand-in wrote.
again() {
  local times
  times=$(wc -l <"${work}/restarted")
  ((times == $1)) || fail "node-said $2 started the node again ${times} times, not $1: ${says}"
}

asked told home
((ended == 0)) || fail "node-said refused the maker home: ${says}"
again 0 "keeping what it was first told"
# The six asks are exactly these words, in this order, so each reads no
# .curlrc and has a limit on each try and on all of them, no flag of any
# spelling added undoes either, and no word is split or joined; a change
# to how node-said asks changes these lines too. It asks through no
# proxy, and the server is the one node-said.nix names, by its address,
# so a program asking another is seen.
ask=(-q --noproxy '*' -fsS --max-time 30 --retry 20 --retry-max-time 120 --retry-all-errors --retry-delay 3)
ask+=(-H 'Metadata-Flavor: Google')
instance=http://169.254.169.254/computeMetadata/v1/instance
asksMeant=()
for path in attributes/mycelium-realm name attributes/mycelium-from \
  attributes/mycelium-leaves-at attributes/mycelium-carries attributes/; do
  asksMeant+=("$(printf '%q ' "${ask[@]}" "${instance}/${path}")")
done
mapfile -t asks <"${work}/metadata-told.asked"
((${#asks[@]} == ${#asksMeant[@]})) ||
  fail "node-said asked the metadata other than six times: $(printf '%s\n' "${asks[@]}")"
for i in "${!asksMeant[@]}"; do
  [[ ${asks[i]} == "${asksMeant[i]}" ]] ||
    fail "node-said asked the metadata other than with its limits: ${asks[i]}"
done
[[ $(<"${work}/told/from") == home && $(<"${work}/told/realm") == work ]] ||
  fail "node-said kept other than the maker and realm the metadata names"
# A machine said to take no carries declares none; the person's, said
# to take them, declares it takes them; any other word keeps nothing.
took=$(jq '.takes_carries // false' "${work}/told/declared.json")
[[ ${took} == false ]] || fail "node-said declared carries for a machine said to take none"
asked carried home work 2026-11-23T04:00:00Z takes
((ended == 0)) || fail "node-said refused a machine that takes carries: ${says}"
took=$(jq '.takes_carries' "${work}/carried/declared.json")
[[ ${took} == true ]] || fail "node-said didn't declare carries for the person's machine"
# Beside the declaration it keeps what the room's pi-carry says its
# arrival takes, asked of it and written nowhere here, as the one line
# mycelium reads strictly: a plain file of root's, read alone, holding
# that line and its end and nothing else.
for folder in told carried; do
  [[ -f ${work}/${folder}/takes && ! -L ${work}/${folder}/takes ]] ||
    fail "node-said kept no plain takes beside the declaration"
  mode=$(stat -c %a "${work}/${folder}/takes")
  [[ ${mode} == 444 ]] ||
    fail "node-said kept takes other than for reading alone: ${mode}"
  bytes=$(od -An -c "${work}/${folder}/takes")
  [[ ${bytes//[$' \n']/} == "${carrySays}"'\n' ]] ||
    fail "node-said kept takes other than the one line the room's pi-carry said: ${bytes}"
done
# The pi-carry is asked once a run, as worker, the account a room's
# sessions run as, in its groups and never to gain a right again, with
# nothing of root's environment, by exactly these words: the room's own
# pi-carry, by its store path, and `takes` alone.
drop=(--reuid=worker --regid=worker --init-groups --no-new-privs -- env -i
  HOME=/home/worker USER=worker LOGNAME=worker PATH=/run/current-system/sw/bin)
dropMeant=$(printf '%q ' "${drop[@]}")
mapfile -t drops <"${work}/metadata-carried.dropped"
[[ ${#drops[@]} == 1 && ${drops[0]} == "${dropMeant}"/nix/store/*-pi-carry/bin/pi-carry' takes ' ]] ||
  fail "node-said asked the room's pi-carry other than once, as worker, what it takes: $(printf '%s\n' "${drops[@]}")"
# node-said holds its lock while it asks, a file open to no account
# but its own, so none but root takes it on a machine, and hands it
# to nothing worker runs: a process of worker's that held it, or kept
# it open, would hold every later run at its start.
[[ $(<"${work}/metadata-carried.lock") == held ]] ||
  fail "node-said asked the room's pi-carry holding no lock: $(<"${work}/metadata-carried.lock")"
mode=$(stat -c %a "${work}/node-said.lock")
[[ ${mode} == 600 ]] ||
  fail "node-said made its lock open to more than its own account: ${mode}"
[[ -s ${work}/metadata-carried.handed ]] ||
  fail "the stand-in for the drop to worker kept no list of what it was handed open"
! grep -qxF -- "${work}/node-said.lock" "${work}/metadata-carried.handed" ||
  fail "node-said handed the pi-carry it asks as worker its lock"
# A lock that can't be opened ends the run, nothing asked or kept.
lockAt=${work}/no-folder/node-said.lock asked unlocked home
((ended == 1)) && [[ ! -e ${work}/unlocked && ! -e ${work}/metadata-unlocked.dropped ]] ||
  fail "node-said went on with a lock it couldn't open (${ended}): ${says}"
[[ ${says} == "node-said: its lock, ${work}/no-folder/node-said.lock, could not be opened, so nothing is changed" ]] ||
  fail "node-said didn't say its lock couldn't be opened: ${says}"
# What that pi-carry prints is taken only as exactly one line and its
# end, of 400 bytes at most, printable ASCII alone, that is one JSON
# object, since a session of worker's can reach a process of worker's.
# One that fails, never answers or prints anything else keeps the line
# said before any pi-carry was asked, and the run says why.
unasked='{"takes":1,"roomTrees":true}'
# untaken WHAT WHY [BYTES]: a first boot over a pi-carry printing BYTES,
# or one WHAT says of the words before the call, keeps that line,
# saying WHY.
untaken() {
  rm -rf -- "${work}/untaken"
  if (($# > 2)); then
    takesSaid=$3 asked untaken home
  else
    asked untaken home
  fi
  ((ended == 0)) || fail "node-said refused a machine whose pi-carry $1: ${says}"
  [[ $(<"${work}/untaken/takes") == "${unasked}" ]] ||
    fail "node-said kept, of a pi-carry that $1, other than the line said before one was asked: $(<"${work}/untaken/takes")"
  [[ ${says} == *"node-said: pi-carry takes $2, so what it takes is kept as the line said before it was asked, ${unasked}"* ]] ||
    fail "node-said didn't say why it took no line of a pi-carry that $1: ${says}"
}
unlined='printed other than one line and its end'
untaken 'printed nothing' "${unlined}" ''
untaken 'printed a line with no end' "${unlined}" "${carrySays}"
untaken 'printed two lines' "${unlined}" "${carrySays}"$'\n'"${carrySays}"$'\n'
untaken 'printed a line and a blank one' "${unlined}" "${carrySays}"$'\n\n'
filling=$(printf 'k%.0s' {1..393})
untaken 'printed a line of 401 bytes' 'printed a line past 400 bytes' "{\"k\":\"${filling}\"}"$'\n'
unplain='printed other than printable ASCII between braces'
untaken 'printed an accented letter' "${unplain}" '{"k":"ö"}'$'\n'
untaken 'ended its line as Windows ends one' "${unplain}" "${carrySays}"$'\r\n'
untaken 'printed a list' "${unplain}" '[1]'$'\n'
unread='printed no one JSON object'
untaken 'printed braces around no JSON' "${unread}" '{nope}'$'\n'
untaken 'printed two objects on its line' "${unread}" '{} {}'$'\n'
takesEnds=3 untaken 'said its line and failed' 'ended 3'
keeps=${hurried} takesStays=yes untaken 'never answered' 'ended 124'
# One that stays through the TERM its time's end sends is killed five
# seconds on, so it holds the run, and the lock, no longer.
keeps=${hurried} takesDeaf=yes untaken 'never answered and heard no TERM' 'ended 137'
# A pi-carry that said its line and ended well, leaving a process that
# holds its output open, holds the run no longer than its own time and
# a few seconds, and its line is taken; and none of what a pi-carry
# says on stderr is said on.
rm -rf -- "${work}/untaken"
keeps=${hurried} takesLingers=yes asked untaken home
((ended == 0)) && [[ $(<"${work}/untaken/takes") == "${carrySays}" ]] ||
  fail "node-said took no line of a pi-carry that left a process holding its output (${ended}): ${says}"
[[ ${says} != *'a word of its own on stderr'* ]] ||
  fail "node-said said on what the room's pi-carry said on stderr: ${says}"
# A line of 400 bytes is taken as it was printed.
rm -rf -- "${work}/untaken"
takesSaid="{\"k\":\"${filling:1}\"}"$'\n' asked untaken home
((ended == 0)) && [[ $(<"${work}/untaken/takes") == "{\"k\":\"${filling:1}\"}" ]] ||
  fail "node-said took no line of 400 bytes of the room's pi-carry (${ended}): ${says}"
# A machine made without mycelium-starts-carried, as every one was,
# starts no carried session at any level, and keeps no list of names.
# The word is counted by its path, so one written false or null under
# any of the three levels the stand-in declares counts (1OGSE7 e07071b4).
started=$(jq -c '[paths | select(.[-1] == "starts_carried")]' "${work}/told/declared.json")
[[ ${started} == '[]' ]] || fail "node-said declared carried starts for a machine made without the word: ${started}"
[[ ! -e ${work}/told/names ]] || fail "node-said kept the metadata's list of names"
# Said as true, it's declared of the whole machine, where mycelium reads
# it, and nowhere else, and asked once more, by name; any other word
# says nothing.
asked starting home work 2026-11-23T04:00:00Z takes true
((ended == 0)) || fail "node-said refused a machine that starts carried sessions: ${says}"
[[ ${says} != *'mycelium-starts-carried is not'* ]] || fail "node-said said the word true starts nothing: ${says}"
started=$(jq -c '[.starts_carried, ([paths | select(.[-1] == "starts_carried")] | length)]' "${work}/starting/declared.json")
[[ ${started} == '[true,1]' ]] || fail "node-said declared carried starts as ${started}, not of the whole machine alone"
mapfile -t asks <"${work}/metadata-starting.asked"
[[ ${#asks[@]} == 7 && ${asks[6]} == "$(printf '%q ' "${ask[@]}" "${instance}/attributes/mycelium-starts-carried")" ]] ||
  fail "node-said asked for the word other than once, with its limits: $(printf '%s\n' "${asks[@]}")"
# A line's end after the word is read past, as $(<file) reads it; any
# other trailing byte, a carriage return among them, is not.
asked ending home work 2026-11-23T04:00:00Z takes $'true\n'
started=$(jq -c '[.starts_carried, ([paths | select(.[-1] == "starts_carried")] | length)]' "${work}/ending/declared.json")
[[ ${started} == '[true,1]' ]] ||
  fail "node-said declared no carried start for the word true and a line's end: ${says}"
for word in '' yes 'true ' TRUE 1 $'true\r'; do
  asked unstarting home work 2026-11-23T04:00:00Z takes "${word}"
  ((ended == 0)) || fail "node-said refused a machine whose word is '${word}': ${says}"
  [[ ${says} == *'node-said: mycelium-starts-carried is not "true", so no carried session starts here'* ]] ||
    fail "node-said didn't say the word '${word}' starts nothing: ${says}"
  started=$(jq -c '[paths | select(.[-1] == "starts_carried")]' "${work}/unstarting/declared.json")
  [[ ${started} == '[]' ]] || fail "node-said declared carried starts for the word '${word}': ${started}"
  rm -rf -- "${work}/unstarting"
done
for word in '' yes 'takes ' TAKES; do
  asked uncarried home work 2026-11-23T04:00:00Z "${word}"
  ((ended == 1)) || fail "node-said kept carries said as '${word}'"
  [[ ${says} == *'no carries are named in the metadata'* ]] ||
    fail "node-said's refusal of carries said as '${word}' wasn't said: ${says}"
  [[ ! -e ${work}/uncarried ]] || fail "node-said kept a folder over carries said as '${word}'"
done
# What the first boot kept stays: run again over it, the metadata since
# naming another maker, node-said keeps nothing new and asks only for
# the end again, as a kept machine's may be put off.
asked told else
((ended == 0)) || fail "node-said over what it kept refused: ${says}"
[[ $(<"${work}/told/from") == home ]] ||
  fail "node-said over what it kept kept the metadata again"
mapfile -t asks <"${work}/metadata-told.asked"
asksAgain=("${asksMeant[@]}" "${asksMeant[3]}")
((${#asks[@]} == ${#asksAgain[@]})) || fail "node-said over what it kept asked the metadata again"
[[ ${asks[6]} == "${asksAgain[6]}" ]] ||
  fail "node-said over what it kept asked other than for its end: ${asks[6]}"
# An end put off in the metadata since is taken over what was kept, in
# the declaration too, the maker and realm kept as they were; one sooner,
# or not in the provider's shape, is never taken.
asked later home
asked later else other 2026-11-24T04:00:00Z
((ended == 0)) || fail "node-said over an end put off refused: ${says}"
again 1 "over an end put off"
[[ $(<"${work}/later/leaves-at") == 2026-11-24T04:00:00Z ]] ||
  fail "node-said over what it kept didn't take an end put off"
declaredEnd=$(jq -r .leaves_at "${work}/later/declared.json")
[[ ${declaredEnd} == 2026-11-24T04:00:00Z ]] ||
  fail "node-said took an end put off but declared the one kept"
[[ $(<"${work}/later/from") == home && $(<"${work}/later/realm") == work ]] ||
  fail "node-said over an end put off kept the metadata's maker or realm"
mode=$(stat -c %a "${work}/later/takes")
[[ $(<"${work}/later/takes") == "${carrySays}" && ${mode} == 444 ]] ||
  fail "node-said over an end put off lost what the arrival takes"
for sooner in 2026-11-23T05:00:00Z 2026-11-31T04:00:00Z '9999-12-31T00:00:00Z --x'; do
  asked later home work "${sooner}"
  ((ended == 0)) || fail "node-said over an end of ${sooner} refused: ${says}"
  [[ $(<"${work}/later/leaves-at") == 2026-11-24T04:00:00Z ]] ||
    fail "node-said over what it kept took the end ${sooner}"
done
# An end put off to none, a machine kept until its release, declares no
# leave time, and is never given one again. It is the person keeping
# the machine (keep.sh), so root's room-kept mark is laid too, saying
# so, and the declaration says kept.
asked later home work none
((ended == 0)) || fail "node-said over an end of none refused: ${says}"
[[ $(<"${work}/later/leaves-at") == none ]] ||
  fail "node-said over what it kept didn't take an end of none"
jq -e 'has("leaves_at") | not' "${work}/later/declared.json" >/dev/null ||
  fail "node-said took an end of none but declared a leave time"
[[ -f ${work}/room-kept && $(<"${work}/room-kept") == $'laid as the person kept it until its release\nthe-persons-own' ]] ||
  fail "node-said over an end put off to none laid no room-kept saying the person kept it"
jq -e '.kept == true' "${work}/later/declared.json" >/dev/null ||
  fail "node-said over an end put off to none didn't declare the machine kept"
rm "${work}/room-kept"
asked later home work 2026-11-25T04:00:00Z
[[ $(<"${work}/later/leaves-at") == none ]] ||
  fail "node-said gave a machine kept with none the end 2026-11-25T04:00:00Z"
# Made with none, as a room or the person's machine is, it declares none.
asked madenone home work none takes
((ended == 0)) || fail "node-said over a first end of none refused: ${says}"
jq -e 'has("leaves_at") | not' "${work}/madenone/declared.json" >/dev/null ||
  fail "node-said made with an end of none declared a leave time"
# What's kept follows the system: run over it by a node-said whose system
# declares otherwise, as a room switched in place runs it, the newer
# declaration is laid with the end, the carries and the carried starts
# kept beside it, the maker and realm as kept and nothing left beside;
# run again it lays nothing; and back on the older system, as a room
# stepped back runs it, the older declaration is laid again.
asked follows home work 2026-11-23T04:00:00Z takes true
((ended == 0)) || fail "node-said over a machine to follow refused: ${says}"
keeps=${following} asked follows else other 2026-11-23T04:00:00Z none
((ended == 0)) || fail "node-said over a system that declares otherwise refused: ${says}"
[[ ${says} == *'node-said: the declaration follows the system, laid anew from'* ]] ||
  fail "node-said over a system that declares otherwise didn't say it laid it: ${says}"
again 1 "over a system that declares otherwise"
laidAnew=$(jq -c . "${work}/follows/declared.json")
newer='{"agents":[],"fence":{"strict":{},"fence":{},"none":{}},"system":"later","leaves_at":"2026-11-23T04:00:00Z","takes_carries":true,"starts_carried":true}'
[[ ${laidAnew} == "${newer}" ]] ||
  fail "node-said over a system that declares otherwise kept other than its declaration with what was kept: ${laidAnew}"
[[ $(<"${work}/follows/from") == home && $(<"${work}/follows/realm") == work ]] ||
  fail "node-said following the system kept the metadata's maker or realm"
mode=$(stat -c %a "${work}/follows/declared.json")
[[ ${mode} == 444 ]] || fail "node-said laid the declaration it follows open to write: ${mode}"
keeps=${following} asked follows home
((ended == 0)) && [[ ${says} != *'follows the system'* ]] ||
  fail "node-said laid again a declaration that already followed the system (${ended}): ${says}"
asked follows home
((ended == 0)) || fail "node-said back on the older system refused: ${says}"
laidBack=$(jq -c . "${work}/follows/declared.json")
older='{"agents":[],"fence":{"strict":{},"fence":{},"none":{}},"leaves_at":"2026-11-23T04:00:00Z","takes_carries":true,"starts_carried":true}'
[[ ${laidBack} == "${older}" ]] ||
  fail "node-said back on the older system kept other than its declaration: ${laidBack}"
# A folder a boot kept before node-said wrote takes holds none: a later
# run lays it once, saying so and starting no node for it alone.
rm -f "${work}/follows/takes"
asked follows home
((ended == 0)) || fail "node-said over a folder kept with no takes refused: ${says}"
[[ ${says} == *"follows/takes laid, since the boot that kept"* && ${says} != *'follows the system'* && ${says} != *'started again'* ]] ||
  fail "node-said over a folder kept with no takes didn't say it laid takes alone: ${says}"
again 0 "laying takes alone"
# A folder an older image kept with no end, or with no carries, is left
# as kept, said so, and the run ends well rather than keeping the node
# down: neither the end's ask nor the declaration's laying reads the
# file that isn't there.
for lacks in leaves-at carries; do
  asked "older-${lacks}" home
  rm -f "${work}/older-${lacks}/${lacks}"
  asked "older-${lacks}" home work 2026-11-25T04:00:00Z
  ((ended == 0)) || fail "node-said over a folder kept with no ${lacks} refused: ${says}"
  [[ ${says} == *'keeps no end or carries, so its declaration stays as kept'* ]] ||
    fail "node-said over a folder kept with no ${lacks} didn't say it stays as kept: ${says}"
done
takesMode=$(stat -c %a "${work}/follows/takes")
[[ $(<"${work}/follows/takes") == "${carrySays}" && ${takesMode} == 444 ]] ||
  fail "node-said laid takes other than the pi-carry's one line, for reading alone (${takesMode})"
laidWithTakes=$(jq -c . "${work}/follows/declared.json")
[[ ${laidWithTakes} == "${older}" ]] ||
  fail "node-said laying takes moved the declaration: ${laidWithTakes}"
# What's kept follows the machine's pi-carry too: a later run over a
# line it no longer says, as when the machine was laid a harness that
# says more, lays the line it says now, saying so, moving no
# declaration and starting no node; over the line it still says it lays
# nothing; and one that fails then lays the line said before any was
# asked. What was laid in the kept folder while the pi-carry was asked,
# as a machine's maker lays its carried starts under no lock of
# node-said's, is kept: the folder is copied only once the pi-carry has
# answered.
more='{"takes":1,"roomTrees":true,"more":true}'
takesMeanwhile=yes takesSaid=${more}$'\n' asked follows home
((ended == 0)) || fail "node-said over a pi-carry that says more refused: ${says}"
[[ -e ${work}/follows/meanwhile ]] ||
  fail "node-said laid its line over what was laid in the kept folder while it asked the pi-carry"
rm -f -- "${work}/follows/meanwhile"
[[ ${says} == *"follows/takes laid again, now saying ${more}"* && ${says} != *'follows the system'* && ${says} != *'started again'* ]] ||
  fail "node-said over a pi-carry that says more didn't say it laid takes alone: ${says}"
takesMode=$(stat -c %a "${work}/follows/takes")
[[ $(<"${work}/follows/takes") == "${more}" && ${takesMode} == 444 ]] ||
  fail "node-said kept the line before over a pi-carry that says more, or one open to write (${takesMode}): $(<"${work}/follows/takes")"
laidWithTakes=$(jq -c . "${work}/follows/declared.json")
[[ ${laidWithTakes} == "${older}" ]] ||
  fail "node-said laying takes again moved the declaration: ${laidWithTakes}"
takesSaid=${more}$'\n' asked follows home
((ended == 0)) && [[ ${says} != *'takes laid'* ]] ||
  fail "node-said laid again the line the machine's pi-carry still says (${ended}): ${says}"
takesEnds=70 asked follows home
((ended == 0)) && [[ $(<"${work}/follows/takes") == "${unasked}" ]] ||
  fail "node-said over a pi-carry that failed kept other than the line said before one was asked (${ended}): ${says}"
[[ ${says} == *'node-said: pi-carry takes ended 70, so'* && ${says} == *"follows/takes laid again, now saying ${unasked}"* ]] ||
  fail "node-said over a pi-carry that failed didn't say why it laid the line said before: ${says}"
# Asked for the line alone, by the word `takes`, it lays the line the
# pi-carry says now over what's kept and does nothing else: it asks the
# metadata nothing, lays no declaration though its system declares
# otherwise, and starts no node. Over the line it still says it lays
# nothing; before anything is kept it keeps nothing and says so; and
# any other word is refused, with nothing asked or kept.
mapfile -t asks <"${work}/metadata-follows.asked"
asksBefore=${#asks[@]}
keeps=${following} only=takes asked follows else shop 2026-11-24T04:00:00Z none
((ended == 0)) || fail "node-said asked for the line alone refused: ${says}"
[[ $(<"${work}/follows/takes") == "${carrySays}" && ${says} == *"follows/takes laid again, now saying ${carrySays}"* ]] ||
  fail "node-said asked for the line alone didn't lay what the machine's pi-carry says now: ${says}"
takesMode=$(stat -c %a "${work}/follows/takes")
[[ ${takesMode} == 444 ]] || fail "node-said asked for the line alone laid it open to write: ${takesMode}"
mapfile -t asks <"${work}/metadata-follows.asked"
((${#asks[@]} == asksBefore)) ||
  fail "node-said asked for the line alone asked the metadata: ${asks[*]:asksBefore}"
laidWithTakes=$(jq -c . "${work}/follows/declared.json")
[[ ${laidWithTakes} == "${older}" && ${says} != *'follows the system'* && ${says} != *'started again'* ]] ||
  fail "node-said asked for the line alone laid a declaration or started the node: ${says}"
[[ $(<"${work}/follows/leaves-at") == 2026-11-23T04:00:00Z && $(<"${work}/follows/from") == home ]] ||
  fail "node-said asked for the line alone took an end or a maker of the metadata"
only=takes asked follows home
((ended == 0)) && [[ -z ${says} ]] ||
  fail "node-said asked for the line the machine's pi-carry still says laid or said something (${ended}): ${says}"
only=takes asked unkeptyet home
((ended == 0)) && [[ ! -e ${work}/unkeptyet && ! -e ${work}/metadata-unkeptyet.asked ]] ||
  fail "node-said asked for the line alone before anything was kept kept or asked something (${ended}): ${says}"
[[ ${says} == *'unkeptyet is not kept yet, so what a carry takes there is laid when it is'* ]] ||
  fail "node-said asked for the line alone before anything was kept didn't say so: ${says}"
for word in declared '' 'takes twice'; do
  read -ra words <<<"${word}"
  [[ -n ${word} ]] || words=('')
  set +e
  says=$(answers=${work}/metadata-worded said=${work}/worded "${keeps}" "${words[@]}" 2>&1)
  ended=$?
  set -e
  ((ended == 64)) && [[ ${says} == *'node-said: asked with no word, or with takes alone'* ]] ||
    fail "node-said asked by the words '${word}' didn't refuse them as asked wrongly (${ended}): ${says}"
  [[ ! -e ${work}/worded && ! -e ${work}/metadata-worded.asked && ! -e ${work}/metadata-worded.dropped ]] ||
    fail "node-said asked by the words '${word}' kept or asked something"
done
leftBeside=$(compgen -G "${work}/follows.later-*" || true)
[[ -z ${leftBeside} ]] || fail "node-said left a declaration it laid beside it: ${leftBeside}"
left=$(compgen -G "${work}/later.later-*" || true)
[[ -z ${left} ]] || fail "node-said left an end it took beside it: ${left}"
# A machine root keeps for one purpose says so by root's own mark on its
# disk, beside what's kept: room-kept, or the room's no-seats marker,
# a file, a folder or a link that names nothing. With either its
# declaration says `kept`, at its first boot and laid anew by a later
# run, which starts the node again; with neither it never says the
# word, and a later run takes away the one it said.
# marked NAME: node-said run over the folder NAME, and the word its
# declaration then says of kept, or unsaid, in word.
marked() {
  asked "$1" home
  word=$(jq -c 'if has("kept") then .kept else "unsaid" end' "${work}/$1/declared.json")
}
marked rooted
((ended == 0)) || fail "node-said over a machine with no mark refused: ${says}"
[[ ${word} == '"unsaid"' ]] || fail "node-said declared a machine with no mark of root's as kept: ${word}"
: >"${work}/room-kept"
marked rootedfirst
((ended == 0)) || fail "node-said over a machine root keeps refused: ${says}"
[[ ${word} == true ]] || fail "node-said at a first boot beside root's room-kept declared kept as ${word}"
marked rooted
((ended == 0)) && [[ ${word} == true && ${says} == *'laid anew from'* ]] ||
  fail "node-said over root's room-kept laid since didn't lay the declaration anew as kept (${ended}): ${says}"
mode=$(stat -c %a "${work}/rooted/declared.json")
[[ ${mode} == 444 ]] || fail "node-said laid a kept machine's declaration open to write: ${mode}"
marked rooted
((ended == 0)) && [[ ${word} == true && ${says} != *'laid anew from'* ]] ||
  fail "node-said laid again a declaration that already said kept (${ended}): ${says}"
rm "${work}/room-kept"
marked rooted
((ended == 0)) && [[ ${word} == '"unsaid"' && ${says} == *'laid anew from'* ]] ||
  fail "node-said went on declaring kept with root's room-kept gone (${ended}): ${says}"
mkdir "${work}/room-bar"
for marker in link folder file; do
  case ${marker} in
    link) ln -s nowhere "${work}/room-bar/no-seats" ;;
    folder) mkdir "${work}/room-bar/no-seats" ;;
    *) : >"${work}/room-bar/no-seats" ;;
  esac
  marked rooted
  ((ended == 0)) && [[ ${word} == true ]] ||
    fail "node-said beside a no-seats marker that is a ${marker} declared kept as ${word} (${ended}): ${says}"
  rm -rf "${work}/room-bar/no-seats"
  marked rooted
  ((ended == 0)) && [[ ${word} == '"unsaid"' ]] ||
    fail "node-said went on declaring kept with the no-seats ${marker} gone (${ended}): ${says}"
done
rmdir "${work}/room-bar"
# A machine its maker keeps, as gcp-provider makes the person's, is
# named so by its metadata's room-kept: at its first boot root's
# room-kept mark is laid from it, saying how and why, open to read,
# and the machine declares kept from its first record. room-kept is
# asked once more, by name, with its limits, and not kept beside the
# declaration. A mark already there, a hand's, is left as it lies,
# and node-said never takes the mark away.
roomKept=the-persons-own asked keptfirst home work none takes
((ended == 0)) || fail "node-said over a machine its maker keeps refused: ${says}"
word=$(jq -c 'if has("kept") then .kept else "unsaid" end' "${work}/keptfirst/declared.json")
[[ ${word} == true ]] || fail "node-said at the first boot of a machine its maker keeps declared kept as ${word}"
[[ -f ${work}/room-kept && $(<"${work}/room-kept") == $'laid at its making by its room-kept key\nthe-persons-own' ]] ||
  fail "node-said laid no room-kept saying how and why its maker keeps the machine"
mode=$(stat -c %a "${work}/room-kept")
[[ ${mode} == 644 ]] || fail "node-said laid root's room-kept other than open to read: ${mode}"
mapfile -t asks <"${work}/metadata-keptfirst.asked"
[[ ${#asks[@]} == 7 && ${asks[6]} == "$(printf '%q ' "${ask[@]}" "${instance}/attributes/room-kept")" ]] ||
  fail "node-said asked for room-kept other than once, with its limits: $(printf '%s\n' "${asks[@]}")"
[[ ! -e ${work}/keptfirst/kept-by ]] || fail "node-said kept the metadata's room-kept beside the declaration"
left=$(compgen -G "${work}/room-kept.staged-*" || true)
[[ -z ${left} ]] || fail "node-said left the mark it staged: ${left}"
asked keptfirst home work none takes
((ended == 0)) && [[ -f ${work}/room-kept ]] ||
  fail "node-said over a machine its maker keeps took root's room-kept away (${ended}): ${says}"
rm "${work}/room-kept"
printf '%s\n' 'a hand' >"${work}/room-kept"
roomKept=the-persons-own asked keptbyhand home work none takes
((ended == 0)) && [[ $(<"${work}/room-kept") == 'a hand' ]] ||
  fail "node-said wrote over a hand's room-kept (${ended}): ${says}"
rm "${work}/room-kept"
# Only its first line's printable ASCII is laid, 200 bytes at the most;
# a room-kept saying nothing so lays nothing, and says so.
roomKept=$'kept\tfor\x01 runs\nand more' asked keptcut home work none takes
why=$(sed -n 2p "${work}/room-kept")
((ended == 0)) && [[ ${why} == 'keptfor runs' ]] ||
  fail "node-said laid a room-kept of other than its first line's printable bytes (${ended}): ${why}"
rm "${work}/room-kept"
long=$(printf 'k%.0s' {1..250})
roomKept=${long} asked keptlong home work none takes
why=$(sed -n 2p "${work}/room-kept")
[[ ${why} == "${long:0:200}" ]] || fail "node-said laid a room-kept of other than 200 bytes: ${#why}"
rm "${work}/room-kept"
for nothing in '' $'\x01\r'; do
  roomKept=${nothing} asked keptunsaid home work none takes
  ((ended == 0)) && [[ ! -e ${work}/room-kept && ${says} == *'room-kept says nothing, so no mark is laid'* ]] ||
    fail "node-said over a room-kept saying nothing laid a mark or said nothing of it (${ended}): ${says}"
  word=$(jq -c 'if has("kept") then .kept else "unsaid" end' "${work}/keptunsaid/declared.json")
  [[ ${word} == '"unsaid"' ]] || fail "node-said over a room-kept saying nothing declared kept as ${word}"
  rm -rf -- "${work}/keptunsaid"
done
# The folder above what's kept is synced again by a later run, which
# fails saying so when it can't be. Here that folder's read is taken
# away, so sync can't open it, which binds a builder that isn't root; a
# root one, which no mode binds, is refused before it can blame node-said.
mkdir "${work}/above"
asked above/told home
((ended == 0)) || fail "node-said refused the maker home: ${says}"
chmod 100 "${work}/above"
[[ ! -r ${work}/above ]] || fail "a folder of mode 100 still reads, so this builder is root"
asked above/told home
chmod 755 "${work}/above"
((ended == 1)) || fail "node-said over what it kept didn't sync the folder above it again: ${says}"
[[ ${says} == *"above/told was kept earlier, but the folder above it is not synced"* ]] ||
  fail "node-said's failed sync over what it kept wasn't said apart: ${says}"
# So is the folder above what a first run keeps, its failure said apart
# from a failure to keep, with what's kept in place.
mkdir "${work}/unsynced"
chmod 300 "${work}/unsynced"
[[ ! -r ${work}/unsynced ]] || fail "a folder of mode 300 still reads, so this builder is root"
asked unsynced/told home
chmod 755 "${work}/unsynced"
((ended == 1)) ||
  fail "node-said didn't fail when the folder above what it kept wouldn't sync: ${says}"
[[ ${says} == *"kept in ${work}/unsynced/told, but the folder above it is not synced"* ]] ||
  fail "node-said's failed sync after keeping wasn't said apart: ${says}"
[[ $(<"${work}/unsynced/told/from") == home ]] ||
  fail "node-said's failed sync after keeping left nothing kept"
withEnd='{"agents":[],"fence":{"strict":{},"fence":{},"none":{}},"leaves_at":"2026-11-23T04:00:00Z"}'
keptDeclared=$(jq -c . "${work}/told/declared.json")
[[ ${keptDeclared} == "${withEnd}" ]] ||
  fail "node-said kept other than the declaration with its end: $(<"${work}/told/declared.json")"

# Each folder by its own number, since two makers can be as long.
made=0
for from in --machine=else '' 'home else' Home höme $'home\nelse'; do
  made=$((made + 1))
  asked "said${made}" "${from}"
  ((ended != 0)) || fail "node-said kept the maker '${from}'"
  [[ ${says} == *'no maker is named in the metadata'* ]] ||
    fail "node-said told no maker didn't say so: ${says}"
  [[ ! -e ${work}/said${made} ]] || fail "node-said kept a folder for the maker '${from}'"
  left=("${work}/said${made}".taking-*)
  [[ ! -e ${left[0]} ]] || fail "node-said left what it was taking for the maker '${from}'"
done
# A realm a flag or anything but a plain name could hide in is never kept
# either, so mending the metadata and resetting the VM mends it.
for realm in --realm=else '' 'work else' Work wörk $'work\nelse'; do
  made=$((made + 1))
  asked "said${made}" home "${realm}"
  ((ended != 0)) || fail "node-said kept the realm '${realm}'"
  [[ ${says} == *'no realm is named in the metadata'* ]] ||
    fail "node-said told no realm didn't say so: ${says}"
  [[ ! -e ${work}/said${made} ]] || fail "node-said kept a folder for the realm '${realm}'"
  left=("${work}/said${made}".taking-*)
  [[ ! -e ${left[0]} ]] || fail "node-said left what it was taking for the realm '${realm}'"
done
# An end but the one shape the provider writes, which declared.json would
# carry as when the node hands over, is never kept either, nor one of that
# shape naming no time, which mycelium wouldn't read, a 24th hour among
# them. A fifth digit of year date reads as a time, so only the shape
# refuses it, and mycelium reads no year past 9999 either.
for end in --leaves=else '' 2026-11-23 $'2026-11-23T04:00:00Z\nelse' \
  10000-01-01T00:00:00Z 2026-13-45T99:99:99Z 2026-02-30T04:00:00Z 2026-11-23T24:00:00Z \
  2026-12-31T23:59:60Z; do
  made=$((made + 1))
  asked "said${made}" home work "${end}"
  ((ended != 0)) || fail "node-said kept the end '${end}'"
  [[ ${says} == *'no end is named in the metadata'* ]] ||
    fail "node-said told no end didn't say so: ${says}"
  [[ ! -e ${work}/said${made} ]] || fail "node-said kept a folder for the end '${end}'"
  left=("${work}/said${made}".taking-*)
  [[ ! -e ${left[0]} ]] || fail "node-said left what it was taking for the end '${end}'"
done
# Metadata naming no maker at all, as a provider older than the image
# makes it, fails the asking itself, at the maker, saying which ask it
# was and curl's own code, and leaves nothing behind either.
asked unnamed -
((ended != 0)) || fail "node-said kept metadata naming no maker"
[[ ${says} == *'asking the metadata for attributes/mycelium-from failed, ending 22'* ]] ||
  fail "node-said told no maker at all didn't say which ask failed: ${says}"
mapfile -t asks <"${work}/metadata-unnamed.asked"
((${#asks[@]} == 3)) || fail "node-said asked on past the maker it was never given"
[[ ! -e ${work}/unnamed ]] || fail "node-said kept a folder for metadata naming no maker"
left=("${work}/unnamed".taking-*)
[[ ! -e ${left[0]} ]] || fail "node-said left what it was taking for metadata naming no maker"
