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
|               | of one source, given what it reads and how often           |
| `refs.nix`    | the refs reader: a named repository's main branch head for |
|               | cells, one program a repository's word                     |
| `refs-git.sh` | the program refs reads a repository by: one ls-remote a    |
|               | round, waiting longer after each failure                   |

The readers a node is told, which read this machine's own sessions for
an ask from another machine, are another thing, in `../node-readers`.
