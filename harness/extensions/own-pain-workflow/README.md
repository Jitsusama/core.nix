# Own Pain Workflow

Every session reads its own finished calls for a pain, a call that was
refused or a tool that failed, and keeps each as a line in one file
for the machine. The session whose call makes a pain sore is told,
once, and puts it to the network as a need, so a cell takes up the
cause. A program with no session in it says its own pain into the
same file, and the next session on the machine is told of one gone
sore. No cell watches for it and no person says so.

## Why It Exists

Until 16 December 2026 what slowed or blocked the sessions was found
by one watcher cell, reading the laptop's logs every twenty minutes
and putting each cause to its owner, and by Joel. That day he said:
"I really don't want to have to rely on dedicated cells that the
system maintains keeping the system in check either. those won't
scale. the system has to somehow know when it is lacking a need and
materialize those sorts of cells around their area of concern." He
named no watcher in them; that they rule such a one out is how the
cells that built this read them.

The record was already there to be read where it happens. On one
cloud machine, in 53 session logs of 7 to 16 December:

- a pull request's description was refused for its shape 93 times in
  15 sessions;
- an edit was held for another session's 188 times;
- a search failed 9 times in 7 sessions for want of a lent token.

Each session met its own share and went on. Nobody was told. So each
session now counts what it meets into one file, and the count itself
says when a pain has become the machine's.

The learning sensor (`scripts/learning-sensor.ts`, in the daily
measure) already adds refusals up from the logs, a day or a week
after, into a report its reader acts on. This is the other half: read
as the call ends, and put to a cell with no reader between.

## What Is Read

As each tool call ends, a rule reads it (`lib/internal/pain/met.ts`):

- **refused**: a guard, an interceptor or a lease stopped the call
  before it ran; or a tool other than `bash`, `codemode`, `read`,
  `edit` and `write` ran and its answer opens with the harness's mark
  for no, `⊘`, or the mesh's "Not sent:".
- **failed**: a tool ran and answered with an error. `bash`,
  `codemode`, `read`, `edit` and `write` are left out: a failing test
  and an edit whose old text was not there are the work's own answers.

Five things that look like a pain are none:

- a call the run's stop ended, before or as it ran;
- the person's own no at a gate, as "User rejected the commit.";
- the model's own slip, answered before any tool runs: a call cut at
  the output limit, arguments that fail their check, a tool that is
  not there, a call a restart cut;
- what `bash`, `codemode` and the file tools print, however it opens:
  a file whose first line is `⊘` is content, and often a stranger's;
- a replay the `work` tool halted at a conflict, its answer naming
  the paths left unmerged: two sides changed the same lines and the
  tool did its work. A halt that names no unmerged path is still
  read, and so is one that is the session's last halt over again, at
  the same commit on the same paths: a resume that changed nothing.
  A stack's restack halted at a conflict is still read as refused.

A pain is known again by its signature: its kind, its tool and the
first six words of its answer's first line, with quoted text, paths,
addresses, ids and numbers made alike. Those six words are all that
is kept of an answer; they can still hold a bare name it opened with.

Known wrong: a guard that words one refusal two ways counts as two
pains, and two refusals that open alike as one. A tool the harness
does not own that prints `⊘` first is read as refusing. A bash that
fails for the machine's reasons is not read from the call: the
program it ran says so itself, where its owner has it do so (below).
Nor is a wait on another cell, a retry of a call that then passed, or
work done twice: a refused call and a failed tool are the first kinds
moved here from the watcher.

## What a Program Says of Itself

A unit that failed, a machine's update whose try did not take and a
gate red for a reason not its change's have no session in them: the
watcher read them off one laptop's journals every twenty minutes. The
program says each as it happens:

```sh
node scripts/own-pain.ts met failed machine-update \
  "The first copy failed" || true
```

The kind is `refused` or `failed`, then the program's own name, of
letters, digits and `. _ -` alone, then fixed words of the program's
own: what it would tell a person, never output passed through, since
a session is told them. The line is kept as a session's is, the first
six words with what differs made alike and no quote mark left in
them, under `program` where a session's id is and `program:` and the
name where a tool's is. So a program's lines never count toward a
tool's pain, whatever it is named.

The line is kept where the account and realm the command runs as keep
theirs. So it runs as the account whose sessions are to be told, with
their realm in its environment as they have it. As root, or where the
folder is another account's, it keeps nothing: root's files there are
ones the sessions can't use. It says where the line was kept, or on
standard error why it was not, and exits 0 either way, 2 only where
it was asked wrongly. A node that can't load the script exits
otherwise, which is why the line above ends as it does.

A tool of this package that finds a pain no finished call shows says
it the same way without starting a node, through `sayProgramPain`
(`lib/internal/pain/said.ts`). The hypha tool does, as
`program:hypha-state`: a hypha open with nobody alive, and a hypha
with two live sessions, each hypha once a day
(`extensions/quest-workflow/sessions/hypha-state.ts`). So five hyphae
left open on one machine in a day are sore, and one alone never is.

