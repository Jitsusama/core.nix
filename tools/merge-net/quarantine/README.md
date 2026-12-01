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
run-subtests, reads this folder through one crate, `modules/quarantine-list`:
run-subtests, written in Python, through the crate's program quarantine-at.
A test's file that doesn't parse leaves the list unread, and so does one any
reader refuses, as below. The list was one file, quarantine.json beside this
folder, until 2 December 2026; the readers still read that file at a commit
whose folder holds no test's file, so an older commit reads as it did. A
tree whose tools were built before they learnt the folder reads no
quarantine at all until it is rebased onto main, which rebuilds its shell.

A file named for no test, holding no entry, or holding another test's entry
makes every reader read no quarantine at all, so
the-quarantine-holds-one-test-a-file refuses it before it merges, with the
crate's own program and parser. It refuses quarantine.json beside a test's
file here too, whatever it holds, since every reader would pass its entries
over, and the net would write its next one there once this folder emptied:
the entries move here in the commit that takes it away.
