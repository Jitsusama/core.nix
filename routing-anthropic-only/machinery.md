# What a Personal Machine's Pi Runs On

Read from source on 17 December 2026: core.nix at 785470ed7b, the public
Jitsusama/dotfiles repository at its head of 1 December, pi 1.5.2 and the
`pi-claude-code` provider core.nix pins (earendil-works/pi-claude-code at
70abb65, with three patches). Nothing was logged in to and nothing was run on
a personal machine. Each part says what the source settles and what only a
run there can.

## Which Models, by Which Provider

Settled by source:

- Both personal machines (methuselah and penelope) set
  `jitsusama.pi.plan = "claude"` in the dotfiles' `modules/pi/home.nix`, and
  nothing there sets `jitsusama.pi.claude.model`.
- With that plan, core.nix's `modules/pi/home.nix` sets pi's provider to
  `claude-code`, its model to `claude-sonnet-5` and its effort to high. The
  "Opus 5.5 at high" default belongs to the other plan, `pi`, which a work
  machine runs. So a personal session starts on **Sonnet 5, not Opus 5.5 and
  not Sonnet 5.5**.
- The provider drives the Claude Code program (`claude -p`, as a stream of
  JSON) under the machine's own Claude Code login. It refuses an API key, a
  proxy, Bedrock and Vertex, and it stops at the first request that would be
  charged to extra usage.
- The models it lists come from Claude Code's own catalogue when pi starts
  (`discoverClaudeModels`). Its fallback list, used when that read fails, is
  Opus 5.5 (as `default` and `opus`, with the one-million window),
  `claude-fable-5-1`, `sonnet` as `claude-sonnet-5` and `haiku` as
  `claude-haiku-4-5-20251001`.
- The launcher's Ask row runs on `claude-code/claude-haiku-4-5-20251001`.

Needs a run on a personal machine:

- Whether Sonnet 5.5, Haiku 5.5 and Fable 5.2 can be named there. It is
  decided by the Claude Code version installed and by the plan, not by
  anything in the repository. `pi --list-models claude-code` on the machine
  says it.
- Which core.nix the machines actually run: the dotfiles pin it through
  their lock file and their head is two weeks old.

## What a Session Costs

Settled by source:

- No dollars. The provider gives each model pi's list price, and pi shows
  the sum as what the tokens would have cost; nothing is billed by it.
- The limit is the plan's allowance: a five-hour window and a weekly window,
  each read as a share from 0 to 1 with the time it resets
  (`harness/lib/internal/spend/claude-plan.ts`; the feed in
  `modules/spend-watch/feeds/claude`, which penelope turns on). The plan
  also keeps windows for single models, which the feed does not read. The
  largest plan has no five-hour window.
- When a limit is hit, Claude Code says "You've hit your usage limit" with
  the reset time; a patch turns that into an error pi does not retry, naming
  which limit and when it resets.

Needs a run:

- Which plan the person holds, and what share of each window one turn of each
  model costs. This is the figure the table's cost column would need on a
  personal machine, and nothing in source gives it. Measured dollars here
  can only rank the models: the plan weighs models in its own way.

## How Long the Cache Lives

Settled by source:

- On the work machine's `anthropic` provider pi asks for five minutes unless
  `PI_CACHE_RETENTION=long`, and the harness sets `long` (one hour) where
  nothing names it.
- On `claude-code` the provider marks what it replays with a one-hour life.
  It starts a fresh Claude Code process after every tool call, and whenever
  the model, the effort or the system prompt changes, and replays the whole
  conversation into it. It keeps at most two warm processes, each for at
  most five minutes.
- A cache belongs to one model. Changing model mid-session writes the whole
  context again at the new model's price, on either provider.

Needs a run: whether Claude Code honours the one-hour mark on the plan, read
from the cache-read and cache-write counts of a session left idle for ten
minutes and then continued.

## Effort

Settled by source: pi passes the session's thinking level to the provider as
the effort (`output_config.effort`, with adaptive thinking), so
`--thinking medium` or `provider/id:medium` sets it for a session, from low to
max. On the `anthropic` provider the newer models (Opus 5.5, Sonnet 5.5,
Haiku 5.5, Fable 5; not Sonnet 5) carry effort per message, so it can change
mid-session without rewriting the cache.

Needs a run: on `claude-code` a change of effort starts a new process
(effort is part of what identifies one). Whether that rewrites the cache or
reads it is seen only in a session's counts.

## Giving a Started Cell a Model

Settled by source:

- `mesh_sprout` passes no model: a sprouted cell starts on the machine's
  default.
- `hypha inoculate` takes `model` (`provider/id[:level]`, or a bare id where
  one provider with credentials has it) and `thinking`.
- `mycelium sprout --model` adds `pi --model <model>` to the realm's agent
  command.
- The same code runs on a personal machine; the names differ
  (`claude-code/claude-opus-5-5` there, `anthropic/claude-opus-5-5` here). A
  bare id is the one spelling that works on both where both catalogues hold
  it.
- `subagent` and `review_ask` run their fleets on one model each.

Needs a run: one `hypha inoculate` with `model` set on a personal machine,
to see that the id resolves against the Claude Code catalogue.
