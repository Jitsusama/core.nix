#!/usr/bin/env bash
# Runs every file of cases that holds empties/a-machine.sh, each in
# turn, and stops at the first that fails: how a session is moved,
# whom the program asks and where it lands them, what it makes of an
# arrival under way, what it says a carry brought, what it keeps of
# what stayed, how it goes round again, how many carries it has out
# at once, how it moves the sessions of one quest together, what it
# says of a carry that failed at a step and keeps of a session the
# landing machine took no more of, what it makes of a scratch
# laid late, how it cordons the machine left, what it makes of an
# order that stands, what it makes of a session whose quest ended,
# how it gives a quest before it asks its carry and whose word it
# judges that machine's sessions by. The files are those beside this
# one.
#
# Usage: tests/empties-a-machine-cases.sh EMPTIES [NODE [KIT [GUARD]]]
#
# EMPTIES, NODE, KIT and GUARD are handed to each file as they came.
set -euo pipefail

here=$(dirname "$0")
for cases in "" -asks -arrives -brings -keeps -again -at-once -together -refused \
	-laid-late -cordons -stands -ended -gives -whole; do
	bash "$here/empties-a-machine$cases.sh" "$@"
done
