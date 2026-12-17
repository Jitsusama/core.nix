# shellcheck shell=bash
# Checks a mycelium: link a page hands the desktop, as the realm's map
# does, reaches the launcher's entry and is run as the entry runs it.
# xdg-open must find the entry by what it says it opens, beside a list of
# defaults a browser wrote, which names none for these links; gio, and so
# the portal, must find it only through niri's own list. The portal opens
# a link straight in its app only when exactly one is registered for the
# scheme, so the entry must be, in the profile's applications, whose
# mimeinfo.cache is written as the home's is. The entry's
# program then runs, built to ask a stand-in qs, over links like the map's
# and ones it mustn't pass on, and a second link within a few seconds of
# the first.
# usage: mycelium-links-open-in-the-launcher.sh <desktop entry> <niri's defaults>
#   <mycelium-link asking a stand-in qs> <Launcher.qml> <mycelium-link's main.rs>
#   <the launcher's Agents.qml>
set -euo pipefail

entry=$1
defaults=$2
asking_stand_in=$3
launcher=$4
link_source=$5
agents=$6
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

mkdir -p data/applications profile/share/applications config
mkdir -m 700 runtime
cp "$entry" profile/share/applications/mycelium-link.desktop
# As Home Manager writes the profile's cache.
update-desktop-database profile/share/applications
printf '[Default Applications]\nx-scheme-handler/https=browser.desktop\n' > config/mimeapps.list
cp "$defaults" config/niri-mimeapps.list

# Runs a command as the account's desktop would, with only these files to
# read.
desktop() {
  HOME=$work XDG_DATA_HOME=$work/data XDG_DATA_DIRS=$work/profile/share \
    XDG_CONFIG_HOME=$work/config \
    XDG_CONFIG_DIRS=$work/none XDG_CURRENT_DESKTOP=niri XDG_RUNTIME_DIR=$work/runtime "$@"
}

found=$(desktop xdg-mime query default x-scheme-handler/mycelium)
if [ "$found" != mycelium-link.desktop ]; then
  echo "xdg-open opens mycelium links with '$found'"
  exit 1
fi
said=$(desktop gio mime x-scheme-handler/mycelium 2>&1)
if ! grep -qxF 'Default application for “x-scheme-handler/mycelium”: mycelium-link.desktop' \
  <<< "$said" || grep -q WARNING <<< "$said"; then
  echo "gio opens mycelium links with: $said"
  exit 1
fi
# The portal counts the apps gio recommends; with none, it asks Open With
# rather than opening the link.
recommended=$(sed -n '/^Recommended applications:$/,$p' <<< "$said" | sed -n 's/^\t//p')
if [ "$recommended" != mycelium-link.desktop ]; then
  echo "the portal would offer '$recommended' for mycelium links, not mycelium-link alone: $said"
  exit 1
fi
# The entry runs the home's own build, asking the shell's qs, so it's
# checked by name; the stand-in's build below is the same program.
command=$(sed -n 's|^Exec=\(/nix/store/[^ ]*/bin/mycelium-link\) %u$|\1|p' "$entry")
if [ -z "$command" ] || [ ! -x "$command" ]; then
  runs=$(sed -n 's|^Exec=||p' "$entry")
  echo "the entry runs '$runs', not mycelium-link"
  exit 1
fi

