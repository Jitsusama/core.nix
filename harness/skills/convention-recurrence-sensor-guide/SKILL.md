---
name: convention-recurrence-sensor-guide
description: >
  Count whether convention corrections recur in pi's session
  logs before and after a gate, and run the learning sensor. Use
  to pick a harness change and to check it bent the count down.
---

# Convention Recurrence Sensor

The convention gates exist to stop the same correction being
typed twice. This sensor measures whether they work: it counts
how often a convention correction recurs in the session logs, by
category and by week, so a recurring category that bends down
after the gates ship is the evidence the fix landed.

The same query that diagnosed the problem is the sensor that
tracks the fix. There is no separate instrumentation to trust.

## Running It

```bash
node scripts/convention-recurrence.ts [--since YYYY-MM-DD] [--here]
```

Node strips the TypeScript types and runs the file directly; no
build step is involved. A `MODULE_TYPELESS_PACKAGE_JSON` warning
on stderr is benign, the output is on stdout. `--since` limits
the scan to logs on or after a date.

Both sensors also read the sessions whose logs the backup has
removed from the machine, reading each back from Drive through
session-backup's index and deleting the copy once it's read. A
copy takes a second or two, so `--here` reads only the machine's
logs, the last 90 days, for a quick look. Each says on stderr
how many logs on Drive went unread, and why.

The output is a tab-separated table, one row per ISO week, one
column per category. Each cell is the number of distinct
sessions that quarter a correction in that category that week,
so a single ranty session counts once, not ten times. Distinct
sessions per week is the right grain for "does this keep coming
back".

## The Categories

The classifier looks for the strong correction signals, not
every phrasing. It favours precision over recall: a trend that
bends is the goal, not a precise census.

- **emdash**: a complaint about emdashes, or the character or its
  escape appearing in a correction.
- **spelling**: a Canadian-versus-American or British spelling
  correction.
- **sections**: a rebuke about inventing or adding sections to a
  PR or issue body.
- **slack-format**: a correction about pipe tables, malformed
  lists or image embeds in Slack.
- **commit**: a correction about conventional-commit shape or
  imperative mood.

The patterns live in `scripts/convention-recurrence.ts` and are
exercised by `tests/scripts/convention-recurrence.test.ts`. Tune
them there if a real correction is being missed; keep precision
high so the trend stays meaningful.

## Recorded Baseline

Captured 2026-05-31, scanning from 2026-04-01, before the
convention gates and the resident block had any effect. Distinct
sessions per week:

| Week     | emdash | spelling | sections | slack-format | commit |
|----------|--------|----------|----------|--------------|--------|
| 2026-W14 | 13     | 0        | 0        | 0            | 0      |
| 2026-W15 | 5      | 0        | 0        | 0            | 0      |
| 2026-W16 | 11     | 1        | 0        | 0            | 0      |
| 2026-W17 | 3      | 2        | 1        | 0            | 1      |
| 2026-W18 | 5      | 0        | 0        | 1            | 1      |
| 2026-W19 | 3      | 1        | 1        | 2            | 1      |
| 2026-W20 | 2      | 0        | 6        | 0            | 1      |
| 2026-W21 | 7      | 1        | 6        | 1            | 4      |
| 2026-W22 | 6      | 0        | 2        | 0            | 3      |

emdash recurs every single week, sections spike in the closing
weeks, and spelling, slack-format and commit recur
intermittently. These are the curves to watch. Re-run a few
weeks after the gates have been active and compare: the
convention categories should bend toward zero as the gates catch
violations before they reach a correction.

## What It Does Not Measure

This counts corrections the person typed, the pain the gates remove.
It does not count the gate blocks themselves (those are the gates
working, not the person correcting). A separate rise in gate blocks
with a fall in the person's corrections is the healthy signature: the
gates are absorbing the corrections the person used to type.

## The Learning Sensor

The gate blocks, and the mistakes no gate catches, are what the
learning sensor counts:

```bash
node scripts/learning-sensor.ts [--since YYYY-MM-DD] [--top N] [--json <file>] [--here]
```

It writes a markdown report to stdout: the sessions active each
week, then the top groups of each kind with distinct sessions per
week. `--json` also writes every group with a few samples, for
checking a group against what the logs say.

- **Refusals**: a harness tool answered `⊘`. Grouped by the
  refusal's first line, with each bullet under it (a section over
  its limit, say) counted again as a reason.
- **Guards**: a call a harness guard refused, a blocking guard's
  or a redirecting guard's (a long `sleep`), and a call a guard
  let run and spoke to on its result (a tracked file rewritten
  from the shell, `git stash`), read from the report it left.
  Ordinary command failures are left out.
