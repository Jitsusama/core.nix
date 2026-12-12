# The Command's Cases Kept Apart

The cases of `../../main.rs`, the command, that stand in files of
their own. The command's `mod tests` names this folder as where its
modules' files are read from, so a module of those cases is a file
here under its own module's name. The `path` line that says so
stands above the `cfg(test)` line, which stays straight over
`mod tests`: the red-first script finds the command's cases by that
pair of lines.

`its_own_node/` holds cases of what the command asks of its own
node.

`run_taken.rs` holds the cases of a run asked until a machine takes
it: one a machine's queue turned away asked of another, the runs
asked once, what a first refusal for cores or memory busy now ends
with, and the flag that tolerates a taint read each time it is said.
