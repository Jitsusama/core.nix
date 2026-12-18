# Where a Model Is Chosen Today, and One Table to Choose It by Kind of Work

The "tooling" part of NW0KRT's routing round, by helper cell D3E8YC, 17 December 2026.
Read from core.nix main `785470ed7b` (harness under `harness/`), mycelium main
`76f425deb5` and the person's dotfiles in World (`home/the-person/dotfiles`) as they stood that
day, and tried on a work room with pi 1.5.2 and the harness that room's sessions load
(core.nix `45472c02`).

## The Answer

A model is chosen in about twenty-five places today, and in all but four the choice is
"whatever this session already runs on" or "whatever this machine's pi settings say". No
place asks what kind of work is being started. The smallest design that changes that needs
no new wire, no new flag and no change to mycelium or to World's start script:

1. **A kind of work is named as a model**: `role/find`, `role/build`. pi 1.5.2 already lets
   an extension register such names (virtual models), and every door that carries a model
   today carries one unchanged: `pi --model`, the sprout wire's `model`, `hypha inoculate`'s
   `model`, a fleet job's, a roster's, pi's own `defaultModel`.
2. **Each machine keeps one table** of role to an ordered list of `provider/id:level`, in the
   harness's own config file, declared in nix. The machine a session lands on resolves the
   role with its own table, so a machine with Anthropic models only resolves the same role
   to what it has. Tried: the same `--model role/find` ran Astra at high on a room's table
   and Opus at high on an Anthropic-only table.
3. **A session is moved onto the physical model once, as it starts**, and never again. Tried
   and measured: effort changes inside a session cost nothing, a model change inside a
   session rewrites the whole context at the new model's write price, so a cell changes its
   effort freely, never its model, and hands a bounded job to a new cell by role.

What follows is the inventory, what a cell starts with, the design as changes with owners,
and the seams tried.

## Part 1: The Inventory

"Trial says" is the row of the trial's table (RPRT-20261217-95EZMS) the work falls under.
Paths are in core.nix unless they open `mycelium:` or `World:` (the latter under
`home/the-person/dotfiles/`). "Names" is whether whoever starts it can name a model or an
effort today.

### Sessions

