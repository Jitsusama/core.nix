# The Disk Guard's Scenarios

The guard's tests against the built program, one binary so they build once,
as [`main.rs`][1] lists them.

Many entries because each file holds the scenarios of the source module of
the same name, so a change to `src/caches.rs` is proven in `caches.rs` here.
The survey's two parts are proven through it: `src/survey/builds.rs` in
`survey_trees.rs` and `replaced_survey.rs`, and `src/survey/sources.rs` in
`survey.rs`, `quest_temp.rs` and `store_roots.rs`.
The few with no module of their name cover what several do together
(`collecting.rs`, `entries.rs`, `procs.rs`, `telling.rs`, `variants.rs`)
or hold what the others share (`sandbox.rs`). A module's file that would pass 800 lines
splits off a part named for what it holds, as `freezer_thaw.rs` holds
what `freezer`'s `disk-guard thaw` runs, `counting_by_night.rs` when
the machine's guard begins `counting` and what it stands down for,
`counting_times.rs` when a count may go and what it kept is let go,
`counting_said.rs` what a count's notes and the guard say of one,
`collecting_young.rs` which band lets `collecting`'s generations under
a week old go, `sustained.rs` the rate `decide` says has held,
`garbage_delete.rs`
`garbage`'s deletes, `host_deletes.rs` how `host`'s reclaimer spaces
them, `pass_lines.rs` what a pass says, `pass_settles.rs` when one
settles to measure, `pass_skips.rs`
what a cut reach skips, `producers.rs` what `daemon`'s producers
are heard and rested for, `survey_commands.rs` what `survey`
offers of commands and why it says it offers one nothing and
`wont_run.rs` what `daemon`'s status tells of a command it won't run.

[1]: main.rs