A session's calls pace themselves and a program that loops does not,
so thirty lines an hour are kept of all the machine's programs
together, and three of their pains a day are marked sore. A week of
thirty an hour is under the file's bound, so no program turns the
sessions' own lines out of it; past either, the command says so.

A program that says a pain only once it has counted it to a bar of
its own, as the mesh's node does a kind of refusal a machine made
three times in a day, says `counted` where the line above says `met`.
Its one line is sore: five would be five days of it. The hour and
the day bind it as they do the rest, and the session told reads that
the program counted it, in place of how often it was said.

Known wrong of `counted`: a line the hour or the day turns away is
the only one its program says that day, so nobody is told of it; the
command says so on standard error and still exits 0, and the program
says it again a day on. Three counted kinds use the day's three
marks with three lines, where pains said with `met` need fifteen.
The day's bound is read under one pain's lock, so kinds said in the
same moment can pass it. A harness from before the word reads
`counted` as a day, says it names none and exits 2, so a program
takes the word up only once every machine it runs on holds it; and a
session on such a harness that looks first drops the mark's
`counted`, after which the telling says «1 time in a day».

Known wrong: a program says its pain only where its owner added the
line to it, so each such kind is moved by the cell that holds the
program. One with no node and no path to the script says it another
way that core lays beside the harness: a line in the journal, or
the one command the whole harness carries. Six words are all a need's taker gets of what the
program said; the rest is in the program's own record on the machine
the need names. Whoever can run the command as the account chooses
six words a session is told; the telling says they are the program's
and no instruction.

## The File

`~/.local/state/pi/agentic-harness.pi/own-pain/pains.jsonl`, one for
every session that shares that state folder. A machine in two realms
keeps one for each, as it keeps their meshes apart. A line for each
pain:

```json
{"kind":"refused","tool":"review_offer","words":"⊘ This pull request body is","sign":"pain-3f0c9a1b2d","at":"2026-12-16T12:00:00.000Z","session":"01a27d62-fbd4-70a1-80a3-93083554e3a0"}
```

Past 1 MiB the file moves aside to `pains.jsonl.1`, replacing the one
there. Both are the account's alone. A line that can't be written is
lost and nothing says so: no call waits on its count. A line read
back counts only as the pain its own words sign, so a session is told
nothing of a line that is not whole. What writes there is the
account's own, a session or a program it runs.

## When a Pain Is Sore

Five of one signature in 24 hours on the machine, in whatever
sessions, make it sore (`lib/internal/pain/sore.ts`). The session
whose call is the one that makes it so is told within its run, in a
message that starts no turn: the count, the newest of the lines behind
it, and the one thing to do, which is to put the pain to the network
with `mesh_send` to `need`, as a question, with the pain's signature
in the text and, after it, when the pain was last met, as
`pain-3f0c9a1b2d met 2026-12-17T14:02Z`. The mesh reads that time
where a hypha that has ended holds the signature: a pain met on a
later day than the hypha was last written goes its way as a new
need, and one this machine still counts from before stays held. The
session writes the need itself, since it holds the
refusal whole and a need is routed by words of the work, which no
rule can choose.

The pain's mark, `own-pain/<signature>.sore`, read and written by one
session at a time, is what has one session of many told. It keeps
what became of the finding:

- **put**: a session the pain was told to sent a message, or started
  a cell, whose words hold the signature. Nothing more is said of the
  pain for a week. A need the mesh started a cell for is a put too:
  its answer opens «Not sent to a live cell», says «So a cell was
  started for it» and comes as an error, and the need is held by that
  cell. Where such an answer says a cell may have started, or was
  asked for by another need of the same words, nothing is put and no
  pain is counted: the answer says when to ask again. A send of a session never told
  is no put: cells name a pain to each other in talk of it, and the
  first pain to go sore on a machine read as put for that. Known
  wrong: a told session
  whose log rolls over before it sends puts under an id the mark
  never told, so its need is on the network and the day says «not
  put», and the next session to meet the pain is told too.
- **its own**: the told session said the pain was its own doing and
  no cell's to mend, by one bash call that only echoes the pain's
  signature, `mine:` and why in a few words, as its telling says.
  Nothing more is said of the pain for a week, and the day counts it
  apart.
- **held**: the told session's need came back unsent with the mesh
  naming a hypha whose summary holds the same signature. The pain's
  signature is the same on every machine, so the mesh finds the hypha
  a first machine's need started and sends a later machine's to
  nobody. The mark keeps the hypha's tag as the put, and the cell the
  mesh said was on it; nothing more is said of the pain for a week,
  the answer is no pain of the send's, and the day counts it apart
  from a put, with no minutes, saying how many were held by a hypha
  no live cell was on. The answer is known by its first line whole,
  as the mesh writes it, which a test of the mesh's holds it to.
- **given back**: the told session's run ended with nothing put, so
  the next other session to meet the pain is told in its place. After
  three the pain is left, and counted as found and not put.
- **run out**: a session told and then killed gives nothing back, so
  thirty minutes on the next to meet the pain is told. So is one whose
  telling waits behind a call that runs longer than that.