# The stand-in qs writes down what it's asked here, each argument in
# brackets.
export ASKED=$work/asked
failed=0
# Opens a link as the entry would, the last one's time forgotten, and checks
# what it asked of qs: nothing, where it's refused.
opening() {
  rm -f asked runtime/mycelium-link.last
  # A refused link exits as it should, so its exit isn't what's checked.
  # shellcheck disable=SC2310
  desktop "$asking_stand_in" "$1" 2> /dev/null || true
  said=$(cat asked 2> /dev/null) || said=
  if [ "$said" != "$2" ]; then
    echo "'$1' asked '$said', not '$2'"
    failed=1
  fi
}
opening 'mycelium:cell/DAHTNJ' '[ipc][call][launcher][talkTo][DAHTNJ]'
opening 'MYCELIUM://cell/DAHTNJ/talk?say=hi#now' '[ipc][call][launcher][talkTo][DAHTNJ]'
# A notice's whole cell link, naming where its session runs and what in it
# the notice is about, reaches the same session by its address alone.
opening 'mycelium:cell/DAHTNJ@kestrel#notice:12' '[ipc][call][launcher][talkTo][DAHTNJ]'
opening 'mycelium:cell/DAHTNJ@kestrel/go#notice:12' '[ipc][call][launcher][goTo][DAHTNJ]'
# The map's Carry It Home, on a room's cell: its carry step asks for that
# session's row with its Carry Home under his hand, and for no carry.
opening 'mycelium:cell/DAHTNJ@kestrel/carry' '[ipc][call][launcher][carryTo][DAHTNJ]'
opening 'mycelium:cell/DAHTNJ/carry/now?to=skiff' '[ipc][call][launcher][carryTo][DAHTNJ]'
opening 'mycelium:network/repo.core-nix' '[ipc][call][launcher][network][repo.core-nix]'
# The system page's Open in the Launcher, on a machine's row.
opening 'mycelium:machine/osprey?from=system' '[ipc][call][launcher][machine][osprey]'
# A place of Agents, as a cell's page, Health and the node's cost under
# Footprint are, by the words the launcher's place reads; no other step
# under a part is one.
opening 'mycelium:cell/DAHTNJ/page' '[ipc][call][launcher][place][cell/DAHTNJ/page]'
opening 'mycelium:health' '[ipc][call][launcher][place][health]'
opening 'mycelium:footprint/node' '[ipc][call][launcher][place][footprint/node]'
opening 'mycelium:footprint/disk' ''
# The map's Start New Work from a cell: the words decoded once, the cell
# kept only as an address, each after a fixed word so neither is a flag.
opening 'mycelium:sprout?words=tidy%20the%20rows%20%26%20more&from=TERN02' \
  '[ipc][call][launcher][newWork][words:tidy the rows & more][from:TERN02]'
opening 'mycelium:sprout?words=-rf+now&from=tern02' \
  '[ipc][call][launcher][newWork][words:-rf now][from:]'
opening 'mycelium:sprout?from=TERN02' ''
opening 'mycelium:sprout?words=tidy&words=reboot' ''
# Its Start New Work Here, on a machine's drawer: the machine after a fixed
# word too, in the launcher's call naming one, and a misshaped one refused.
opening 'mycelium:sprout?words=tidy&on=osprey' \
  '[ipc][call][launcher][newWorkOn][words:tidy][from:][on:osprey]'
opening 'mycelium:sprout?words=tidy&from=TERN02&on=cloud' \
  '[ipc][call][launcher][newWorkOn][words:tidy][from:TERN02][on:cloud]'
opening 'mycelium:sprout?words=tidy&on=-h' ''
# Code's page's Open it in the launcher, on a repository's row.
opening 'mycelium:repository/github:someone/thing' \
  '[ipc][call][launcher][code][github:someone/thing]'
opening 'mycelium:repository/github:someone/thing;reboot' ''
# A live site's look, drawn whole there, on its row in For You.
opening 'mycelium:look/0175b442b5f20e43?from=home' '[ipc][call][launcher][look][0175b442b5f20e43]'
opening 'mycelium:look/-h' ''
opening 'mycelium:cell/dahtnj' ''
opening 'mycelium:cell/DAHTNJ@kes;trel' ''
opening 'mycelium:cell/-h' ''
opening 'mycelium:cell/DAH%20TNJ' ''
opening 'mycelium:cell/DAHTNJ;reboot' ''
opening 'mycelium:session/DAHTNJ' ''
opening 'https://example.com/mycelium:cell/DAHTNJ' ''

# A page's second link, right after the first, opens nothing more.
rm -f asked runtime/mycelium-link.last
desktop "$asking_stand_in" 'mycelium:cell/DAHTNJ'
desktop "$asking_stand_in" 'mycelium:network/repo.core-nix' 2> /dev/null
said=$(cat asked)
if [ "$said" != '[ipc][call][launcher][talkTo][DAHTNJ]' ]; then
  echo "two links at once asked: $said"
  failed=1
fi

# The stand-in answers any call, so each function the program calls must
# be one the launcher's IpcHandler has, taking as many arguments as the
# program passes it, as the asks above show; qs refuses any other, and the
# link opens nothing.
passes='carryTo 1
code 1
goTo 1
look 1
machine 1
network 1
newWork 2
newWorkOn 3
place 1
talkTo 1'
# Each function of the handler and how many arguments it takes.
handles=$(sed -n '/^    IpcHandler {$/,/^    }$/p' "$launcher" |
  sed -n 's/^        function \([A-Za-z]*\)(\(.*\)).*{$/\1 \2/p' |
  awk '{ name = $1; $1 = ""; print name, ($0 ~ /[^ ]/ ? split($0, each, ",") : 0) }')
