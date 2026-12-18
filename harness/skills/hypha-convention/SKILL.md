---
name: hypha-convention
description: >
  When to grow a hypha, a ramus or an anastomosis, forage for a
  plan or research, feed or starve a hypha's growth, autolyse or
  regress. Use when driving the hypha tool (once the quest tool),
  choosing a kind, changing what is worked on first, or
  organising a project as hyphae.
---

# Hypha Convention

A hypha is one thread of the mycelium's growth: a piece of
the person's work with a stable id, a title, what it grows
toward, its documents, its journey and every session that
has worked on it. A ramus is a branch: a hypha whose spirit
serves a leading hypha. An anastomosis is a small unit of
work that came in from outside the planned growth and fused
with it, often from a Slack message or a GitHub issue.

The format skill, hypha-format, teaches the shape; this
skill teaches the choices.

The tool was the quest tool until 16 December 2026. It still
takes that name and every older word for an act, so a habit
or a resumed session breaks nothing, and a record keeps the
words it was written in (hypha-format lists them). Say the
words here: they are what the tool answers in.

## Kind: Hypha, Ramus or Anastomosis

- **Hypha**: a thread of work with a north star that
  spans weeks or months. A hypha at the top has no leading
  hypha. A project under
  `~/src/localhost/documents/projects/` becomes one at the
  top; what leads it is that folder itself, which we do not
  model.
- **Ramus**: a thread whose existence depends on a leading
  hypha's spirit. A ramus names its leading hypha. Useful
  for parting a large hypha into strands tracked on their
  own. A ramus sits flat at the root beside what leads it;
  the tie lives in front matter, never in directory
  nesting.
- **Anastomosis**: a small or external unit of work,
  typically germinated from a Slack thread, a PR review or
  an incident. One that stands free has no leading hypha;
  one that is scoped (a PR review under a growing hypha,
  say) names the hypha this session extends as its leading
  hypha so the audit trail composes. Either form is valid.

When in doubt, start as an anastomosis and change it
later. One that grows a north star becomes a hypha with
`reclassify`, which flips the kind in place. Reclassifying
to a ramus needs a leading hypha to rank within, so name
one as `leading` in the same call if it has none: the one
call takes the leading hypha and sets the kind, and one
`undo` puts both back. `rebranch` alone moves a hypha
under a leading one and leaves its kind as it was.

## Growth

A hypha's growth says how near the growing front it is,
front to rest: `apical`, `vegetative`, `primordial`,
`sclerotial`, `latent`. Each is its own pool; the rank
field orders within it.

- **apical**: at the tip, the one or two hyphae carried
  this week. Status-bar prominence.
- **vegetative**: live growth, not the headline.
- **primordial**: formed and ready to be taken up.
- **sclerotial**: resting on purpose, as a sclerotium
  does. Will return.
- **latent**: may never grow.

`feed` moves a hypha toward the front and `starve` toward
rest, one step, or straight to the growth `priority` names:
`feed` with `priority: apical` puts it at the tip, `starve`
with `priority: sclerotial` rests it.

A hypha keeps a growth and no place in a queue: a mycelium
grows where there is something to grow toward, and is no
list worked from the top. The tool offers no act that puts
one hypha above another. A record still keeps a `rank`,
which germinating a hypha and moving one to a new growth
set by themselves, and which orders a listing within one
growth; never set it by hand. The listing sorts growing
hyphae ahead of ended ones whatever their growth, so an
ended hypha never stands above live work.

## Ties

A mycelium is a web. Where two hyphae meet they fuse, and
what one part absorbs is moved to the part that grows. A
hypha says what it is joined to with `tie`, each tie by
its cause in `ref`, as `cause:ID`:

- **fuses**: it came up beside that hypha and the two now
  share what they hold, as hyphae that meet fuse
  (anastomosis).
- **nourishes**: what it lands goes to that hypha's work,
  as a mycelium moves what one part absorbed to another.
- **draws**: its work lives on what that hypha lands.

`tie` with `ref: nourishes:F0BKO3` writes the tie on the
hypha this session extends, or the one `id` names, and
`untie` takes it off. A tie is the claim of the hypha that
keeps it: the hypha named is told nothing and owes nothing
by it. `tie` with no `ref` reads the web around a hypha
from both ends: the hypha it branched from, the ties it
keeps, and the ties every other hypha here keeps to it.
`show` says a hypha's own ties under how it stands.

