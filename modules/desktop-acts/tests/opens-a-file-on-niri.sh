# shellcheck shell=bash
# open-file and open-sent on a real niri, nested in the build sandbox
# (tests/lib/nested-niri.sh runs this with NIRI_SOCKET at niri), with the
# real kitty and Neovim they show a file in. The window is read as niri
# names it and as kitty draws it, and typed into, through kitty's own
# socket, which the kitty.conf written here opens.
#
# A file under a folder its act names is shown, by a name whose marks
# would each run or split it in a shell and through a link that stays
# under that folder. The file's own settings line is passed by, though
# Neovim alone obeys it; a .nvim.lua, .nvimrc and .exrc beside it, each
# of which would run a command, run nothing; keys that would run one in
# the session's shell run nothing, and keys that would change and write
# the file change nothing; and its folder holds nothing new once the
# window closes. A path that isn't there, a folder, a file outside the
# folders named, a link or a .. that leads out from under them, any file
# where the folder named is the root, a path
# that isn't whole and a word of the asker's that would name a folder are
# refused, the first four in the same words, and open no window.
#
# What a session sent is shown as the kind its act names, a diff as a
# diff, its own settings line passed by, and its file is gone while the
# window still shows it. A kind that is none of the three, a second word
# and nothing sent are refused and leave no file. Asked as an act asks,
# with no environment but the runtime folder, neither opens anything
# while the only niri there is one no session started, and neither does
# where a niri is gone; no ask leaves what was sent behind in a file.
# usage: opens-a-file-on-niri.sh <open-file> <open-sent>
set -euo pipefail

open=$1
sent=$2
# Set by tests/lib/nested-niri.sh.
runtime=${XDG_RUNTIME_DIR:?}
# Set by the check, before niri starts, so what niri starts reads it too.
config=${XDG_CONFIG_HOME:?}

# Says what went wrong, the windows niri holds, what each kitty draws and
# what the runtime folder holds, where a window that never came or stayed
# and a file left behind show.
fail() {
  local listening
  echo "FAIL: $*" >&2
  niri msg --json windows >&2 || true
  for listening in "$runtime"/kitty-*; do
    kitty @ --to "unix:$listening" get-text >&2 || true
  done
  ls -A "$runtime" >&2
  exit 1
}

# kitty listens where the case can read its window and type into it.
mkdir -p "$config/kitty"
printf '%s\n' "allow_remote_control socket-only" "listen_on unix:$runtime/kitty-{kitty_pid}" \
  > "$config/kitty/kitty.conf"

# Waits for one window titled so, and names the kitty that holds it.
window() {
  local title=$1 pid
  for _ in $(seq 600); do
    pid=$(niri msg --json windows |
      jq -r --arg title "$title" '.[] | select(.title == $title) | .pid')
    if [ -n "$pid" ] && [ -S "$runtime/kitty-$pid" ]; then
      printf '%s\n' "$pid"
      return 0
    fi
    sleep 0.1
  done
  fail "no window titled '$title' came"
}

# Waits for the window of this kitty to draw a line that matches.
draws() {
  local pid=$1 line=$2 drawn
  for _ in $(seq 300); do
    drawn=$(kitty @ --to "unix:$runtime/kitty-$pid" get-text 2> /dev/null) || drawn=
    if grep -q -E -e "$line" <<< "$drawn"; then
      return 0
    fi
    sleep 0.1
  done
  fail "the window never drew a line matching '$line'"
}

# Types into the window of this kitty.
types() {
  kitty @ --to "unix:$runtime/kitty-$1" send-text "$2"
}

# How many windows niri holds.
windows() {
  local held
  held=$(niri msg --json windows)
  jq length <<< "$held"
}

# Waits for niri to hold no window.
closes() {
  local held
  for _ in $(seq 300); do
    held=$(windows)
    [ "$held" = 0 ] && return 0
    sleep 0.1
  done
  fail "$1"
}

# Fails where a window came within a second.
opens_nothing() {
  local held
  # No event says a window wasn't opened: niri starts what it is asked in
  # well under this, as each case that opens shows.
  sleep 1
  held=$(windows)
  [ "$held" = 0 ] || fail "$1"
}

# Waits for nothing sent to be left in a file of the runtime folder.
keeps_no_file() {
  local left
  for _ in $(seq 100); do
    left=$(find "$runtime" -maxdepth 1 -name 'open-sent.*')
    [ -z "$left" ] && return 0
    sleep 0.1
  done
  fail "$1: $left"
}

# A folder the act names, one beside it that it doesn't, and in the first
# a file whose every neighbour would run a command if Neovim let it.
mkdir -p named/work other
name="notes \$(touch ran) \`touch ran\`; +q %.txt"
printf '%s\n' "the first line of the notes" "# vim: set textwidth=37 :" > "named/work/$name"
touch_ran="touch $PWD/ran"
printf '%s\n' "os.execute('$touch_ran')" > named/work/.nvim.lua
printf '%s\n' "call system('$touch_ran')" > named/work/.nvimrc
printf '%s\n' "call system('$touch_ran')" > named/work/.exrc
printf '%s\n' "root = true" "[*]" "max_line_length = 37" > named/work/.editorconfig
ln -s "work/$name" named/link.txt
cp "named/work/$name" kept
echo outside > other/outside.txt
ln -s ../../other/outside.txt named/work/out.txt
before=$(ls -A named/work)

