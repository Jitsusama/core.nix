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
session whose start names one, `role/find` where a model's name goes,
and no start does unless somebody writes it: a session started on a
plain model, or on none, runs as it did before. That is why both are
on by default.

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
has credentials for. Where it can ask none of them it is moved onto
the machine's default model, the one pi's settings start a session on
with no model named, so naming a role never leaves a start worse off
than naming nothing. From there it is a plain session on that model:
its prices, its window, its cache and its compaction read what they
always did. Its log keeps a `started-on-role` entry saying the role,
the model and which candidates were passed over.

The table is the one the package ships, `data/roles.json`, with each
row this machine's config names laid over it (`lib/roles/settled.ts`):

```json
{ "sections": { "roles": { "table": {
  "watch": ["anthropic/claude-opus-5-5:medium"] } } } }
```

A candidate names an effort after a colon, and the session is set to
it; on the machine's default model, which the table names no effort
for, it keeps the level it was started at. The start's own effort wins
over the table's: `--thinking low`, or `role/find:low`. It is read from the words pi was started with, so in
a shared pi host, where a conversation has no command line of its own,
an opening's effort isn't seen and the table's stands. A spawn that
names a role carries an effort only where the spawn itself names one
(`quest-workflow/verbs/spawn-model.ts`), since the asking session's
own, carried along as it is for a plain model, would read as the
caller's choice and beat the table's.

The move is once. A model changed under a live session writes its whole
context to the new model's cache, so a table that changes reaches only
sessions started after it, and a session that already holds an answer
is never moved: one that chose a role from `/model`, or was reloaded
or resumed on one, goes on asking the model that answered it last. The
one exception is a first call that says its model can't be asked from
here: its provider can't be reached, or doesn't serve the model to
this machine's credentials. The session has no cache to lose yet, so
it is moved to the role's next candidate, then the machine's default,
never to a model that already failed it.

A machine that can ask none of a role's candidates, and whose settings
name no default model it can ask, leaves a session started on the role
on the virtual model, whose first request fails saying so and what to
do. `/model-roles` shows such a role before any session meets it.

## Files

- `index.ts`: registration and the command handler.
- `started.ts`: the roles as models, what each runs on in a session,
  the move at a session's start and the move on from a first choice
  that can't be asked.
- `machine-default.ts`: the model pi's settings start a session on
  where its start names none.
- `reading.ts`: what `/model-roles` reads of a session, the roles
  left out of the derivation, since one prices nothing.
- `render.ts`: turns that reading into panel lines.

The derivation, `deriveRoles` and `findArchaic`, lives in `lib/roles/`,
since it needs nothing from pi and is exercised directly by its own
tests.
