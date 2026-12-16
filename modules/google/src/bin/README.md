# Google's Other Programs

Three programs built beside google's daemon from its own code, so neither
keeps a copy of it that drifts:

- `google-people.rs` is a People source the people daemon runs as a child
  ([people](../../../people)): everyone Joel's meetings and mail name, followed from
  google's daemon socket as it comes and goes.
- `google-senses.rs` is the program the calendar's reader and the mail's
  each run every round ([senses.nix](../../senses.nix)): what each unit
  of the calendar, or of the mail, the realm's cells want holds now,
  from the meetings and the mail google's daemon holds.
- `google-rows.rs` makes the rows and drawers a state's meetings make, as
  the daemon serves them, for the desktop tests' stand-in for the daemon,
  [stand-in-google.py](../../../../tests/desktop/stand-ins/stand-in-google.py).