calls=$(sed -n '/^    fn call(&self)/,/^    }$/p' "$link_source" | grep -oE '"[A-Za-z]+"' |
  tr -d '"' | LC_ALL=C sort -u)
# Taken apart from the test, so a failing cut isn't masked by it.
passed=$(cut -d ' ' -f 1 <<< "$passes")
if [ "$calls" != "$passed" ]; then
  echo "mycelium-link calls $calls; say here how many arguments each is passed"
  failed=1
fi
# A carry step's call only shows the act's row: what the launcher does for
# it walks there and says so, and never does the row's act, asks anything
# for it or carries, which is his own Return's on the row. No check walks a
# link to a row that offers the act, none laying a session on a second
# machine, so its source is held to the calls it makes now, by name: the
# launcher's carryTo and the two of Agents it asks, which read the rows
# served, make them, walk there and say why, each held to its own list,
# since Agents' find is the node's own ask. One more is a change to read
# here, against its list, before it lands. A call written so no name
# stands before its bracket, the node, and the names of what carries are
# refused in all three, called or handed on. goneSaid only words why a
# session isn't held, from whether any was heard: it asks and does nothing.
shown_by='carryTo carryWalk carryless concat find freshen goneSaid goTo info intoAgentsToTell
inUse join landed linked map name of reached steadyId String toldGone toldThat typedShown'
walked_by='carryServed carryWalk cellWalk footName heldAt named toUpperCase'
told_by='carryless of'
carries='\?\.\(|\]\(|\)\(|(^|[^A-Za-z])node\.|carryHome|carryBack|CarryBack\.carry([^A-Za-z]|$)'
# Whether what stands at "$1" in the launcher's file "$2", named "$3", is
# there and calls only the names "$4".
only_calls() {
  local body more
  body=$(sed -n "/^    function $1 {\$/,/^    }\$/p" "$2")
  if [ -z "$body" ]; then
    echo "the launcher has no $3 for a carry step to ask"
    failed=1
    return
  fi
  more=$(grep -oE '[A-Za-z_][A-Za-z0-9_]*\(' <<< "$body" | tr -d '(' | sort -u \
    | grep -vxFf <(tr ' ' '\n' <<< "$4") || true)
  if [ -n "$more" ] || grep -qE "$carries" <<< "$body"; then
    echo "the launcher's $3 does more than show the row: ${more//$'\n'/ }: $body"
    failed=1
  fi
}
only_calls 'carryTo(said)' "$launcher" carryTo "$shown_by"
only_calls 'carryWalk(said)' "$agents" "Agents' carryWalk" "$walked_by"
only_calls 'carryless()' "$agents" "Agents' carryless" "$told_by"
# toldGone, which carryTo asks for a session no longer here, is held
# whole, each statement as it stands, with what it asks beneath it: it
# words that the session is gone and hands the word to toldNothing, which
# asks the launcher's one rule who hears (hearsNothing), tells the word
# where that hearer is him and nowhere else (wordTold, by Reached.saidAt,
# whose rows are tests/catalogue.qml's), keeping one that waits for an
# opening his own chord makes (hisToTell), and does what the hearer asks
# (heardBy). Held at toldGone alone, each of the others could lose its
# part with every check green (#9493's round). It asked inUse itself
# once, and so threw away the word of a Go To Joel pressed himself where
# he had opened the launcher again by the time it ran; then it told
# before it asked, and so wrote a program's late Go To on his foot, and
# his own over a launcher a link had opened (Y2YBTS's rulings,
# 2026-12-10 [fd69d5aa], [fe2dd214]). Held by the calls it makes alone,
# the same check put back as three reads passed (#9482's round). The
# press itself is run on niri, the rows that wait for the launcher to be
# gone held while a case lays what stands (tests/agents-on-niri-test.py).
# Whether what stands from the line "$1" to the line "$4" at the same
# indent, in the file "$2", reads as what's given on its input, each
# line's indent and its comments apart; says "$3" and how the two differ
# where it doesn't. The lines are matched as they are written, no
# pattern.
stands_as() {
  local found
  cat > wanted
  awk -v first="$1" -v last="$4" '
    { line = $0; sub(/^ */, "", line) }
    !on && line == first { on = 1; match($0, /^ */); shut = substr($0, 1, RLENGTH) last }
    on && line !~ /^\/\// { print line }
    on && $0 == shut { exit }
  ' "$2" > stands
  found=$(diff wanted stands) || true
  if [ -n "$found" ]; then
    printf '%s, wanted (<) and as it stands (>):\n%s\n' "$3" "$found"
    failed=1
  fi
}
unasked="the launcher's toldGone no longer hands a gone session's word to toldNothing and"
unasked="$unasked gives who heard, so a Go To Joel pressed may say nothing"
stands_as 'function toldGone(moved) {' "$launcher" "$unasked" '}' << 'WANTED'
function toldGone(moved) {
const gone = goneSaid(moved);
return toldNothing({ told: failedWords(gone.gone, gone.why), loose: true,
about: gone.gone, failed: true }, gone.why, gone.gone);
}
WANTED
untold="the launcher's toldNothing no longer asks who hears before it tells, tells where"
untold="$untold that says and gives who heard, so a program's word may be written on his"
untold="$untold foot, or his own over a launcher a link opened"
stands_as 'function toldNothing(tell, why, what) {' "$launcher" "$untold" '}' << 'WANTED'
function toldNothing(tell, why, what) {
const hears = hearsNothing(why, what, prompt.returnWaits && !actsNow);
wordTold(Reached.saidAt(hears.by), tell);
return heardBy(hears);
}
WANTED
elsewhere="the launcher's wordTold no longer tells a word only where its hearer is Joel:"
elsewhere="$elsewhere as the launcher is or comes open, or kept for an opening of his own"
stands_as 'function wordTold(where, tell) {' "$launcher" "$elsewhere" '}' << 'WANTED'
function wordTold(where, tell) {
if (where === "open") {
if (tell.failed === true)
failedNow();
tellOnOpen(tell.told, tell.loose, tell.about);
} else if (where === "next") {
toldForHim = ToldShut.toldShut(toldForHim,
ToldShut.tell(tell.told, tell.loose, tell.about, Date.now()), walking);
}
}
WANTED
spent="the launcher's hisToTell no longer takes what waits for his own opening in only as"
spent="$spent his chord opens it from shut"
stands_as 'function hisToTell() {' "$launcher" "$spent" '}' << 'WANTED'
function hisToTell() {
if (open || opening || toldForHim.length === 0)
return;
console.info(`launcher: ${toldForHim.length} kept for an opening of his own taken in`);
toldOnOpen = ToldShut.joined(toldOnOpen, toldForHim);
toldForHim = [];
}
WANTED
atonce="the launcher's ranNow no longer marks an act as run at once only while it runs, so"
atonce="$atonce a click in a launcher a link opened may shut it saying nothing, or a late"
atonce="$atonce press be taken for one"
stands_as 'function ranNow(choice) {' "$launcher" "$atonce" '}' << 'WANTED'
function ranNow(choice) {
actsNow = true;
try {
choice.run();
} finally {
actsNow = false;
}
}
WANTED
unread="the launcher's hearsNothing no longer gives the rule every fact of how it stands"
stands_as 'function hearsNothing(why, what, linked) {' "$launcher" "$unread" '}' << 'WANTED'
function hearsNothing(why, what, linked) {
return Reached.heard({ walking, late: walkedLate, why, what, open, opening,
talk: talkLine.up, linked });
}
WANTED
undone="the launcher's heardBy no longer does only what who hears asks of it"
stands_as 'function heardBy(hears) {' "$launcher" "$undone" '}' << 'WANTED'
function heardBy(hears) {
if (hears.by === "walk" || hears.by === "late") {
walkRefused(hears.word);
} else if (hears.by === "unworded") {
console.warn(`launcher: ${walkAsked}, asked from outside, did nothing and had `
+ "no word to tell its walk, which answers done");
} else if (hears.by === "stayed") {
stayUp();
} else if (hears.by === "opened") {
intoAgentsToTell();
prompt.linked();
}
return hears.by;
}
WANTED
# Every line of the launcher that names what waits for an opening of his
# own, its taking in or the mark of an act run at once stands as listed,
# comments apart, so nothing else spends, keeps or forgets the word, or
# sets the mark, unseen. And it is taken in where his chord asks the
# launcher open and nowhere else: toggle's and a place's as the socket
# launcher-say writes hears them, which is the road niri's binds take,
# and as the IPC words it falls back to do. Held to the IPC words alone,
# the row was green while no key of his took the word in (#9498's round).
named="what waits for Joel's own opening, or the mark of an act run at once, is named"
named="$named somewhere new in the launcher, wanted (<) and as it stands (>)"
names=$(grep -v '^ *//' "$launcher" | grep -w -e toldForHim -e hisToTell -e actsNow -e ranNow \
  | sed 's/^ *//') || true
