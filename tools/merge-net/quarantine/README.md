# The Quarantine List

The net's quarantine list, a file for each test: `<test>.json` holds that
test's entries alone, as a JSON list of at least one, each with its
subtests, reason, owner and due. A test goes on when the net quarantines a
failure only main shows, and comes off when its owner deletes its file, so
two quarantines, or a quarantine and a test taken off, never meet in one
file.

Every reader of the list, the net, changed-checks, nix-offload,
run-subtests and cadence, reads this folder once it holds a test's file, any
`.json` here, and the one file it was, quarantine.json beside it, only while
it holds none. A test's file that doesn't parse leaves the list unread, and
so does one any reader refuses, as below.
Until every reader on main and on the machine that runs the net reads it so,
the entries stay in that one file and this folder holds its note alone.

A file named for no test, holding no entry, or holding another test's entry
makes every reader read no quarantine at all, so
the-quarantine-holds-one-test-a-file refuses it before it merges
(`../quarantine-holds.py`). It refuses a test's file here while
quarantine.json still holds an entry too, since every reader would then pass
that entry over: the entries move here in one commit.
