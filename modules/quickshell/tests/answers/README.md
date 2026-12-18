# Answers

The cases of the launcher's answers, one file a place: what's typed into it
and what has to come back, or that nothing should. `../answers.qml` imports
each file and runs its `run` in turn, in the order it lists them, so two
places' cases never share a file. A new place adds its file to both of that
root's lists.

`common.js` holds what more than one place's cases use: quoting what's typed,
reading a file the check copies beside the root, and the checker that counts
each case asked. It also holds the run of every place in turn, which says a
place whose cases throw by its file and the line it threw at and runs the
places after it. `throws.js` is no place of the launcher's: its cases hand
that run places that throw. Nor is `foot.js`: its cases are core's, of the
keys the foot keeps when it's short of room and of the marks that give way
to an entry's Return, dd and ss, in a file of their own so `core.js` stays
within the 500 lines a file may run to.
