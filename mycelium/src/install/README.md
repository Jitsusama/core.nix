# Whether a Process Runs the Installed Build: Its Parts

What `../install.rs` keeps apart from itself:

- `ended.rs`: what a link's far end keeps as it ends for a build
  installed since it began, one file for each name a link key bears
  under its machine's state folder, in `ended-for/`: the build it
  ran as, the build it ended for and how many ends in a row ended
  so. The end started next reads it, to tell an ending that changed
  nothing: one after which it was started as the same build again.
- `tests/`: the cases of `../install.rs` kept apart from it, by what
  each holds.
