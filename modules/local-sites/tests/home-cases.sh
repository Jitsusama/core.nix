# shellcheck shell=bash
# What the case files of the home's builder share, each of which sources
# this as its check hands it (home-tells-whose-fault-it-is.sh and
# home-minds-its-copies.sh): a folder to work in, cleared at the end, a
# theme, a record of two sites laid beside a page that asks a strip, a
# build run under the bounds a case may count on, with how it ended and
# what it said kept, and what holds a build's end, its lines and the home
# it left. It is sourced with the name a case's failure is said under and
# then the words of the file that sources it, of which the first is the
# Python a machine builds its home with and the second the folder it
# builds it from.
set -euo pipefail

cases=$1
python=$2
sources=$3
failed=0
work=$(mktemp -d)
# A case takes the folder's writing away, which is given back to clear it.
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
theme=$work/theme.css
printf ':root { --action: amber; --background: forest; }\n' > "$theme"
# How long a build has before it is stopped, in seconds.
within=60
# Whether this system lets a program's memory be bounded, asked once. Where
# it does, every build is bounded, and a refusal then is the build's own
# failure. Where it doesn't, as a Mac, that is said here, and the one build
# that could read without end is stopped in seconds rather than a minute.
bounded=yes
(ulimit -v 1000000) 2> /dev/null || bounded=no
[ "$bounded" = yes ] ||
  echo "note: no memory bound here, so a build that could read without end has 15 seconds" >&2

fail() {
  echo "$cases: $*" >&2
  failed=1
}

# Ends the file that sources this, by whether any of its cases failed.
finished() {
  exit "$failed"
}

tern='{"path": "tern/", "name": "Tern", "what": "A first look.", "when": "1 Dec", "kind": "mock"}'
wren='{"path": "wren/", "name": "Wren", "what": "How it went.", "when": "2 Dec", "kind": "record",'
wren+=' "strip": true}'

# Lays in $work/$1 a record of Tern, the rows $2 where given, and Wren,
# beside a page of Wren's that asks a strip.
laid() {
  mkdir -p "$work/$1/wren"
  printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/$1/wren/index.html"
  printf '{"sites": [\n%s,\n%s%s\n]}\n' "$tern" "${2:+$2, }" "$wren" > "$work/$1/sites.json"
}

# Builds the home in $work/$1, under the words after it where given, a
# program the builder runs in. How it ended is kept in $ended, what it said
# on standard output in $said and on standard error in $told. A build that
# waits on a pipe is stopped after $within seconds, and one that reads a
# device with no end runs out of the memory it is let, where the system
# bounds a program's memory; a bound refused there ends the build by 97.
build() {
  local name=$1
  shift
  ended=0
  (
    if [ "$bounded" = yes ]; then
      ulimit -v 1000000 || exit 97
    fi
    exec timeout "$within" "$python" "$@" "$sources/home.py" "$sources" "$work/$name" "$theme"
  ) > "$work/$name.out" 2> "$work/$name.said" || ended=$?
  said=$(< "$work/$name.out")
  told=$(< "$work/$name.said")
}

# Holds that the build of $1 ended by $2, saying $3 on standard error and no more.
ends() {
  if [ "$ended" = 124 ]; then
    fail "$1: the build never ended, and was stopped after $within seconds"
  elif [ "$ended" != "$2" ]; then
    fail "$1: the build ended $ended, not $2: ${told##*$'\n'}"
  elif [ "$told" != "$3" ]; then
    fail "$1: standard error said: $told"
  fi
}

# Holds that each list named after $1 is a plain file in $work/$1 listing
# both rows, that rows.json reads as JSON where it is one of them, that
# Wren's page took its strip and that no copy of any build's is left.
whole() {
  local name=$1 listing left
  shift
  for listing in "$@"; do
    if [ ! -f "$work/$name/$listing" ] || [ -L "$work/$name/$listing" ]; then
      fail "$name: $listing is no plain file"
    elif ! grep -q 'Tern' "$work/$name/$listing" || ! grep -q 'Wren' "$work/$name/$listing"; then
      fail "$name: $listing lacks a row"
    elif [ "$listing" = rows.json ] &&
      ! "$python" -m json.tool "$work/$name/rows.json" > /dev/null 2>&1; then
      fail "$name: rows.json is no JSON"
    fi
  done
  grep -q 'sites strip' "$work/$name/wren/index.html" || fail "$name: Wren's page got no strip"
  left=$(find "$work/$name" -name '.*.new' -printf '%P ')
  [ -z "$left" ] || fail "$name: a copy was left in the sites' folder: $left"
}

# Holds that the home's own line, of the build of $1, said $2.
says() {
  [ "$said" = "$2" ] || fail "$1: the home's own line said: $said"
}
