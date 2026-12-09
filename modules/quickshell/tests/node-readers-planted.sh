#!/usr/bin/env bash
# Sees node-readers.sh end each way it can, given shells planted in place
# of the real one: node-readers-planted.sh SCRIPT. Over the shell itself
# that script only ever passes, so one of its refusals could stop refusing
# with nothing to show it (#8991's round). It must pass a shell whose
# connections to a node each say a reader of their own, or the place they
# watch, counting those and no other connection; and it must refuse, each
# in its own words, one that says no reader, one that says it only after
# a handler of its own has closed, two that say one reader, in one file
# and in two, a node's socket handed on under another name, on a line of
# its own, on the line after the one that makes it up and on a line that
# asks whether it's there, a connection whose socket comes after a
# handler of its own, and a shell with no connection to a node.
set -euo pipefail

it=${1:?the script to hold}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# A connection as the shell writes one: its socket, then what else is
# given, each on a line of its own.
connection() {
  printf '    Daemon {\n        socket: %s\n' "$1"
  shift
  printf '        %s\n' "$@"
  printf '    }\n'
}

# A shell of one file, named $1, holding what's read from stdin; or a
# file more of it, named $2.
shell() {
  mkdir -p "$work/$1"
  cat >"$work/$1/${2:-Shell}.qml"
}

# Holds the script to an ending over the shell named $1: whether it
# `passes` or `fails`, as $2 says, and the words $3 among what it says.
ends() {
  local ended=passes said
  said=$(bash "$it" "$work/$1" 2>&1) || ended=fails
  if [ "$ended" != "$2" ] || ! grep -qF -- "$3" <<<"$said"; then
    echo "over a shell with $1 it $ended, where it $2 and says \"$3\", and said:"
    echo "$said"
    exit 1
  fi
}

made='    readonly property string nodePath: realm !== ""
        ? run + "/mycelium/" + realm + ".sock" : ""
    // Its nodePath is asked for below.
    readonly property bool there: root.nodePath !== ""'

{
  echo "$made"
  connection 'root.nodePath' 'readBy: "sessions"'
  connection 'run + "/mycelium/" + modelData + ".sock"' 'watching: ({ place: root.place })'
  connection 'run + "/daemons/machine.sock"'
} | shell "each named"
ends "each named" passes "2 connections to a node, 0 naming no reader"

connection 'root.nodePath' 'onHeard: line => root.heard(line)' | shell "no reader"
ends "no reader" fails "Shell.qml:1: a connection to a node names no reader"

connection 'root.nodePath' 'onHeard: line => {' '}' 'readBy: "sessions"' | shell "a late reader"
ends "a late reader" fails "Shell.qml:1: a connection to a node names no reader"

{
  connection 'root.nodePath' 'readBy: "sessions"'
  connection 'Sessions.nodePath' 'readBy: "sessions"'
} | shell "one reader twice"
ends "one reader twice" fails "Shell.qml:5: a connection to a node says the reader sessions, as"

connection 'root.nodePath' 'readBy: "sessions"' | shell "one reader in two files"
connection 'Sessions.nodePath' 'readBy: "sessions"' | shell "one reader in two files" Talk
ends "one reader in two files" fails \
  "Talk.qml:1: a connection to a node says the reader sessions, as"

# Each of the next two holds a connection that says its reader as well,
# so it's the socket named outside one that fails it, not a count of none.
{
  echo '    readonly property string link: Sessions.nodePath'
  connection 'root.link' 'readBy: "sessions"'
  connection 'Sessions.nodePath' 'readBy: "runs"'
} | shell "a socket handed on"
ends "a socket handed on" fails "Shell.qml:1: a node socket is named outside any connection"

# Neither place its name may stand passes what else its line says: the
# line after the one that makes it up, and one that asks whether it's
# there and hands it on (#9016's round).
{
  echo '    readonly property string nodePath: Sessions.nodePath'
  echo '    readonly property string link: root.nodePath'
  connection 'root.link' 'readBy: "sessions"'
  connection 'Sessions.nodePath' 'readBy: "runs"'
} | shell "a socket handed on after it's made up"
ends "a socket handed on after it's made up" fails \
  "Shell.qml:2: a node socket is named outside any connection"

{
  echo '    readonly property string link: root.nodePath !== "" ? root.nodePath : ""'
  connection 'root.link' 'readBy: "sessions"'
  connection 'Sessions.nodePath' 'readBy: "runs"'
} | shell "a socket handed on where it's asked"
ends "a socket handed on where it's asked" fails \
  "Shell.qml:1: a node socket is named outside any connection"

{
  printf '    %s\n' 'Daemon {' 'onHeard: line => {' '}' 'socket: root.nodePath' \
    'readBy: "sessions"' '}'
  connection 'Sessions.nodePath' 'readBy: "runs"'
} | shell "a socket after a handler"
ends "a socket after a handler" fails "Shell.qml:4: a node socket is named outside any connection"

connection 'run + "/daemons/machine.sock"' 'readBy: "the machine"' | shell "no node"
ends "no node" fails "0 connections to a node, 0 naming no reader"