A hypha another machine keeps, of which this machine holds
no record, is tied to by its whole long id
(`nourishes:QEST-20261128-F0BKO3`): a bare tag is refused
there, since nothing here says which hypha it is. `tie` and
`show` say such a tie as kept and unread here. It is not
broken, and `untie` with the same long id takes it off. A
cell that carries another hypha's open work says so this
way, on its own hypha, wherever it runs. One tie is
written for you: a cell that ends itself once a cell
answered its remains has `draws` to that cell's hypha
written in its own record as it ends. Remains that went
to the network as a need get none, so a cell that takes
those up ties `nourishes` to the ended hypha itself.

Tie when a reader of one hypha would be lost without the
other: work that feeds a larger effort, work that waits on
another's landing, two threads found to be one. Do not tie
for a passing mention; the Journey holds those.

## Status and Journey

Status is coarse. Three values are reached through acts: a
hypha is growing from germination, `autolyse` and
`regress` end it as autolysed or regressed, and `regrow`
returns an ended one to growing. `paused` and `blocked`
are reserved: the parser still takes them so old records
stay visible, and no act sets them. Do not hand-edit a
status into either; record in the Journey that the work is
waiting.

Status is not where the narrative goes. That lives in the
Journey: dated bullets, newest first, saying what happened
and why. It is kept in the hypha's `attachments/journey/`,
a file for each day and machine; read it only when the
history matters, since `show` already gives the newest
entries.

When asked what is happening on a hypha, the tool
synthesises a paragraph from front matter and recent
Journey entries; you don't write status prose yourself.

## Germinating from a URL

The commonest start: "look at this Slack thread" or "start
something for this PR". `germinate` takes a `url`; the
workflow:

1. Fetches the URL's content (Slack thread, GitHub issue
   or PR, Graphite PR).
2. Checks whether any hypha already has the URL as an
   alias. If so, it proposes extending that one instead.
3. Seeds the new hypha's title, aliases, Cast (the
   originator resolved through the people registry) and
   first Journey entry (the quoted source).

Confirm what is proposed before germinating it.
Adjustments happen through prose; there is no form.

When the fetch fails, the tool seeds only the URL as an
alias and asks for the title and Summary.

A session that extends no hypha is put on the one it
germinates. A session already on one stays there, since it
is usually filing a follow-up or a ramus for later or for
another session: `extend` the new hypha to work on it
here, or `inoculate` it to give it a session of its own.

A hypha has one live session, its cell, whose purpose is
the hypha's. `extend` and `inoculate` refuse to put a
second live session on one, a handover apart: a session
that takes over once the earlier one has ended. So a
piece of a hypha's work never goes to a second session on
it. Germinate a ramus under the hypha, with a title naming
the piece and a note saying what done is, then `inoculate`
the ramus. Where `inoculate` starts nothing or is refused,
as from a cloud machine, germinate none and start the piece
with `mesh_sprout`, giving its title: the tool germinates
the ramus under the hypha and its session extends it. Where
the ramus can't be given to the machine that session lands
on, the piece starts as a cell that makes a hypha of its
own, and the answer says so.

## When to Colonise a Document

Plans, research, briefs and reports live as documents
under a hypha. Write one when:

- **Plan**: there is implementation work substantial
  enough to think through before doing. The
  planning-guide skill teaches the methodology.
- **Research**: there is an investigation whose findings
  outlive the session, with a question worth recording
  and a verdict worth quoting later.
- **Brief**: you need someone to make a decision or take
  an action. The brief is the artifact you hand them.
- **Report**: the work has landed and you want a record
  of what happened, what landed and what didn't.

A small hypha needs no documents. The README and the
Journey are enough.

## Focus and the Document Loop

A document grows as a mycelium does: it forages for what
it is about, colonises it, fruits, and ends sporulated, or
aborted. The acts are `forage`, `colonise`, `fruit`,
`sporulate` and `abort`; the stages a document's front
matter keeps are `think`, `draft`, `build`, `concluded`
and `retired`, which the tool says as foraging,
colonising, fruiting, sporulated and aborted.

