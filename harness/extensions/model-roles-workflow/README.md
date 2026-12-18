# Model Roles Workflow

Registers each kind of work a session is started for as a model,
`role/find`, and moves a session started on one onto the model this
machine's roles table names for it. Registers `/model-roles`, which
shows what each role runs on here, derives premium, primary and light
per provider from the live model registry, and names every model that
a same-family, cheaper-or-equal, newer sibling has made redundant.

## Why the Live Registry, Not a Settings File

`ctx.modelRegistry` answers for what is actually installed and priced
right now. A settings file on disk is a snapshot somebody wrote down
once, and drifts the moment a provider reprices or a new model lands.

## Archaic, Precisely

A model is archaic when some other model, same family (`claude-opus-4-5`
and `claude-opus-4-8` share the family `claude-opus`; a trailing
eight-digit segment is read as a pinned snapshot date, not a version
step), same provider namespace (`anthropic` and `anthropic-flex` are
not compared against each other, since they reach overlapping catalogs
differently), is strictly newer by version and no costlier on any of
input, output, cache read or cache write. An older model that is still
cheaper on some axis is a genuine tradeoff, not obsolescence, and is
left alone.

## Why This Needed No Gate

Everything else built for the wider spend plan that changes what a
model actually sees, or which one runs, ships behind a flag until there
is a way to measure the tradeoff. The derivation does neither: it
derives a reading and shows it. The roles choose a model only for a
session whose start asks for one: by naming a role, `role/find` where
a model's name goes, or by handing over a kind of work in its seed (A
Kind Said at a Hand-Over, below). A session started on a plain model,
or on none with no kind handed, runs as it did before. That is why
both are on by default.

## Roles as Models

Each kind of work a session is started for (`build`, `find`, `lead`,
`config`, `report`, `list`, `watch`) is registered as a model under
the provider `role`, so `role/find` goes wherever a model's name does:
`--model`, a settings default, `/model`, a spawn's model. The starter
names the kind of work and never a model, and the machine the session
starts on says what that kind runs on there.

A session started on one is moved, once and before its first request,
onto the first model its machine's roles table names for the role that
the session can ask, which is the first whose provider this machine
has credentials for. A fresh pi fills its record of those as each
provider's resolve, so where a candidate reads as one it can't ask,
that provider's are settled and the role is read once more before the
candidate is passed over. Where it can ask none of them it is moved onto
the machine's default model, the one pi's settings start a session on
with no model named, so naming a role never leaves a start worse off
than naming nothing. The folder's own settings count for that only
where the session trusts the folder. From there it is a plain session on that model:
its prices, its window, its cache and its compaction read what they
always did. Its log keeps a `started-on-role` entry saying the role,
the model, the effort it ended at and which candidates were passed
over.

A config or a `roles` section that can't be read lays nothing over the
shipped table, and neither does a `roles` written beside `sections`.
A session started on a role is then told so as it starts, its entry
keeps why, and `/model-roles` says it above the rows.

The table is the one the package ships, `data/roles.json`, with each
row this machine's config names laid over it (`lib/roles/settled.ts`):

```json
{ "sections": { "roles": { "table": {
  "watch": ["anthropic/claude-fable-5-2:high"] } } } }
```

The shipped row for `watch` names Opus 5.5 at high and no second
candidate, so a session started on `role/watch` on a machine that
can't ask it runs on the machine's default model, unless its
machine's config gives the role a row. A machine whose default model
is cheaper keeps watching on it by naming the role an empty row.

The row was empty until a setting passed a bar set before any pass
was read. A setting was replayed on real passes of sessions that wait
and watch, beside Fable 5.2 at high, which those sessions ran on,
asked the same passes again. The bar let it rest without a message
both of two blind judges call needed in at most two more passes than
Fable did, and in no more passes than Fable where either judge calls
one needed. Over 1,175 passes of four sessions Opus 5.5 at high
had 3 of the first against 1, and 8 of the second against 9. It
passes at the bar's edge, and no cheaper setting measured passed it,
so nothing follows it in the row. The change that filled the
row, #15044, says where the measure's records are.

The shipped row for `find` names GPT-6.3 Astra at high first and
Opus 5.5 at high second. Astra was marked higher at finding itself,
1.78 of 2 against Opus's 1.39 on the cause of a production fault over
nine incidents and 2.00 against 1.84 on ten questions about code, and
lower on a change read as a maintainer would, 6.7 of ten against 7.5
over six changes. Finding out turns to building: of the eight
sessions of one week whose starting words asked to find something
out, $108 of their $181 went on work the `build` row is for, and the
kind's own words take in a cause "even where its fix follows". The
move up at a compaction, below, is what puts such a session on the
`build` row's model, and it reaches a session started on Astra as it
does one started on Opus: the summariser that writes for each names
the kind. So Astra is first, and Opus stays for a machine that can't
ask Astra. A machine that has turned the move up off, and would not
have building done on Astra, gives `find` a row of its own. The row
named Opus first, by #15286, for as long as only a session on the
Anthropic messages API was moved; that change says where the marks'
records are, and the one that put Astra back says where the
measure of its naming is.

