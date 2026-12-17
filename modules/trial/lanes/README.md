# Lanes

A lane is a trial kept whole, to be run again when a model arrives. Each is a
folder `trial` reads as it stands; what it is run over that is private to a
machine, or too large for a repository, lies outside it and is linked in by
the lane's own `lay` script. [When a New Model Arrives][new] says the lines to
add and the commands to run.

| Lane               | What it asks                                                      | Items                           | A piece is            |
| ------------------ | ----------------------------------------------------------------- | ------------------------------- | --------------------- |
| [`speech/`][speech] | How a model speaks to the person from inside a whole real session | 29 sessions, each on 8 rungs    | one call's reply      |
| [`code/`][code]     | How a model makes a merged change of this repository again        | 23 changes, each from its parent | a session and its patch |

Both were first run in December 2026 by scripts of their own, over four
models: GPT-6.3 Astra, Gemini 4 Neon, Claude Fable 5.2 and Claude Opus 5.5.
What those scripts made was brought in with each lane's importer and `trial
adopt`, so no reading of it is paid for twice, and each lane's README says
which of the first run's figures the tables here give again and where they
differ.

## What Lies Where

```text
models.toml        the models both lanes ask, as one machine's model lend reaches them
new-model.md       what to add and run when a model arrives
speech/            the speech ladder: its declaration, lay_speech.py, import_ladder.py
code/              the code changes: its declaration, lay_code.py, import_rig.py, scripts/
```

A machine's own material for a lane lies in `$TRIAL_LANES_DATA/<lane>`, else
`$XDG_DATA_HOME/trial/lanes/<lane>`, else `~/.local/share/trial/lanes/<lane>`:
never in a repository, and with it every record the lane makes, so a record
outlives the checkout it was made from. A machine that holds none of it is
told so by the lane's `lay` script, which names each thing missing and how it
is made, lays nothing and ends with 66.

`models.toml` names an address on one machine and the prices there. A machine
that reaches the models elsewhere writes its own and names it with `--models`,
or lays it as `~/.config/trial/models.toml` and removes each lane's link.

The lanes aren't in the built command: they are run from a checkout, as
`python3 modules/trial/trial.py check modules/trial/lanes/speech`.

[code]: code/README.md
[new]: new-model.md
[speech]: speech/README.md