At most one document is focused in a hypha at a time.
Switching focus does not change a document's stage. A
sporulated or aborted document is ended and no act regrows
it. `sporulate` or `abort` puts the focused document down
(the hypha's live plan, if any, is focused in its place),
and foraging or colonising while an ended one is still
focused starts a fresh loop beside it. With nothing in
hand, `colonise` given a note and a title forages and
colonises in one call, and so does `colonise` with a new
title while a document being colonised or fruited is
focused: that one is put down where it stands, and `focus`
takes it up again. `forage` with a kind likewise starts a
fresh loop beside the focused document; `forage` with no
kind sends the focused document back to foraging. The kind
is a provisional intent until `colonise` mints the id, so
a wrong kind chosen while foraging is fixed by passing
`kind` to `colonise`. A change of stage is written to the
document's file before it advances in memory, so a failed
write refuses and never reports a stage the file didn't
reach.

Code-write discipline holds only while the focused
document is a plan being foraged or colonised. The other
kinds (research, brief, report) have no implementation
phase and never hold back a code write.

Every hypha's folder is held to its record, whether or not
a session extends it and whatever is focused (hypha-format
describes the record). The gate refuses a write it is sure
is wrong and names where it belongs instead:

- a new document written by hand, where `colonise` mints
  one;
- a document or README written by bash, where the edit or
  write tool should;
- a document, the README or a kind folder removed, where
  the hypha should be regressed;
- anything else in a hypha's folder outside
  `attachments/`, which belongs in the scratch folder;
- an attachment whose name says raw data, unless the name
  is one the harness itself keeps there (hypha-format
  lists them).

A script, a build or a clone can make files no command
names, so after each call that could touch a hypha's
folder the gate reads the record from disk and appends
what the call broke to the result. Put it right straight
away: move the file to the destination named. If a run
ends with the record still broken, the agent is asked once
to put it right before finishing. `autolyse` refuses while
anything remains, and names attachments no document cites.

The gate reads each write, edit and bash destination, and
treats the scratch folder and devices as first-class so
ad-hoc work is never cornered. Writes to a `/dev` node
(the discard sink, the standard streams) always flow.
While a session extends a hypha, commands run with
`TMPDIR` pointing at its scratch folder's `tmp/`, or on a
cloud room at a folder of its own that no group can write,
and with Go's caches in the scratch folder too. Use
`$TMPDIR` or `mktemp`, never a path you name in `/tmp`,
which is refused with that remedy. A move to another
machine takes the scratch folder and leaves `$TMPDIR`
behind, so put what a later step reads in the scratch
folder. `autolyse` and `regress` remove
the whole scratch folder, so first move what a document
cites into `attachments/`. Raw data never goes there,
however small: of a run's log kept as evidence, quote the
lines that carry the claim in the Journey entry, or write
them as a note in `attachments/`. A write to any hypha's scratch
folder flows, so a note left in another's flows too. While
a plan is foraged or colonised, only edits to tracked code
in the hypha's own trees wait for `fruit` (any tree, while
the hypha tracks none). While it fruits, a write inside
any tree the hypha tracks flows; a write inside a git tree
it does not track is refused with guidance to register it
through `tree-adopt`, so the hypha comes to account for
every tree its code lives in. Both `tree-adopt` and
`tree-add` take a `cwd`, so you adopt or cut a tree from
any session without changing its directory: point `cwd` at
a path inside the tree to adopt, or at the repo to cut
from.

The hypha tool cuts the tree; the `work` tool moves the
work along inside it. That boundary is worth stating
because both tools can produce a worktree and only one of
them remembers it for longer than a session. A tree a
hypha owns is cut with `tree-add`, recorded in front
matter and released when the hypha ends, so it is still
findable next week. `work tree` records against the
session instead, which is the right lifetime for an errand
and the wrong one for a hypha. Once the tree exists, the
hypha tool has no acts for branching, committing, pushing,
rebasing or stacking, and `work` has all of them: reach
for it there, not for raw git.

