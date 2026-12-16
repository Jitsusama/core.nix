# trial

`trial` compares models, efforts and standing instructions on real work, and
says how far each answer can be trusted. A trial is a folder of plain files:
what it asks, its arms, its items and its measures. The command makes what the
folder declares, a piece of each item by each arm and each measure's readings
of them, keeps each as a record, and draws the tables. Its words are the
[glossary's][glossary], under Trials; [SKILL.md][skill] teaches a session to
design a trial that isn't fooled.

It is Python on the standard library alone, so it also runs from a checkout
with no build: `python3 modules/trial/trial.py`. It names no model, endpoint or
price: those are the trial's, in `models.toml`.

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
```

`models.toml` may sit outside the folder, since it names what a machine can
reach: `--models FILE` names one, and with neither, the account's
`~/.config/trial/models.toml` is read. A model's `api` is `anthropic-messages`,
`openai-responses` or `google-generate`; its `key_env` names an environment
variable holding a key where its endpoint wants one, never the key.

An arm is a model at an effort. `system_add` lists texts put after what every
arm holds, `ask_add` texts put before the person's line, and `[request]` is
passed to the endpoint as it stands, over what a call sends by itself. An arm
with `from = "<arm>"` and an `instruction` is made from that arm's piece: it is
sent the instruction, the person's line and the piece, and the item's context
too only with `holds_context = true`. Arms sharing a `group` are read side by
side by a panel.

An item says where it came from (`from`), which is required. Its `context` is
what an arm holds before the person's line, its `ask` that line. Items of one
`scenario` are tabled together, and a `rung` names one of several asks of the
same context. `[real]` names a piece really written at the time, with its
maker, which is read beside the arms' as the arm `real`. An item is private
unless it says `private = false`.

## The Measures

| Kind     | What it reads                                                         | Its reader holds          |
| -------- | --------------------------------------------------------------------- | ------------------------- |
| `counts` | words, first paragraph, words a sentence, ids, paths, lists, time, $  | no reader                 |
| `quiz`   | what a reader could answer of what the person most needed             | one piece, the questions  |
| `panel`  | marks, yes-or-no checks, a rank, where the thread was lost, each pair | the ask, the pieces blind |
| `truth`  | how many of a piece's claims the record contradicts                   | the context, one piece    |

A quiz's key is drafted by the models in `drafted_by`, each holding the
context, and merged by `merged_by` into the questions at least two drafts
answer; `graded_by` grades each reader's answers right, partly, wrong or not
said. A panel says who its reader is (`reader_is`), what each mark means
(`[measure.marks]`) and what each check asks (`[measure.checks]`); every
reader meets the pieces under letters in an order made for that reading, and
then in its mirror.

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
  verdict that flips between them is a tie.
- A key is drafted by two models or more (`drafted_by`).

Others can't be argued out of. A failed call is set aside and never counted.
The question, the primary measure and the stopping rule are kept when the
first key or reading is made, and a report says when they changed after. Every
table says how many readings of how many items it rests on, and why it is thin.

## The Records

Each is one JSON file naming its `schema`, written whole and moved into place:

```text
records/pieces/<item>/<arm>/<repeat>.json                  trial.piece/1
records/keys/<measure>/<item>/draft.<model>.json            trial.key-draft/1
records/keys/<measure>/<item>/key.json                      trial.key/1
records/readings/<measure>/<item>/<arm>.<repeat>.<reader>.json           quiz, truth
records/readings/<measure>/<item>/<group>.<repeat>.<reader>.<take>.json  trial.panel-reading/1
records/set-aside/<the same path>.<when>.json               a failed call, with why
records/declared.json                                       trial.declared/1
```

Every record of a call holds its `usage` (`input`, `output`, `cache_read`,
`cache_write`, `reasoning`, in tokens), its `usd` at the model's prices with
cache read and write priced apart, its `model_seconds`, the call's own time
from its request to the last byte of its answer, and `at`. A piece holds its
`text`, what it was `given` by hash and size, and for an arm made from
another, what that arm's piece cost under `from`. A panel reading holds the
`letters` its pieces stood under, its `given` and its `marks`; a record set
aside holds `why`, and `said`, what the model answered.

## The Report

`trial report DIR` draws, for each scenario and rung of items and each group
of arms: the counts; what got across; a panel's marks, its pairs and its
readers; then truth, apart; then what the trial spent on pieces, keys and
readings. A share carries a 95% interval, and so does a mean of marks, by
drawing whole items again, since two readings of one item aren't two looks
at the arm. A pair says how many readers' verdicts and how many items each
side won, the exact sign test over items, how often the longer piece won, and
why it is thin. The readers' table says how often each put the first piece
shown first, flipped, and put its own maker's piece first against how often
the others did. `--format markdown` quotes; `--json` gives each row as facts
under `trial.report/1`.

[glossary]: ../../docs/glossary.md#trials
[skill]: SKILL.md