A candidate names an effort after a colon, and the session is set to
it; on the machine's default model, which the table names no effort
for, it keeps the level it was started at. The start's own effort wins
over the table's: `--thinking low`, or `role/find:low`. It is read
from the words pi was started with, so in a shared pi host, where a conversation has no command line of its own,
an opening's effort isn't seen and the table's stands. A spawn that
names a role carries an effort only where the spawn itself names one
(`quest-workflow/verbs/spawn-model.ts`), since the asking session's
own, carried along as it is for a plain model, would read as the
caller's choice and beat the table's.

The model is chosen once, at the start, and never again. A model
changed under a live session writes its whole context to the new
model's cache, so a table that changes reaches only sessions started
after it, and nothing moves a session whose model fails a call: pi's
own retries stand, as for any session. A session started again with
its role named, as a parked, reloaded or resumed one is, holds answers
already, so it is put back on the model that answered it last, at the
effort it was asked at, whatever the table says by then; only where pi
no longer has that model, or won't move to it, is it resolved as a
fresh start is. The one move made after a start is the move up at a
compaction, below.

A session that takes a role from `/model` part way through is not
moved. It stays on the virtual model, which goes on asking the model
that answered it last, and reads the virtual model's price card and
window until it is started again.

A fleet or a review round runs another model than its usual one only
where the person named it, by its id or a word of it. A role's id is
an everyday word, so a role is held to its whole word, `role/find`
(`lib/roles/named.ts`).

A machine that can ask none of a role's candidates, and whose settings
name no default model it can ask, leaves a session started on the role
on the virtual model, whose first request fails saying so and what to
do. `/model-roles` shows such a role before any session meets it.

## A Kind Said at a Hand-Over

A session that starts another says what kind of work it hands over,
and the kind folds to a role (`lib/roles/kinds.ts`): `build` and
`study` to `build`, `chore` to `config`, and `find`, `lead`, `report`,
`list` and `watch` each to the role of its name. `mesh_sprout` asks
every call for one, in its own declaration, which a session reads
only once it reaches for the tool; `hypha inoculate` takes one where
it names no model. Eight kinds are said where seven roles resolve,
since a session tells research from building more surely than either
from the role they share.

The machine the new session lands on chooses what the kind runs on,
and whoever asked for the start knows nothing of that machine. A pi
whose harness is from before roles ends at once on `role/find`, each
machine takes up a new harness in its own time, and a node may place
a start on a machine its asker never learns of. So a sprout's kind
goes as a word of its own (`mycelium sprout --kind=find`,
`lib/mesh/sprout-kind.ts`) and never as a model. The node lays it in
the seed it hands the session, under `kind`, and the session's own
harness reads it there (`lib/roles/handed.ts`): quest-workflow says
it on the session's bus as it takes the seed, and waits, before the
start's first words go, for this extension to move the session onto
what the table names for the kind's role (`started.ts`). It listens
until its runtime ends, since the bus outlives a reload and the seed's
kind is said again at the start that follows. The session
started on what its machine starts any session on, so a row that
names nothing it can ask moves nothing and reads no settings, and
neither does a move pi refuses or one that fails. A session that
runs on no model yet, as a fresh process may while its credentials
settle, is moved all the same, and one already on the model its
kind names is not handed to pi: it takes the table's effort where
it is.

The start waits fifteen seconds for the move and then goes on. A
move not begun by then is not made, and one pi is still making,
settling a provider's credentials, is undone when it lands: the
first request is out on what the session ran on as its start went
on, so it is put back there. Where it can't be, since it ran on no
model then or pi now refuses that one, it stays on the kind's model
and a second entry says so, once pi has answered: a put-back pi is
still making is in no entry yet. A start that goes on between pi putting
the session on the model and pi saying so finds it there, and the
move counts as made. The first request leaves a moment after the
start goes on, so a move that lands in that moment is undone as
that request is made, and may answer it. Its log keeps the role and the kind whatever
became of the move, in the `started-on-role` entry, with what was
passed over or why nothing moved: written as the start goes on
where the move is still under way, so it stands ahead of the first
answer. A session with a screen is told where its kind was to move
it and did not.
That entry is what spend by role reads such a session's role from
(`lib/ledger/role.ts`), since its log opens on no role.

A harness from before kinds passes the
seed's key over, and a mycelium or a node from before a sprout said a
kind refuses the word, so the start is asked again without it: either
way the session runs as it would have before a kind was said, and no
start is lost to its kind.

A start that names a model keeps it. A pi of its own reads that from
its command line. A conversation in a shared host has none to read,
so the start that opens it there hands its seed on saying no kind
where its open says a model (quest-workflow's
`starts/no-screen-start.ts`). A model named by its id alone is told
no host, as before kinds, so there the kind still chooses; and an
open made any other way that says both a model and a kind is moved
by its kind. An effort a start names is read from its command
line too, so in a shared host the table's effort stands over one the
open carried, for a kind as for a role.