printf '%s\n' "$names" > names
found=$(diff - names << 'WANTED') || true
property bool actsNow: false
function ranNow(choice) {
actsNow = true;
actsNow = false;
const hears = hearsNothing(why, what, prompt.returnWaits && !actsNow);
toldForHim = ToldShut.toldShut(toldForHim,
property var toldForHim: []
function hisToTell() {
if (open || opening || toldForHim.length === 0)
console.info(`launcher: ${toldForHim.length} kept for an opening of his own taken in`);
toldOnOpen = ToldShut.joined(toldOnOpen, toldForHim);
toldForHim = [];
const forgotten = ToldShut.said(toldOnOpen.concat(toldForHim)).length + saying.length;
toldForHim = [];
ranNow(choice);
root.hisToTell();
root.hisToTell();
root.hisToTell();
toldKept: root.toldForHim.length,
WANTED
if [ -n "$found" ]; then
  printf '%s:\n%s\n' "$named" "$found"
  failed=1
fi
chords="what waits for Joel's own opening is taken in other than as his chord asks the"
chords="$chords launcher open, wanted (<) and as it stands (>)"
takers=$(grep -B 1 -A 1 'root\.hisToTell();$' "$launcher" | sed 's/^ *//') || true
printf '%s\n' "$takers" > takers
found=$(diff - takers << 'WANTED') || true
if (said[0] === "toggle" || said[0] === "collection")
root.hisToTell();
root.askedToOpen();
--
function toggle(): void {
root.hisToTell();
root.askedToOpen();
--
function collection(name: string): void {
root.hisToTell();
root.askedToOpen();
WANTED
if [ -n "$found" ]; then
  printf '%s:\n%s\n' "$chords" "$found"
  failed=1
fi
# Agents' Go To for a session not heard yet asks toldGone and journals who
# heard, and asks nothing of what is up itself, from the act's first line
# on: the same check put back there threw his word away as surely.
unheard="Agents' Go To no longer asks the launcher's toldGone alone for a session not"
unheard="$unheard heard yet and journals who heard"
switch='switch: () => act("switch", { later: true, run: () => {'
stands_as "$switch" "$agents" "$unheard" '} }),' << 'WANTED'
switch: () => act("switch", { later: true, run: () => {
const going = current();
if (going.unheard === true) {
const heard = provider.launcher?.toldGone?.() ?? "nobody, with no launcher";
console.info("launcher: Go To found no session at "
+ `${JSON.stringify(String(session.address).toUpperCase())},`
+ ` the sessions here ${Sessions.heard ? "heard" : "not heard yet"},`
+ ` heard by: ${heard}`);
return;
}
provider.heard(session.address);
Sessions.goTo(going);
places.went(session.address);
} }),
WANTED
shows=$(sed -n '/^    function carryTo(said) {$/,/^    }$/p' "$launcher")
# On the row that offers the act, only his first keys being held stands
# between a page's click and a Return meant for another window, and no VM
# check walks that path: none lays a session on a second machine. So the
# walk there must be followed by the hold before anything is returned, in
# the walk's finally, so that a walk that throws is held too.
held=$(awk '
  /goTo\(/ { walked = 1; next }
  walked && /finally/ { after = 1; next }
  walked && /prompt\.linked\(\)/ { print (after ? "held" : "unheld where it throws"); exit }
  walked && /return / { print "returned"; exit }
' <<< "$shows")
if [ -n "$shows" ] && [ "$held" != held ]; then
  echo "the launcher's carryTo walks to the act's row and doesn't hold his first keys: $shows"
  failed=1
fi
while read -r function count; do
  if ! grep -qxF "$function $count" <<< "$handles"; then
    echo "mycelium-link calls $function with $count, which the launcher's IpcHandler hasn't"
    failed=1
  fi
done <<< "$passes"
[ "$failed" = 0 ]
