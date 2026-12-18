# Scripts

Programs run by hand, by `pnpm`, by a user's merge gate or by the
host or a user timer: the load check, the check of what laying a
head costs each running session's cache (`lay-cost.ts`, run by name
before a lay), the merge and host gates, the
gate run laid on a machine kept for it (`hgate-run.sh`), the rules
such a run weighs a merged tree by (`merged-rules.sh`), the list
of what a gate reads of main's own tree (`judged-by-main.txt`), the
list of those among them that decide what a lane runs, a move of
which alone voids a pass begun before it
(`lanes-decided-by-main.txt`), the reader of both that says what
main moved of each under a pass (`gate-lists.sh`), the
list of paths both moved that such a run leaves to the rules
(`both-moved-by-rules.txt`), the list of those it leaves to the tests
that reach them (`both-moved-by-tests.txt`), the run of those
tests that are a host's on the hosts' runtime (`related-host.sh`),
the lookup of the mycelium client both it and the host gate reach
the node by (`host-attach.sh`), the
mover of the ref that names the newest main a gate judged, the
sensors, the measure of what each cell's hours took of it
(`cell-load.ts`), the sort of what a day's busiest cells were sent
(`talk-sorted.ts`), the count of the hyphae that stand with no end
(`hyphae-standing.ts`), the count of the person's lines that ask a
cell where it stands, what holds it or what it is for
(`asks-of-cells.ts`), the count of a day of the machine's own pains
(`own-pain.ts`), the count of the starts a machine's sessions
asked for and whether each came up, for each harness laid
(`restarts-came-up.ts`), the pass that keeps the compiled code pis
share bounded, in the temporary folder and in the login's runtime
folder, which a session starts as a run of its ends
(`age-compiled-code.ts`), the host rollout tools, the work-tree sweep a timer runs
outside the hosts, with its pass over sealed hyphae's temporary
folders (`pi-sweep-temps.ts`) and the passes it ends on over the trees of hyphae
nobody will come back to (`pi-sweep-hypha-trees.ts`) and the trees a
carry brought whose sessions have ended
(`pi-sweep-carried-trees.ts`), the readers a mycelium node runs for an ask it was
sent, the word a desk's shell runs at a press to say the person is
back, the void's door the launcher's agents daemon runs on each line
said at the talk line (`void-line.ts`), the count of a day's overlaps
between cells (`overlaps-day.ts`), the count of what a day's sessions
were told of their own record (`readings-day.ts`), the count of the
strains a day's sessions sensed of themselves and what came of each,
on a machine and over the realm (`strains-of-realm.ts`), and one-shot
migrators of the hypha store. Two folders hold programs of their own,
each described by its own README: `ssh-guard/`, the stand-ins an
agent's shell finds before ssh while the ssh guard is on, and
`head-lands/`, the program a writer runs to gate and land its own head,
the run it lays and what that run reads of the repository's waiting
lists first, kept out of this folder so that a change to them voids no
gate's pass.

Many entries because each is run by its path from somewhere outside
this folder: `package.json`, a user's merge-gate setting, the docs and
skills that name them, and the host gate's own match on `scripts/host-*`,
so a subfolder would move what every one of those names.

Run `pnpm lay-cost` before laying a change to what a session's
request leads with: a tool declared, hidden or reordered, the system
prompt, a hook on what is sent, or the cache life asked for. It
begins a session on origin's main (or `--from <ref>`), restarts it on
the checkout and says "Laying this will cost every running session
its cache" with the reason, or that it keeps it, and ends 1 or 0; it
ends 2 where it weighed nothing, which is never a pass. It weighs a
session's first turn on the checkout's own pi, says with each answer
what that leaves out, and no gate runs it.
