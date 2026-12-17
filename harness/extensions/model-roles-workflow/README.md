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
session whose start names one, `role/find` where a model's name goes:
a session started on a plain model, or on none, runs as it did
before. A start names one where somebody writes it, or where a
session hands work on and says its kind (A Kind Said at a Hand-Over,
below), and then only on a machine whose own sessions say a start
there takes a role. That is why both are on by default.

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
  "watch": ["anthropic/claude-opus-5-5:medium"] } } } }
```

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
fresh start is.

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

The role goes as the start's model only where the machine the session
lands on takes one (`lib/mesh/sprout-kind.ts`). A pi whose harness is
from before roles ends at once on `role/find`, and each machine takes
up a new harness in its own time. So every session says in its
presence what a start on its code takes (`code.takes`, holding
`role`), and the starter reads the session on the landing machine
whose code was loaded last. Where that one doesn't say it, where no
session there says what it runs, or where a node places the start on
a machine the starter can't know, the start names no model and runs
as it would have before a kind was said; its answer says which.

## Files

- `index.ts`: registration and the command handler.
- `started.ts`: the roles as models, what each runs on in a session,
  the move at a session's start and the way back for a session started
  again.
- `machine-default.ts`: the model pi's settings start a session on
  where its start names none.
- `reading.ts`: what `/model-roles` reads of a session, the roles
  left out of the derivation, since one prices nothing.
- `render.ts`: turns that reading into panel lines.

The derivation, `deriveRoles` and `findArchaic`, lives in `lib/roles/`,
since it needs nothing from pi and is exercised directly by its own
tests.
