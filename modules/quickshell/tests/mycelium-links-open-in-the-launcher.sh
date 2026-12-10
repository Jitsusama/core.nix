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
walked_by='carryWalk heldAt includes keyServed map named offered rowAt served toUpperCase
walkedTo'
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
only_calls 'carryless(unlisted)' "$agents" "Agents' carryless" "$told_by"
# toldGone, which carryTo asks for a session no longer here, is held
# whole, each statement as it stands: it words that the session is gone,
# asks the launcher's one rule who hears, tells the word where that
# hearer is him and nowhere else (Reached.saidAt, whose rows are
# tests/catalogue.qml's), and gives who heard. It asked inUse itself
# once, and so threw away the word of a Go To Joel pressed himself where
# he had opened the launcher again by the time it ran; then it told
# before it asked, and so wrote a program's late Go To on his foot, and
# his own over a launcher a link had opened (Y2YBTS's rulings,
# 2026-12-10 [fd69d5aa], [fe2dd214]). Held by the calls it makes alone,
# the same check put back as three reads passed (#9482's round). No
# check runs that press: it waits on the launcher's closed frame and a
# motion's length, nothing a test lays, so a case of it would judge a
# time.
# Whether what stands from the line "$1" to the next closing brace alone
# on a line, in the file "$2", reads as what's given on its input, each
# line's indent apart; says "$3" and what stands there where it doesn't.
stands_as() {
  local body wanted
  wanted=$(cat)
  body=$(sed -n "/^ *$1\$/,/^ *}\$/p" "$2" | sed 's/^ *//')
  if [ "$body" != "$wanted" ]; then
    echo "$3: $body"
    failed=1
  fi
}
unasked="the launcher's toldGone no longer asks who hears a gone session's word before it"
unasked="$unasked tells it, tells it where that says and gives who heard, so a Go To Joel"
unasked="$unasked pressed may say nothing, or a program's be written on his foot"
stands_as 'function toldGone(moved) {' "$launcher" "$unasked" << 'WANTED'
function toldGone(moved) {
const gone = goneSaid(moved);
const hears = hearsNothing(gone.why, gone.gone, prompt.returnWaits);
goneTold(Reached.saidAt(hears.by), gone);
return heardBy(hears);
}
WANTED
elsewhere="the launcher's goneTold no longer tells a gone session's word only where its"
elsewhere="$elsewhere hearer is Joel, as the launcher is or comes open or at his next opening"
stands_as 'function goneTold(where, gone) {' "$launcher" "$elsewhere" << 'WANTED'
function goneTold(where, gone) {
if (where === "open")
toldThat(gone.gone, gone.why);
else if (where === "next")
toldNext(gone.gone, gone.why);
}
WANTED
# Agents' Go To for a session not heard yet asks toldGone and journals who
# heard, and asks nothing of what is up itself: the same check put back
# there threw his word away as surely.
unheard="Agents' Go To for a session not heard yet no longer asks the launcher's toldGone"
unheard="$unheard alone and journals who heard"
stands_as 'if (going.unheard === true) {' "$agents" "$unheard" << 'WANTED'
if (going.unheard === true) {
const heard = provider.launcher?.toldGone?.() ?? "nobody, with no launcher";
console.info("launcher: Go To found no session at "
+ `${JSON.stringify(String(session.address).toUpperCase())},`
+ ` the sessions here ${Sessions.heard ? "heard" : "not heard yet"},`
+ ` heard by: ${heard}`);
return;
}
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