- **Overrides**: a redirect made again unchanged, so it went
  through, read from the guard report it left.
- **Habits**: a tool call that breaks a standing rule no guard
  catches, such as `nice` added or a plan read whole. Heredoc
  bodies are cut before matching.
- **Context grown large**: a turn that read 400k tokens or more,
  and a compaction a run overtook (the `compaction-stalled` entry).
  Calls count turns and stalls, not only sessions.
- **Blocked with nothing to wake it**: an unattended run that ended
  `Blocked:` with no job, question, hold or Needs You item of its
  own out, sent back once or left to rest (the `away-blocked-unwoken`
  entry).

Refusals, guards and overrides are exact. Habits are patterns, so check a
group's samples before acting on it. A group that recurs across
many sessions is a candidate harness change: a refusal that
loops wants a better answer or an automatic fix, and a habit
wants a guard or a line in the standing context. Re-run it after
the change lands, and compare that group's sessions per week
against the sessions active, since a short week reads lower.
The harness owner reviews each suggested change.

The measure runs the sensor beside the `spend` tool's audit,
with no pi session, and writes one report to the state
directory's `measure/` folder, named for the day it ends. A
day's measure audits the last 24 hours against the 24 before,
and counts the sensor's last seven days day by day, so a change
shows within a day of landing; `--week` measures the week
instead:

```bash
node scripts/measure.ts [--week] [--out <file>] [--top N]
```

It is what the daily timer runs, and what each re-take reads.
The sensor alone counts by day with `--by day`.

## The Ask Sensor

The asks that reached the person, and what he did with each, are
what the ask sensor counts:

```bash
node scripts/ask-sensor.ts [--days N] [--json <file>] [--samples <file>]
```

It reads this machine's session logs for the last seven days and
prints a row a UTC day. An ask is a run's last reply marked
`Needs you:`, a `Blocked:` line, a question a run closed on, a
question on the ask tool's panel, a look with choices or a to-do. What
he did with it is read from the first line he said to that session
after it, from his pick, or from the session's own taking back:

- **answered**: he said something more than a yes, or picked an
  answer.
- **bare-yes**: he said yes and nothing more, so the session's
  own choice stood.
- **yours-to-settle**: his line says the session should have
  settled it ("why are you asking me", "figure it out").
- **not-understood**: his line asks what is being asked.
- **taken-back**: the session ended the ask itself before he said
  anything, so it never needed him. Where the line that took it
  back says he answered elsewhere (a gate's own panel, a row), it
  reads answered.
- **carried**: the session took it back to ask it again on the
  machine it was carried to, whose count holds it from there.
- **unanswered** and **open**: it stood a day with no word of his,
  or stands less than a day old.

Settleable is yours-to-settle and taken-back together: the asks a
cell could have settled. Its share of the day's asks, and the
day's lines of his that say he should not have been asked, are
the two figures to bend to zero. Under the table, each ask's kind
of decision is read from its own words: production, spending,
his-name, no-undo, access and taste are his by the rules every
session reads; go-ahead, choice and other are where a cell's own
judgement is most often enough. A bare yes to one of those is
the nearest sign of an ask he would have approved anyway; its
kinds are said apart and are not counted settleable. A change
to how sessions ask aims at the commonest settleable kind, and
the days after it lands say whether it worked.

The table's last two columns read the send-back before an ask
(`extensions/away-workflow/settle-first.ts`). Held-first is
asks sent back to their session to settle first, which never
reached him; went-on is those whose next run ended with no ask.
That is what sessions settled themselves once told to, and the
one place a decision that was his could have been made without
him: read each by eye in the samples file, where its line stands
beside the answering run's last line, and sort it as his or the
session's. One that was his means the send-back's words change.

The readings are patterns, in `scripts/ask-words.ts`, so check
them before acting: `--samples` writes each ask's reading beside
its own words, a session's and never his, to a file kept to the
account. No word of his is written anywhere. An answered ask may
be one he answered while thinking it should not have reached
him, approvals at a gate and secret asks are not read, and each
machine counts its own sessions, so the whole is the machines'
rows added. The daily measure holds this table.

The machines' rows are added by one command, with no cell on any
of them asked:

```bash
node scripts/asks-of-realm.ts [--day YYYY-MM-DD]
```

Each machine writes its days as numbers to
`counts/<day>/asks-reached.json`, where a run from another machine
reads them: the daily measure does where a timer runs it, and a
session's closed-day count does on a worker machine. The command
asks every ready machine for the day's file and prints the
machines that had any ask side by side with their sum; the daily
measure ends on the same reading. A machine that keeps more than
one realm's sessions writes none, so its row is read from its
own measure. A worker's file is written soon after its day
closes, so an ask he answers the day after reads open in it.
