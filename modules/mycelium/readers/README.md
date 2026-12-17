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
| `refs.nix`    | the refs reader: for cells, the head of a named            |
|               | repository's main branch, of a branch by its name and of   |
|               | each ref the machine names beside them, one program a      |
|               | repository's word                                          |
| `refs-git.sh` | the program refs reads a repository by: one ls-remote a    |
|               | round for every ref wanted, a named branch that isn't      |
|               | there said with no commit, a unit above the refs named     |
|               | beside the branches read as each of them, waiting longer   |
|               | after each failure and after an answer that lists nothing  |
| `typed.nix`   | the typed reader: that the person typed a line to a        |
|               | session of this machine, for the home realm's cells, under |
|               | the word the machine gives itself                          |
| `typed-lines.sh` | the program typed reads the harness's record of the     |
|               | person's lines by: on from where it last read, one line a  |
|               | session a round, and never a word of one                   |
| `ordered.sh`  | the check that systemd starts a reader's stand, rounds and |
|               | timer at login in an order it keeps, with no cycle         |

The calendar's reader and the mail's are made of the same rounds beside
what they read, in `../../google/senses.nix`, and Slack's is its own
daemon (`../../slack`).

The readers a node is told, which read this machine's own sessions for
an ask from another machine, are another thing, in `../node-readers`.