The two origins are released differently. A tree the tool
cut is the tool's to remove: it is released when the hypha
is autolysed or regressed, and a manual `tree-release`
removes it freely. An adopted tree is a checkout the tool
did not create, so it is never released by itself, and a
manual `tree-release` drops only the hypha's record of it
and leaves the folder; when the work tool cut that folder,
the answer names the `work release` that gives it back. A
legacy, unmarked tree may be a shared checkout, so its
`tree-release` refuses unless you pass `force: true` after
confirming with the person, and `force` deletes the folder
of either. A tree whose folder is already gone, tracked by
the hypha or not, is released by naming its path:
`tree-release` then clears the one entry git still keeps
for it, the entry that holds its branch as checked out,
and the branch stays. Once its hypha has ended, an adopted tree is no
longer the hypha's to hold: `work tidy` and `work reclaim`
judge it as any tree nothing holds, taking it only when it
is clean and trunk holds its branch. Name the tree to
release or expand with `cwd`, a path inside it: a hypha
with several trees refuses where it would have to guess,
and a path that names none of them is refused too. A tree
on another machine is that machine's to release, and a
`tree-release` of one is refused. The one exception is the
machine this session was carried from: `tree-release` with
`machine` naming it asks that machine to let go the trees
the carry left there, or the one `cwd` names by its whole
path there, and the answer says what became of each in
that machine's words. Nothing on this machine changes. The
`tree-list` inventory flags any recorded tree whose
directory has gone missing on disk, so a stale entry is
seen and not trusted.

The two origins also draw a session differently. A fresh
session, and an `extend` with no id, find a hypha from the
cwd only through the hypha's own directory and the trees
it cut. An adopted tree never draws one, because a
checkout adopted by several hyphae cannot say which you
meant; extend such a hypha by id. For the same reason
`tree-adopt` warns and requires `force: true` before tying
a hypha to a repository's main checkout or to a path
another hypha already tracks. A main checkout this session
asked the work tool for is shared with nobody, so it is
adopted, and expanded, without force. Adoption stays first-class:
it is the deliberate way to account for a shared checkout,
and the guard only stops it happening by accident.

When a session has ended up active on more than one hypha
(a legacy store, or a lost reconcile), `session-audit`
repairs it. By default it previews: for each such session
it names the one hypha the session's own log records as
owner and lists the strays it would detach. It also lists
any active session whose captured identity a probe reads
gone, so a crashed pane's stale membership can be cleaned
up. Pass `force: true` to apply both. Two safeguards hold:
a session whose log names no current claimant is reported
conflicted and left for you to settle by extending its
true hypha, and a session that is dead only by the recency
heuristic (no captured identity to probe) is never
detached, because a probe must have seen the process or
pane gone before the act touches it.

## Session Liveness and Recovery

A hypha tracks the pi sessions that worked on it, and the
tool answers which are alive honestly, never guessing from
a clock. Liveness is observed when you ask, never stored:
a session resolves to live, idle, dead, unknown or
conflicted from a read-time probe of its recorded process
and terminal, and unknown is a real answer for a session
on another host or one the probe could not reach. A stored
record holds identity, not a verdict.

These views serve recovery, and none of them extends or
changes anything:

- On session start the tool shows a passive hint naming
  the few most recently active sessions, so a fresh shell
  after a crash can see where work was. The hint reads
  only cheap log activity; it never probes liveness and
  never extends a hypha.
- `recent` is the authoritative picker: one row per prior
  session across every hypha, resolved to its hypha, cwd,
  activity age and probed liveness. It keeps dead and
  detached sessions so a crashed pane is recoverable, and
  a session claimed by several hyphae collapses to the
  one its own log names as owner. Each row prints its
  `pi --session <id>` resume command.
- `sessions` is the live view: one row per session, never
  collapsed per hypha, so two live panes read as two rows
  and a crash shows beside its live sibling.
- `reopen-sessions` brings back the tabs something took
  away. A session records itself when it extends a hypha,
  and a crash, a closed tab, the terminal dying or
  quitting, or a shutdown all leave that record marked
  lost; a deliberate `/quit` does not. It lists the lost
  sessions with a `pi --session` recipe each (a fresh pi
  on its hypha for one lost before pi saved it), then the
  sessions closed on purpose in the last day as a
  backstop. It lists only; `force` reopens the lost ones,
  and `id` (session ids or unique prefixes,
  comma-separated) narrows it to named sessions from
  either list, which `force` then reopens. Pass `force`
  when the person asked for their sessions back; unasked,
  list first, since it opens a terminal per session. One
  call opens sixteen and names any left by id; pass those
  ids with `force` for the rest, where they asked for
  every one. The listing says which terminal and layout
  `force` would use; pass `layout` (window, tab or pane),
  `terminal` or `nesting` to change it for this call, and
  leave them out to follow the person's settings.
