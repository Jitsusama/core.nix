#!/usr/bin/env bash
# No train lands a head for this crate: a head lands by its writer's
# own runs and the host's merge, as the Gate binding of AGENTS.md
# tells them. This file stands so that whoever still asks a train of
# it is told so, whatever is asked: it makes, lands and stops
# nothing. It ends 2, which is what a train said of a landing to stop
# where none stood, so whoever stops a landing by it ends the
# landing's command and asks no second time.
echo "merge-train: no train lands a head for this crate, so nothing was made," \
  "landed or stopped. A head that moves a path under mycelium/ lands by its" \
  "writer's own runs, as the Gate binding of mycelium/AGENTS.md tells them: the" \
  "writers' gate, main's copy, at the head's whole sha on a room lent for builds;" \
  "then, where the head is checked out, \`nix-offload there --changed --here\`;" \
  "then \`merge-net needs\`, asked of a merge-net built from main; then" \
  "\`WRITERS_GATE_OUT=FOLDER merge-net ready HEAD\`, FOLDER the one that gate left" \
  "its rc.txt in and HEAD the head's whole sha; then the host's merge." >&2
exit 2
