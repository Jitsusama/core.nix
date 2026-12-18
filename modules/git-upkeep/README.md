# git-upkeep

Runs git's own clean-up, `git maintenance run --auto`, each night in the repositories
under the roots an account names, one at a time, and says what the night found and did
in one line. git starts that clean-up by itself behind a lock a killed run leaves for
good, after which every run does nothing and says nothing; git-upkeep removes such a
lock once it is six hours old and nobody holds it, with the part-written packs a day
old beside it, and runs the clean-up itself.

An account that imports it names its roots, each with how many folders down it is
listed:

```nix
jitsusama.git-upkeep = {
  keep = [ { under = "src"; down = 4; } ];
  name = [ { under = ".local/state"; down = 2; } ];
  reads."/dev/nvme0n1" = "50M";
};
```

- `keep` is for roots where an agent's fenced command can't write a clone's config:
  git reads that config, so git is run only there.
- `name` is for every other root: its repositories are counted, and named once they
  are past git's bars, for a hand to clean. A root to name that lies in one to keep is
  refused, since the kept root's listing would reach it first.
- `reads` holds the job's reads from each disk it names, and the job starts only
  where each is there. A disk misnamed is a job that never starts and fails nothing:
  `systemctl --user status night-shift-git-upkeep` says it was skipped, and nothing
  else does.
- `unless` names further programs git mustn't start beside, each by its whole path:
  one lets git start only by ending 1, as `a-call-is-on` does where no call is on.
  So write one to end 1 only where it knows nothing is on, and with another code
  where it failed: a shell script that dies on a command's failure often ends 1 too.

A kept root is held against a clone's config, and against a link among what a fenced
command may write in one: a repository that holds a link is passed over, and one laid
as the run comes to it fails the night. A link laid while git is at work in the clone
is seen by nothing, so a kept root is no place for a session set on that.

An account that names no root gets the `git-upkeep` command and no job. On Linux the
job is night-shift's, tried three times an hour from 01:00 to 05:59, stopped after forty
minutes of a night for a later try to go on, and resting twenty hours once it has run;
`home.nix` says its bounds and why.

On a Mac the job is a launchd agent, started once a night at 03:09 at the lowest
priority. It starts once no call is on and no build is, asking every twenty minutes
until 05:49, asks both again before git starts in each repository, and is stopped an
hour after it started. A night the bars held is passed by and says so, as is one
launchd starts over twenty minutes late, which it does at the waking of a Mac that
slept through 03:09. One it starts before 03:09:00, as a clock stepped back a second
can make it, is passed by too, which is a night lost and not yet mended.

A build there is a cargo, a rustc, a `nix build`, the lock of what keeps a Mac's node
up, or any `nix` command root runs, which is how a machine's own update shows to the
account. That last is wider than a build, as a deletion from the store is one too, and
it has no bound in time. A bar met part way through a run ends that run, and the job is
taken up again at the next of the night's tries still due, as night-shift does on
Linux: the repositories already kept need nothing then, so it goes on from where the
bar met it. One met after the last try at 05:49 ends the night. Each run's line says
`barred by` and after how many repositories, which is the figure to watch.

## What Git's Clean-Up Drops

On git 2.56, which core's own pin gives the job, `git maintenance run --auto` is git's
geometric strategy. It folds nothing while under about 6,700 objects lie loose and no
two packs would fold into one. Otherwise it packs the loose objects and folds the small
packs, leaving a pack be while it outweighs those it would be folded with. Once none
does it folds every pack into one, and that whole fold drops what nothing reaches once
it is two weeks old, counted from the day of the pack that held it. It never runs `git
prune`, so a loose object nothing reaches stays however old.

A store over 1 GiB is given that fold's task alone, `--task=geometric-repack`. It folds
the same way, so it leaves the large pack be only while that outweighs the small ones
and rewrites the whole store once it doesn't; naming it only leaves git's other tasks
out.

On git 2.51 the plain run is git's gc, past 6,700 loose objects or 50 packs, which
drops the same and prunes the old loose objects too. The fold's task isn't in it, and
git ends 129 where it is named. The night's line names a repository as past git's bars
by those two figures on either git.

## A Shallow Repository

A repository whose history a shallow file cuts is only packed: git is given its
`loose-objects` and `incremental-repack` tasks alone, which pack the loose objects and
fold the small packs by the index over them, and take no object away. The night's line
counts them as `shallow and only packed`, one on the small step among them, which is
given the same two tasks and named there as well.

Everything past the cut is hidden from every walk git makes, so git's clean-up takes it
for reached by nothing and drops it once it is two weeks old, counted from the day of
the pack that held it. A clone cut by mistake, as a typed `git fetch --depth 400` cut a
shared one on 18 December 2026, would so lose what the cut hid for good on its machine
at a later night, to be had again only from its remote. One cut on purpose loses
nothing by the gentler fold.

Measured that day with git 2.56.0, the git core's own pin gives this job, in a clone of
40 commits cut to 5 by `git fetch --depth 5`, which hid 105 objects, each road run as
the job runs git:

