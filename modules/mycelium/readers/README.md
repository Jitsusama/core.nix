# The Readers of Outside Sources

What reads each outside source this machine's cells sense, once a round
for all of them, and hands each node what its cells asked for, so no
cell asks the source itself. The reader each runs is sense-reader, in
`../sense-reader`; GitHub's program for it is in `../changes-github`.

| File          | What it holds                                              |
| ------------- | ---------------------------------------------------------- |
| `default.nix` | the readers' options, the changes reader's hosts and its   |
|               | units, and `rounds`, which `../home.nix` gives the others  |
| `rounds.nix`  | the unit, timer and stand that make any reader's rounds    |
|               | of one source, given what it reads and how often, and      |
|               | whether it says itself the source's receptor               |
| `lines.nix`   | the lines a check hands the locked node for a source a     |
|               | module says: every shape and field of its grammar, plain   |
|               | and at the longest, and a line as its reader hands one     |
| `taken.nix`   | the check that the locked node takes those lines, and      |
|               | refuses the ones no reader may hand it                     |
| `refs.nix`    | the refs reader: a named repository's main branch head for |
|               | cells, one program a repository's word                     |
| `refs-git.sh` | the program refs reads a repository by: one ls-remote a    |
|               | round, waiting longer after each failure                   |

The calendar's reader and the mail's are made of the same rounds beside
what they read, in `../../google/senses.nix`, and Slack's is its own
daemon (`../../slack`).

The readers a node is told, which read this machine's own sessions for
an ask from another machine, are another thing, in `../node-readers`.
