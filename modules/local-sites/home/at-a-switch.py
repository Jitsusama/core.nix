"""Runs the home's builder as a machine switches, and goes on past what sessions write.

home-manager ends a switch at the first step that fails, and the steps after
the home's, its units' reload among them, shouldn't wait on the sites' record
or folder, which sessions write and no switch mends. So where the builder
ends by the code it keeps for those, home.py's RECORD, this says in one line
how the home stands and when it builds again, and ends 0. The home's service
hasn't run, so nothing shows failed and the line is all a person is told:
the last home still serves, and the path unit builds it again when sites.json
next changes.

Any other end of the builder's, a traceback or its usage among them, is the
machine's own fault, and a switch is where that should be seen: this ends as
the builder did, and the switch ends there.

usage: at-a-switch.py <builder> [<argument> ...], the builder's program and
what home.nix hands it for the home's service. It runs here, in this
program's own Python, as it would alone.
"""

import runpy
import sys
from pathlib import Path

from home import RECORD

USAGE = "usage: at-a-switch.py <builder> [<argument> ...]"
AGAIN = "it builds again when sites.json next changes, and the switch goes on"

if __name__ == "__main__":
    if not sys.argv[1:]:
        sys.exit(USAGE)
    # The builder is handed its own words and finds what it imports beside
    # itself, as a program run alone does, and ends by raising its code.
    sys.argv = sys.argv[1:]
    sys.path[0] = str(Path(sys.argv[0]).parent)
    try:
        runpy.run_path(sys.argv[0], run_name="__main__")
    except SystemExit as ended:
        if ended.code != RECORD:
            raise
        stands = "the home wasn't built, so the last one still serves"
        print(f"local-sites: {stands}; {AGAIN}", file=sys.stderr)