| What was hidden, and the store beside it    | Road                      | Hidden left |
| ------------------------------------------- | ------------------------- | ----------- |
| In a pack 15 days old, 52 small packs       | `--auto` alone            | 0 of 105    |
| The same                                    | `--task=gc`               | 0 of 105    |
| The same                                    | `--task=geometric-repack` | 0 of 105    |
| The same                                    | the two tasks given here  | 105 of 105  |
| In a pack 40 s short of two weeks, the same | `--auto` alone            | 105 of 105  |
| That clone a minute later, 52 packs more    | `--auto` alone            | 0 of 105    |
| Loose and 15 days old, 52 small packs       | `--task=gc`               | 0 of 105    |
| The same                                    | `--task=geometric-repack` | 105 of 105  |
| In a pack 15 days old, 3 small packs        | `--task=geometric-repack` | 105 of 105  |

The two tasks given here left 105 of 105 in each of the eight cases they were run in,
hidden objects packed or loose, old or fresh, the store past git's bars by packs or by
loose objects, and again in the clone a minute past two weeks. The geometric fold drops
as the gc does whenever it folds every pack into one, which is why a shallow repository
gets neither. Where the pack that hides them outweighs the rest, as in the last row,
the fold leaves it be. git 2.51.2, whose `--auto` is its gc, dropped the same 105.

A repository counts as shallow where git doesn't say `false` to `git rev-parse
--is-shallow-repository` in the ten seconds it gets to read a config, or where a file
named `shallow` stands in it that git couldn't read. The fold is slower than git's own:
each night folds only as many small packs as together reach the size of the second
largest, so a shallow repository past git's bars may be named as past them for some
nights, with `since it is shallow, so git only packed it`.

## Reading a Night

- `journalctl --user -u night-shift-git-upkeep` holds each run's line. A run that
  failed opens it with `failed run:`, and that line and each resting try's are
  warnings there, which is how health hears of a failed night; night-shift says a try
  held by a call, the balance or a rest as a wait. What git itself said is marked
  `git said:`.
- `~/.local/state/git-upkeep/lines` keeps the last sixty lines, in a folder an
  agent's fenced command can write, so the journal is the one to go by.
- `~/.local/state/git-upkeep/failed` is the mark a failed run leaves, with what
  failed. The tries of the next twenty hours rest behind it, and a good run removes it.
- `~/.local/state/git-upkeep/small-steps` lists the repositories git was once stopped
  in under memory pressure, a path a line. Each gets git's smaller, incremental repack
  from then on, and nothing takes one off the list but removing its line by hand.
- `git-upkeep --look GIT STATE (--keep|--name) ROOT DEPTH...` says what a run would do
  and changes nothing; the unit's own command holds the words after `--then`.
- On a Mac `~/Library/Logs/git-upkeep.log` holds each night: the day, what barred the
  start and for how long, and the run's line, which opens with `failed run:` where it
  failed and says `barred by` where a call or a build ended it early.
- A Mac reads that log itself each morning at 07:39. Where the last three nights the
  job ran ended with none finished, it says `git upkeep: no finished run in the last 3
  nights it ran` as an error in the Mac's own log, which `health` shows under
  `git-upkeep`. It says so on the morning after each such night and on no other: a
  night a sleep passed by counts for nothing, so a Mac asleep through its nights says
  nothing, and nothing is said of a night once it is a day old. A night the starter
  refused, as for a bar that is no program, is one that didn't finish.
- Where the log is there and can't be read, being a link, a folder, a pipe or closed
  to the account, or failing part way through the read, the reader says `git upkeep:
  the log of its nights can't be read` the same way.
  `~/Library/Logs/git-upkeep-unkept.log` holds each morning's count, a line a day,
  and nothing trims it.
- Known wrongs, each read by nothing yet. A Mac whose agent never starts at all, or
  whose job stops running after it failed, logs no night, so the reader goes quiet the
  next morning. A log that is gone reads as no night yet. A night whose opening
  holds a date that can't be read is taken as long past, so three such say nothing.
  A third unfinished night whose morning the reader missed, as on a Mac shut from
  before 07:39 until over a day after the night opened, is never said: its age is
  taken for its having been told, and nothing records that it was. Three nights that
  said over eight mebibytes between them read as fewer than three, and say nothing.
  A night still waiting when a Mac wakes over four hours after it opened is read as
  unfinished that morning, though it then says it was passed by. Whoever can write
  the log decides what the reader finds in it: the fixed words keep a stranger's text
  out of the Mac's log, and nothing keeps a forged night out of the count. A night
  that finished kept what it could, which a lock, a link or a root that is gone may
  have made little: the night's own line says which. And the line speaks only for the
  roots this job is given: a repository another job keeps is that job's to speak for.

## Files

- `upkeep.sh` is the program, and its opening says what it leaves alone, what it only
  packs and why.
- `may-start.sh` lets a night's run start only while no call is on and the pool's
  balance isn't at work.
- `once-free.sh` starts a Mac's night once nothing bars it, and `a-build-is-on.sh`
  says whether a build is on there.
- `unkept.sh` reads a Mac's nights for ones that went unfinished, and
  `says-unkept.c`, built by `says-unkept.nix`, says the same line into the Mac's log.
- `git-upkeep-keeps-every-repository.sh`,
  `git-upkeep-waits-out-a-call-and-the-balance.sh`,
  `git-upkeep-waits-for-a-free-machine.sh` and `git-upkeep-says-unkept-nights.sh` are
  their tests, the first over
  repositories git itself makes.
