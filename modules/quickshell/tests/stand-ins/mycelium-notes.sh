#!/usr/bin/env bash
# The realm's mycelium, for tests/sessions-start-goes-to-holder.qml, laid
# on the PATH by its name: each ask it is put is noted in $STARTED, its
# words on a line, and a start is answered as a node that refused it, so
# the case reads whether a start was asked of the node at all and no
# window is opened to join one.
set -euo pipefail
: "${STARTED:?the check names the file each ask is noted in}"

echo "$*" >>"$STARTED"
case " $* " in
*" start "*) echo '{"Err":"stood in"}' ;;
*) ;;
esac