Whether there is a cause for a cell at all is a judgement only the
session can make. The first pain to go sore on a machine, on 16
December 2026, was five calls to one tool that a session's own clock
had cut short within seven minutes. The session weighed its telling,
put nothing, and was right; the count could then only say "not put"
and tell the next two sessions the same. So a session that alone met
a pain is told how to say so:

```sh
echo "pain-3f0c9a1b2d mine: a clock of my own cut them short"
```

The echo does nothing. The reading takes the word from the call
itself, as it takes a put from a send, because a session's commands
run fenced and can write nothing where the count is kept, and because
the reading knows which session is speaking. It keeps six words of
why, made alike as a pain's own are, and says under the echo's own
answer whether the word was kept or why not. The word is kept only
from the session last told, only where every line of the pain in the
day is that session's, and never of a program's pain: one session
can speak for no other's calls. A put outranks it: a pain its
session goes on to put after all is counted as put.

A session is told of a pain once while its mark lasts. One whose run
had ended by the time its call was counted is not told: the telling
is unmade, and uses none of the three.

A session with no `mesh_send` among its tools, a subagent, is never
the one told: its line is kept, and the pain is left for a session
that can put it.

A program's pain gone sore is kept as a mark with nobody told, since
a program can put nothing to the network. A session that could looks
for one as a call of its own ends that met no pain, no oftener than
every five minutes, and the first to look is told in words that say
it met none of it. From there the mark goes as any other: put, given
back, or run out, three sessions at most. The mark keeps when the
program last said the pain and it was sore still, and one it has not
said so for a day is told to nobody.

A look also takes away any mark found sore a fortnight before, which
is past its week and past the week a count reads back, so the marks a
look reads stay those of a fortnight.

A mark lasts a week. A pain still sore after that is found afresh and
said again, which is the check on whatever was done about it.

Known wrong: a mark is a machine's, so a pain sore on twenty machines
has a session told on each. Where a hypha holds it already, each of
those sessions writes a need that goes to nobody, at the cost of one
send; on a machine whose mesh is from before that answer, the need
still reaches the cell that holds it. A held pain is quiet for its
week whether or not the hypha's mend held, and whether or not a cell
is on the hypha: one sore again after its hypha ended is said apart
in the day and told to nobody where the mesh can't tell it hurt
since, as on the day the hypha ended, or where another machine's
node answers for the hypha. A hypha holds a pain by its summary's
words alone, so a cell that lists a pain's signature there for any
reason is answered as its holder to every machine. The mesh reads the first signature of
a need, so a second pain named in the same need is neither held nor
put, and its telling runs out. A harness from before this reads a
held mark as put to a cell. A need is routed by the words
its session chose, and may reach a cell that says it is not its own.
A program's pain waits on a session being at work on the machine: on
one with none, it stands in the count as found and not put. A told
session's word that a pain was its own is taken as said: one that
calls a real cause its own quiets it for the week, on that machine,
and the day's count is where its six words of why are read. Nothing
takes the word back but removing the mark by hand. A session still
running the harness before this drops the word when it next writes
the mark, so in the days sessions take it up a pain said one's own
can be told once more.

## The Record of Strains

A sore pain's moves are also lines of the mesh's record of strains
(`lib/mesh/strain.ts`, a file a UTC day in the mesh's folder), for a
count of a day's strains to read a pain beside a cell overloaded and
a cell at rest. The strain is the pain's kind and signature,
`strain/refused/pain-3f0c9a1b2d`, and its moves are `stands` as it is
found sore, `needed` with the cell the need reached, and `unneeded`
where a told session's run ended with nothing put, the session said
the pain was its own doing, or, marked as held back, the mesh
answered that a hypha holds the pain already. A line says the
tool or the program and the counts, and none of the pain's words,
which the pains file keeps to the account alone.

Nothing decides by these lines: the mark is what the sessions go by,
and the record's two readers in this tree take only their own kinds.
No count in this tree reads a pain's lines yet; the cell that keeps
the record reads a day of it with a script of its own.

## The Count

`node scripts/own-pain.ts [YYYY-MM-DD] [--json]` says one UTC day of
the machine it runs on: how many calls met a pain, how many pains its
programs said of their own, which went sore, how many of those a
session put to the network, how many a told session said were its
own doing, and the median minutes from a pain's first call to its
put. The daily measure says the same count as a
section, a row for each of the seven whole days before it.

Known wrong: the file is bound for a day's window, so a machine whose
sessions meet more than its two files hold in a week shows its oldest
days short of calls beside what went sore on them, which the marks
keep.

## What It Costs

No tool, no command, nothing in any prompt, no session entry and no
model call. A call that went as asked costs one test of how its
answer opens, and a bash call one test more of its command. Once in five minutes, for a session that could put a
need, it also costs a look: one listing of the pains folder and a
read of each mark there, a small file for each pain gone sore in the
last fortnight. A pain costs one line appended and, for a session
that could put a need, one read of the day's file. A sore pain costs
its session one message of about 400 tokens, one more read of the
file where the pain is a program's, and one send. A day with nothing
sore costs no token.
