# The Job Sorter's Source

One module for each thing the sorter does at a look, or reads to do it:
what goes through the door and what it knows of it (`door.rs`, `known.rs`,
`quick.rs`), who runs where (`census.rs`, `sessions.rs`, `strays.rs`,
`left.rs`, `whose.rs`), how the windows and hosts rank (`low.rs`,
`focus.rs`, `holds.rs`, `keep.rs`, `kitty.rs`, `hosts.rs`, `joins.rs`,
`own.rs`, `stirred.rs`, `swap_in.rs`), what memory is held and given back
(`ceiling.rs`, `budget.rs`, `cache.rs`, `leftovers.rs`, `lists.rs`,
`oom.rs`, `revive.rs`), what holds work back (`brake.rs`, `calls.rs`,
`elsewhere.rs`, `battery.rs`, `power.rs`, `real_time.rs`), how quests rank
(`quests.rs`, `tiers.rs`), and what the rest read through (`kept.rs`,
`listed.rs`, `wrote.rs`, `probe.rs`, `pain.rs`). `main.rs` is the look that runs
them and `cli.rs` what it is asked with.

Many entries because each module is one thing the look calls on its own,
and the look reads several from every group in one pass: the census
answers the door, the ranks and the memory alike, so folders by group
would put each away from what it is read beside. A part that grows parts
of its own takes a folder, as `cache/`, `census/`, `elsewhere/`, `keep/`
and `revive/` have.
