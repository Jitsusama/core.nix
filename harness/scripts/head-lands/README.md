# Head Lands

The two programs by which a writer lands its own harness head, with no
cell asked along the way: one it runs where it works, and the run that
one lays on a run machine. [How a Head Lands][lands] says when to run
them and what to do with each answer.

- `lay.sh`: what the writer runs, once its head is pushed and proposed.
  It reads origin, refuses in seconds a head that can't land (the
  branch isn't at it, main holds it, git can't join it with main, it
  moves nothing under `harness/`) with the step that mends it, lays
  one run folder in the machine's run road, waits for that run's end
  and prints its result. It ends 0 only where the repository's gate
  wrote its yes on the head, and then the writer merges its own change.
  Run again for a head already laid, it lays nothing and waits for the
  same run, so a wait that ran out is taken up by running it again.
  While it waits it says so in the road's folder, `waits/` and the
  run's name, holding the pid of a live program named for the run: a
  road that reads that file says nothing on the mesh of an end a
  writer's own program is about to read. A waiter that dies under
  the lay is started again and said anew. Where the head moves a file
  `tools/merge-net/his-side.txt` lists, it says as it lays that a
  his-side reader must read the head, so the writer asks for that
  read while the run goes and not at its end.
- `laid-run.sh`: the run it lays, as that run's `run.sh`, which runs
  on the run machine in its own folder. It runs the harness's whole gate (`../hgate-run.sh`, as
  origin's main holds it) at what git makes of main and the head,
  beside the checks the change moved; weighs the merged folder where
  main moved it meanwhile, or gates again where that can't weigh the
  move; and last asks `merge-net ready`, naming what each left. Where
  ready's one no is that no his-side reader has read the head yet, it
  asks again for fifteen minutes, for a read written meanwhile. Its
  `out/result.txt` opens `GREEN`, `RED` or `NOT RUN`.

Both live in a folder of their own, and not beside the gate's scripts,
because `../judged-by-main.txt` lists `harness/scripts/*.sh` as what a
gate reads of main's own tree: a program there that changed would void
every pass then in flight, and neither of these judges anything.

A writer runs main's copy, never its checkout's, so a head can't bring
the program that lands it:

```bash
git fetch -q origin main &&
  git show FETCH_HEAD:harness/scripts/head-lands/lay.sh |
  bash -s -- ADDRESS HEAD_SHA BRANCH
```

Neither program names a machine. A machine with a run road says where
it lies, and what a run on its run machines begins with, in one file
of its own, `head-lands/machine.sh`: bash that `lay.sh` writes into
each run ahead of the program, with a `# road FOLDER` line and a
`# carried FOLDER` line among its comments. The machine's setup lays
it for every account under `/etc/xdg`, and an account may lay its own
under `~/.config`, which is read first. On a machine with neither
`lay.sh` ends 69 and lays nothing; a writer whose machine has a run
road and no file yet writes the account's own. The head of each
program says its other settings: how long to wait, how many cores to
ask for, and the repository.

[lands]: ../../docs/before-the-gate.md#how-a-head-lands
