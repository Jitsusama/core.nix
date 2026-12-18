# Head Lands

The programs by which a writer lands its own harness head, with no
cell asked along the way: one it runs where it works, the run that
one lays on a run machine, and what that run reads first.
[How a Head Lands][lands] says when to run them and what to do with
each answer.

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
  the lay is started again and said anew. While it waits it prints
  each step the run says, as the road carries it into `said/` and
  the run's name, so a refusal is read with its reason when it
  happens and a run that is weighed again isn't read as hung.
  Where the head moves a file
  `tools/merge-net/his-side.txt` lists, it says as it lays that a
  his-side reader must read the head, so the writer asks for that
  read while the run goes and not at its end. A read of origin that
  fails is made again, three times more at the most and each said,
  since a host that refuses one connection mostly takes the next; the
  run it lays does the same of its clone and of each read of main,
  and `hgate-run.sh` of its own.
- `laid-run.sh`: the run it lays, as that run's `run.sh`, which runs
  on the run machine in its own folder. It first reads three of the
  repository's waiting lists (`waiting-lists.sh`), and ends `RED`
  there, before a lane begins, where the head leaves one off. Then
  it runs the harness's whole gate (`../hgate-run.sh`, as
  origin's main holds it) at what git makes of main and the head,
  beside the checks the change moved, telling the checks a quarter
  of the run's cores and the gate the rest, so the two together ask
  no more than the run is held to; weighs the merged folder where
  main moved it meanwhile, or gates again where that can't weigh the
  move; and last asks `merge-net ready`, naming what each left. Where
  ready's one no is that no his-side reader has read the head yet, it
  asks again for fifteen minutes, for a read written meanwhile. Its
  `out/result.txt` opens `GREEN`, `RED` or `NOT RUN`. Each step is a
  line of `out/steps.txt` and, for the road to carry as the run
  goes, of `out/said.txt`; the line of a refusal says ready's
  reason. A refusal for a held count the head itself raises past
  main's room ends the run at once, with the count, the rise and the
  room in that line, and isn't weighed again as main moves.
- `waiting-lists.sh`: what the run reads before it builds anything,
  main's copy as the other two are. It judges three rules of the
  repository at what git makes of main and the head, each holding a
  list under core's `tests/repository` that a head moves by taking a
  line out or giving a folder its note: `stands-alone-waits`,
  `stands-alone-holds` and `every-folder-says-what-it-holds`. A head
  that left one off passed every lane and was refused at the run's
  end, half an hour in. The program counts nothing itself: it lays
  that tree in the run's folder, whole, and runs each rule's own
  script over it as the rule's check does, in about ten seconds. It
  ends 1 only where a rule passes at main alone and fails at that
  tree, with a line for each count: the list's file, what it holds,
  what the tree counts and what to write there. A rule it can't read
  so is said in the run's steps, on a line opening `lists unread: `,
  and left to the run's end, so it refuses no head that end would
  pass: one whose script the head moves, one whose Nix file no
  longer runs it by the lines the program knows (it names the line,
  and is taught the new one), one a machine with no ripgrep can't
  count, and one that fails at main too, which is main's own red.

  All three are read against the whole tree, so none is left for the
  run's end for want of one. What that end still judges alone: every
  other rule of the repository, which a writer runs in its own tree
  with `tools/rules-here/rules-here.sh`; a list as main moves it
  after the run began; and, for the folders' list, the head's own
  tree, which the run's checks read where this reads what git makes
  of the two, so a folder only the two together leave silent is
  refused here and would have passed there, to fail on main.

They live in a folder of their own, and not beside the gate's scripts,
because `../judged-by-main.txt` lists `harness/scripts/*.sh` as what a
gate reads of main's own tree: a program there that changed would void
every pass then in flight, and none of these judges anything a pass
stands on: what `waiting-lists.sh` refuses, the run's end refuses too.

A writer runs main's copy, never its checkout's, so a head can't bring
the program that lands it:

```bash
git fetch -q origin main &&
  git show FETCH_HEAD:harness/scripts/head-lands/lay.sh |
  bash -s -- ADDRESS HEAD_SHA BRANCH
```

None of them names a machine. A machine with a run road says where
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

A road carries what a run says as it goes by one file. The run only
ever adds whole lines to `out/said.txt` in its own folder, each of
printable bytes and under a thousand of them, and the road adds what
is new there to `said/` and the run's name in its folder at the
writer's seat, a whole line at a time. A road that carries nothing
before a run's end costs the writer only the wait: the run's result
holds every step.

[lands]: ../../docs/before-the-gate.md#how-a-head-lands
