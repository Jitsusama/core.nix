# The Spend Watch's Source

One module for each thing the watch reads, keeps, works out or says: what it
reads (`logs.rs`, `ingest.rs`, `feed.rs`, `runs.rs`, `quests.rs`), what it
keeps (`history.rs`, `aged.rs`, `twins.rs`, `findings.rs`), how spend stands
(`series.rs`, `name.rs`, `folded.rs`, `picture.rs`, `budgets.rs`, `caps.rs`,
`standing.rs`, `tokens.rs`, `waste.rs`, `wasted.rs`, `session_turns.rs`), what it finds and
forecasts (`detect/`,
`forecast.rs`, `backtest.rs`), and what it says and answers (`status.rs`,
`notices.rs`, `report/`, `cli/`, `interface.rs`, `acts.rs`, `split.rs` for
the top of AI Spend where the account rents, `turns_asked.rs` for a session's
turns asked of the socket). `daemon.rs` is
the loop that runs them, and `lib.rs` names each.

Many entries because each module is one thing the daemon's pass or a
command calls on its own, and nearly every one reads the history and the
picture: grouping them into folders by kind would put a reader away from
what it reads without making either easier to find. A part that grows parts
of its own takes a folder, as `detect/`, `report/`, `cli/` and `logs/` have.
