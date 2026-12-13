"""Runs the home's builder as a machine switches, and goes on past what sessions write.

home-manager ends a switch at the first step that fails, and the steps after
the home's, its units' reload among them, shouldn't wait on the sites' record
or folder, which sessions write and no switch mends. So where the builder
ends by the code it keeps for those, laying.py's RECORD, this says in one line
how the home stands and what builds it again, and ends 0. The home's service
hasn't run, so nothing shows failed and the line is all a person is told:
that the last home still serves, where the builder kept it, or that one was
built past what the builder said, and that starting the home's service
builds it again once what the builder said is mended. That is the one
remedy for every such fault: the path unit builds only when sites.json
changes, which clearing the sites' folder never does. The builder says its
own line, on standard output, only of a home it built, which is how the two
are told apart.

Any other end of the builder's, a traceback or its usage among them, is the
machine's own fault, a disk with no room among them (laying.py, beside
this), and a switch is where that should be seen: this ends as the builder
did, and the switch ends there.

usage: at-a-switch.py <builder> [<argument> ...], the builder's program and
what home.nix hands it for the home's service. It runs here, in this
program's own Python, as it would alone.
"""

import contextlib
import io
import runpy
import sys
from pathlib import Path

from laying import RECORD, START

USAGE = "usage: at-a-switch.py <builder> [<argument> ...]"
BUILT = "the home was built past what is said above"
KEPT = "the home wasn't built, so the last one still serves"
AGAIN = f"once what the builder said is mended, {START}, and the switch goes on"

if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit(USAGE)
    # The builder is handed its own words and finds what it imports beside
    # itself, as a program run alone does, and ends by raising its code.
    sys.argv = sys.argv[1:]
    sys.path[0] = str(Path(sys.argv[0]).parent)
    said, stands = io.StringIO(), ""
    try:
        with contextlib.redirect_stdout(said):
            runpy.run_path(sys.argv[0], run_name="__main__")
    except SystemExit as ended:
        if ended.code != RECORD:
            raise
        stands = BUILT if said.getvalue().strip() else KEPT
    finally:
        print(said.getvalue(), end="", flush=True)
    if stands:
        print(f"local-sites: {stands}; {AGAIN}", file=sys.stderr)