`hypha inoculate` starts its pi itself, on this machine or by another
machine's command, and hands it no seed. Where it lands here and the
asking session's own registry lists the role as a model, which it
does once this pi was given the roles, and can ask one of the models
this machine's table names for it, the kind's
role goes as the model, `--model role/find`; on another machine,
from a pi that holds none, or for a role whose row names nothing it
can ask, it names what it would have with no kind said, and its
answer says why.

A session started with `--model role/find` carries those words into
every restart of it. Rolling a machine's harness back past roles
leaves such a session unable to start again until it is started on a
model by name; its log's `started-on-role` entry says which it ran on.
A session handed its kind in a seed names no model on its command
line and is not held so.

## A Move up at a Compaction

Work turns. A session started to lead a piece of work ends up
building it, on the model leading runs on. Over one week's real sessions the
stretch before a compaction was mostly building at 178 of 210
compaction moments, whatever each session was started for.

So a session started on a role other than `build` is moved, once,
onto what `build` runs on here, at a compaction whose summary names
its work as building (`drift.ts`). Whichever summariser writes for
the session's model names the kind as it writes the summary, the
harness's own for a model on the Anthropic messages API and pi's for
any other (`compaction-workflow`, The Kind of Work It Names), and the
compaction's end says it on the session's bus. Where the kind is
`build` or `study`, and the `build` row names a model this machine
can ask that is not the one the session runs on, the session is put
on it at the row's effort (the start's own, where its command line
named one), once the summary is applied and before its next request.
A compaction is when that costs least: the context is at its
smallest and the new model writes it to its cache once, about $0.94
at the median of that week. A session with a
window is told, in one line, where it was moved from and to.

Its log keeps the move in an entry, `moved-on-drift`: the row it was
started under, `build`, the kind named, the model and effort it was
put on, and the compaction that named the kind. A session started
again with its role named is put back on the later of that move and
its last answer, so one stopped before the model it was moved to has
answered comes back there, and the spend ledger books its work from
the move on to `build` (`spend-workflow`). Where that model can't be
asked any more, it is started as `build` resolves here and not as
the role it names, since it is a session of building from its move
on.

The rule is narrow by measure:

- **Only a session a start put on a role, on that start's model ever
  since.** One the person put on a model, at its start or with
  `/model` since, is never moved, and is not asked for the line; nor
  is one they put on another model and then back. The log is what
  says so, and a change to the start's own model is what a start
  writes as it puts a session back: a person who picks the very
  model the start left it on, or a role and then that model, reads
  as having chosen nothing.
- **Only up.** Nothing moves a session down: work alternates, and in
  that week a rule that moved both ways changed one session's model
  up to 40 times.
- **Only once, and only at a compaction.** A session that never
  compacts is never moved, and no second, cheaper model is asked for
  the kind between compactions.
- **No line, no move.** A summary with no such line or one naming no
  kind, a summary pi's own summariser wrote for a session the
  harness's own could have asked, a `build` row that names
  nothing this machine can ask or names the session's own model, and
  a move pi refuses all leave the session where it is with nothing
  written, and the next compaction asks again.
- **In doubt, no move.** A machine whose own rows can't be read is
  not moved onto the shipped row, which is not what building runs on
  there. A move the log would not keep, or one pi fails part way, is
  put back, since no start, no later compaction and no ledger would
  know of it; and a session put back stays for good, its log no
  longer telling it from one the person put on a model. A session
  with a window is told, in one line, why it stays, for these, for a
  move pi refuses or fails, and for a compaction that went on first:
  never in an error's own words, which may be a credential tool's.
  One with no window is told nothing, and its log keeps nothing of a
  move not made. The kind is a model's word about text the session
  read, which may be written to steer it; all it can reach is this
  one move, onto this machine's own `build` row.
- **A machine can turn it off.** `PI_MOVE_UP=off` in a session's
  environment, or a line `off` in the file `move-up` of this
  extension's state folder, which is read as each summary is asked
  for and so reaches sessions already running. No summary is then
  asked for its kind, and nothing moves.

The compaction's end waits for the move for fifteen seconds at most,
as a start waits for its kind's (`MOVE_WAIT_MS`). Who may be moved is
read again just before pi is asked, the table and the credentials
having been waited on, and a move not yet asked of pi by the time the
compaction has gone on is not made. Only a move pi is already making
then lands when pi answers, with the session's next request perhaps
already out on the model it was on; where the person has put the
session on a model meanwhile, it is put back on theirs, and where
another compaction's move landed first, that one is kept. The listener is taken off the bus
as its runtime ends, so a reload leaves no second one to move the
session.

## Files

- `index.ts`: registration and the command handler.
- `started.ts`: the roles as models, what each runs on in a session,
  the move at a session's start, for one started on a role and for
  one handed a kind of work, and the way back for a session started
  again.
- `drift.ts`: the one move up, at a compaction whose summary names
  the work of a session started on a lesser role as building.
- `machine-default.ts`: the model pi's settings start a session on
  where its start names none.
- `reading.ts`: what `/model-roles` reads of a session, the roles
  left out of the derivation, since one prices nothing.
- `render.ts`: turns that reading into panel lines.

The derivation, `deriveRoles` and `findArchaic`, lives in `lib/roles/`,
since it needs nothing from pi and is exercised directly by its own
tests.