| Starting point | Where | Runs on today | Names model / effort | Owner | Trial says |
|---|---|---|---|---|---|
| A session the person opens, personal machine | `modules/pi/home.nix:517-525` writes pi's settings at each switch | `anthropic/claude-opus-5-5` at high | yes / yes (`--model`, `--thinking`, `/model`) | core.nix pi module | build: Fable high where the machine has it, else Opus high |
| The same on his Claude plan (`pi-claude`, or `plan = "claude"`) | `modules/pi/claude/claude.sh:74`, `modules/pi/home.nix:262` | `claude-code/claude-sonnet-5`, pi's default level | yes (`--model` drops the plan's) / yes | core.nix pi module | plan limits, not dollars: its own row of the table |
| The same on the work laptop | `World: layers/employer/home.nix:14-17, 335-345` (the launcher's `EMPLOYER_PI_DEFAULT_*`) | Opus 5.5 at high | yes / yes | World dotfiles | as personal |
| A session a room starts | `World: modules/gcp-provider/node.nix:591-593`; `pi-in-session.sh:508` passes `--provider --model --models --thinking` and refuses other options | `anthropic/claude-fable-5-2` at high | yes / yes, by the start's words | World dotfiles (rooms) | by kind |
| The launcher starting or resuming one | `modules/quickshell/SessionStarts.js:184` (`mycelium start … pi`, no model), `:195` (resume, with the model its record says) | new: the machine's default; resumed: what it ran on | no / no | quickshell module | by kind |
| `mesh_sprout` | `harness/extensions/mesh-workflow/tools/sprout.ts:148` (no such parameter); `harness/lib/mesh/sprout.ts:359` (no `--model`) | the default of the machine it lands on: a room's Fable at high | no / no. `mycelium sprout --model` exists (`mycelium: src/main/sprouting.rs:34`, `src/sprout.rs:1419`) and the tool never passes it | tool XL4N3E; mycelium B4UHT7 | by kind |
| A cell started for a need | `harness/extensions/mesh-workflow/tools/need-start.ts` through the same `sprout()`; capped in dollars at `harness/lib/mesh/need-start.ts:65` | as `mesh_sprout` | no / no | XL4N3E | find: Astra high |
| A receptor's or a desk's item | `mycelium: src/node/feeding.rs:19`, PROTOCOL.md "desks" | starts no session: it feeds a live cell's turn, on that cell's model | n/a | Q6MSGA | n/a |
| `hypha inoculate` | `harness/extensions/quest-workflow/verbs/session.ts:369`, `verbs/spawn-model.ts:59`, `verbs/spawn-command.ts:57` | the asking session's model and level, carried as `--model provider/id:level` | yes / yes (`model`, `thinking`) | XL4N3E | by kind |
| `hypha` reopen, `reopen-sessions` | `verbs/session.ts:446-455` | the model the session was started on; naming a model starts it afresh | only by starting afresh | XL4N3E | keep (a reopened session has a cache or a record to keep) |
| Hosted pi (a session with no screen of pi's) | `harness/extensions/quest-workflow/starts/no-screen-start.ts:227`, `harness/host/service/protocol.ts:58` | the start's `--model` and `--thinking`, else settings | yes / yes | XL4N3E | by kind |
| Park and wake, reload, the node bringing one back | `harness/lib/internal/session/park.ts:222`, `lib/internal/reload/laid.ts:667`, `mycelium: src/node/comes_back.rs:119` | what it ran on (`--model`, `--thinking` kept) | no | XL4N3E, B4UHT7 | keep |
| Rollover into a fresh log | `harness/extensions/rollover-workflow/index.ts:490-500` | the same model and level, set back | no | XL4N3E | keep |
| Orchestrators and stewards revived by the hourly tick | `modules/cadence/home.nix:596` (the option, empty); `World: machines/optimus/cadence.nix:646` (its value) | `pi --model anthropic/claude-opus-5-5:high` | in nix | World dotfiles | lead and decide: Astra high |

### Calls a Session Makes off Its Own Loop

| Starting point | Where | Runs on today | Names model / effort | Owner | Trial says |
|---|---|---|---|---|---|
| `subagent` fleets | `harness/extensions/subagent-workflow/sizing.ts:160-185`, `fleet-settings.ts:69`, `harness/lib/subagent/launch.ts:234-238` | first of: job, run, hypha's, project's, config's, then the session's model; high | yes / yes, but a model the agent names is refused unless the person typed it or the config names it (`harness/lib/internal/session/asked-models.ts:103`) | XL4N3E | several readers of one thing: one model, by ruling; a bounded job by kind |
| `review_ask` councils and judges | `harness/extensions/review-integration/roster.ts:40, 60, 183, 208`, `tools/ask-roster.ts:172` | the session's model at high; a range of documents alone asks one reviewer at medium | yes / yes, held to the same refusal | XL4N3E | review: Fable high |
| Compaction's summary | `harness/extensions/compaction-workflow/conversation.ts:362`, `pi-summary.ts:54` | the session's own model and level, reading the session's cache | no | XL4N3E | "a digest: Opus medium" does not apply: another model pays the whole context as fresh input |
| Cache warming | `harness/extensions/compaction-workflow/warm.ts:629`, `warm-neighbours.ts:289`, `harness/host/engine/parked-warming.ts:321` | the session's own model, by need | no | XL4N3E | keep |
| The side model: advisor, correction capture | `harness/lib/completion/settings.ts:72`, `resolve.ts:41`; `extensions/advisor/index.ts:295` (off until switched on), `extensions/correction-capture/index.ts:253` | first of: the caller's, `sections.completion.model`, a model named like GLM, the session's own. The room's config has no such section and its registry no GLM, so there it is the session's model | caller yes / no | XL4N3E | a cheap watcher |
| The judge of each typed line | `harness/extensions/line-needs-workflow/judge.ts:65, 95` | `sections.line-needs.judge`, else the cheapest model of the session's provider at low, then the session's own. Seen here: Haiku 5.5 then Fable on an Anthropic session; `openai/gpt-4o-2024-05-13` alone on an Astra session | config / no | XL4N3E | nobody measured gpt-4o as this judge |
| Classifiers: compaction's excerpts, the mesh's, the budget's | `harness/extensions/compaction-selection-provider/classifier.ts:19`, `extensions/mesh-workflow/peer/mesh.ts:68`, `extensions/quest-workflow/budget.ts:209`, `harness/lib/classifier/jev.ts:65` | a variable each, else the first Jev classifier with credentials | by variable | XL4N3E | not a chat model; out of the table |
| The reread of a reply | `harness/lib/prose/reread.ts:48`, `extensions/convention-context/reread.ts` | a second turn of the session itself, its model and level | no | TCX6YP | "a rewrite by Astra" for short lines; the reread's own note found a rewrite by a model holding only the draft did worse than the session's second pass |
| Model retry | `harness/extensions/model-retry-workflow/` | waits and asks the same model again | no | XL4N3E | keep |
| The launcher's Ask row | `modules/pi/ask.sh:107-108`, `ask.nix:23`, `modules/pi/home.nix:168-171` | `anthropic/claude-haiku-4-5` (plan: `claude-code/claude-haiku-4-5-20251001`), thinking off; its digest is local files, no model | in nix | core.nix pi module | a one-line answer; two Haiku versions behind |
| `/model-roles` | `harness/extensions/model-roles-workflow/index.ts`, `harness/lib/roles/derive.ts` | chooses nothing: derives premium, primary and light by price and shows them | n/a | XL4N3E | the place the table grows from |
| `trial` | `modules/trial/`, `kept/models.toml` | each arm names a model and an effort; the models file is per machine | yes / yes | NW0KRT's tool | the gate for changing the table |

Timers in `modules/pi/timers/` (log compression, room sweeps) call no model.

### What a Cell Starts With

Measured on real starts here, each request tapped on its way to the model lend
(`rig/tap.py`), dressed as World's `pi-in-session.sh` dresses a room's cell but with the
mesh off. A real sprouted cell, mesh on (this helper's own start), is the last row.

| Part | Characters | Anthropic tokens | Astra tokens |
|---|---|---|---|
| 27 declared tools | 48,674 | 16,848 | |
| Standing text, one block | 57,391 | 20,558 | |
| Whole start, before the first word | 106,065 | 37,410 | 24,216 |
| This helper's real start, with its hypha's context and its ask | | 39,382 (16,848 read, 22,530 written) | |

The standing text by section, in characters: skills index 18,700; rules 15,300; resident
conventions 8,300; tools index on demand 7,000; project instructions 3,700; tool lines
2,700; docs 1,300. The count is the same on Fable, Opus, Sonnet 5.5 and Haiku 5.5; Astra
counts the same bytes as about 65% as many tokens.

What that costs, at the lend's prices:

| Model | Tools read from cache, text written | Nothing cached |
|---|---|---|
| Fable 5.2 | $0.18 | $0.31 |
| Opus 5.5 | $0.09 | $0.16 |
| Sonnet 5.5 | $0.03 | $0.06 |
| Haiku 5.5 | $0.002 | $0.004 |
| Astra 6.3 | $0.20 | $0.20 |

Three things decide which column a start pays. The tools are read from cache when any
session on the machine used that model within the hour, which on a busy room is always.
The standing text is one cache block with the session's folder at 73% of its length, so
every cell in a different folder writes all 20,558 tokens again; two starts in one folder
read it whole (37,406 read, none written). Astra's cache is keyed by session and lives 30
minutes, so nothing is ever shared.

Model and effort at the start: the settings' (`defaultModel`, `defaultThinkingLevel`)
unless the start's words name them. pi sends a fixed effort in the cached part of the
request (low to Anthropic, medium to OpenAI) and the real level as a last item after it.

## Part 2: The Design

### The Table

Roles are few and are the trial's rows. Sessions and one-shot calls share the table.

| Role | Kind of work | A room (lend: Anthropic, OpenAI, Google) | Anthropic only |
|---|---|---|---|
| `build` | change code, plan, review, research that must be right | Fable high | Fable high, else Opus high |
| `find` | find a cause, answer a question about code or production, lead and decide | Astra high, else Opus high | Opus high |
| `config` | a configuration change, reading screens, a digest | Opus medium | Opus medium |
| `report` | a report for someone who was not there, research from documentation | Opus high | Opus high |
| `list` | a long list worked unattended | Fable medium, else Opus medium | Opus medium |
| `line` (call) | a one-line answer, a pinned line, a look-list row | Astra low, else Haiku | Haiku |
| `side` (call) | the advisor, correction capture, the line judge's first reader | Haiku | Haiku |
| default | no kind given | what the machine runs today | what the machine runs today |

It lives in the harness's config file, `~/.config/pi/agentic-harness.pi/config.json`, as

```json
"sections": { "roles": {
  "default": "anthropic/claude-fable-5-2:high",
  "table": { "find": ["openai/gpt-6.3-astra:high", "anthropic/claude-opus-5-5:high"] }
} }
```

and is declared per machine through `jitsusama.pi.harness.settings.sections.roles`
(`modules/pi/harness-settings.nix` already merges such settings at every switch): core.nix
gives every machine the Anthropic-only table; World's the employer layer and its room module
give the work laptop and the rooms theirs. A realm needs no table of its own: a candidate
whose provider has no credentials in this session is passed over, so on a machine where
`pi-claude` runs beside pi, a list that names `claude-code/…` after `anthropic/…` resolves
rightly in each. One function reads it, `harness/lib/roles/`, beside `deriveRoles`.

How each rule the question asks for falls out:

- **No kind given:** nothing changes. A start with no role runs on the machine's settings,
  and a child with no role inherits as it does today.
- **The model is not on this machine:** the role's next candidate, then `default`. A role
  the table leaves out, or one this harness has no word for, takes `default` (tried:
  `role/nosuch` ran the default).
- **The provider is down:** a session that already has a cache waits and retries on its
  model, as `model-retry-workflow` does now; moving it would cost the whole context
  (below). A session's first call has no cache to lose, so a first call that fails as
  unreachable (`isModelUnreachable` in `harness/lib/completion/resolve.ts`, with the
  machine's memory of gone models in `gone.ts`) takes the next candidate. One-shot calls
  already walk a ranked list this way.
- **The wire:** it carries the role's name in the field it already has. The level is the
  receiving machine's to say, from its table; a caller that must fix the level writes
  `role/find:low`, which pi and mycelium's `Model` both take as one word.
- **Spend by kind:** a session's log already opens with a `model_change` entry naming what
  it was started on, `role/find`, then the physical model it was moved to, and every
  answer names the physical model that gave it. The ledger reads the first for a "by role"
  grouping; nothing new is recorded. Fleet members and council reviewers add the role to
  the run record that already holds model and level
  (`extensions/subagent-workflow/run.ts:292`).
- **Changing the table safely:** a row changes only with a `trial` report behind it
  (`modules/trial/kept/new-model.md` is the page; the kept speech trial backs `find`,
  `report` and `line`, the kept code trial `build`, `config` and `list`), one role and one
  kind of machine at a time. A live session never resolves again, so a table change
  reaches only sessions started after it and rewrites no cache. `/model-roles` shows the
  table as this machine resolves it, with which candidate won and why the others were
  passed over. Undoing a row is reverting one nix line.

### Why Resolve Once, Not Route Each Request

pi's virtual models can route every request. Kept that way (tried, `keep-virtual`), the
session's selected model has prices of zero and a window of zero, which is the fault
World's `modules/dev/home.nix` already records of another router: compaction's cost
triggers go quiet. Moved onto the physical model as it starts, the session is an ordinary
one on that model: prices, window, cache, rollover, park and spend read what they always
did.

### The Changes, in Order

Each lands alone and is undone by removing it. The receivers (1 to 3) come before any
sender: a start that names a role on a machine whose harness has no word for roles ends at
once (tried: `Error: Model "role/find" not found`, exit 1).

1. **Read the table and show it** (XL4N3E, gated by PPXNM0). `harness/lib/roles/` gains the
   parser and the resolver; `/model-roles` prints the resolved table. Changes no behaviour.
   Rests on: `lib/completion/settings.ts`'s way of reading a section; the prototype's
   `chosenFor`.
2. **Register the roles and move a session onto its model as it starts** (XL4N3E).
   `model-roles-workflow` registers `role/<name>` for a fixed vocabulary and, at
   `session_start`, sets the model and the level, the start's own `:level` or `--thinking`
   winning over the table's. Does nothing for a session not started on a role. Rests on:
   seams 4 to 9 below.
3. **Declare the tables** (core.nix pi module; World dotfiles for the laptop and rooms).
   Until a machine declares one, every role resolves to its default, so this too changes
   nothing by itself.
4. **`mesh_sprout` takes `role`** (XL4N3E). One optional parameter, an enum whose
   description is the table's "kind of work" column, passed as `--model=role/<name>` in
   `sproutArguments`. This is how a cell knows to start a cell on the right model: the
   mapping costs one parameter's description, in a tool loaded on demand. mycelium is
   unchanged. Rests on: seams 1 to 3.
5. **`hypha inoculate` and the need start** (XL4N3E). `inoculate` takes `role/<name>` as
   its `model` already, since the registry lists the roles as available; say so in its
   description. A cell started for a need starts as `role/find`.
6. **Fleets take a role for a bounded job** (XL4N3E). A job's `role` is a layer of
   `settleJob` read from the table, and counts as the config's naming, so the gate that
   refuses a model the agent chose leaves it be. A council's roster is untouched: the
   ruling of 1 November stands for several readers of one thing.
7. **One-shot calls ask by role** (XL4N3E). `lib/completion` reads the table's `side`
   ahead of its guess by name, and the line judge's first reader is `side` rather than
   "the cheapest of the session's provider", which on an Astra session is a 2024 model.
8. **Spend by role** (XL4N3E). The ledger reads each session's first `model_change`; the
   `spend` tool groups by it.
9. **A list worked unattended drops to the `list` level** (XL4N3E, with TCX6YP for what the
   session says of it). Where `list` names the session's own model at a lower level,
   `away` sets that level and puts it back on return. It is free: the cache is kept
   (measured). It rests on the trial's "same work, half the cost" and should wait for the
   kept code trial to say so again on a list.
10. **The nix-declared starts name roles** (World dotfiles, core.nix pi module). The
    revive command becomes `pi --model role/find` or stays as it is by the person's choice; the
    Ask row's model becomes the table's `line`.

Not proposed: a new flag (the node's told flags and the room's start script would both
need it), a `level` field on the wire (the receiving machine's table says it), any change
of model inside a session, and compaction on another model.

## Part 3: The Seams Tried

| # | Seam | What was tried | What happened |
|---|---|---|---|
| 1 | Does the node pass the model to pi | `mycelium sprout --model=openai/gpt-6.3-astra:medium` from this cell | A cell stood and reported `PI_PROVIDER=openai`, `PI_MODEL=gpt-6.3-astra`, `PI_REASONING_LEVEL=medium`, 26 tools declared; it sent its finding over the mesh and ended itself |
| 2 | Does the level ride the wire | the same, and `--model openai/gpt-6.3-astra:medium` with no `--thinking` through the room's dressing | the level after the colon was the one the request carried |
| 3 | Does a room's pi accept Astra with the whole dressing; do the tools and standing text work on it | 14 tools called one by one on Astra and on Opus, plus a tool loaded on demand | all 15 calls worked on both. Astra made them in 16 turns, Opus in 3 (it calls in parallel): $0.42 against $0.18 for the same errand, one run each |
| 4 | A role named as a model resolves per machine | `--model role/find` under a room's table and an Anthropic-only one | Astra at high; Opus at high, its first candidate's provider being absent |
| 5 | A role whose every candidate is missing; a role nobody declared | `role/list` naming only absent models; `role/nosuch` | the table's default both times |
| 6 | A role as pi's own default | `defaultProvider: role`, `defaultModel: digest` in a private settings file | Opus at medium |
| 7 | What the log keeps | read each session's log | `model_change role/find`, then `model_change openai/gpt-6.3-astra`; each answer names the physical model and its cost |
| 8 | Routing each request, not resolving once | the prototype with `PI_ROLES_KEEP_VIRTUAL=1` | it runs, and the selected model's prices and window are zero |
| 9 | A machine from before roles | `--model role/find` with no roles extension | pi exits 1 at once, `Model "role/find" not found` |
| 10 | Does changing effort in a session cost cache | an 83k-token session, high, medium, low, high | Fable read 82,656 to 82,722 and wrote 22 to 44 each turn; Astra read 59,346 to 59,405 and wrote 24 to 35 |
| 11 | What changing model in a session costs | the same session moved Fable to Opus, Fable to Astra, Astra to Fable, and back | the first call on the new model reads nothing of the conversation and writes it all: 65,903 tokens to Opus ($0.28), 61,212 to Astra ($0.50), 64,547 to Fable ($0.54). Moving back inside the old cache's life reads it whole (82,828 read, 149 written) |

Seam 11 at the size the person's cells run (175k to 340k tokens): one move costs $0.74 to $1.43
onto Opus and $1.47 to $2.86 onto Fable, against $0.09 to $0.20 for a fresh cell on that
model. A move costs what 25 turns of reading that context from cache cost on Opus, and 50
on Fable or Astra. Astra's
window in the room's `models.json` is 272k tokens (about 380k as Anthropic counts), with
prices doubling above it, so a long-lived cell on Astra needs a compaction ceiling below
that.

Not tried: `hypha inoculate` with a role (the asking session would need the prototype
loaded; its gate was read, and `pi --list-models` with the prototype lists the eight roles
as available, which is what the gate asks), a
fleet job by role (needs change 6), a sprout by role across machines (the far room's pi
would need the prototype loaded, which its start script rightly refuses).

## How Thin This Is

Each seam is one run, or two. The token counts are exact; the dollars are those counts at
the lend's prices of 17 December. The start was measured with the mesh off; the real cell
in the table shows the mesh and a hypha add about 2,000 tokens. The table's cells are the
trial's, not re-measured here. Nothing was measured on a personal machine: the
Anthropic-only table was a file on this room.

## Findings for Owners, to Hand On

- **XL4N3E:** the standing text is one cache block and the session's folder sits at 73% of
  it, so each cell writes 20,558 tokens that differ from its neighbour's by a path. A
  second breakpoint before the folder would let about 15,000 of them be read at a start
  (about $0.12 a start on Fable).
- **XL4N3E:** on a session whose model is OpenAI's, the line judge's first reader is
  `openai/gpt-4o-2024-05-13`, the cheapest in pi's catalog for that provider.
- **XL4N3E:** pi's logged cost uses its catalog's prices, not the lend's: this helper's
  first call is logged at $0.383 and costs $0.208 at the lend's. Spend by role should say
  which it reports.
- **Rooms' owner:** the room's config names no side model (`sections.completion`), so a
  side completion falls to the session's own model.
- **core.nix pi module:** the Ask row runs `claude-haiku-4-5`.
- **Seen, source not found:** Anthropic requests carry `"fallbacks": [{"model":
  "claude-opus-5"}]`, set by neither the harness nor its config.

## The Records

In this folder: `rig/` (the tap, the dressed start, the rpc driver, the counters) and
`proto/roles/` (the prototype extension and the two tables). The runs themselves, with
every request body, are in the helper's scratch on the room, since a request holds the
standing text whole: `runs/start`, `runs/switch`, `runs/roles`, `runs/tools`. Spent, at the
lend's prices: $6.72 in runs (`rig/spent.py`) and about $10 in the helper's own session.
