# The Quarantine List

The net's quarantine list, a file for each test: `<test>.json` holds that
test's entries alone, as a JSON list of at least one, each with its
subtests, reason, owner and due. A test goes on when the net quarantines a
failure only main shows, and comes off when its owner deletes its file, so
two quarantines, or a quarantine and a test taken off, never meet in one
file.

Many entries because each quarantined test is a file of its own: the folder
holds as many files as the net holds tests, read whole by every reader.

Every reader of the list, the net, changed-checks, nix-offload, cadence and
run-subtests, reads this folder once it holds a test's file, any `.json`
here, and the one file it was, quarantine.json beside it, only while it
holds none, all through one crate, `modules/quarantine-list`: run-subtests,
written in Python, through the crate's program quarantine-at. A test's file that doesn't parse
leaves the list unread, and so does one any reader refuses, as below.
Until every reader on main and on the machine that runs the net reads it so,
the entries stay in that one file and this folder holds its note alone.

A file named for no test, holding no entry, or holding another test's entry
makes every reader read no quarantine at all, so
the-quarantine-holds-one-test-a-file refuses it before it merges, with the
crate's own program and parser. It refuses quarantine.json beside a test's
file here too, whatever it holds, since every reader would pass its entries
over, and the net would write its next one there once this folder emptied:
the entries move here in the commit that takes it away.