# As a terminal of the session asks, through a link that stays under the
# folder named: the window shows the file the link leads to.
said=$("$open" --under "$PWD/named" "$PWD/named/link.txt") ||
  fail "open-file failed on a session's niri: $said"
[ "$said" = "asked the desktop here to open $PWD/named/link.txt" ] || fail "it said: $said"
# Neovim titles a file from the account's home folder, which is this one.
shown=$(window "📝 ~/named/work/$name")
draws "$shown" '^ *1 the first line of the notes *$'
# Its settings line would have set its width to 37, and so would the
# folder's .editorconfig. Neovim says the width and the kind in its
# window's title, which stays, where a line it writes goes at its next
# drawing.
types "$shown" ':let &titlestring=&tw." ".&ft\r'
window "0 text" > /dev/null
# Keys that would run a command in the session's shell, which the check
# names for niri, then keys that would change the file and write it.
types "$shown" ":!$touch_ran\\r\\r"
types "$shown" 'ichanged\x1b:write!\r:quitall!\r'
closes "the window stayed open after it was told to close"
[ ! -e ran ] || fail "something beside the file, a mark in its name or a key typed ran"
cmp -s kept "named/work/$name" || fail "the file was changed"
after=$(ls -A named/work)
[ "$after" = "$before" ] || fail "its folder holds something new: $after"

# Each path the act won't open is refused with 64, in the words given,
# and opens nothing.
refused() {
  local words=$1 status=0 said
  shift
  said=$("$open" "$@" 2>&1) || status=$?
  [ "$status" = 64 ] || fail "open-file $* ended $status, not 64: $said"
  [[ $said == "$words"* ]] || fail "open-file $* said: $said"
}
for path in "$PWD/named/missing.txt" "$PWD/named/work" "$PWD/other/outside.txt" \
  "$PWD/named/work/out.txt" "$PWD/named/work/../../other/outside.txt"; do
  refused "$path is no file this act opens: it opens a file under" --under "$PWD/named" "$path"
done
# The root folder is no folder to open under.
refused "$PWD/named/link.txt is no file this act opens: it opens a file under" \
  --under / "$PWD/named/link.txt"
wrong="open-file takes --under and a folder, then one whole path"
refused "$wrong"
refused "$wrong" "$PWD/named/link.txt"
refused "$wrong" --under "$PWD/named" named/link.txt
refused "$wrong" --under "$PWD/named" --under
refused "$wrong" --under "$PWD/named" "$PWD/named/link.txt" "$PWD/other"
opens_nothing "a refused path opened a window"

# What a session sent, as a diff: shown as one, its settings line passed
# by, and its file gone while the window still shows it.
printf '%s\n' "--- a/notes" "+++ b/notes" "@@ -1 +1 @@" "-the old line" "+the new line" \
  "# vim: set textwidth=37 :" > sent.diff
said=$("$sent" diff < sent.diff) || fail "open-sent failed on a session's niri: $said"
[ "$said" = "asked the desktop here to show 90 bytes sent, as diff" ] || fail "it said: $said"
shown=$(window "📝 sent by a session")
draws "$shown" '^ *[0-9]+ \+the new line *$'
keeps_no_file "what was sent stayed in a file while the window showed it"
types "$shown" ':let &titlestring=&tw." ".&ft\r'
window "0 diff" > /dev/null
types "$shown" ':quitall!\r'
closes "the window stayed open after it was told to close"

# A wrong ask is refused with 64, opens nothing and leaves no file.
unsent() {
  local status=0
  "$sent" "$@" > /dev/null 2>&1 || status=$?
  [ "$status" = 64 ] || fail "open-sent $* ended $status, not 64"
}
unsent picture < sent.diff
unsent diff text < sent.diff
unsent "$PWD/other/outside.txt" < sent.diff
unsent diff < /dev/null
keeps_no_file "a refused ask left a file"
opens_nothing "a refused ask opened a window"

# As an act asks: no environment, so no niri is named. The nested niri
# was started by no session, so it isn't asked.
unanswered() {
  local words=$1 status=0 said
  shift
  said=$("$@" < sent.diff 2>&1) || status=$?
  [ "$status" = 69 ] || fail "$* ended $status, not 69: $said"
  [[ $said == "$words"* ]] || fail "$* said: $said"
}
unsigned="no one is signed in at this machine's desktop, so nothing was"
unanswered "$unsigned opened" \
  env -i XDG_RUNTIME_DIR="$runtime" "$open" --under "$PWD/named" "$PWD/named/link.txt"
unanswered "$unsigned shown" env -i XDG_RUNTIME_DIR="$runtime" "$sent" diff

# A session's niri that is gone leaves its socket's name: the ask fails,
# says so and keeps no file.
gone="this machine's desktop didn't answer, so nothing was"
unanswered "$gone opened" \
  env NIRI_SOCKET="$runtime/gone.sock" "$open" --under "$PWD/named" "$PWD/named/link.txt"
unanswered "$gone shown" env NIRI_SOCKET="$runtime/gone.sock" "$sent" diff
keeps_no_file "an ask no desktop answered left a file"
opens_nothing "an ask no desktop answered opened a window"
