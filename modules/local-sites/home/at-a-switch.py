"""Runs the home's builder as a machine switches, and goes on past what sessions write.

home-manager ends a switch at the first step that fails, and the steps after
the home's, its units' reload among them, shouldn't wait on the sites' record
or folder, which sessions write and no switch mends. So where the builder
ends by the code it keeps for those, laying.py's RECORD, this says in one line
how the home stands and what builds it again, and ends 0. The home's service
hasn't run, so nothing shows failed and the line is all a person is told:
that the last home still serves, where the builder kept it, that no home
is built yet, where it built none and none stands, or that one was built
past what the builder said, and that starting the home's service builds
it again once what the builder said is mended. That is the one remedy for
every such fault: the path unit builds only when sites.json changes, which
moving what is in a file's way never does. The builder says its own line,
on standard output, only of a home it built, which is how the first two
are told from the third; the home's page tells the first from the second.

Any other end of the builder's, a traceback or its usage among them, is the
machine's own fault, its disk's or its limits' among them (laying.py,
beside this), and a switch is where that should be seen: this ends as the
builder did, and the switch ends there. The builder's own line for such a
fault reaches the switch as every line of its does, since the builder runs
here and says it on this program's standard error. That line names the
command that builds the home again, which is all it does: run after a
switch that ended here, it leaves the steps after this one undone. So this
says one line after it, last, that the switch itself is to be run again.

A builder a signal stops ends this program as the signal does, the builder
running here, so the switch ends at this step as it does when the signal
reaches the step itself.

usage: at-a-switch.py <builder> <sources> <root> [<argument> ...], the
builder's program and what home.nix hands it for the home's service, of
which the second is the sites' folder, as home.py's usage has it: this
looks there for the home's page. The builder runs here, in this program's
own Python, as it would alone.
"""

import contextlib
import io
import runpy
import sys
from pathlib import Path

from laying import RECORD, START, served

USAGE = "usage: at-a-switch.py <builder> <sources> <root> [<argument> ...]"
BUILT = "the home was built past what is said above"
KEPT = "the home wasn't built, so the last one still serves"
NONE = "the home wasn't built, and no home is built yet"
AGAIN = f"once what the builder said is mended, {START}, and the switch goes on"
HALF = (
    "local-sites: this switch ended at the home's step, half applied; once that is mended,"
    " switch again, since the command above only builds the home."
)

if __name__ == "__main__":
    # The program, the builder and its two folders, at the least.
    least = 4
    if len(sys.argv) < least:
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
        # The builder's second word is the sites' folder, by the usage. The
        # words are the builder's own by now, whatever ran it having handed
        # them on as this does.
        kept = KEPT if served(Path(sys.argv[2])) else NONE
        stands = BUILT if said.getvalue().strip() else kept
    except OSError as fault:
        # A fault that bears a line is one the builder ended by as the
        # machine's, and Python says its lines in turn, so this one is last.
        if getattr(fault, "__notes__", None):
            fault.add_note(HALF)
        raise
    finally:
        print(said.getvalue(), end="", flush=True)
    if stands:
        print(f"local-sites: {stands}; {AGAIN}", file=sys.stderr)
