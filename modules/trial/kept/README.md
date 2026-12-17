# Kept Trials

A kept trial is a trial held whole in the repository, to be run again when a
model arrives. Each is a folder `trial` reads as it stands; what it is run
over that is private to a machine, or too large for a repository, lies
outside it and is linked in by the trial's own `lay` script. [When a New
Model Arrives][new] says the lines to add and the commands to run.

| Trial               | What it asks                                                      | Items                           | A piece is            |
| ------------------ | ----------------------------------------------------------------- | ------------------------------- | --------------------- |
| [`speech/`][speech] | How a model speaks to the person from inside a whole real session | 29 sessions, each on 8 rungs    | one call's reply      |
| [`code/`][code]     | How a model makes a merged change of this repository again        | 23 changes, each from its parent | a session and its patch |

Both were first run in December 2026 by scripts of their own, over four
models: GPT-6.3 Astra, Gemini 4 Neon, Claude Fable 5.2 and Claude Opus 5.5.
What those scripts made was brought in with each trial's importer and `trial
adopt`, so no reading of it is paid for twice, and each trial's README says
which of the first run's figures the tables here give again and where they
differ.

## What Lies Where

- `models.toml`: the models both kept trials ask, as one machine's model
  lend reaches them.
- `new-model.md`: what to add and run when a model arrives.
- [`speech/`][speech]: the speech ladder, with its declaration and
  `lay_speech.py`, which lays it on a machine.
- [`code/`][code]: the code changes, with their declaration and the scripts
  that make a change's tree, score it and lay the trial on a machine.
- `first-run/`: what brought the first run in, `import_ladder.py` for the
  speech ladder and `import_rig.py` for the code changes, each run once with
  the folder that run left, and `brought.py`, which both read.

A machine's own material for a trial lies in `$TRIAL_KEPT_DATA/<trial>`, else
`$XDG_DATA_HOME/trial/kept/<trial>`, else `~/.local/share/trial/kept/<trial>`:
never in a repository, and with it every record the trial makes, so a record
outlives the checkout it was made from. A machine that holds none of it is
told so by the trial's `lay` script, which names each thing missing and how it
is made, lays nothing and ends with 66.

`models.toml` names an address on one machine and the prices there. A machine
that reaches the models elsewhere writes its own and names it with `--models`,
or lays it as `~/.config/trial/models.toml` and removes each trial's link.

The kept trials aren't in the built command: they are run from a checkout, as
`python3 modules/trial/trial.py check modules/trial/kept/speech`.

[code]: code/README.md
[new]: new-model.md
[speech]: speech/README.md
