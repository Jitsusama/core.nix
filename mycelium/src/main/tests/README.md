# The Command's Cases Kept Apart

The cases of `../../main.rs`, the command, that stand in files of
their own. The command's `mod tests` names this folder as where its
modules' files are read from, so a module of those cases is a file
here under its own module's name. The `path` line that says so
stands above the `cfg(test)` line, which stays straight over
`mod tests`: the red-first script finds the command's cases by that
pair of lines.

`held_own.rs` holds the case of the hold a session runs in, asked
of a node that takes the ask and never answers: the command gives
up for its own bound and says so, where it read on for ever.

`its_own_node/` holds cases of what the command asks of its own
node.

`share_flags.rs` holds the cases of the flag by which a share gives
a machine its quest for a session there: its new word and its old
ask the same share, are taken only where a machine is named, are
refused beside the same flags, and help shows the new alone and
says what the flag gives by no word that begins as its older one.

`run_taken.rs` holds the cases of a run asked until a machine takes
it: one a machine's queue turned away asked of another, the runs
asked once, what a first refusal for cores or memory busy now ends
with, the flag that tolerates a taint read each time it is said,
the flag that names the commit a run runs at, refused beside a
folder or input, and such a run asked on a worker machine, which
goes by its worker socket as its machine, its commit and its
command.

`send_flags.rs` holds the cases of the flag by which a send is said
for a program that is no session: taken in place of a session's
name, refused beside one and beside another realm, and a label no
node takes refused as it is typed.
