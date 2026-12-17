# Change Read Interceptor

Tells a session when a change it keeps reading comes to rest, so it
stops reading it to wait.

On 4 December one machine made 3,038 reads of a change's state from
73 sessions, counted from its sessions' logs. Of the 2,096 that
named their change, 806 were one session reading the same change
again within ten minutes: a session waiting on CI or a merge by
looking. The machine's node already reads each change its cells
sense, once for all of them, so a session that waits this way is
given the node's word instead.

## What It Does

A session's second look at one change within ten minutes is taken
as a wait. Reads less than twenty seconds apart are one look, as a
`view` and a `checks` in one turn are. The read runs as it was
asked, and nothing is refused. At the second look a sense for the
change's checks, state and place in a merge queue is said through
the session's sense watcher, marked as a watch's. Once the node
tells of the change running, its checks pending or a merge queue
holding it:

- a background job, `word of tideline/skiff#12`, holds the wait;
- the read's result is followed by a note saying the node now watches
  the change, how it last stood, and that there is no need to read it
  again to wait. Each later read while word is promised says the same.

The job ends with one message when the change comes to rest: its
checks settled, or the change merged, closed or out of the merge
queue. A change that moves without resting, a queued one that starts
running, says nothing. The message is written from the node's own
fields with no read of the forge, and from fixed words alone: a
field holding anything else is said as `unknown`, so nothing a
stranger wrote crosses. After it the reads are counted afresh.

A job the person or the session stops ends the watch in silence, and
that change is not watched again in that session.

## Which Reads

A read is told by its own words, without running anything. The
harness knows GitHub's: `gh pr view N` and `gh pr checks N` where
the command names the repository with `-R` or `--repo`, or the pull
request by its address.

Another host's reads are its own package's to tell. Such a package
registers a host over pi's bus, by the contract in
[`lib/change-reads`](../../lib/change-reads/): which changes a call
reads, by its tool's name and input, and which read a unit of the
node's names. A host may register before this extension loads or
after, and registering again under one id replaces, except under
GitHub's own (`github`), which nothing registered replaces. With no
host registered, only GitHub's reads are taken as waits.

A host registers as its extension loads, and its two functions
answer at once: one that answers a promise reads nothing. A watch a
move carried is taken up once, when the session's extensions have
loaded, so a watch of a host not registered by then ends there.

What a host tells is held to its shape before it is counted: a unit
written `changes/HOST/OWNER/NAME/NUMBER`, a label of plain letters,
digits and `._/#-`, and the same label when the host is asked for
the unit's read. A read that fails any of them is passed over, as
is a host that throws, so a registered host can leave a read
uncounted but can put no words of its own in front of the model
beyond such a label. Where two hosts know one unit, the change is
named as the first of them names it, GitHub's before any other.

A command that ended in an error is still a read: `gh pr checks`
ends in one while checks run or fail. A command that starts
something is no read. Neither is a `view` asked for something a
watch doesn't tell: its comments, a browser, or JSON fields naming
none of the change's state.

A read whose change its words don't name is passed over: a number
xargs fills in, digits the shell joins to more, as the branch in
`gh pr view 12-mend`, or hard against a redirect, as the descriptor
in `gh pr checks 2>&1`, `gh pr view` taking its repository from the
folder, one naming two repositories that differ or one it can't
read, or one whose `GH_HOST` is set to another host than GitHub's.
So is a call that reads more than three changes, of one
host or across every host, a sweep rather than a wait. A read made
inside a codemode script is not seen, and neither is the review
tool's own, whose `watch` already waits this way.

## Where Nothing Tells

Nothing is said, and no job started, until the node tells of the
change running. A session told to expect word where none comes
would wait on silence, so a want the node merely took promises
nothing. A machine with no node, a node from before the tray, one
that refuses the sense, or one that never reads the change is found
out by one try in silence, which ends in three minutes at most.
Until the node has told the session of some change, no change is
tried again for ten minutes after such a try; once it has, only the
change it told nothing of is left alone.

Nor is word promised of a change the node tells of at rest, which a
session reads for something else. What a node keeps of a change
nobody sensed for a while may be old, though: a session that pushed
and reads its checks again finds the node still holding the last
run's end. So such a watch waits three minutes in silence. If the
node reads the change running in that time, the job starts then and
the next read says so; if not, the watch lets go and the change is
left alone for ten minutes.

A watch whose watcher goes, as at a reload, is taken up by the new
load's watcher. If no watcher tells of the change within a minute
of the first one going, the job says that nothing tells of it any
more. After two hours with the change never at rest, the job says
so and ends. A move to another process carries the watch, written
down as its change and when it began, and it is watched on there
under the same job and to the same two hours. There, a change the
node still had at rest is told only after three minutes in which
the node read nothing else of it, since what it had may be older
than the run the session waits on. Where the node there tells
nothing of the change in three minutes, the job says that nothing
has told of it since the session was carried, and ends: the
session was told to expect word, and is not left to wait on
silence.

A move to another machine carries it the same way. What the watch
writes down is the change's name, when it began and how the change
last stood, none of it one machine's alone, so a carry
leaves it in the session's log and the session's start where it
lands watches on, asking that machine's node for word
([job-workflow](../job-workflow/)). A presence says such a wait is
laid again.

- **Either carry leaves it.** An ordered carry and the person's own
  Carry of a session to another machine both ask for the record
  before the log is copied. A carry that can leave nothing, as for
  a session nobody can name, ends the watch: an ordered one says
  so in a note the session reads where it lands, the person's own
  only on their screen and in its journal.
- **Read again where it lands.** A log arrives through a hypha's
  handover, which a fenced command may write, so a record is taken
  up only by its unit's name, its start and how the change stood,
  each read to its shape; its start is held no later than now, so
  the two hours are real; and no more are taken up than the
  session's own reads could have laid.
- **A node that never read the change** takes a minute or two, and
  the session's watcher may stand only after its start, so a watch
  taken up is given three minutes to hear of its change before the
  session is told nothing here tells of it.
- **Watched in both places for a moment.** The carry leaves the
  watch in the log before the session closes where it was, so until
  that close lands both machines' nodes are asked; where the close
  fails, the carry says so and the run here is stopped.

## What It Leaves

- A `gh` read made against another host, as one with `GH_HOST`
  set is, is named as github.com's.
- On a pi that hosts one conversation, the counts are the process's
  and carry over a new conversation in it.
- A change the review tool already watches is watched a second time
  when it is also read twice by a command.
- A reload gives a standing watch one minute to find its new
  watcher.

## Cost

One read of the tray's record beside the second look, which holds
that read's result until the node's first word of the change, three
seconds at most. The sense is one of
the sixteen a cell may say, and it is lowered when the watch ends;
a session is watched for six changes at most at once. The Slack
read interceptor takes four more, so six stay free for what the
session asks for itself and for the review tool. The telling
starts a turn in
an idle session, as any background job's result does: a session
that read a change twice for another reason pays one turn for it,
or stops the job the note names.