- `inoculate` starts a session on a hypha no live session
  extends, in a terminal
  in the person's default layout; `layout` names another.
  `host` set to `attended` or `background` starts it in
  this machine's shared pi host instead, a `background`
  one with no window on the person's screen. A host runs
  sessions on its own machine alone: `machine` beside
  `host` may name this machine, and the call then goes as
  `host` alone, while one naming another machine is
  refused. To start on another machine, name it and leave
  `host` out.
  Pass `dryRun` to see where it would open first.

To resume a prior session, run `recent` and copy the
resume command for the row you want; don't reach for a raw
session id. A session also names its pi tab with its
hypha's short name, so a person scanning their terminal's
tabs can tell them apart without a query.

## The Regrowth Pattern

A common motion: an anastomosis went quiet weeks ago, and
a new Slack ping brings it back. The steps:

1. `find` with a hint, then `extend` with the id, to pick
   the old one up.
2. `regrow` if it was autolysed or regressed, to return
   it to growing; then `feed` with `priority: apical` (or
   one step, with none) to set its growth.
3. `alias-add` for the new context (the Slack thread or
   PR that brought it back).
4. `journal` a note of what brought it back.
5. `forage` with `kind: plan` if the regrowth needs
   structured work.

Each step is a separate call. `regrow` covers the status;
the rest read cleanly enough as separate moves that no
composite act is planned.

## Autolyse vs Regress

- **Autolyse**: the work landed. A spent hypha digests
  itself and what it held feeds the rest: the Outcomes
  section records what shipped, and the record lives on
  in the audit trail.
- **Regress**: the work was abandoned, as a hypha
  withdraws from ground that gave it nothing. It carries
  a reason in its Journey. A regressed hypha lives on
  too, and ranks below growing ones when the tool walks
  the tree.

A regressed hypha is brought back with `regrow`. An
autolysed one can be too, though a new hypha is usually
cleaner when the work returns in a new shape.

A hypha is only ever ended by name: `autolyse` and
`regress` need its `id`, and refuse without one, saying
which to pass. Naming the hypha this session extends ends
it in full, releasing its trees and removing its whole
scratch folder; naming hyphae no session here extends runs
the status sweep, which removes each one's whole scratch
folder too. `undo` brings back a sweep's status and
growth, never a scratch folder, so a `dryRun` first names
the folders it would remove. A `dryRun` of the hypha this
session extends, named alone, changes nothing and says
what its close would refuse, and what it would remove and
leave: its scratch and temporary folders and whether each
holds anything, each tree with the work it holds, and each
document with the stage it would be left at. Read it
before a close where another cell may still read files in
what goes. `regress` needs a `reason`.

A hypha a cell asked for that is autolysed with lines
unticked sends them, whole, to that cell, and its record
keeps that it did. Where another cell holds one of those
lines, end the line `(held by ADDRESS)`, the address in
capitals, before autolysing: the record then names that
holder beside the asker.

A document's ending has its own words, `sporulate` and
`abort`: they act on the focused document, or on the one
`id` names, and never end a hypha.

## Retract vs Autolyse

- **Retract** puts a hypha down: this session stops
  extending it and holds its tip no longer, so another
  session may extend it. Its list of sessions says this
  one detached, and nothing else of the hypha changes.
  Use it to switch away, to pause, to hand the hypha to
  a session that takes this one's place, or when asked
  to close a hypha without being told it is done.
- **Autolyse** ends a hypha for good: its status, growth,
  documents and trees all change. Use it only when the
  work has landed and you were told to, or the plan says
  so, and name the hypha's id.

When it is not clear which was meant, retract: extending
again undoes it, and nothing so simple undoes an ending.

## Editing a Hypha's Documents

The workflow rewrites a README or plan on its own, between
the moment a hand edit reads it and the moment it writes,
so routine edits go through acts that hold the hypha's
lock:

- `journal` with `note` adds a dated Journey entry.
- `tick` and `untick` with `query` set a checkbox item,
  named by its text or a start only it has.
