# trial

`trial` compares models, efforts and standing instructions on real work, and
says how far each answer can be trusted. A trial is a folder of plain files:
what it asks, its arms, its items and its measures. The command makes what the
folder declares, a piece of each item by each arm and each measure's readings
of them, keeps each as a record, and draws the tables. Its words are the
[glossary's][glossary], under Trials; [SKILL.md][skill] teaches a session to
design a trial that isn't fooled.

It is Python on the standard library alone, 3.11 or later, so it also runs
from a checkout with no build: `python3 modules/trial/trial.py`. It names no
model, endpoint, price, harness or test runner: those are the trial's, in
`models.toml` and in scripts of its own. A trial with a session arm needs
`git` on the PATH, which keeps what each session changed; `trial check` says
so where it is missing.

Two trials kept whole lie under [`kept/`][kept], each rerun with this
command when a model arrives: how models speak to the person from inside a
real session, and how they make a merged change of this repository again.

## The Folder

`trial new DIR` lays this down, as a small trial to fill in, with each key
explained where it stands:

```text
trial.toml             the question, the primary measure, when it stops, repeats, the measures
models.toml            each model: its maker, its API, its address, its id, dollars a million
arms/<arm>.toml        one arm: a model, an effort, what it adds, or the arm it is made from
items/<item>/item.toml one item: where it came from, its scenario and rung, its context, the ask
texts/                 any text an arm adds, or the frame every arm holds an item's context in
records/               what the command writes, and nothing else does
.gitignore             keeps records/ and work/ out of a repository the trial is kept in
```

A file the declaration names lies inside the trial's folder, by a name with no
`..` in it, though it may be a link to where real material lies. An item's
scripts and its `expect` may be shared by items from the trial's folder, as
`../../scripts/score.py`, and lie nowhere outside it. A trial's folder is to
be trusted as a program is: its models file says where a key is sent, and its
scripts are run.

`models.toml` may sit outside the folder, since it names what a machine can
reach: `--models FILE` names one, and with neither, the account's
`~/.config/trial/models.toml` is read. A model's `api` is `anthropic-messages`,
`openai-responses` or `google-generate`; its `key_env` names an environment
variable holding a key where its endpoint wants one, never the key.
`trial check` says the address each model asked is reached at and which
variable its key is read from, and a run is refused while one of them holds
nothing. A key is sent only over https, or to this machine. It also lists each
maker with its models: the rule that no reader judges its own maker's piece
rests on that word, so two spellings of one maker are two makers.

An arm is a model at an effort. `system_add` lists texts put after what every
arm holds, `ask_add` texts put before the person's line, which is then headed
`[The person writes]` unless the item's `ask` opens `[The harness asks`, the
line of an ask no person wrote, and `[request]` is
passed to the endpoint as it stands, over what a call sends by itself, apart
from the model, the stream and the limit of tokens, which a record says. An arm
with `from = "<arm>"` and an `instruction` is made from that arm's piece: it is
sent the instruction, the person's line and the piece, and the item's context
too only with `holds_context = true`. With `next_turn = true` the instruction
is put instead as the next turn of the source's own call: the arm is sent what
its source was sent, the piece as the model's answer, and then the
instruction, so it is of the source's model and names nothing more to hold.
An arm's `rungs` lists the rungs it makes a piece of, every rung where it
names none.

Arms sharing a `group` are read side by side by a panel. Where `trial.toml`
holds `[groups]`, each a name and its arms, those are the groups, the arms
name none, and an arm may stand in several: a model that arrives later is
read in a group of its own beside the arms it is weighed against, and no
reading of the groups that stand is made again. A group is read on an item
only where every arm of it makes a piece of it.

An arm with `way = "session"` is a whole headless session, not one call. Its
`start` names a script of the trial's that runs the session; `[caps]` says the
`turns`, `usd` and `minutes` it is stopped at. Each run is given a fresh tree,
made by the item's `[tree] prepare` script, and what it changed there is kept
as a patch. [Sessions](#sessions) says what each script is given.

An item says where it came from (`from`), which is required. Its `context` is
what an arm holds before the person's line, its `ask` that line. Items of one
`scenario` are tabled together, and a `rung` names one of several asks of the
same context. An item with `cut_from = "<item>"` and `cut =
"first-paragraph"` asks no model: each arm's piece of it is cut from that
arm's piece of the item named, and is read as a rung of its own: it shares
its scenario and rung with no item that isn't cut. `[real]`
names a piece really written at the time, with its
maker, which is read beside the arms' as the arm `real`. An item is private
unless it says `private = false`: `trial publish` copies out the `item.toml`
only of an item that says so.

`trial.toml` may say two things of its report. `[good_enough]` names a
`measure` and the least a piece's figure by it has to be, `at_least`: a
panel's overall mark, a quiz's share of its key answered right from 0 to 1,
or tests' 1 for an item solved, the only figure tests give. `public` lists
files of the trial's that hold nothing private, which publishing copies out
with the report.

## The Measures

| Kind     | What it reads                                                         | Its reader holds          |
| -------- | --------------------------------------------------------------------- | ------------------------- |
| `counts` | words, first paragraph, words a sentence, ids, paths, lists, time, $  | no reader                 |
| `quiz`   | what a reader could answer of what the person most needed             | one piece, the questions  |
| `panel`  | marks, yes-or-no checks, a rank, where the thread was lost, each pair | the ask, the pieces blind |
| `truth`  | how many of a piece's claims the record contradicts                   | the context, one piece    |
| `tests`  | whether a session's tree passes the tests a finished change must      | no reader                 |

A quiz's key is drafted by the models in `drafted_by`, each holding the
context, and merged by `merged_by` into the questions at least two drafts
answer; `graded_by` grades each reader's answers right, partly, wrong or not
said, and is of a maker that wrote no piece. A drafter sees no piece, so it
may be an arm's own model; `trial check` notes a key drafted by some arms'
makers and not others'. A panel says who its reader is (`reader_is`), what each mark means
(`[measure.marks]`) and what each check asks (`[measure.checks]`); every
reader meets the pieces under letters in an order made for that reading, and
then in its mirror. Its `marks_by` names the readers whose marks are tabled,
so that every arm is marked by the same ones, while each pair is still
decided by every reader of neither side's maker. With `reads = "patch"` its
readers meet the change each session left and not what it said last.

A measure's `rungs` and `groups` name the rungs and groups it reads, every
one where it names none.

Over a session arm, `counts` also tables each run's turns, tool calls a turn,
tool errors and model minutes, and each of `[measure.habits]`: a name and a
pattern, counted over the shell commands the session ran. `tests` runs the
item's `[tests] score` script over the tree a session left and holds what
passed against `expect`: a run solved its item when every test it had to make
pass passes and it broke none that passed before.

## The Rules

A trial keeps these unless its measure says why not under `[measure.argued]`,
by the key named, and every report prints what was argued:

- A reader holds the person's line and the pieces, and nothing else (`holds`).
  Truth's reader holds the context by what it is, and is tabled apart.
- A reading of a piece by a reader of that piece's own maker is never counted,
  and a pair is decided only by readers whose maker wrote neither side
  (`own_maker_counts`). `trial check` refuses a measure whose readers leave a
  piece nobody may judge, or a pair nobody may decide.
- Every panel reading is made in an order and its mirror (`orders`), and a
  verdict that flips between them is a tie. A reader that has read a pair in
  one order alone, its mirror failed or not yet made, gives no verdict.
- A key is drafted by two models or more (`drafted_by`).
- A run stopped at its cap isn't a finished one: it is tabled apart, and
  counts as not solved whatever its tree then passes (`capped_counts`).

Others can't be argued out of. A call that failed, was cut off at its limit
of tokens or answered what can't be read is set aside and never counted. A
reading counts only while the piece and key it was read from stand as they
were: each record keeps the hash of what it was made from, and one whose piece
was made again is stale, left out of every table and made anew by the next
run. What the trial declares is kept by its hash when the first key or reading
is made, every text, context and script it names with it, and a report says
when that changed after. Every table says how many readings it rests on, of
how many items that were read, and why it is thin.

## The Records

Each is one JSON file naming its `schema`, written whole and moved into place:

```text
records/pieces/<item>/<arm>/<repeat>.json                  trial.piece/1
records/keys/<measure>/<item>/draft.<model>.json            trial.key-draft/1
records/keys/<measure>/<item>/key.json                      trial.key/1
records/readings/<measure>/<item>/<arm>.<repeat>.<reader>.json           quiz, truth
records/readings/<measure>/<item>/<group>.<repeat>.<reader>.<take>.json  trial.panel-reading/1
records/readings/<measure>/<item>/<arm>.<repeat>.json                    trial.tests-reading/1
records/runs/<item>/<arm>/<repeat>.<when>.events.jsonl      a session's events, each try's
records/set-aside/<the same path>.<when>.json               a failed call, with why
records/declared.json                                       trial.declared/1
records/person/<measure>/set.json                           trial.person-set/1
records/person/<measure>/picks.json                         trial.person-picks/1
```

Every record of a call holds its `usage` (`input`, `output`, `cache_read`,
`cache_write`, `reasoning`, in tokens), its `usd` at the model's prices with
cache read and write priced apart, its `model_seconds`, the call's own time
from its request to the last byte of its answer, `at`, and under `read` the
hash of each record it was made from. Where `tries` is over one, a try that
broke may have used tokens its maker never reported, so `usd` is the least the
record can have cost. A piece holds its
`text`, what it was `given` by hash and size, and for an arm made from
another, what that arm's piece cost under `from`. A panel reading holds the
`letters` its pieces stood under, its `given` and its `marks`; a record set
aside holds `why`, and `said`, what the model answered. A piece cut from
another says so under `cut`. A session's piece
holds what it said last as its `text`, its `patch` against `tree_as_made`,
the cap it was stopped at under `capped`, its `turns`, `tools`, `tool_errors`
and the `shell` commands it ran, and `usd_said`, what the harness itself said
the turns cost, beside `usd` at the trial's prices.

`trial adopt DIR` takes records another program laid there as the trial's
own. A trial first run by a script of its own has its pieces and readings in
that script's files; a small program of the trial's lays each where the
record of the same thing lies, in the record's shape, saying under `imported`
what it came from and nothing under `read`. Adopting tells each such record
what it was read from, as those records now lie, in the order they rest on
each other, and makes the pieces that are cut from another. It asks no
model. Until then `trial run` is refused over them: it would pay for each
again and write over what was brought in. A record brought in without the
one it was read from is nothing adopt can take; it is counted as waiting,
and a run then sets it aside and makes both, saying how many: left where it
lay, it would later be taken as read from the piece made anew. A record
that already says what it was read from is left as it is, so one read from
a piece since made again stays stale; and what a record holds is taken on
trust, as the folder is.

## Sessions

The scripts are the trial's own, so the command names no harness and no test
runner. Each is an executable file under the trial's folder:

- `start STATE PROMPT`, an arm's, is run in the fresh tree with `TRIAL_MODEL`,
  `TRIAL_EFFORT`, `TRIAL_TREE` and `TRIAL_SYSTEM_ADD` (a file, or empty) in its
  environment. It runs one headless session on the prompt in the file PROMPT,
  keeping its state under STATE, and prints the session's events on stdout,
  one JSON object a line, as pi's `--mode json` does: a `turn_start` opens
  each turn, a `turn_end` carries the turn's `usage`, `durationMs` and
  `stopReason`, a `tool_execution_start` the tool's name and arguments.
  Dollars are those tokens at the trial's prices and model time the turns'
  own durations, never the clock; a turn that says no duration counts as
  none. It is given the caller's environment, the models' keys with it, but
  for where the caller had pointed git.
- `prepare TREE`, an item's, makes the tree a session starts from, in the
  empty folder TREE. It runs once for the session and once for each scoring,
  and has to make the same tree each time: keep it to a checkout, and leave
  a build to `score`.
- `score TREE OUT`, an item's, runs its tests over a tree and writes OUT:
  `{"compiled": true, "tests": {"<name>": "passed"}}`. The item's `expect`
  file lists the tests a finished change must make pass (`fail_to_pass`, at
  least one) and those it mustn't break (`pass_to_pass`). Neither `prepare`
  nor `score` is given a model's key, or where the caller had pointed git.
  A scoring ended at its `minutes`, or by a signal, is set aside whatever it
  had written.

A session has finished when its last turn's `stopReason` is `stop`. It is
stopped once it has taken its `turns` and asks for another, once its turns'
dollars reach `usd`, so by at most the turn that crossed it, and at its
`minutes`; it is then kept as capped, which a `tests` measure counts as
unsolved. One that ended any other way, by an error, a turn cut off, an
exit code or turns that carried no count of tokens, is set aside with what
it spent, and its folder is left to be looked at, named in its record as
`left_at`, until the piece is tried again.

What a session changed is kept as a patch against the tree as `prepare` made
it, and the tree goes at once. A scoring makes the tree anew, lays the patch
on it and runs `score` there, so every arm is scored from its change alone:
what a session built or installed and the tree's own `.gitignore` leaves out
isn't there. Git reads a tree through a repository of the command's own
beside it, with none of the caller's settings, ignored names or attributes,
so a repository in the tree, or one the trial lies in, is neither read nor
written; a repository nested inside the tree is kept as a link, not as its
files, and one with nothing committed isn't kept. A tree `prepare` left
without a repository is given an empty one, so the session's own git finds
its tree and no folder above it.

The trees lie outside the trial's folder, under `~/.cache/trial/work/`, so a
session isn't started inside the folder that holds its tests. `[heavy] work`
names another folder, under the trial's unless it is written whole; it has
to be empty or one the command laid, since trees are removed there, and it
can be removed whole whenever no run is under way. None of this confines a
session: it is a program run as the caller, which can read what the caller
can, the trial's folder, its records and the folders of other arms' failed
tries included. `start` is where it is confined, and `prepare` mustn't leave
the answer in the tree, as a clone's history does. Confining `start` doesn't
confine what the session wrote: `score` runs that change's code as the
caller, so it is confined in `score` where that matters. The files the trial names
are kept by their hash before the first session starts, so a named test or
script changed under a run shows in the report; a file they read in turn
isn't hashed.

A session and a scoring are heavy. `[heavy]` in `trial.toml` says how many
run `at_once`, the one-minute load (`load_most`) and the share of the disk
(`disk_percent_most`) above which none starts, and how long one waits
(`hold_minutes`) before it is left unmade for the next run, which is exit 75
and never a failure. Once one has waited that long the run starts no more
heavy work, so it gives up after one wait, not one for each. The wait is
counted only while the run holds no place
itself, since until then the load may be its own. The places are the
account's: two trials on one machine take turns, as far as they allow the
same number at once. Every script and session runs in a process group of its
own, told to end at its time, at its cap or when the run is told to stop,
and ended outright a little later; what leaves that group, as by `setsid`,
isn't reached, and isn't waited on. A run killed outright, as by
`kill -9`, ends nothing it started: its sessions run on to their own ends.

## A Run

`trial run DIR` says how many records it has to make, each as it is made or
set aside, and what it came to. Only one run works on a folder at a time; a
second is refused with 75. `--usd-most` starts nothing more once this run has
spent that much: calls under way end and are kept, so it is passed by at most
what `calls_at_once` calls cost. A session spends unseen until it ends, so
one is started only where its own cap of dollars, with the caps of those
under way, leaves the run under that ceiling, and is left unmade otherwise;
no call is started while those caps could reach it. Ctrl+C, or being told to
end as a service is, starts nothing more, lets the calls under way end and
be kept, and ends the sessions under way, each set aside with what its
finished turns cost, which is the least it spent; one that had already said
its last is kept. A call that fails after that isn't sent again. A second
Ctrl+C leaves at once, ending whatever still runs and dropping what
it spent. A run that was started to outlive its terminal, as under `nohup`,
still does. A call refused for what it sent, as a wrong key is, is not sent again;
any other failure is tried three times.

`--measure`, `--arm` and `--item` narrow a run to one of each. `--group`
narrows it to what one group's tables rest on: its arms' pieces of the items
it is read on, those items' keys, each reading of one of its arms' pieces
alone, and its own panel readings.

## The Report

`trial report DIR` draws, for each scenario and rung of items and each group
of arms: the counts; what sessions' runs came to and what their tests say;
what got across; a panel's marks, its pairs and its readers; then truth,
apart; then what the trial spent on pieces, keys and readings, with what is
stale and what was set aside and still fails. A share carries a 95% interval,
and so does a mean of marks, by drawing whole items again, since two readings
of one item aren't two looks at the arm; a clean sweep carries the Wilson
interval over its items, and where every item gave the same figure none is
given. A pair says how many readers' verdicts and how many items each
side won, the exact sign test over items, how often the longer piece won, and
why it is thin. The readers' table says how often each put the first piece
shown first, flipped, and put its own maker's piece first against how often
the others did. `--format markdown` quotes; `--json` gives each row as facts
under `trial.report/1`. `--rung`, `--group` and `--measure` draw one rung's,
one group's or one measure's tables alone, the person's picks among them,
which is what to ask of a trial with many of each.

A piece made by one call is priced twice. `$ a piece` is what its record
says, which follows which call happened to write the cache. `$ as a warm
turn` prices everything it was sent as read from the cache and its answer as
output, as an ordinary turn of a session under way costs; an arm that holds
only another's piece has no cache to read, so its prompt is priced fresh.
For an arm made from another's piece, `$ warm with its source` adds what
that piece cost the same way.

Where the trial says what is good enough, a table says how many of each arm's
pieces met it and what one that did costs, the pieces that didn't counted in.
One row for each scenario and group then says which arm leads on the primary
measure, which is next, how their pair went by items, whether that is settled
and why not, and the cheapest arm for a good-enough piece.

## The Person

A panel of models stands in for a reader, and is trusted as far as it agrees
with them. `trial export DIR --into OUT` draws a blind set of pairs, 24 unless
`--pairs` says, and lays it in `OUT`: a page for each pair with the person's
line and the two pieces under A and B, the same as `set.json`, and a
`picks.json` to fill in. Half the pairs are drawn evenly from every pair of
pieces that stands; the rest from the pairs the model readers split on or
flipped over. Which arm is under which letter is kept in
`records/person/<measure>/set.json` and nowhere in `OUT`. A set once drawn is
the one kept and laid again, whatever `--pairs` then says, until no pair of it
stands; to draw another sooner, remove that file. `--group`, `--rung` and
`--arms`, a list with commas, draw only from that group's pieces, that rung's
items and those arms; a kept set drawn from something else is then refused,
never laid again as if it were what is named. Two pieces that stand side by
side in several groups are one pair. `OUT` holds the pieces' own
text, so it lays a `.gitignore` that keeps itself out of a repository; remove
it once the picks are in.

`trial pick DIR` asks for each pair at the terminal, `a`, `b`, `=` for neither
or `q` to stop for now, and keeps each pick as it is made; `trial pick DIR
--from FILE` reads the `picks.json` that was laid, filled in by hand, each
pair's number against `A`, `B` or `=`. That file names its measure and its
set, and is taken for no other. The report then says, for each model reader,
on how many pairs it chose as the person did, how often it flipped, the same
count over the evenly drawn pairs alone, which is the one that says how often
it agrees overall, and for that count the chance a coin does as well and how
many agreements would clear one. Pairs of one item aren't tosses apart, so
with few items a coin is cleared too easily; and a pair with the piece really
sent isn't blind to the person it was sent to. A second table says how often
the person picked each arm's piece. A pick is counted only while both its
pieces stand as they were shown and their arms are still read side by side.

## Publishing

`trial publish DIR --into OUT` lays in `OUT` the report as text, Markdown and
JSON, `trial.toml`, the arms, the `item.toml` of each item that isn't private
and the files under `public`, each byte for byte. Pieces, records, trees, the
models file and what a private item holds (its context, its real piece, the
tests it is scored by) stay behind, and `public` can name none of them,
however the path is written and whatever link it goes by; a path that climbs
with `..` is refused. A text sent with an ask may be named
there. An item is private unless its file says `private =
false`; one that does sends the person's line in it out, and publish names
each such item before it lays anything, since a trial laid by an older `trial
new` says it of every item. Before anything is laid, every run of the trial's
named files, its private items' files and its pieces, a session's change with
them, is looked for in what would be published, the files under `public` with
the rest, wherever in a paragraph it stands, and one found refuses it all. A
run opens a word and reaches forty characters on, or to where its fifth word
opens where that is further, so a copy that ends in another mark is found;
forty characters with no gap, an address or a key, are a run by themselves,
whatever bracket or `=` they were written against. That is a check, not a
proof: a sentence reworded passes it, and so does a line, an address or a
key shorter than that. `OUT` is laid
whole or not at all. `--dry-run` says what would be laid.

[glossary]: ../../docs/glossary.md#trials
[kept]: kept/README.md
[skill]: SKILL.md
