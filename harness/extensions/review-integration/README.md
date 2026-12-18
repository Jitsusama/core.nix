# Review Integration

Hosts the [review substrate][substrate] for a session:
owns the provider registry, registers the providers this package
ships, and exposes reviewing as tools rather than as shell
commands.

Many entries because each file here is one rule or reader the tools
share and changes for its own reason (who may post, the merge gate,
the queue, a round's reading, what a run recorded); the parts that
grew files of their own have folders: `tools/` for each tool's
steps, `personas/` for the council's lenses and `bidden/` for what
the person said of a post.

## The Tools

| Tool | For |
|---|---|
| `review` | What the session is working on: attach, detach, next, prev, capabilities |
| `review_see` | Every read: change, diff, checks (with `watch`, waited on in the background), stack, changes, threads, reviews, messages |
| `review_say` | Saying something now: reply, comment, resolve, unresolve, react |
| `review_ask` | Putting the change to other models: council, start, judge, critique, audit, stack, runs, collect, retry, release |
| `review_offer` | Putting work up and moving it along: propose, edit, ready, draft, reviewers, close, reopen, merge |
| `review_draft` | Composing a review, seeing what publishing would do, then publishing or rendering it, and holding the findings you decided to fix rather than say |

Split by intent rather than by subject. The subject is nearly
always the change, so a subject-shaped split (`review_stack`,
`review_thread`) only asked the caller to guess which noun owned
which question. What actually varies is whether you are reading,
saying something now, or composing something to say later.

One tool per intent rather than one per verb. Twenty-five tools
would crowd out everything else in a session; one tool with
twenty-five actions is unreadable in a registry listing.

`review_offer` is the sixth, and the one that makes the set an
arc rather than a reading surface: it puts a branch up as a
change and moves it along to a merge. It asks the provider
whether an intent is possible before it asks the network,
because authoring has no graceful degradation the way an
unanchorable comment does.

A merge ends the branch it merged, in the same act, where its
provider says a merged branch is the merge's to end
(`endsMergedBranch`, GitHub's alone today). The branch goes from
origin under a lease naming the commit that merged, and from the
checkout where trunk has all of it, only for a change a tool on
this machine proposed with no open change based on it or
proposing it too. A branch another merged change was based on
or proposed stays as well: it is taken for one kept beyond this
change, a staging or release line, though a first change from
such a branch is not told from a topic's. Anything else stays,
and the answer's one line says why; one that went is named with
the commit it stood at, so a wrong one can be put back by it. A
branch that can't be ended never fails the merge, and its host
is waited on for twenty seconds a question, no longer.

The branch is ended in a checkout of the change's repository:
the folder the act was asked in, where git says its origin is
that repository, and else the first of the places a write to a
host runs in (Where a Write to a Host Runs, below) of which git
says so (`checkoutToEndIn` in `tools/offer-ends-branch.ts`). A
session asks from its own folder, which is often its hypha's
scratch and no repository: of some hundred closes one machine's
sessions made in the week to 18 December 2026, seventy-two kept
their branch for that alone. Where the machine names no checkout
the branch stays, and the line says git's words of the folder
the act was asked in.

A merge a queue only accepted, or one handed to another to make,
lands after its call has answered, so its branch is ended when
the session's look finds it merged (`queued-ending.ts`): by the
same rule, from the checkout the merge was asked in or one the
machine finds, tried once,
and told to the session in one line beside the landing. A change
queued by a `/merge` comment names no checkout, and its branch
is left for whatever keeps the remote.

A close ends its branch the same way, held to all of that, and
to one thing more, since a closed change's commits are on no
trunk: the branch goes from origin only where the change's host
keeps its head under a ref of the change's own (`keptHead`,
GitHub's `refs/pull/N/head`), and origin shows that ref at the
very head that closed, or where the host keeps the head it
recorded under no ref the remote shows and hands that commit to
a fetch that names it (`keepsClosedHead`). The checkout's own
branch always stays: nothing merged it. A reopen of a change
that reads as closed puts the branch back on origin first, from
that ref or that commit, since a host opens no change whose
branch is gone. It is held to what the delete was: origin is the
change's repository where the checkout fetches and where it
pushes, what is pushed is the change's own head, and the push is
taken only while origin has no such branch. A change no tool here proposed has no branch looked for,
and one that merged has none put back. What became of the branch
is said even where the host then refuses the reopen. Each gate
says it before the yes: the close's that the branch may go, the
reopen's that it is put back.

## Whose Change It Is Decides What Is Posted

Every session posts under the person's own account, so what it
says on a colleague's change reads as the person's word. On a
change the person did not write, nothing is posted at all, no
verdict, finding, reply, reaction or comment, unless its author
is on a list the person keeps (`review.posting.authors`, under
Configuration), within the repository and paths the entry names.
With no list kept, that is every change but their own. A change
written by an account the person calls their own
(`review.posting.own`), as one their agents open changes under,
is their own here and for every act below, whoever is signed in.

A comment under a change the person did not write is refused
wherever the rest would go, by a listed author's too
(`tools/say.ts`): what a session says of another's change goes as
a review, its remarks on their lines and its other words as the
verdict's body, and the refusal names that way. An answer in a
thread that is there, a resolution and a reaction stay, and so
does a comment on the person's own change. The command that
queues a merge, alone in its comment with nothing after it but
its options, is no remark and is judged as a merge; with lines
or words after it, it is the comment those are, and refused.
Where the change can't be told from the person's own (its host
didn't say who is signed in), the comment is refused too, and
the refusal says that, not that they did not write it, and to
call again once it can be told. A list of their own accounts
that didn't read is said with the refusal, since one of theirs
then reads as another's. Three roads still put words under
another's change: the comment a close they typed for carries
(`review_offer close`); a review on a host that takes none,
which is published as the one message such a host has; and a
shell command that posts by a road not read here (below).
Marking another's change ready says its size and asks no why
for it, since that why is its writer's and would be such a
comment.

Reading such a change and drafting a review of it stay as they
were, and `review_draft render` shows the draft as a document
for the person alone. So that no review is written toward a
publish that will be refused, `review_see change`, a draft's
`open` and the first words written into a draft say it in one
line, with the change. The refusal itself
is made by the tools that post, before they read, gate or send
anything (`posting.ts`): `review_say`, and `review_draft`'s
`plan`, `publish` and `publish-stack`, which asks of each
change with something to send. Nothing reads what a session
wrote to decide it: the same words post on the person's own
change. Where a host won't say who is signed in, or who wrote
the change, it can't be told from the person's own and nothing
is posted; the refusal carries the host's own reason, so a
passing fault isn't read as the rule.

Before the list, on a change that is not the person's own, their
machine's node is asked what they said of this very post
(`bidden/bidden-for.ts`, `lib/mesh/biddings.ts`,
`lib/core/review/posting/bidden.ts`). A
node keeps two says of theirs, each only of a press at a surface it
proves, so no session and no peer can make one: a bidding on one
change, and an arrangement with one author for one repository,
narrowed to paths or not. The node of the machine they pressed at
tells each bidding to the machines it made, so a session on a
machine made for agents reads at its own node what they pressed at
their desk (Joel, 10 December: "cloud machines and non cloud
machines need to be treated the same").

- A bidding that says `show` holds a review, a remark on a line, a
  reply and a reaction (Joel, 14 December: "if i say it should give
  me an overview before posting, it should wait on me"). One that
  says `decline` holds them too, and tells the session to write for
  the person alone.
- A bidding that says `post` lets go one thing, once: a
  `review_draft` publish of the draft their press was made on,
  item for item, with its verdict and summary, none added and none
  taken away (`lib/core/review/posting/shown.ts`). The press says
  which: the row's choices carry one mark of what the row shows,
  `showing`, their node keeps it with the bidding, and the draft
  of that mark goes and no other. A bidding that names none, from
  a launcher or a node before the mark, is read by its time, as
  the newest draft shown before they pressed. A
  publish it lets go keeps what was left of the draft once it
  ended, and the press then lets that remainder go and nothing
  else, so the rest of a review that landed in part still goes and
  a press whose review has landed whole lets nothing more go,
  however long the bidding stands. A draft that changed since, or
  was cut down, is held and shown again; a reply, a remark or a
  reaction outside a draft never goes by it. A press made before
  anything was shown lets nothing go by itself: a start they asked
  at a surface already puts them behind that session.
- With no bidding that decides, an arrangement that stands for the
  change's host, author and repository, the names read in any case,
  lets them go where it says `post` and holds them where it says
  `show`, where every path the change touches lies in or under one
  of the arrangement's paths. A change one of whose files shows no
  path is covered by no narrowed arrangement. The host is the one
  the change's page names, and the repository its key after its
  provider's prefix. Where the node keeps none for the repository,
  one its machine's own list declared for every repository of the
  host (`repository` `*`, `by` `declared`, no paths) is read the
  same way; one kept for the repository, standing or ended,
  decides alone, so a press of theirs still ends one repository. A
  node from before that list serves none, and a `*` one a press
  made is never read. Where the change's host numbers its accounts
  (GitHub's pull request says its author's), the `*` one is read
  only where its `author` is that number, written `id:` and the
  number, which no login can spell: a login there grants nothing,
  since another account can take one given up, and a change of
  GitHub's that says no number reads no `*` one at all. A host that
  numbers no accounts, as one that names an author by address, is
  read by the author's name.
- What holds a post gives way to a newer say of theirs on that
  post: a line of their own in the session's log dated later that
  asks for the post, or the words of a start they asked themselves,
  counted later (`postAskedFor` in
  `lib/core/review/posting/asked-acts.ts`). It is read narrower
  than a comment's line: only "post" said of it or of the review,
  with nothing it waits on ("post it after I read it" lifts
  nothing), and a newer line that says not to stands over it. One
  that names the change lifts any hold. One that names none ("post
  it") lifts a hold that waits on a showing, and only where this
  change's review is the one the session showed them last and the
  line came after that showing; it lifts no decline. The line that
  asks for the review lifts nothing, nor does one that asks for a
  comment, names the change or speaks of anything else, and a
  start a cell asked, saying they were behind it, is the cell's
  word. A bidding they spoke past holds no more, and what they
  arranged is read after it.
- Their own change is never asked about. A session whose commands
  run in the strict sandbox reads neither say: it reads strangers'
  text, so what it would post is not theirs to have bid on, and a
  node lists neither to it.
- A say that lets a post go, a press to post or an arrangement that
  posts, is read only from a listener that stands apart from the
  session's own account (`lib/mesh/stands-apart.ts`): a worker
  machine's socket, in a folder of the node's own account. At home
  the node serves in the person's own runtime folder, where any
  command of a session could listen in its place and say they let a
  post go; what is listed there may hold a post back and never lets
  one go, and no row is laid there, since a press could post
  nothing. A post there goes by the list and by the person behind
  the session, as before.

A node that lists no biddings, by not answering in time, by knowing
no such kind or by a record for the change that doesn't read whole,
may hide a decline: nothing they arranged lets a post go then, and
the rule is the one below. So is it with no node, and with no
record. A session whose commands are fenced asks the worker socket
alone, whose folder its commands can't write; one that runs
unfenced asks the machine's node's own socket after it. A post
their say lets go is written down as going on it (`bidding` or
`arrangement`, with its surface and its time), and an approval it
lets go is told as a landing, as one the person behind a session
lets go is, since no line of theirs was typed for it.

A review held for want of their say is shown to them, and they
answer it with a press (Joel, 14 December, of a request he did not
expect: "i will want for us to internally review it but then i
should be prompted before posting"). A publish refused because they
bid or arranged to be shown first, or because the list doesn't
cover the change and nobody is behind the session, writes the
draft out as a document and asks the mesh to lay its row
(`tools/draft-shown.ts`, `lib/internal/session/held-review.ts`).
The document says first what posting sends, each thread it
resolves or reopens and each reaction with it, since the press
lets all of that go. It is written in the harness's own state
folder, which a fenced session's commands can't write, and is
taken away thirty days on.
The row's words and its two choices, Post It and Don't Post It, are
the harness's own, and each choice carries what a press on it bids
of the change and the mark of the review the row shows; the
person's surface asks that of their node and
then tells the session, which publishes again and is let go by the
gate's own read of the node. Nothing the session is told opens the
gate. One row stands for a change, the same review is shown once
while its row is fresh (a day), or once more for a press that
could not be read as made on it, and none is laid for a change they
declined, for a plan, in the strict sandbox, in a session started
with no person, or where no node that stands apart lists their
biddings, since no press could come back. Where no row is laid the
refusal says what it said before. A row that comes back says why in
its own words:
their press to post could not be matched to the review, the review
changed since it was shown, or its row left their list unanswered.
The same review is laid no row again while its first still stands
on their list, or where the list can't be read: the mesh, which
keeps the list, says so, and the review waits on its row as before.

The person's surface asks their node to keep a press before it
tells the session, and tells no session of a press the node did not
keep. A session told they pressed to post, whose own node holds no
such press when it publishes, is held as before, says so once, and
keeps a `review-press-unkept` entry in its log naming the change
(`bidden/press-unkept.ts`), once for each telling: an answer of
theirs the session did not get. A row they pressed on is never said
to have gone unanswered. Tried again a day on, the same review comes
back after such a press to post as one whose press could not be
matched; after a press not to post that the session was told of, no
row is laid for the change's review again, changed or not, and the
session is told to leave it a draft.

Known wrong, 17 December. A worker machine's node serves a session
neither kind until it runs the node's change of 16 December, so a
session there reads nothing said and lays no row. At home, and on
any machine whose node runs as the person's own account, no press
and no arrangement posts and no row is laid, until the node there
runs as an account of its own as a worker machine's does. No
surface asks a node to keep an arrangement; the list root declares
is the one maker of a standing say with no press. A press kept at
the person's own node that a worker machine's node hears late finds
the session's publish held: nothing publishes again by itself, so
the review waits until the session next tries. A row leaves the
list as its session ends, as any look does, and a press after that
reaches no session. A press that
names no showing, which a press is where their launcher or their
node is from before the mark, is read
as made after a showing by two machines' clocks, the node's that
kept the press and the session's that dated the showing; where
they disagree by more than the time they took to press, the
review is shown again, once; where the session's clock runs
behind, a draft changed and shown again just after such a press
can read as shown before it. A row laid by a harness that says
the mark, pressed at a launcher from before it, keeps no bidding:
that launcher can't read the bid and refuses the pick. A press
that names a showing lets go the draft of that mark in whichever
session's log holds a showing of it, made before the press or
after, and what one session's publish left is kept in that
session's log alone. So a press posts by one session of a
machine: the gate reads the machine's record of posts
(`lib/core/review/posting/posted.ts`), and where another session
there posted a review of the change by that press, this one's is
held. Two sessions on two machines that each showed the same
review of one change can still each post it on the one press,
since no record is shared between them. A line
is read as
typed after a hold by the same two clocks. The later line, the
showing and what a press's publish left are read from the
session's own log, which the session's shell can write, as whether
they are behind it is; and on a machine made for agents no command
is fenced, so the document can be rewritten there. A line typed
before the session's log was rolled is not read. On a machine made
for agents the node's file of biddings lies where sessions hold
root, so there a bidding is that machine's own word. A session
whose commands run unfenced asks the node's own socket, which lies
in the account's folder: a command of that session can listen there
in the node's place, so no say that lets a post go is read from
it, and a line forged in its log is the one such road. A fenced session
asks the worker socket alone, which its commands can't replace. A
node that is there and answers late is read as one that lists nothing, so a
decline it holds is not heard and the list and the person behind
the session decide as before. And a change whose label holds a
word of six capitals is laid no row, since no look may say one.

The clocks and bounds these reads hold to:

| What                                      | Held to     | Where                  |
| ----------------------------------------- | ----------- | ---------------------- |
| A node's list of what they bid            | 2 s         | `BIDDINGS_PATIENCE_MS` |
| A node's list of what they arranged       | 2 s         | `BIDDINGS_PATIENCE_MS` |
| The mesh laying a held review's row       | 20 s        | `SHOWN_WAIT_MS`        |
| A showing standing for its row            | 1 day       | `SHOWN_STANDS_MS`      |
| A shown review's document kept            | 30 days     | `SHOWN_KEPT_MS`        |
| A change's spelling on a choice's bid     | 300 letters | `CHANGE_MOST`          |
| An author's name in a row's sentence      | 24 letters  | `AUTHOR_MOST`          |

Where the list refuses, one thing is asked before anything else:
whether the person is behind the session
(`lib/internal/session/person-behind.ts`). They are where its log
holds a line of theirs, typed in its window or said to it from
their launcher, or where its node says they asked its start at
their own machine, or that the session which asked its start
said they were behind it. A
session that holds a line of theirs, or whose start they asked
themselves, says so with each start it makes (`mesh_sprout`), so
one started for their work posts as the one that started it may.
The word goes that one start and no further: a session started on
it says nothing with a start of its own. It is the asking
session's word about itself, and the record of a post names the
cell that said it. Then a
review, a remark on a line, a reply and a reaction all go, on any
author's change, though no comment under it, with no draft shown
first and no word typed for it: what
they asked for is the session's to read, as it reads everything
else they say. A turn the harness began, what pi's command line
handed it and a subagent's log are no line of theirs. A start
writes what it was handed to its log, so a pi started again by
that log reads the same words as nobody's, and a roll says whether
they spoke in the log it left. A start asks its node once who is
behind it and writes a yes to its log too (`start-behind.ts`), read
before a node is asked: a node speaks of the hold a session runs
in, and a session carried to another machine runs in a hold nobody
asked, so until 18 December 2026 a review they started from their
launcher was refused as nobody's once its session had moved. A
roll carries that word to the fresh log. A session in the strict
sandbox keeps no such word and reads none, since it reads
strangers' text and its log may hold their doing. A start its node
says has no person is nobody's ask, whatever its log keeps. Where
a node can be asked of the start, a log from before starts were
kept has its first line left out, and a roll from before says
nothing. A session nobody is behind is held
to the list; its refusal tells it to say what it would post to the cell
that asked for its work or to the session that started it, and never to have
the person type; where they read the session themselves it posts
once they have said anything there. Each review and
remark that lands is written to `<state>/review/posted.jsonl`
(`lib/core/review/posting/posted.ts`): when, from which session,
on which change and whose, a review's verdict and what it went on,
with no notice and no row.

One post is told as it goes: an approving review that only the
person behind the session lets go, since it alone lets another's
change merge (`tools/draft-approved.ts`). It still goes at once,
and is said as a landing, where they read what their sessions
landed, carrying the change, its author, the review's id and their
newest line in the session; its ref names the review, so it stands
beside a merge of the same change. It is written into the session's
own log too (`review-approved`), since a landing is listed for a day
and the log is what a session started again still holds. Their word
to withdraw it comes as an answer whose want is `approval:` and the
landing's time; the session whose log holds that approval dismisses
the review at its host, writes the try into its log
(`review-withdrawn`) and says the landing again with how that went,
`dismissed` or the host's refusal in words. A refusal leaves the
approval standing, to be asked again. A host whose provider has no
such act is said so the same way. An approval they took back is not
posted again by that session until they write a line in it. An
approval the list lets go says nothing.

Every post is said as a landing as well (`tools/posted-said.ts`), for
whatever reads a session's landings to show the person what was
posted in their name: one landing a change a session, named by
the change with «posts» after it, said again at each post with the
newest post, what let it go and how many it stands for, and kept in
the session's log (`review-posted`) so a later post counts on. It
bears no line for them and no link, so nothing reads it as a merge.

Until 14 December a road lay under that question, for a process
that heard a line its log didn't hold: an ask for a review kept by
the change it named, a word to post a draft once it was shown, the
ask a seat was started with, and each of them kept while pi started
again. It is gone. The log holds every line the person typed by the
time a tool runs, so the question answered first wherever they
typed, and what the road still let through was a post from a
session nobody was behind.

Gone with it is the claim a session handed on with each start it
made, its own word that the person had typed a line asking a review
of a change. A started session posts where its starter said the
person is behind it, and that word is read from the starter's log
and its node, never from what the starter says of its window.

Only a line typed into the session's own window is heard as theirs
for an act (below). A mesh
message, a steer, a relay and a host's first words are marked by
pi as not typed; the first input of a pi started with a message
or a file is what its command line gave it, until a run has
started in that process; a command opening with a slash or a bang
is said to pi; and nothing is heard in a session with no window,
in a subagent, under the harness's header or in another's steer.
What a session writes itself is never read. A program that types
into the session's terminal, or fills the prompt for the person
to send, is not told from their hand, and neither is a line they
paste from someone else.

A change that can't be read is posted on by nobody.

A review never says `/merge`, the command that queues a change
to land where a host reads it: the queue reads it from the first
line of a review's own words and of each line remark and
reply it carries, and a review goes unshown from a session the
person is behind. So a `review_draft` publish, or a plan of one, whose
summary, a remark or a reply opens with the command is refused
before it is asked whose change it is, on any change and for
each change of a stack. The refusal names every part that does,
says how each is written again, and says the road these tools
give a merge. The command is read wider than the queue is known
to read it: in any case of letter, and past a NUL byte. The
queue's parser is not in this repository, so what it takes
beyond that is not held here. A comment typed in the shell is
read apart, as said below, and one that is the merge's command
alone is left as it stands.

`review_offer` acts in the person's name beyond a change's
conversation: its `edit`, `ready`, `unready`, `close`, `reopen`,
`rerun`, `merge`, `reviewers` and `retarget-stack`. On a change
the person did not write those need a line of theirs, the list
not asked: the list was given for reviewing, and a merge or a
close is a larger act than a review. So does what `review_say`
says that opens with `/merge`, which queues a change to land
where a host reads it; the command spoken of further into a
remark is a remark. The refusal is made once the change is found
and before anything is gated or sent. Retargeting a stack asks of each
change it would move, and moves none where one is another's with
no line for it. Proposing a branch
is the person's own work and is untouched. A change a service
account opened reads as another's, since nothing on it says whom
it was opened for. A host that failed to say who is signed in
refuses the act until it answers; a provider with no way to say
it refuses every one, and says so.

The line that lets such an act go is one the person typed in the
session's own window, heard as above, among their last twenty and
under twelve hours old (`typedAsk` in `typed.ts`, read by
`lib/core/review/posting/asked-acts.ts`). On 7 December Joel
typed that a session make the edits on a change one of his
agents' accounts wrote; the edit was refused and the session
spent four turns on whether his word was enough. "you are NOT
allowed to block me from valid work." So the act goes on the
line, with no showing and no second word, and they are told in
their window which line it went on ("Going ahead with ... because
you typed: ..."). What the program reads the line for:

- It says the act in the words a person would ("make the edits",
  "take it out of draft", "ask robin to review it", "rerun the
  checks", "close it", "land it", "reply to Sam"), of the change
  it names or, naming none, of whichever the session is at. A
  line that names other changes alone says nothing of this one.
- Or it names the change, by its link, as `owner/name#12`, as
  `name#12` where the name is its repository's or as `PR#12`, and
  the act posts nothing and lands nothing: an edit, draft and
  ready, reviewers, a rerun, a reopen, a move in a stack.
- A merge, a close and a comment each take their own word, said
  of a change ("merge it", "close that one", "reply to the
  thread", "leave a comment"), to someone where a clause opens
  with it ("tell Robin", "reply to the author"), or as the
  command a clause opens with ("ok, merge"). Our own council
  read the first cut on 8 December: the act's word anywhere in a
  line was the ask, so "tell me what you find" let comments go
  on any author's change for twelve hours. A word said of
  something else ("close the file", "merged main into the
  branch") or of what is done ("it merged") now asks nothing,
  so a line asking for a look is never a go to land a change,
  end it or speak on it. Our security desk read that cut the
  same day: "reply briefly", "tell nobody" and "I'll tell Sam
  myself" were a go to comment, "I will merge it myself" and "I
  want it in draft" a go to merge, "drop it, I don't care" a go
  to close. So a word said back needs its "to", a merge or a
  close another does ("let Sam merge it", "ask me before you
  close it") asks nothing, "get it in" is the ask only where it
  ends its clause, and "drop", "kill", "scrap" and "retire" need
  the change named as a thing ("drop the PR").
- The newest line that speaks of the act decides, and one that
  says not to ("don't merge it yet", "hold off closing it", "it
  shouldn't be merged", "nobody should merge it", "avoid
  merging it", "merge it? no.") is heard over every older line.
  A line that asks nothing itself and opens "stop", "wait", "not
  yet", "no" or "never mind" takes back what an older line asked.
- What they did not say themselves says nothing: a quoted line
  (`>`), a fenced block, and a question that asks nothing done
  ("did you merge it?", "should we merge it?"). What they typed
  that names other changes alone speaks of those.

A line is not used up, since an act may take several calls. But
one that says a merge, a close or a comment of one change and
names none ("merge it", "reply to Sam") is held to the first
change it goes on, so typed of one change at ten it lands or
speaks on no other at noon; one that speaks of several ("merge
them", "land the stack", "reply on both PRs") is held to none.
With no such line the refusal says so and where to turn: to the
person, or to their steward as a question, naming the change and
the act. It never tells a session to have the person do it by
hand.

And their plain yes is their word for what was refused. On
11 December Joel typed "you have my word" to a session he had
started for three acts on a change another account wrote, was
refused again, and was handed a line to type that named each
act: "that is not my rule." The rule is that the word is theirs,
typed in the session's window, and never that it has a wording.
So an act refused for want of their word is kept
(`lib/guardian/wanted.ts`) and said to them there, once ("Held
for your word: merging ... A yes as your next line here does
it."), and the refusal tells the session so. That telling is a
question, and the next line they type there answers it. Where
it is a yes and nothing else ("yes", "do it", "go ahead", "you
have my word", "ok, do all three":
`lib/core/review/posting/plain-yes.ts`) it is their word for
the act held, and they are told what it took ("Your yes takes:
..."). Any other line ends the wait: the act, tried again, is
held and said again.

One yes does the act, or the reply to it says the one thing
still holding it (`lib/guardian/typed-yes.ts`). On 18 December
the person typed yes four times to a merge held for their word
and nothing took it: the harness had begun again under the row,
which then took its answer on its row alone, while each refusal
still called a typed yes their word. So a plain yes typed in the
window takes the act whose row stands, however the row came to
stand, and a refusal says a typed yes does the act only where
one typed then would take it; in a session with no window it
says the row is the one road and that a typed yes is not read.
A yes grants what was asked of them there. Of several acts held
it takes the first alone and says how many still wait. Where
the session has asked them another thing since it held the act,
a yes answers that and takes no held act: the row stands, and
the session is told to say in its reply that the act still
waits and that its answer is on its row. The telling of the
hold is no other thing: an ask laid by the run that was refused
the act, or one whose line names the change, which the refusal
asks of the session. Where no refusal of the act is known, as
after a start, an ask can't be told from the telling and the
yes takes the act. A yes the act cannot
take, since they left it on its row or it has waited past
twelve hours, is answered once in that reply with what holds it
and the road, and touches no act: one they left stays left. An
act refused still after their yes is held no more anew: its
refusal, said once, sends the session to the person's steward
with the act, the change, its head and the time of their line,
and asks them nothing again. One they left is sent nowhere: its
refusal says it is left, theirs to ask for in a line of their
own, as before any yes. Each typed yes that
met an act held leaves one entry in the session's log,
`held-act-typed-yes`, saying what it did; where the act it took
stood behind other rows, since the row they saw was past its
twelve hours, its `behind` says how many.

Our council and our security desk read the first cut the same
day. Its yes answered all that had been held in twelve hours,
whatever they had typed since, and a word of thanks was a yes:
"ok thanks" in the evening would have merged what a session
tried at noon. So a yes is narrow (a word that only
acknowledges, as "fine", "sounds good" or "ok thanks", is
none, nor is one with a condition beside it); it answers only
what waits as it is typed; and it stands for half an hour, as
often as the act takes, through a line typed into the run it
began, until a line of theirs begins other work or says no. A
merge and a close are each held by themselves; a yes to any
other act is a yes to every act on that change that lands and
posts nothing, as a line naming the change is. It is a yes to
nothing said on the change. A comment under another's change
is refused and goes as a review. A thread resolved or reopened
says in their name that a remark is settled or is not, and
goes where they are behind the session, as an answer in it
does. Neither is held for a yes, so what the person is told a
yes covers names each as past it. A refusal on
their own line that says not to is held for no yes. In a
session with no window no yes can be typed, so none is
promised: the act waits on its row.

A word of assent is read through one slip of the fingers. On
18 December Joel typed "yees" to a merge held for his word; it
was read as any other line, the wait ended, and the plain
yeses he typed after it took nothing. So a word of assent with
a letter typed more than once ("yees", "yesss"), one left out
("definitly") or two neighbours changed round ("yse") is that
word. A slip that is a word of its own is none ("approve" is
an order, "up" is no "yup"), nor is a word two slips away,
and no slip of one says no. Only the words that assent alone
are read so: a saying ("go ahead") is read as it is spelled.

A session that no longer wants an act it holds takes it back
itself. On 16 December six sessions held rows asking for a yes
to acts they no longer wanted, one an edit since done by
another road, and none had a call that lowered its row. So
each refusal that holds an act quotes the name it is held
under, and the away tool's `withdraw` given that name takes it
back (`takeBackWanted` in `lib/guardian/wanted.ts`): the row
leaves their list and the session's file, so no start raises
it again, and nothing else happens. The act is not done,
nothing is closed, no yes of theirs is given or undone, an act
they left on its row stays left, and only the calling
session's own acts are in reach. Tried again, the act is held
and asked anew.

A session that holds several acts holds them in order. On
18 December one held a rerun and then the merge that waits on
it; the merge's row stood over the rerun's, so the person was
asked the later act first, and the session said both stood on
their list, where one showed. So the first act held stays the
row they see, with its words, start and count as they were, and
each later one waits behind it in the order held
(`lib/guardian/rows-in-order.ts`). A row says after its own
words how many wait behind it and that each follows as a row of
its own once it is answered, and the refusal of an act put
behind others says how many it waits behind
(`lib/guardian/held-behind.ts`). A row that comes up is said
under the count it was held under, and no sound is promised for
it. A gate's own panel and a look that offers choices still
go over a held row.

The words of a start the person asked, where the session's node
says so, are read as a line typed in its window is, dated when
they asked, for an act that lands and posts nothing. A merge and
a close they ask for there are held for a yes typed in the
window: a start is theirs on a node's word, and on a machine
where a command can borrow that word it would otherwise land a
change on words nobody said. An answer in a thread goes where
they are behind the session, as a review does. Not read at all
where a cell
asked the start: the start's words are then the cell's.

Not told apart: a thing pasted with no fence or quote mark reads
as their own words. Heard as an ask where it may be none: a
question with no question mark ("should we merge it or wait")
and a bare "merge?"; an order about a peer ("ask Sam to chase
the build") is heard as a go to comment, on one change; a
comment's word said of the person's own message or of code
("reply to this with the sha", "add a comment explaining the
regex"); and "drop the draft" as a go to close.
Not heard yet: "send it" is no merge; "drop it" is no close; a
bare "reply" or "respond" is no comment, which takes whom or
what it answers; a merge the person says they will do ("I want
to merge it", "I'm going to merge it") is theirs, and so is "it's
fine if you merge it" until they say "merge it"; and an ask
typed in one session does not travel to another it hands the
work to.

A comment or a review typed in the shell is asked the first
question alone (`shell-posts.ts`). A `gh pr comment` or a `gh pr
review` a bash line is made of is read before it runs, and the
change it names is resolved as a tool's is: by its page, by its
number and `--repo`, by its number in the folder the line runs
in, or, where it names a branch or none, by asking the host which
change that branch has. On the person's own change it runs as it
always did. On another's it is refused, on a list or off it and
whoever is behind the session: a comment is sent to a review, as
a tool's loose comment is, and a review to `review_draft`, which
asks who is behind the session and writes the post down, as one
typed in the shell does not. Where whose change it is can't be
told (the host didn't say who is signed in, the branch has no
change, the folder can't be read from the line) it is refused
too, and so is one inside another command's words, as a shell's
`-c` line, where the change can't be read. No mode lets one by
and none is held for a yes. Three are not held: a comment that
is the merge's command alone, which says nothing under the
change; a command that names a host other than github.com for
itself, which the review tools don't reach through `gh` and so
can't be named as the way; and a line that only speaks of such a
command, as a search for it does. In the seven days before this
was written no session on the machine it was written on had
typed one, in 140 logs and 122,746 bash calls.

Each is read as the shell would run it: its words unquoted, and
its verb found past a flag that stands before it, as `gh pr -R
OWNER/REPO comment`. The other commands that act on a change in
the person's name are asked the same question. A `gh issue comment` goes on
a pull request by its number as on an issue, so the host is asked
which the number is: an issue that is no pull request is no
change and runs, a pull request is asked whose it is, and where
the host doesn't say which, the comment is refused until it
does. A `gh pr close` or `gh pr reopen` that carries a comment
is refused on another's change and sent to `review_offer close`
or `review_offer reopen`; one with no comment is not read. Any
`gh pr edit` is refused on another's change, its title, labels
and reviewers no more the session's to set than its description,
and sent to `review_offer edit` and `review_offer reviewers`.
Each of those tools acts on another's change only at the
person's word.

A guard on a shell narrows a road and walls none. Not asked
either question yet: a raw `gh api` call that posts, any other
program that reaches a host, what `xargs` runs, a verb that
comes from a variable or an alias, a close's comment or an edit
inside another command's words, a `gh issue close` or `gh issue
edit` on a pull request's number, and a merge typed in
the shell beyond what is said under What a Merge Tells the
Person. What posts in the person's name through the review tools
is held by their own gate, whatever the shell lets by. And the
rule holds a session to the lists as they are
written, not the lists to the person: where a session can write
the package config, nothing here stops it adding an author or
calling an account the person's own, so keep the config where
sessions can't write it.

## What Holds a Write

Anything that changes someone else's change comes to a
confirmation gate showing what is about to happen, which asks
only where its guard is set to (below); by default the write
goes ahead, held by the posting rule above alone. This is what
lets the authoring flows eventually stop leaning on the shell
guardians: the gate lives where the action is, instead of
downstream of a command line that has to be parsed back into
intent.

Where a guard asks and the session has no person, the call is
refused with its reason; where the person is away it is kept for
their return and refused until then, a remark, a review and an act
alike. Otherwise, where the session has no screen to ask on, as
inside a subagent, a remark or a review is refused, never sent,
since it goes out in the person's name (`confirmBatch`), and an act
of `review_offer` goes ahead (`confirmWrite`). A session its host
bound with no screen of pi's has a person, reading it from a window
that is not pi's: there the refusal says the session could not ask
and sends the agent to its own reply, and the act that goes ahead
is reported to the transcript as its panel would have shown it.

Each gate belongs to a guard: `review-offer` for proposing,
editing and merging a change, `review-say` for replies, comments
and reactions, and `review-publish` for a drafted review. All
three are approvals that redirect by default, so the write goes
ahead and what the gate would have shown lands in the transcript.
`/guards review block` makes every one of them ask again. See
[guard-policy-workflow](../guard-policy-workflow/README.md).

One renderer draws all of them, in four parts and a fixed order,
so the shape is learned once: where this is going, what it is
answering, what is being sent, and what follows. The payload is
never clipped, because it is the one thing the gate exists to
show, and it is drawn as markdown, because a review body is
written as markdown and every other gate in the package renders
its own that way. Quoted context is clipped, one remark at a
time rather than across the exchange, so a long opening cannot
push the reply that prompted all this off the bottom.

The panel wears the same nameplate as its neighbours: a Title
Case phrase naming the act, no question mark, since the panel is
already a question and its footer says so. A batch opens each
tab by saying which of how many it is. Both are held by
`tests/package/ui/gate-titles-read-alike.test.ts`, which exists
because the review gates went out looking like a different
application and no test could tell.

A gate can be argued with. `Shift+Escape` redirects and
`Shift+r` annotates a rejection, and both come back as a refusal
carrying what was said, for the model to read as an instruction.
A bare rejection keeps the tool's own wording, because the
person said no and nothing else.

## One Gate Per Intent

A gate interrupts once per human intent, never once per request,
and only when it can show something the transcript could not.

Answering a thread and closing it is one intent, so `reply`
carries `settleThread` and costs one call. Answering five is one
intent too, so `items` takes them all and opens one gate with a
tab each. A tab nobody touched is sent when the panel is
submitted, which diverges from the Slack gate deliberately: the
items were composed in one breath and are all on screen, so the
keypresses being saved decide nothing. A tab explicitly rejected
stays rejected, and a redirect anywhere abandons the batch,
since steering one item means composing them again.

## Publishing Is Planned Out Loud

`review_draft plan` narrates what will happen before anything is
sent: which requests will run, which items will land somewhere
other than where they were aimed and why, and which cannot land
at all. Degradation announced up front is a decision;
degradation discovered from a rejected request is a surprise.

`publish` keeps whatever failed in the draft, so a retry sends
the remainder rather than duplicating what already landed.

A review goes out in the person's name, so `publish` refuses one
carrying our workings (`in-his-name.ts`): a cell's or a
session's address, any review round's id, a fix-after, or talk
of our own open changes. `review_say` refuses a remark carrying
them the same way, before its gate. When the change's
description names other changes the review never mentions, the
plan tab asks whether they were read.

The gate itself gives every operation a tab and shows each
payload whole, with the plan leading. Rejecting a tab drops the
draft items behind it and the plan is compiled again without
them, so the gate is the last chance to drop a remark rather
than something you run `drop` for beforehand and then cannot see
what you dropped. Remarks are shown against the code they point
at, from the diff already fetched to judge degradation.

## A Review From a Machine the Host Refuses

An owner on a host may list the addresses its repositories
answer, and a machine made for the work, as a cloud one, has an
address of its own that is on no such list. Every call it makes
of that owner's changes is refused with the right sign-in, and
the refusal now says so (`lib/core/exec/machine-refused.ts`):
asking again from that machine can't help. On 17 December two
reviews the person had asked for were written on such a machine
and posted by another session's hand at home. The person, that
day: "how many times do I need to say that cloud machines need
the same level of access?!"

`review_draft publish` on such a change sends the review to the
person's own machine instead (`tools/draft-at-home.ts`,
`lib/core/review/posting/home/`). The call names the commit the review
read as `head`, by its whole name, since nothing here can read
the change's head. The plan is compiled here without the diff,
as one review of a verdict, a summary and line remarks, and is
held to the same prose and workings gates and the same publish
gate. The session's node is then asked for the act
`review-post` on the machine that made this one
(`mycelium act review-post --on HOME --input -- PAGE`), with
the change's page as the act's one word and the draft, as JSON,
on its standard input. A strict session asks no act: it is told to
hand its review to the session that asked for the work.

Whether the review is posted is judged on the person's machine,
by the program the act runs (`scripts/pi-review-at-home.ts`),
from what the host says of the change with their sign-in and
what that machine keeps. Nothing the asking session says of
itself lets a post go. It posts only where the change is open
and still at that commit, and its author is on that machine's
`review.posting.authors` list, within the entry's repositories
and paths and, for an entry with `whenAsked`, while the host
says the person is asked to review it; or the person's
arrangement with the author says post. A row that names
repositories (`--repo OWNER/NAME`, or `OWNER/*`) holds the review,
and the branch update, to them, as it holds the push. Their bidding to be
shown a review first, or declining one, holds it. One review
goes on a change at a head by this road, and where this road
approved a change, a later approval or request for changes is
posted only where the host says the person is asked again. A
remark whose line is not in the diff goes into the summary
there. What is posted is a line in that machine's own record
(`for-machines/posted.jsonl`, in the review state folder),
written before the post: where the line can't be written nothing
is posted, and where the host then takes no review the line is
taken back. That folder, `for-machines/`, holds only what the
machine wrote for others, so a row that runs the program in a
fence lets it write there and nothing else of the review state.

Run in a fence, that program is given no socket of the node's to
read the person's biddings and arrangements from. The act's row
then names a reader its node runs before the fence, once for each
(`scripts/pi-review-said-at-node.ts bidding` and `arrangement`, with
`--realm NAME` where the machine holds more than one), and lays
what each prints as a read-only file the program finds in
`PI_REVIEW_BIDDINGS` and `PI_REVIEW_ARRANGEMENTS`
(`lib/mesh/biddings-told.ts`). Both are named or neither: with one,
or a file that doesn't read, nothing is posted. The reader ends
without a line where no node lists the kind, so no post is made on
a guess of what the person said.

The person may decline, or bid to be shown the review, while the
program reads the host. So it asks their say twice: once to judge,
and again as its last step before the record's line and the post,
judging again by that answer. A socket answers what stands then.
The two files are read again, and each line says when its reader
asked the node: one read more than ten seconds from that step
posts nothing and ends 9, and the act asked again has its readers
read anew: the asking machine asks it once more at once, and says
so to its session where the second ends 9 too. It ends 9 as well
where a node listed their biddings at the first ask and none does
at the last, since a decline made since can't be told. Ten runs of the reader and the program on a real node
and a real host, with no fence, took 2.1 to 2.5 seconds from the
first read to the post. So in a fence that lays the files once,
the longest between the read and the post is ten seconds, and a
decline made inside them is not seen; where the files are laid
again as they are read, it is.

A review that is not posted leaves the draft whole, and its
refusal says the machine, the cause and a way on. One held
because nothing lets a post go is sent to the person's steward
(`mesh_send` to `person`), which posts it from a machine the
host answers; no row is laid for the person and no word is
asked of them. The asking machine asks again, six times at most
and twenty seconds apart, only where its node says a post is
under way on the person's machine for another, in the sentence
a node says of an act of that name running. On 18 December a
node refused a review for what its ask carried, in words that
ended by saying how to ask it again, and three publishes asked
it eighteen times over eight minutes. So a refusal by the node
that names any other reason ends at the first ask: the session
is told the reason in the node's words, that nothing was posted
and the draft is kept, to publish no more for that cause, and
to put the act, the pull, its head and the time of the person's
line to the steward as a question. A later publish of the same
draft asks the node once, however that ask ends. Each ask and
how it ended is a line in the asking machine's record
(`asked-home.jsonl`, in the review state folder;
`lib/core/review/posting/home/asks-kept.ts`), which holds the
draft by a digest and none of its words. Only the review goes
by this road: a reply, a resolution, a reaction and every read
of the change still ask the host from the refused machine, and
are refused there.

## A Pull's Branch Brought Up From Its Base

No tool here brought a pull's branch up from its base, so a
session ran the host's CLI for it in its shell. On 17 December
one did so on a machine the host refuses by its address, was
refused, and the person's steward ran it by hand from another
machine.

`review_offer update` asks the host for it
(`tools/offer-update.ts`, `lib/core/review/posting/home/update.ts`),
at the head the host was just read to hold, so a branch that
moved meanwhile is refused. It is held to the person's own work:
the host says the pull is open and its author is the account
signed in, or the host is asked for nothing. Where the host
refuses this machine, the session's node is asked for the act
`pull-update` on the machine that made this one, with the pull's
page as its one word, and the program that act runs
(`scripts/pi-pull-update-at-home.ts`) judges the same way there.
A strict session asks no act and is told so. Each pass and
refusal is a line of `for-machines/written.jsonl` in the review
state folder of the machine that asked the host.

The answer says the commit the branch stood at. Its new head is
the host's to say, and a checkout on a machine the host refuses
can't fetch it: a push from that checkout afterwards names a head
the host no longer holds, and is refused as moved.

## Where a Write to a Host Runs

A machine may keep the program that reaches a code host, and judge
a write by the folder it runs in. Every write of these tools ran in
whatever folder pi did, so on 18 December a proposal was refused on
a machine whose program takes a write only from a checkout of the
repository written to, in that program's own words.

Each write GitHub's provider makes, and the ask that brings a
pull's branch up from its base, now runs in a checkout of the
repository it writes to (`host-writes.ts`,
`lib/core/review/providers/host-writes.ts`). The first of these whose origin,
as git says it there, is that repository:

- the checkout the call named with `repo`, or sits in;
- the one `review.repos` says the repository is checked out at;
- a tree the session asked the work tool for;
- the checkout the machine keeps in the folders its settings name
  as homes of repositories.

Where none of them holds one, the write runs as it always did,
since most machines ask nothing of where one runs. Where it then
fails in words that show neither the host answering (a status, or
a body) nor the host unreached, the failure ends on how to give a
checkout: name one with `repo`, or cut a tree of the repository
with `work tree`. A checkout once found is used for the
repository's later writes while git still says it is one, so a
run of writes walks these places once.

A reply in a thread goes by REST, under the comment the thread
opens with, and a thread is resolved by the plain mutation with
the thread's id as its one variable, no name and no comment line:
the forms such a program may still take. Four acts have no form
but a mutation: marking a pull ready, returning it to draft,
reopening a resolved thread and joining a merge queue. Where the
machine says its program refuses mutations (under Configuration)
each is refused here before the host is asked, and a move between
draft and ready before its why is said on the change or its
approval asked. The refusal says to ask the network for a session
on a machine that says no such thing, with `mesh_send` to `need`.
A thread whose opening comment GitHub gave no number takes no
reply; the refusal says to comment on the change instead.

## A Round While It Runs

A council, judge, critique or audit docks a board above the
editor: one row per participant, its state, what it is doing and
how long it has been at it. The editor keeps focus, so a round of
a quarter of an hour does not stop anybody typing. Escape in the
editor stops the turn and so the round. `Ctrl+Alt+N` moves the
keys to the board, where `r` cancels the selected participant,
Escape cancels the round while the turn goes on, and the same
chord moves on to the next widget docked, or back to the
editor from the last.

The board leaves as the call returns, and the answer's card opens
with the same rows as they ended, so what each participant did
stays in the transcript after the board has gone.

Every round, a detached one included, is also said in its run
record, the mesh's `runs/` file the launcher reads under the
session that asked, until each participant has ended
(`run-records.ts`; the shape is in mesh-workflow's README).

A local range whose base names the trunk (origin's HEAD when it
names a plain branch, else `main`, else `master`), as
`origin/<trunk>` or as a commit the trunk holds, is read from the
later of the head's merge bases with the trunk and with the base,
so neither the trunk's commits nor the base's own unpushed ones are
read as the change's, and its description names both commits. A
head that parted from both, neither base holding the other, is
refused. A local branch of the trunk's name counts as the trunk
while it tracks origin's, and otherwise only as a commit the trunk
holds. The trunk is read at
`refs/prefetch/remotes/origin/<trunk>` when the repository has
one, fetching nothing, unless the tracking ref is newer; otherwise
the trunk alone is fetched first, for at most 60 seconds, and a
fetch that fails leaves the tracking ref read as it stands, which
the description says. A head the trunk already holds is read from
the base as named, and refused when the base already holds it,
since the range would be empty. A base off the trunk that the head
holds, such as a stack's parent, is read as named, or from its upstream's tip when the local
branch is only behind it. A base neither holds is refused before
anyone is asked, naming the merge base to ask with. A checkout with
no origin reads every base as named
(`lib/core/review/upstream-base.ts`).

No reviewer answers a prompt past 1,200,000 characters, and a
change of 884 files could once be put to no round at all. A round
on one change whose prompt would pass that leaves whole files'
lines out until it fits (`lib/core/review/ask/fit.ts`): the files
the change adds whole go first, the largest first, and a file it
only alters goes ahead of them only as far as they fall short. A
file lighter than its own note stays. A council a room would take
is fitted to what a room's start carries, which is less, so it is
not left too large for a room and refused by a machine that runs
no rounds. Each file left out keeps its place in the diff with a
note of its size, saying to read it in the tree, and the line
ahead of the diff says how many were left out. The round's run
records them (`given.unsent`), so its answer names them whenever
it is read, a collect's and a later session's too. A prompt still
too large with every file's lines left out is refused before
anyone is asked, saying that (`tooLargeFitted`), as a stack's
round is (`tooLargeToAsk` in `lib/core/review/ask/prompt.ts`),
which reads several changes and says to ask about fewer.

Every participant reads a change a stranger may have written, so
each runs under `PI_SANDBOX=strict` and loads the sandbox file
interceptor and the secret scrub, whatever its round. Its file
tools reach only what a fenced command could, and a credential
its tools turn up is scrubbed before a finding could quote it
onto the change. The setting is given to each run, wrap-up and
resume as it starts, never read from a run saved before.

## Word of a Change, Not a Look

A `review_see checks` watch and the look at changes sent to a merge
queue both wait on a change's forge, and each read it on a clock: the
watch every half minute for up to two hours, the look every five
minutes for up to a week. Where the machine's node senses changes,
each asks it for word of its change instead, through the session's
sense watcher (`lib/mesh/sense-watch.ts`, found on pi's bus), and
reads the forge when the node has word: the watch once the change's
checks no longer run or it is no longer open, the look once it is no
longer open (`lib/mesh/sensed-change.ts`). Both still look on a slow
clock, ten minutes and half an hour, as a fail-safe for word that
never came. Once word says a look is worth making, the forge may be
a moment behind the node, or the read may fail: the watch then looks
every half minute until it settles or word says the checks run
again, and the queued change is read at each five-minute look until
it lands or word says it is open. Word of one queued change reads
that change alone, never those no node tells of.

A change is named to the node by its provider, the changes facet's
`unit`: `changes/github.com/OWNER/NAME/NUMBER` for GitHub. A
provider that names none, a node that keeps no tray or refuses the
sense, and one that stops answering each leave the watch looking as
it did before. So does a reload, for a watch begun before it: the
watcher ends with its load.

## Waiting Through a Move

A detached round and a `review_see checks` watch both wait on work
outside the pi, so a move to a host (`/host`, or a wave) carries
them rather than waiting them out. The old pi stops looking and says
nothing; the host's review-integration takes each up under the job
id it had, on the `jobs:take-up:v1` bus (`lib/jobs/take-up.ts`).

- **A checks watch** is carried as its target, and the host binds
  it again through the provider that serves it. It keeps the start
  it had, so the two-hour cap holds across the move. When nothing
  there serves the change, the watch ends saying so.
- **A round** is carried as its run id, its reviewers and when it
  started, whose supervisors already outlive the session. The host
  watches the same run record and says when to collect, and the
  session's running note says the round since it started, not since
  the move.
- A watch from a caller that names no target, or a round with no
  reviewers named, still holds a move, as "a review watch".

A checks watch goes to another machine too, with less. A log
arrives there through a hypha's handover, which a fenced command
may write, and the watch is run again with no call of the model's,
so what is taken up is closed:

- **Written down as a name and a start.** Where the provider's
  `ofUnit` reads the change's `unit` back to the same change, the
  watch's carry says `{kind: "review-checks-unit", unit, startedAt}`
  as what any machine takes up (`JobCarry.anywhere`): nothing of the
  target, whose repository may name this machine's checkout. An
  ordered carry leaves it in the session's log, and a presence says
  the wait is laid again ([job-workflow](../job-workflow/)).
- **Found again from the name.** The session's start where it lands
  asks the engine's `ofUnit`, which binds the first provider that
  reads the whole name and names its change back the same, asking
  no host and reading no checkout. GitHub reads
  `changes/github.com/OWNER/NAME/NUMBER` and nothing looser. The
  label said to the model is made from those parts; a name no
  provider reads is never said.
- **Two hours from a start no later than now**, whatever the record
  says of either, six watches at most for a session, and one of a
  change.
- **Looked at as it lands**, since nothing there has read the forge
  yet. A look that fails puts the watch on the half minute until a
  look reads the forge again, whatever the node says meanwhile, so a
  machine that can't read the forge (no sign-in there, say) says so
  within minutes; a look that reads it puts the slow clock back.
- **Watched in both places for a moment.** The carry leaves the
  watch in the log before the session closes where it was, so checks
  that settle in between are said by both.
- **Not carried so:** a watch whose provider names no `unit` or
  reads none back, which still moves within its machine and holds a
  carry that leaves it; and the person's own Carry of a session,
  which writes no such record yet and ends the watch without a word.

Nothing tells a log that came from another machine from one this
machine wrote, so the record a move within one machine leaves
(`review-checks`) is read as narrowly, wherever it came from:

- **Only a hosted change is taken up.** No watch is started on a
  range or a stack, and binding one would read a folder the record
  chose.
- **Three words are read of it:** a provider's id, a repository's
  key (`github:Harbour/app`) and a change's id, each of a plain
  shape that no command reads as a flag and no folder as a way up.
  The change is bound from those alone. The record's label and key
  are made again from them, and a checkout's path or a remote it
  names is left out, which no provider's read of checks needs.
- **Its times are held** to a start no later than now and two hours
  at most.
- **It counts toward the same six**, and is one of a change: a
  record of a change the session watches already is not taken up,
  however the change's name is spelled.
- **Once bound it moves on as a watch begun here does**, to another
  machine too where its backend reads its name back.

## Configuration

The `review` section of
`~/.config/pi/agentic-harness.pi/config.json`:

```json
{
  "sections": {
    "review": {
      "repos": [
        { "match": "quay/wharf", "providers": ["tideline", "github"] }
      ],
      "references": [
        {
          "pattern": "^cr/(?<repo>[^/]+)/(?<id>\\d+)$",
          "provider": "tideline"
        }
      ],
      "posting": {
        "own": ["my-agent[bot]"],
        "authors": [
          { "author": "a-colleague" },
          {
            "author": "another",
            "repos": ["quay/wharf"],
            "paths": ["areas/platforms/their-project"]
          }
        ]
      }
    }
  }
}
```

`repos` pins a repo to providers in preference order, skipping
any that are not registered, which makes a mapping safe to write
before the provider ships. `references` teaches the substrate a
URL or short form no provider recognizes. Neither is required,
and nothing defaults: an unrecognized reference comes back as a
refusal naming the knob that would fix it.

`own` lists the repositories that are the person's own beyond
those their account owns, each as `owner/name` or as its whole
key (`github:owner/name`), in any case: a change there is opened
for review or marked ready with no council of ours started. An
entry written `{ "repo": "owner/name", "paths": ["a/folder/"] }`
keeps that to changes wholly under those paths, and to `ready`.
A list with an entry that doesn't read, as one with a key
misspelt or with no paths, is read as none.

`posting.own` lists the accounts, beyond the one signed in, whose
changes are the person's own: each a name as the host gives it,
in any case. A change one of them wrote is posted on and acted on
as the person's own. A list that is not all non-empty strings is
reported and read as none. Never list an account that other
people's agents open changes under too: every change it wrote, in
every repository, would then be the person's own for every act,
with no line of theirs. A change of such an account is acted on by
the line the person types.

`posting.authors` lists the authors whose changes a session may
post on in the person's name; nobody's but their own where it is
left out. `author` is as the host names them (a login on
GitHub), in any case. `repos` narrows an entry to the
repositories it names, each by its whole key
(`github:owner/name`) or by `owner/name` alone, in any case,
and `paths` to changes whose every touched path, a moved file's
old place too, lies in or under one of its folders; a change
that strays outside, or shows no paths, is not covered, and its
refusal says so. `whenAsked`, set true, holds an entry to a
change its host says the person is asked to review now; it is
read where a review is posted from the person's own machine for
a machine the host refuses (below), and a session's own review
tools, which read no review request, read the entry without it.
An entry that doesn't read, or that names a key other than
these four, is reported and dropped, never read as wider than
it was written, and a refusal names what was dropped.

### What a Repo Says Before a Merge

`merge.gates`, in the package config's `sections.review` as every
snippet here is, names, by repo key, a command `review_offer merge`
runs before it asks to merge, with the head's full sha as its last
word, in the change's local checkout (or the `repo` the call names):

```json
{ "merge": { "gates": { "github:Jitsusama/core.nix": "merge-net ready" } } }
```

Exit 0 lets the merge go on. Any other exit refuses it, with what
the gate said; so does a gate that isn't on the machine or runs past
its time, since a gate skipped whenever it breaks guards nothing. It
came of four checks going red on core.nix's main on 8 November, each
from a branch that built before rebasing.

A repository says its own gate too, so a machine need not be laid
with it: `.pi/merge-gate.json` at its top holds one gate, in either
form a machine's entry takes:

```json
{ "command": "merge-net ready", "minutes": 60 }
```

It is read where this machine's config names no gate for the repo,
so a machine may still name another. Where it is read from decides
who names a command the merge runs, so it is read narrowly
(`repo-gate.ts`):

- As origin's own branch holds it in the checkout the merge runs
  in (`origin/HEAD`, the repo's default branch), from the top
  whatever folder of the checkout that is. Never from the working
  tree, which often stands on the change being merged, and never
  from the change's base, which for a stacked change is its
  author's own lower branch: either way a change would name the
  gate it is held to. Only a clone that doesn't say which branch is
  origin's own is read at the change's base. A change to the gate
  so takes hold once it has merged.
- Only in a checkout whose origin is the change's repo.
- Never in a session whose commands run in a sandbox. The gate
  runs outside it, and a fenced command can write the refs and
  objects the file is read from; a reload onto a tree is refused
  there for the same reason. Such a merge says why no gate ran.
- Believed only as origin has it now. A fenced command, one of
  another session that shares the clone too, can write the clone's
  refs and objects: a commit that holds the file, and the clone's
  copy of origin's branch at it. So that copy says only whether a
  file is there to ask about. Where it shows one, origin is asked
  which branch is its own and where it stands, and the file is read
  at that commit, the branch fetched first where the clone lacks
  it; where origin's branch holds none there, none is run, and the
  merge says so. Where origin can't be asked or fetched, nothing
  merges: a gate skipped whenever it can't be read guards nothing.
  The fetch has two minutes, since one stopped part way keeps
  nothing.
- With each object held to its name. Git hashes no object again
  as it reads one, so a pack, a loose file or a replacement written
  into the clone could answer the commit origin named with other
  bytes. Each object on the way from the commit to the file is read
  once and hashed by the merge itself, replacements not followed,
  and one whose bytes aren't its name's refuses the merge.
- With nothing asked of origin where the clone's copy shows no
  file: the branch is not fetched, and the sentence that says none
  ran names the commit last fetched, so a checkout behind the
  commit that names the gate shows as one.

A file there that names no gate that can be read refuses the merge,
naming the file, the commit and the branch to mend it on. It came of
16 December, when a cloud machine's config named no gate and eight
merges of core.nix went to GitHub with none run, each refused for
the status only that gate writes.

A repo neither names a gate for merges with none run, and says so
twice: on top of what the person is asked, and in the answer, after
the commit it merged at or the word that a queue took it: "No merge
gate is named for `github:Jitsusama/core.nix` in this machine's
config, and none was read from the repository (...), so none ran.",
the brackets holding why: the branch as last fetched holds no such
file, origin's branch holds none though the clone's copy shows one,
the folder is another repo's checkout or none, or the session is
fenced. Its details carry `mergeGate: "none"`. Where the host
then refuses the merge for a status it wants on the head (GitHub's
"Required status check ... is expected"), the refusal says which
status, on which head, and why no gate ran that might have earned
it, then the host's own words. A host says the same of a check
still running, so the refusal says to wait for one. Where the
status is named as a program and its verb, as `merge-net/ready`
is, and a program of that name is a file on the machine's PATH,
it names what that program would be asked (the program, the verb
and the full head) as what to run where that is what writes the
status. Where a gate did pass and the status is still wanted, the
refusal says the gate left none.

A gate that writes its yes on the head as a commit status need not
run twice. A repository says which status that is, and how long a
yes stands, in a file beside its gate's:

```json
{ "status": "merge-net/ready", "minutes": 2 }
```

in `.pi/merge-gate-yes.json`, with `minutes` from 1 to 60. It may
hold a third key, `wholeTree`: a list of paths whose checks weigh
the whole tree, so a change that moves one keeps a yes only for the
very base it was said with. Each is a path from the repository's
top, a file or a folder with all under it, and no pattern:

```json
{
  "status": "merge-net/ready",
  "minutes": 2,
  "wholeTree": ["counts/held.txt", "rules/"]
}
```

The file is one
of its own, not a key of the gate's, because a session that
reads no such key refuses every merge of a gate file that holds
one. It is read from the commit of origin's own branch the gate was
read at, so under the same rules: never in a sandboxed session, and
never where the machine's config names the gate. Before the gate
runs, the merge asks the host for the head's statuses, and goes to
the merge with the gate not run again where a yes stands
(`tools/offer-yes-stands.ts`):

- The newest status of that name on the head, by its whole name, is
  a success.
- It was written no more than `minutes` ago, after which the gate is
  asked again.
- Its words name the base it was said with, as `with main at` and
  twelve characters of a commit, for a change bound for `main`.
- That commit is where the base stands on origin now, or an ancestor
  of it with no path moved since that the change moves too. The
  checkout is asked this of its own objects, and fetches the base
  from origin first (`git fetch origin` of that one branch, whole)
  where it doesn't hold where the base stands now.
- Where the change moves a path `wholeTree` names, that commit is
  where the base stands on origin now, or the base has moved no path
  at all since. A count such a path holds is weighed against every
  file, so a base that moved any other is a pair nothing weighed.

The answer then says the gate was not run again here, with the
status's own words and the minute it was written, and its details
carry `mergeGate: "standing"`. The host still judges the merge, and
the base is read once more after the merge is approved, as for any
gate. Anything else runs the gate as before: no such status, a
failure or a pending one, a yes past its minutes, a base that moved
a path of the change's, a base that moved at all under a change that
moves a path `wholeTree` names, a base that couldn't be fetched, a checkout
that still lacks one of the commits, a
host that can't be read or reads no statuses, or a file that can't
be read as one. Where the gate then refuses, the refusal opens with
why the yes wasn't taken, and where it ran for a path `wholeTree`
names and passed, the answer says so too. Past those paths it reads
paths alone, not what a moved
neighbour means to the change, which is why a yes stands for
minutes only. A session from before `wholeTree` reads a file that
holds it as no yes at all, and runs the gate at every merge. The key
came of 18 December, when a change lowered a held count to main's
own figure, two merges after its yes added repeated lines in files
it never touched, its yes was taken a minute old, and main failed
the count for six minutes. Whoever holds the host's token can write the status
by hand, as they could merge by hand: the host holds the gate, and
this spares a second run of it. It came of 17 December, when a
worker machine's gate program was older than its repository's own
branch builds and twice refused a head that already held its yes.

A machine's entry is written under the repo's key as that sentence
writes it. On `github:`, which reads a repo's name without
case, a key that differs from the repo's only by case names the same
repo; two such keys that say the one gate are read as it, and two
whose gates differ are refused, since which is meant can't be told.
Other forges are read letter for letter. Settings out of shape
refuse the merge too, whatever repo is merging, never read as naming
no gate, so a slip of a key doesn't leave every merge unread: a
`review` section that is no object, or written at the file's root
rather than under `sections`; `merge` in another case, or `gates`
written straight under `review`; any key under `merge` other than
`gates`; and a key under `gates` with no forge before its colon or
with space around it, which can name no repo. Each refusal names the
file to mend. The file is read by every session on the machine, so a
key a later version reads under `merge` refuses merges in sessions
still running this one until they are reloaded.

Once the backend has answered that it merged a change, or that its
queue took it, the answer says so whatever follows: where the
attachment then can't be let go, or the change can't be noted as
queued, that is said after, with what it leaves to do, and the
details carry `stillAttached: true` or `noted: false`; the landing
is said on the bus all the same. So a merge the backend said went
through never reads as one that failed. A backend whose own answer
is lost after the forge merged still reads as a failure: read the
change to see.

A merge that asks for a `method` hands it to the gate in
`REVIEW_MERGE_METHOD`, and a merge that asks for none runs the gate
with that variable unset, so one left in pi's own environment never
reads as asked; merge-net reads it to merge each rider as asked. On
a `github:` repo a method other than `merge`, `squash` or `rebase` is
refused before the gate runs, since those are the only words its gate
acts on; another forge's gate is handed the method as asked, text a
model wrote, which that gate must treat as untrusted. A blank method
is none. With none asked the backend chooses (GitHub by the repo's
settings), so a gate that merges should take the same default as the
repo, not guess one. The gate runs before the person confirms, so a
gate that merges as it runs acts on a method nobody has approved yet.

A gate has five minutes unless it names its own, from 1 to 180:

```json
{ "merge": { "gates": { "github:Jitsusama/core.nix":
  { "command": "merge-net ready", "minutes": 30 } } } }
```

core.nix's gate builds the merge's net, about 13 minutes on 21
November, so the five minutes refused every merge there as late.
A key the gate doesn't read, such as a misspelt `minutes`, refuses
the merge rather than leaving the gate five, and a package config
that can't be parsed refuses every merge rather than reading as no
gate. A gate past its time, or a call stopped while it runs, ends
with everything it started; a gate exiting 124 or 130 itself is a
refusal like any other. Once the gate passes, the head and where
the base is on origin (`git ls-remote` in the checkout) are read
again, and a merge whose head or base moved while the gate ran is
refused: two gated merges overlapping would otherwise land a pair
nothing built. One move of the base goes on to the merge, since a
busy base moves under nearly every read: a base that still holds
the commit the gate read it at and has moved no path the change
moves, asked of the checkout's own objects as a standing yes's base
is, fetched the same way, and the answer says the move. Under a
change that moves a path `wholeTree` names, a base that moved any
path has the gate read the head again, three reads at most, as a
base that moved a path of the change's does. A move that
couldn't be read, as where that fetch fails, is refused in words of
its own: merge again as it stands, with no word of a rebase, which
would cost the head its gate. A backend that doesn't report the head can't be
gated, and says so before the gate runs. A push during the
confirmation after the gate is left to the backend's own guard:
the merge is held to the head the gate was handed. No backend
guards the base but in the moment it merges, so it is read once
more after the merge is approved, and one that moved meanwhile is
refused too.

GitHub does guard the base in that moment, and refuses a merge
whose base took another commit just then ("Base branch was
modified"). That no is not passed on at once: the head is held to
its gate again, as at the merge's start, and the merge is asked
again, three askings in all (`tools/offer-merge-again.ts`). So a
yes still standing at the host is taken, a base that moved a path
of the change's has the gate read the head again, and a head that
moved, or one its gate now refuses, ends the merge with that
refusal, said after why the merge was not asked again. The person
is not asked again, since their yes was to the head, which the
host is held to at every asking. A merge that then goes through
says how often its host refused it first, and its details carry
`askedAgain`; after a third such no the host's words are passed
on with the count, and the word to merge again as it stands. Any
other no of the host's is passed on at the first. It came of
17 December, when a merge refused so went through seconds later,
asked again unchanged.

A forge that lands a change through a queue puts it onto main's
newest tip itself and runs its own checks there, so comparing the
base guards nothing; on a heavy checkout, whose main moved 40 times in 140
seconds on 23 November, it would refuse nearly every merge. Such a
gate says its base is queued, and its base is neither read nor
compared, while its head is read again as any gate's is:

```json
{ "merge": { "gates": { "delta:quay/wharf":
  { "command": "zone-gate ready", "base": "queued" } } } }
```

Only a gate on a repo whose provider says a queue lands every
change may say it: `landsByQueue`, among what a provider can author
(`queueLands` in `merge-gate.ts`), since the package holds no
forge's name for it. A forge read so before a provider could say it
is read so still, from the one list that file keeps until that
provider says it on every machine. On any other the gate is
refused as unreadable when a merge is asked, since the base its
gate read may be the one the change lands on. A queued change that
names no base is still refused.

A gate may fetch nothing and read the head from the checkout alone,
as one on a person's machine does, where a fetch pulls a large
repository's new history over their own line. Its refusal of a head
the checkout lacks says nothing of the change, so a refused head is
looked for in the checkout, by git told to fetch nothing, and where
it isn't there the refusal says so first: the merge goes to a
machine whose checkout holds the head, as a cloud room's does, and
is not got past by fetching here. On 7 December such a refusal read
as the gate's judgement and was got past by that fetch, over a home
line.

### The Person's Own Repositories

The wait for a council of ours is about asking other people to
look. In a repository of the person's own nobody else is asked,
so there `propose` without `draft`, `propose-stack` and `ready`
wait for none: the writer merges once its checks pass, and a
council reads the change after, its findings the next change
(`own.ts`). A repository is the person's own when its owner is
the account signed in to its host, or when `review.own` lists it.
Naming reviewers, there too, asks other people and still waits.

An entry of `review.own` may keep a repository to paths, for the
person's own corner of one an organisation holds. Then `ready`
waits for no council only where every file the change touches, a
moved file's old place too, lies under them; a change that
touches anything else asks other people and waits, as does one
whose files can't all be read: a diff refused or late, or a file
that shows no path. A list that doesn't read lifts nothing, and
the wait then says so. Proposing there still waits unless it
is a draft, since only a change already put up is read against
paths.

### A Host Program That Refuses Mutations

A machine whose program for reaching a code host refuses GraphQL
mutations says so, and the acts only a mutation does are refused
before they are tried (Where a Write to a Host Runs):

```json
{ "review": { "hostMutations": "refused" } }
```

`refused` is the one word it takes; left out, the program takes
mutations. Any other value is reported and read as left out. It
is read at each act, so a session started before it was written
hears it.

### Councils Mirrored From Another Machine

Proposing or merging waits for a council of ours. A round run on
another machine counts once its ledger is mirrored here, in the
review state's `runs-from/<node>/*.json`: the files of that
machine's `review/runs`, on local disk. It is read only when this
machine's ledger has no council for the change.

Two things fill it. Whatever outside the harness copies a machine's
ledger there is one. The other is the gate itself: before it reads
the mirrors for a hosted change, it asks each machine the settings
name for the rounds that machine holds on it, and lays each answer in
that machine's mirror (`rounds-asked.ts`), so a round ended on
another machine counts at the next ask and no timer stands between.
The machines are named in the `review` section:

```json
{ "review": { "roundsFrom": ["kestrel", "*"] } }
```

A name is one machine, and `*` is every machine the node lists, since
a machine made for a day has a name no setting can hold. They are
asked at once, each given 20 seconds, and a refusal that asked more
than three counts them rather than naming each.

Each is asked through this machine's node, as `mycelium act
council-rounds --on kestrel -- PAGE/commits/HEAD`: the change's own
page, its head commit under it. A machine answers only where its
configuration declares that act, running `scripts/pi-rounds-here.ts`
as the account that holds the ledger, taking one https address on the
hosts changes live on. Where one ledger folder serves more than one
realm, the act's own words hold it to the repositories it answers
for: `pi-rounds-here.ts --of github:example/ PAGE` hands back only a
ledger of a repository named, whatever the page asked, and with none
named, any. A repository is named by its key as a ledger spells it,
whole and in its exact case, or by a start of one that ends in `/` or
`:`. It hands back the ledger of the change the page
names and each ledger with a round that read the commit, which is how
a council held on a range before it was put up crosses too. An answer
is laid only where it is a ledger of the change asked of, or of a
round at its head; a refusal says what each machine answered (`kestrel
holds none`, `osprey couldn't be asked ("...")`). A range no host
holds has no page and is asked of no machine, and a strict session
asks none, since its node refuses the word.

A refusal names the mirrors it
asked, each with the age of its newest file (`kestrel (newest file
9 min old)`, or `no file`), and any it couldn't read
(`mirrored-ledgers.ts`). Where it names a council as missing it
says too that a round run on another machine counts once its mirror
carries it: a session whose round ran there asks again once that
mirror's newest file is no older than the round, and runs no second
council. On 17 December a move to ready was refused on one machine
five minutes after another had written a council at the change's
head, and nothing in the refusal said the mirror was behind. The age
is the file's time of writing as this machine's disk has it: the
other machine's where the copy keeps times, the copy's where it
doesn't. Whatever fills the folder is trusted as this machine's own
ledger is: a machine named in `roundsFrom`, anything there that can
write its ledger, and the nodes between are trusted so.

### A Change the Checkout Doesn't Hold

The gate reads a change's commits from a checkout: the one `repo`
names, the repository's own, or the folder the session stands in.
Where that checkout can't read the range, as for a change
proposed from another clone or asked about in a folder that is
some other repository, the change's host is asked which commits
it holds (`commits` on a provider's changes; GitHub lists a pull
request's, at most 250). The change then goes through when a
council held on the change alone read one of them. A council
held on a bare range, or on another change, doesn't count there:
with no checkout to say which commits the change below holds too,
it would lend that one's council to this. Nor does a round on a
stack, which is kept on its tip with the head of every change
below: a tip that merges into the trunk lists those commits as
its own. Such a round still counts for the head it read, which
is judged before the checkout is. The host is asked only once a
council held on the change is on the ledgers, since nothing it
lists could let the change through otherwise, and the refusal
says how many commits it listed, never that the change holds no
commit a council read. Asking the host fetches and writes
nothing. Where the
host has no such reading, can't be asked or lists none, the
refusal is the checkout's own, which says the host was asked and
what came of it, and ends on the way for the end the checkout
lacks. On 8 December a
move to ready the person had asked for was refused this way from
a folder that held none of the change's commits.

### A Base the Checkout Names Otherwise

The gate reads a range's base by the first name the checkout has
(`range-ends.ts`): origin's, the name as given, origin's as a
prefetch keeps it, the one the remote the head was pushed to
views or a prefetch keeps of it, then the one other remote's, as
the work tool judges a tree's trunk. Two other remotes' name no
one base, a name past the second is read only where the head
shares its history, and a base named under a remote other than
origin is read under no other name. Where no name is there and
the checkout holds the head, the remote the head was pushed to is
asked which commit the base is at, and that one branch is fetched
where the checkout lacks the commit. Each of the two is stopped
at the trunk fetch's 60 seconds and runs behind the turn the
`work` section's fetch rule names for the checkout. The fetch
asks no depth and writes no setting, no FETCH_HEAD and no ref
past the tracking ref that remote's own refspec keeps, and the
base is read at the commit the remote said. A stand-in can be
behind the remote's own, as a local branch nobody pulls can: the
range then holds trunk's commits above it, told from the change's
own as in every range. A range still unread is said by the end the
checkout lacks, the base, the head or both, and ends on the way
for that end: a fetch of the base, a fetch or push of the head,
or `repo` naming a checkout that has them. On one cloud machine
five sessions in a day were told "Push the branch" of a branch
already pushed, in a tree that held main only as another remote
views it.

### A Round's Tree Is Given Back

A round reads a snapshot cut at the commit under review, and the
session that asked holds it like any tree it asked for. The call
that runs the round gives it back as it ends, however it ends, so
a session that runs rounds all day doesn't hold a tree for every
head it asked about. A round handed to a job after a minute is
still that call, and its tree goes back when its reviewers have
ended. What stays held:

- a started round's tree, since `start` answers at once and its
  reviewers read on; it goes back when the session ends;
- a tree that stood before the round asked, held by this session
  or left by an earlier life of it;
- a tree the session asked for again by another road, or was sent
  to by path, as attaching a change that names it does, while a
  round read it; listing the session's trees is no ask, and keeps
  none;
- a tree another round of the session still reads, until the last
  of them ends;
- a tree that went under the round, as a sweep takes one, and was
  cut again by another road;
- a tree left while any ask of the session for a tree is under
  way, since that ask may be handed it.

Which is which is counted, not dated: the working layer counts
what the session's asks made of each cutting of a tree, the rounds
count their own, and a tree goes back only where the two agree.
The count is the session's, so it holds through the session
starting again in its process while a round reads on. Keeping a
tree too long is what happened before; letting one go under a
reader breaks it, so the tree is judged and marked as leaving in
one step, and an ask made a moment later waits for it to go and
cuts it afresh.

Giving back is the working layer's release, so a snapshot another
session shares stays on disk for it, and a round that was stopped
gives its tree back all the same. The answer waits on it. The next
round cuts its tree again, a judge over a council included. A
give-back that fails is said at the end of the answer, with the
`work` release that does it by hand; the tree then stays until
that release or the session's end.

### Slow Calls Written Down

Every git and gh command the review tools run, every read of the
ledgers above, and the own-council gate as a whole, that takes five
seconds or more leaves one line in the review state's
`slow-calls.jsonl`: when it began, what ran and where (its first
eight arguments), how long it took and its exit code. A gate that
takes minutes to refuse then names the call that took them, or
shows its own time where many short calls did. A URL's user and
password, and anything shaped like a token, are taken out of the
arguments first. Nothing fast is written, and nothing is added once
the file passes 4 MB.

### How Long a Round's Transcripts Stay

Each round's reviewers leave their transcripts under the review
state's `transcripts`, megabytes apiece, and a session's start
sweeps them, awaited by nothing:

- a round open on a ledger stays until it is collected or stopped,
  since until then these files are the only copy of what its
  reviewers said;
- any other round goes a week on, finished or not, and a finished
  one sooner once a hundred newer finished rounds stand.

The week is read from the round's own folder, whose time moves
when a reviewer's folder is made or removed in it: the round's
start, in practice, and never a reviewer's later writing.

An unfinished round on no ledger was kept four weeks, as one
somebody might still recover. A round is recovered through its
ledger entry, and one open there is kept anyway: 249 of one
machine's 289 rounds on 10 December were unfinished and on no
ledger. What the shorter wait costs is a reviewer's transcript
that never finished, kept for whoever asks why, three weeks
less; a round collected after its week loses it at that start.
Nothing is swept while a ledger can't be read, since the rounds
it holds open can't then be told apart.

A sweep takes a bounded amount, the oldest first: once what it has
removed reaches 20,000 entries or 256 MiB it stops, and a start an
hour on or later takes up the rest. A stamp beside the rounds,
`.runs-swept.json`, holds when the last one began, and a start
inside the hour after that sweeps nothing. So a round past its week
may stand an hour longer, and a backlog goes over as many starts
as it has sweeps' worth: no timer runs one, only a session's
start. Processes that start in the same instant each read the
stamp before either writes it, and each may take a sweep's worth.

### When a Queued Change Lands

A merge that lands at once is said landed then, so the mesh keeps
it in the session's presence and its landings record. A change sent
to a queue lands later: a `review_offer merge` the backend answers
as enqueued, or a `review_say` comment of `/merge`, which is how
a heavy checkout's changes merge. Each is noted for the session that sent it,
looked at every five minutes, or on the node's word where it senses
the change (above), and said landed once it shows merged,
or closed once it shows closed; one still queued after a week is
let go. On 8 November the record held 320 landings and none of
a heavy checkout's. One that merged has its branch ended then, where its
merge was asked through `review_offer` (above).

A merge may say which of the person's kinds of notice its landing
is, as `noticeKind`: `important`, `interest` or `none`
(`lib/internal/session/notice-kind.ts`), kept on the landing and,
for a queued change, with its note until it lands. Important is
only what they will meet today without looking for it and would
otherwise be surprised by, as a change to what every session runs
on or to how their machines or their sessions behave; a thing they
may try
when they like is interest, and a report of finished work is none.
A landing that says no kind carries none, and its reader takes it
as no reaction. A session never says `needs`: that is worked out
from what a thing is, and an approval or a post said as a landing
carries no kind.

### What a Merge Tells the Person

A session merges a change it can undo without asking, and tells the
person after. So that the telling doesn't rest on the session
remembering it, every `review_offer merge` is refused, before
anything merges, unless `person` says in one sentence what changes
for them. So nothing reaches their important unexplained either.

The line is held to one rule (`lib/internal/session/landing-line.ts`),
since the person reads it in a list of what landed. It opens with
the act they do or the thing they see, as "Type /harness to read
which code a session runs" does: one that opens with "Merged",
"Landed" or "Nothing" is refused, and the refusal names the line that
passes. Of the 110 lines sessions wrote in the three days to 16
December 2026, 88 opened with such a word. A change that alters
nothing the person meets says the one word `nothing`, and its landing
is kept with no line for them, rather than a line saying there is
nothing to read. The landing is marked `nothingForPerson`, and by
that mark the note to the repository's network says "For the person:
nothing.", so a count of merges that showed them nothing still
weighs it; a merge that gave no line at all carries no mark.

Whether their machine runs the change yet is the merge's to say, not
the line's. Once a change has merged, the answer names each machine
of theirs built from its repository, which the merge has not reached
and which runs it after its next update
(`lib/mesh/looks/runs-yet.ts`); the session tells them so beside
anything they could type or press. Where no node answers, no machine
is built from the repository, or its host is never asked, the answer
says it is not known. The node is waited on three seconds and the
host five for each machine's build, once a build.

What undoes the merge is kept with the landing as `undo`, and
answered to the session for its closing reply, which says it as
what the session does at the person's word, never as a command for
them to run. The merge works it
out, since the commit to revert doesn't exist until it is made
(`lib/internal/session/landing-undo.ts`): `git revert -m 1` of a
merge commit, `git revert` of a squash, and words where the change
was rebased or how it landed can't be told, as for a queue's merge.
A session says `undo` itself only where a revert is not the whole
of it, and its words are kept in place of the line. Where the host
names no commit, none is kept and the answer says the reply must
tell it. A queued change keeps its line, its kind and any such
words with its note, and the person is told when the queue lands
it, not when it is asked. The note is its session's own, so where
that session has ended before the change lands, a session still
running on its hypha says the landing with the line the note kept
(`lib/mesh/looks/untold.ts`).

What is known wrong with what lands is the merge's to say too. A
`review_offer merge` is refused, before anything merges, unless
`wrong` says it in one line, worst first: what never ran on a real
machine, what no check covers, what is left undone; or the one word
`none` (`lib/internal/session/landing-wrong.ts`). It is kept with
the landing in one line of at most 600 characters, any credential
taken out, and the mesh's note to the repository's network says it
with the commit and what undoes it. The merge's answer says so, and
that no landing line is to be written by hand after: on one cloud
machine in under seven hours of 18 December 2026, 129 sessions
wrote 330 such lines beside 361 of the mesh's notes, to 1,114
addresses. A queued change keeps it with its note. A merge handed
to another is not asked for it, since a keeper's loop copies only
the lines it knows, and a merge the mesh found carries none.

A merge typed in the shell says no landing, so on github.com, the
one host `review_offer` reaches through `gh`, it is refused and
sent here (the
[GitHub CLI interceptor](../github-cli-interceptor/README.md)).
A merge made by any other road, as a push, a comment a queue
reads or the host's own page, is heard by the read of what the
hypha proposed, and said landed as one that told the person
nothing (the mesh workflow's `peer/own-landed.ts`).

A change another merges, as a keeper's loop does the second a
head's gate passes, never reaches its writer's merge, so its line
would never be given. Its writer calls `review_offer merge` with
`handed` (`tools/offer-handed.ts`): nothing merges and no merge
gate runs, and it is refused without `person` as a merge is, and
of a change already merged or closed. The line, its kind and any
words for the undoing are written as a quoted block under the
description's TL;DR, in place of one an earlier handing left, with
any credential taken out, and noted for the session as a queued
change's are; a merge the writer then makes itself forgets the
note. A description that holds more than its four sections is not
written anew: it keeps every line and takes the block at its end.
An edit that gives all four sections, or a whole body, writes the
description without the block, so the change is handed again after
one. A loop copies the block's lines into the merge commit, their
quote marks off, directly above the line its message ends on,
`Merged-By-Loop: KEEPER for WRITER`
(`lib/internal/session/handed-landing.ts`), so whichever machine
finds the change merged says the landing with the writer's line
(`lib/mesh/looks/untold.ts`). The line is taken from a merge commit
only of a change the account signed in to its host wrote, in a
repository that account owns, where only the person's sessions and
their keeper's loop merge; elsewhere, and where the loop found no
line, the landing is said untold with `byLoop`, counted apart from
a session that merged and said nothing.

Where the merge fails as its host is asked for it, a fault and not
a refusal, the session is not left with a finished change and no
way to land it, nor the person with a guard to type off. By then
the head, the line for the person, the repository's gate and the
person's own say have all passed, so the merge says the fault on
the bus (`lib/internal/session/merge-faults.ts`) and its answer
gives one command: `gh pr merge` of the change by its page, held
to that head with `--match-head-commit`. The shell lets that
command through for that session, once and within five minutes of
the fault, since the shell holds a merge to its head and not to the
base the gate read, and the tool refuses a merge whose base has
moved. Where that command ends clean the landing is then said
untold with `byFault`, so a tool that fails often is counted as
the tool's to mend. A refusal opens nothing: not the tool's, and
not the host's own no, which a merge in the shell would be given
too. A no is any answer `gh` got from the host but its breaking
(an `HTTP 5xx`), so a merge queue's refusal, which carries no
status, is one; a fault is the host giving no answer at all. Nor does a merge held to no whole head,
or one on a host the shell's rule doesn't hold.

### Who a Round Asks

A round works with no `ask` subsection at all. It then asks the
built-in roster: four reviewers, `correctness-and-tests`,
`test-skeptic`, `security-attacker` and `operational-safety`, and
a judge. Four lenses that each look for something different, and
small on purpose: a bigger council is a choice somebody makes.

Anything written under `ask` replaces it, and the roster is
chosen in layers, first match winning:

```jsonc
{
  "ask": {
    "sets": {
      "deep": {
        "reviewers": [
          { "persona": "correctness-and-tests" },
          { "persona": "architecture-hawk" },
          { "persona": "intent-fidelity" }
        ],
        "judge": { "id": "judge" }
      }
    },
    "quests": { "QEST-20261012-9JKNEV": "deep" },
    "projects": { "github:Jitsusama/agentic-harness.pi": "deep" },
    "reviewers": [{ "persona": "correctness-and-tests" }],
    "maxReviewers": 8
  }
}
```

| Layer | Chosen when |
|---|---|
| The round's `set` | The call names one; `built-in` names the package's own |
| `quests` | The session has that hypha loaded |
| `projects` | The change belongs to that repository |
| `reviewers` and `judge` | Written straight under `ask` |
| Built-in | Nothing above applies |

Every answer says which layer chose, and `review_ask roster`
lists the choice, every set and its size. A project's set is
named here, by repository, rather than in a file inside the
repository: a file there is one the change under review could
edit.

A participant with no `model` runs on the session's model, written
out at dispatch, so a reviewer never silently falls back to pi's
`defaultModel`. One with no `thinkingLevel` thinks at `high`. A
round that would ask more than `maxReviewers` reviewers, eight by
default, is refused with the count and how to raise it.

A council or a background round asks every reviewer its roster has
unless the call's `only` names the ones to ask, by id. The rest are
left out of that round alone: its record keeps them as `notAsked`
beside the participants it asked, and its answer and the listing of
rounds name both. The cap counts those asked. `only` is refused, with
nobody asked, when it names nobody or an id the roster's reviewers
lack, and on every action but `council` and `start`; a judge is asked
as the roster has it. `who` changes how a participant is asked and
leaves nobody out, so an entry of it that sets nothing is refused,
naming `only`, as is one for somebody `only` left out. Until `only`
came, twice a call meant a round of two by naming two reviewers in
`who` with nothing to change, and paid for the four its roster had.

A machine that should run no rounds of its own says so in
`notHere` under `ask`, as words naming where rounds run. A council,
stack round or critique asked there whose reviewers would run on that
machine is stopped at once with those words. One sent to a room
starts.

A round starts when it is asked. It waits on no other round, no gap
between starts and no reading of the machine, so rounds run side by
side. Until 4 December 2026 each round took a place in a line and
started once it was first, a gap had passed and the machine read no
memory or CPU short. That held rounds on machines with room for them:
755 of 773 starts waited a minute or more on 30 November, and on
4 December a round waited five minutes on a Mac's memory while Joel
watched. He ruled the waiting out that day. A machine that can't
carry its rounds sends their reviewers to a room (`room` under
`review`), and `notHere` turns rounds away from it outright.

A round whose reviewers run here still reads the machine once as it
starts, and its answer says what read short, so a machine that slowed
can be told why. On Linux that is the kernel's memory `full avg60` at
5 or more, `MemAvailable` under 16 GiB (half of all memory on a
machine with less than 32 GiB), or CPU `some avg60` at 20 or more on
the agents' slice or 2 or more on Joel's app and session slices, read
from `/proc/pressure`, `/proc/meminfo` and each slice's
`cpu.pressure` (`lib/internal/machine/room.ts`). Where a slice
can't be read, the machine's CPU `some avg60` reads short at 40. The
`MemAvailable` floor is read after 4 GiB is kept back for each round
still young, since its reviewers may not have loaded yet: a start
claims its round under the transcripts' `starting` as it takes it,
and the claim counts as a young round until its own round's folder
comes. A claim whose process is gone, that says it was taken more than
5 seconds ahead of the look, or with no folder 5 minutes on, counts no
more, and a round that gives its start back drops its claim. A Mac
keeps none of those figures, so it reads the rule the machine queue
reads there (`lib/core/review/ask/mac-room.ts`): short at the
kernel's warning pressure, after a swap-out within the last minute, or
with under 35% of its memory available. It reads only
`/usr/sbin/sysctl` and `/usr/bin/vm_stat`, each apart and without
blocking. A reading that fails says nothing, and holds nothing.

Four settings no longer do anything, and may be taken out of a
config: `startSpacingMinutes` under `ask`, and `roundsAtOnce`,
`youngRoundGB` and `freeFloorPercent` under `mac`. So does a mark
in the `urgent` file beside the record of starts.

A round that was already waiting when this install came keeps the
rule it loaded, and reads those settings still: it spaces itself from
the newest start, and every round started here moves that on, so it
waits longer rather than shorter. Ask it again from a session that has
loaded this install, which replaces the waiting ask, and take the
settings out only once no session runs the older one.

The record of starts (`line.json` beside the council-starts state)
keeps what a round still needs of it: its place from the moment it is
asked, so a round that fails before it opens stays there as failed
with why, and whom its start is owed to, who is told once if it fails
or comes past its promised time.

Persona charters are read from your persona directory first and
then from `personas/` here, which ships seven: the four above,
`architecture-hawk`, `clean-design` and `intent-fidelity`. A file
of yours with a built-in's name replaces it.

### What Bounds a Reviewer

The `ask` subsection holds three durations, in milliseconds, and
they answer three different questions:

| Key | Default | What it decides |
|---|---|---|
| `backstopMs` | 45 min | When a reviewer is stopped regardless |
| `idleMs` | 15 min | How long it may say nothing before it is wedged |
| `answerMs` | 5 min | How much of the backstop is kept back for its answer |

Only `idleMs` is a liveness guard. `backstopMs` is a last resort
for a reviewer nothing else will stop, and using a wall clock to
answer the liveness question is what killed working reviewers in
six consecutive rounds.

`answerMs` is the one that is not a limit. It is carved out of
`backstopMs` rather than added to it, so a reviewer with the
defaults investigates for forty minutes and is then asked, with
five minutes in hand, for what it has. Whatever is reserved is
what the wrap-up is allowed, so raising it buys a longer answer
and costs the same amount of investigation.

Zero switches it off: a reviewer then runs to the wall and is
asked afterwards, on time nobody budgeted, which is what this
did before the reserve existed. It is the only clock here where
zero is honoured rather than read as a typo, because for the
other two a zero would stop every reviewer the instant it
started.

A reserve at least half the backstop is ignored rather than
honoured, since a reviewer asked to wrap up before it has read
anything has nothing to wrap up.

### Clocks One Reviewer Keeps

The three above bound the round. Any of them can also be written
on a participant, and that one is then bounded by its own:

```jsonc
{
  "reviewers": [
    { "id": "hawk" },
    {
      "id": "opus",
      "model": "anthropic/claude-opus-5",
      "thinkingLevel": "xhigh",
      "backstopMs": 5400000
    }
  ]
}
```

A single number for a whole fan-out has to be sized for its
slowest member, so a roster mixing a small fast model with a
large one at high thinking either holds slots the fast reviewers
do not need or cuts the slow one off mid-thought. Each clock is
taken on its own: moving the wall for a reviewer with a lot to
read leaves its liveness guard where it was.

The same three can be passed per round through `who`, which is
the adjustment somebody makes right after being told a reviewer
ran out of time. A clock that could not be used is refused where
it is written rather than dropped, on either road.

## Registering a Provider

A provider registers over the event bus, so it can live in
another package entirely:

```ts
import {
  REVIEW_READY,
  REVIEW_REGISTER_PROVIDER,
} from "@jitsusama/agentic-harness.core/review";

// Both directions, so load order does not matter.
pi.events.on(REVIEW_READY, () => {
  pi.events.emit(REVIEW_REGISTER_PROVIDER, myProvider);
});
pi.events.emit(REVIEW_REGISTER_PROVIDER, myProvider);
```

A provider that specializes in one repo should claim at a lower
priority number than the generalist it needs to beat.

## Using the Substrate From Another Extension

A consumer needs the same two directions, for the opposite
reason. The bus does not replay, so an extension that loaded
after this one missed the announcement and cannot tell that it
happened. Asking is how it catches up:

```ts
import {
  REVIEW_READY,
  REVIEW_REQUEST_SUBSTRATE,
  type ReviewSubstrateApi,
} from "@jitsusama/agentic-harness.core/review";

let substrate: ReviewSubstrateApi | undefined;

pi.events.on(REVIEW_READY, (api) => {
  substrate = api as ReviewSubstrateApi;
});
// In case the host was already up when we loaded.
pi.events.emit(REVIEW_REQUEST_SUBSTRATE, undefined);
```

Take the engine from the api rather than building one. A private
engine sees only the providers it registered itself, so a
provider that arrived over the bus would be invisible to it, and
that provider is usually the whole reason the consumer cares.

```ts
const engine = await substrate.engine();
const bound = await engine.resolve("Harbour/wharf#2000970");
const threads = await bound.conversation?.threads(bound.target.change);
```

Two narrower questions are answered on the bus without the
substrate. Before a branch is published, the working layer asks
whether its change is queued to merge (`guard-publish.ts`). Before
a look goes on the person's list, the mesh asks who wrote the
change a URL names (`authored.ts`): the host that claims it reads
the change's author and the account signed in there, and a change
that account wrote is one of the person's own sessions'.

## Folders

- `personas/`: the persona charters the package ships, one
  Markdown file each. Every `.md` in it is read as a charter, so
  what the folder holds is said here rather than in a README
  there.

## Joy

The renderings use one glyph per concept, always the same one,
so the eye learns a vocabulary rather than decoding a new rebus
each time: 🌐 target, 🪜 stack, 🧵 thread, 📌 finding, 🎭
verdict, ✨ lands, 🌥 lands differently, 🚧 will not land, 📜
document.

None of them reach a forge. What gets posted is someone else's
surface.

[substrate]: https://github.com/Jitsusama/agentic-harness.core/tree/main/review