- `section` with `title` and `body` replaces one `##`
  section. A plan, research, brief or report that has no
  such section gets it added at its end. A README's
  sections are a closed set: one of its four optional
  sections (Milestones, Spirit, Outcomes, Context) is
  added in its place, with its emoji, and any other
  heading it lacks is refused. Journey is never replaced,
  only added to.

They act on the focused document, or the README when
nothing is focused. `id` names any document or any hypha
(for its README), extended here or not, so a note for
another hypha never needs an `extend`; `journal` given a
document's id writes to that document's hypha. `sporulate`
and `abort` take any document's id the same way, and a
document of another hypha is ended where it lies, with the
Journey entry in its own hypha. Larger rewrites still use
edit and write, and never change the fields the workflow
owns: a document's `stage`, `id`, `kind` and the id of the
hypha it belongs to, and a hypha's `id`, `kind` and
`status`. The gate refuses that and names the act that
does it.

Read a document through `show` too: its `id` alone gives
the outline (each section with its size and the line it
starts at, the open items, the next), `title` one section,
and `query` one item with its notes, or, for a phrase no
item reads (`a|b` for either), the lines holding it, each
whole with its number, its section and its item. A plan
grows past 400 KB, and whatever a read
brings in is paid for on every turn after it, so a shell
`grep` or `sed` of a document, or a `read` of a whole one,
is refused with the `show` call that answers it. Asked
again, it goes through, for the rare time the raw file is
what you need.

A hypha another machine keeps is read with `show` through
this machine's node, and never written here. It is read by
its tag or by either of its long ids, the `QEST-` one or
the `HYPH-` one, whichever the machine that keeps it knows
it by. A document of it is read in one call by naming its
hypha before it (`id: F0BKO3/PLAN-20261128-IIMUVI`), or by
the document's id alone (`id: PLAN-20261128-IIMUVI`) where
no hypha here names that id; what it attaches is listed
with `id: F0BKO3/attachments`, and one attachment is read
by the name that list gives. Which cell extends it is
answered by `sessions` with its id: the cells the mesh
shows on it, each by the address `mesh_send` writes to,
with its state and its machine.

Ending a hypha cascades so it leaves nothing live behind:
its growth drops to `latent` and every document still
growing ends at the hypha's own ending. You do not end
documents by hand before autolysing the hypha that owns
them.

## Echoes

An Echo is an incoming reference: another hypha's body
mentions yours by id, or by a URL the refs registry can
resolve back to one of your aliases. `show` splits Echoes
by intent: `Produced by` lists every hypha whose body
referred to yours with the → sigil, and `Referenced by`
lists every one that mentioned you with a bare id. Either
section is left out when its list is empty.

## Acts and Aliases

`status` is another word for `show`; both give the whole
view of the hypha this session extends. `alias-add`
refuses a ref already attached to another hypha, naming
it, so the same outside reference never points at two;
extend that one, or remove the alias there, before adding
it again. Alias types are matched without regard to case,
so `github-pr` and `GitHub-PR` are one type. A hypha is
named by its long id or by its six-character tag alone,
wherever an id is taken. When you say an act no act
matches, the tool refuses and suggests the nearest (`lst`
is told to try `list`; `shw` is told to try `show`). When
nothing is close the refusal points you at the schema.

## Disambiguation

When `find` returns more than one match, ask the person.
Give the top three (by how recently each was updated) with
the hypha's title and a line on what it is. The person
picks by number ("the second one") or by saying the title.
Avoid menus: everything stays prose.

## People Resolution

Cast bullets are parsed for a role and a subject (the name
or handle). The tool runs each subject through the
people-resolver chain (built-in: Slack; downstream
packages add their own, such as Vault). When a resolver
returns an identity, the bullet is tagged with the
identity id so a question across hyphae, "which does Joel
own", is answered without fuzzy matching.

Unresolved subjects fall back by the fallback setting:
`silent` keeps the bare name, `warn` records it and flags
the gap in tool results, and the third, ask, raises it for
the agent to ask the person. The default is `warn`.

## Migration from the Old Substrate

If you're working in a project that still uses the old
asks/issues/sidequests substrate under
`~/src/localhost/documents/projects/`, migration is a
collaborative one-shot effort the agent drives with you.
There is no permanent migrate tool. See the plan in
`.pi/plans/PLAN-20260603-yo8-...` for the mapping rules
and the per-project substeps.
