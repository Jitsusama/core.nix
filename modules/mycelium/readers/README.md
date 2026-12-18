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
|               | of one source, given what it reads and how often,          |
|               | whether it says itself the source's receptor, and the      |
|               | folders whose moving starts a round at once                |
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
| `runs.nix`    | the runs reader: for cells, how a run kept for them ended, |
|               | by the name it was laid under, on each road the machine    |
|               | names with the folder it lays its ended runs in, a round   |
|               | as soon as that folder moves                               |
| `runs-ended.sh` | the program runs reads a road's folder by: each wanted   |
|               | run's file there, said as passed, failed or stopped with   |
|               | its code and when it ended, and never another word of it   |
| `runs-ended-cases.sh` | the cases `runs-ended.sh` is held to, over a folder |
|               | it makes: what is said of a run, what is left unsaid, and  |
|               | that three hundred runs start no more programs than one    |
| `runs-reads-a-road.sh` | the check that the program a machine's reader is  |
|               | told for a road reads the folder the machine names, and    |
|               | holds those cases as the machine packages it               |
| `names.nix`   | whether the mycelium a machine's nodes are built from      |
|               | reads a part of a unit a cell spells for itself, which     |
|               | refs and runs each say a shape by only where it does       |
| `said.nix`    | the readers of the sources a module outside this one says: |
|               | the same rounds, over the programs that module names for   |
|               | each first part of the source's units                      |
| `spend.nix`   | the spend reader: what the account's AI use has cost, for  |
|               | cells, as whole dollars today and this month, the account  |
|               | whole and one hypha by its tag, under the word the machine |
|               | gives its watch                                            |
| `spend-counts.sh` | the program spend reads spend-watch by: the account    |
|               | from what the watch's last pass summed, asked on its       |
|               | socket, as what the budgets that aren't the person's own   |
|               | paid, a hypha from its collection as a floor where the     |
|               | realm's folder of hyphae shows it to be the realm's and no |
|               | other budget paid that month, and nothing a pass older     |
|               | than eleven minutes summed                                 |
| `tests/`      | what holds the spend reader's program: its cases with a    |
|               | stand-in socat, the packaged program against a socket that |
|               | answers as the watch does, and each key it reads held to   |
|               | the line of spend-watch's source that writes it; the other |
|               | readers' tests are in `../tests`                           |
| `ordered.sh`  | the check that systemd starts a reader's stand, rounds,    |
|               | timer and path unit at login in an order it keeps, with    |
|               | no cycle; given the unit that moves the state folder       |
|               | (`../state-subvolume`), that the move is ordered           |
|               | before the rounds and the stand, and that ordering it      |
|               | before the timer or the path unit would close a cycle      |

The calendar's reader and the mail's are made of the same rounds beside
what they read, in `../../google/senses.nix`, and Slack's is its own
daemon (`../../slack`).

The readers a node is told, which read this machine's own sessions for
an ask from another machine, are another thing, in `../node-readers`.
