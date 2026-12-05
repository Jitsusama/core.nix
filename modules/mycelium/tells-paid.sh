#!/usr/bin/env bash
# Tells groups of a realm's mesh what its machines that cost money carried
# over the last hour, in the line `mycelium balance --hours 1` says.
#
# Usage: tells-paid.sh MYCELIUM REALM FROM GROUP...
#
# MYCELIUM is the program, REALM the realm read and sent in, FROM the name
# it is sent from, and each GROUP one it goes to, as `mycelium send` names
# them. The hour is read whole before anything is sent, so an hour with
# nothing to say ends here with what mycelium said of it, and nobody is
# sent an empty line. The line goes in on standard input, never as a word
# of a command every process here can read.
set -euo pipefail

mycelium=$1 realm=$2 from=$3
shift 3
said=$("$mycelium" --realm "$realm" balance --hours 1)
"$mycelium" --realm "$realm" send --from "$from" --intent fyi --text - "$@" <<<"$said"
