//! cadence's commands, each with help of its own, which the terminal kit
//! answers for `cadence tick --help`, `-h` and `cadence help tick`. Every
//! flag a unit passes is named here with its value, so the kit passes the
//! value over rather than reading it as a command.

use terminal_kit::{Exit, Help};

/// What `cadence --help` says, and each command's help under it.
pub fn help() -> Help {
    Help::new(
        "cadence",
        "watches the delivery cycle and asks when a target slips",
    )
    .example("cadence axes", "the axes the machine is held to")
    .example("cadence axes speed", "one of them, stepped into")
    .example(
        "cadence landed",
        "the last day's landings, and what each gave Joel to see",
    )
    .subcommand(tick())
    .subcommand(idle())
    .subcommand(day())
    .subcommand(units())
    .subcommand(axes())
    .subcommand(review())
    .subcommand(hour())
    .subcommand(landed())
    .subcommand(fan_out())
    .subcommand(owe())
    .exit(Exit::Usage, "it was asked wrongly")
    .exit(Exit::Failed, "its records couldn't be read or kept")
}

/// The flags that name who hears of what, for `tick` and `day` alike.
fn telling(help: Help) -> Help {
    help.option("--watcher ADDRESS", "the session keeping the cycle fast")
        .option("--orchestrator ADDRESS", "who hears when the watcher can't")
        .option(
            "--owner PREFIX=ADDRESS",
            "who hears of a finding whose key starts so",
        )
}

fn tick() -> Help {
    telling(Help::new(
        "tick",
        "writes the hour's card, asking of each target missed",
    ))
    .example("cadence tick", "the card alone, asking no one")
    .example(
        "cadence tick --watcher W --orchestrator O",
        "the card, and a question for each slip",
    )
    .option("--restart WORDS", "what starts a died session again")
    .option(
        "--revive ADDRESS",
        "an orchestrator revived, again and again",
    )
    .option("--skip ADDRESS", "a session never revived")
    .option(
        "--realm NAME",
        "a realm whose machines' failed updates it says",
    )
    .exit(Exit::Usage, "a flag it doesn't take, or one with no value")
    .exit(
        Exit::Failed,
        "the card couldn't be written or a question sent",
    )
}

fn idle() -> Help {
    Help::new(
        "idle",
        "asks this machine's idle sessions to take a step or stop",
    )
    .example(
        "cadence idle",
        "each session whose pi runs here, by the mesh's folder",
    )
    .example(
        "cadence idle --realm work --home /home/worker",
        "each the realm's node runs here, said by that node, for its account",
    )
    .option(
        "--realm NAME",
        "the realm whose node says which sessions run here, and says each line",
    )
    .option(
        "--home FOLDER",
        "the home of the account whose sessions it asks, where another runs it",
    )
    .exit(
        Exit::Usage,
        "a flag it doesn't take, or one with no value it reads",
    )
    .exit(
        Exit::Failed,
        "the account names no home to keep its record in",
    )
}

fn day() -> Help {
    telling(Help::new(
        "day",
        "reads the day just ended against the days before it",
    ))
    .example("cadence day", "the day read and kept, telling no one")
    .example(
        "cadence day --orchestrator O",
        "and its note sent to the orchestrator",
    )
    .option(
        "--rank NAME=COVER,COVER",
        "a rank of Joel's order, highest first, by key prefix or owner",
    )
    .exit(Exit::Usage, "a flag it doesn't take, or one with no value")
    .exit(Exit::Failed, "the day couldn't be read, kept or sent")
}

fn units() -> Help {
    Help::new("units", "what the unit watch reads and would tell")
        .example("cadence units", "the account's units as they are now")
        .example(
            "cadence units --at 1794600000",
            "as they were then, from the journal",
        )
        .option("--at SECONDS", "a moment past, in seconds since the epoch")
        .exit(Exit::Usage, "--at isn't a number of seconds")
}

fn axes() -> Help {
    Help::new(
        "axes",
        "the axes Joel holds the machine to, each by its bar",
    )
    .example("cadence axes", "every axis, its reading and its owner")
    .example("cadence axes speed", "one, found by the start of its name")
    .example(
        "cadence axes --served words.json",
        "the launcher's Spec rows, as one line of JSON",
    )
    .example(
        "cadence axes --asked words.json",
        "what Joel asked for that's open, as Asked For's rows",
    )
    .argument("[axis]", "the one to step into")
    .option("--served WORDS", "Spec's rows, in the launcher's words")
    .option("--asked WORDS", "Asked For's rows, in the launcher's words")
    .option(
        "--rank NAME=COVER,COVER",
        "after --asked, a rank of Joel's order, highest first, by a seat's address",
    )
    .exit(Exit::NotFound, "no axis goes by that name")
    .exit(
        Exit::Failed,
        "its records couldn't be read, or held nothing",
    )
}

fn review() -> Help {
    Help::new("review", "the week's noise and blind spots")
        .example(
            "cadence review",
            "the week's review, kept and sent to no one",
        )
        .exit(Exit::Usage, "a flag it doesn't take")
        .exit(Exit::Failed, "the week couldn't be read or kept")
}

fn hour() -> Help {
    Help::new("hour", "the hour against its targets, and its drag")
        .example("cadence hour", "the hour's card, a look that keeps nothing")
        .example(
            "cadence hour --to O",
            "the card kept, each owner asked its lines",
        )
        .example(
            "cadence hour --checkout mycelium=~/src/mycelium",
            "and a check named there closes once it merges",
        )
        .example(
            "mkdir -p ~/.config/cadence && printf '%s\\n' 2026-12-03T09:00:00-05:00 why \
             > ~/.config/cadence/paused",
            "no hour sent nor session woken until then",
        )
        .option(
            "--to ADDRESS",
            "who the card is sent to; only then is the hour kept",
        )
        .option(
            "--checkout NAME=PATH",
            "a repository whose main says what merged",
        )
        .option(
            "--realm NAME",
            "a realm whose machines and sessions it measures",
        )
        .option(
            "--owner PREFIX=ADDRESS",
            "who is asked of a one-owner measure whose key, after hour:, starts so",
        )
        .option(
            "--open-work PATH|none",
            "the file of open work and asks no live session carries, asked of when unread",
        )
        .exit(
            Exit::Usage,
            "a flag it doesn't take, one with no value, or a word after --open-work that \
             is neither a path from the root nor `none`",
        )
        .exit(Exit::Failed, "the hour couldn't be read, kept or sent")
}

fn fan_out() -> Help {
    Help::new(
        "fan-out",
        "tells a lead when something outside slows the sessions under it",
    )
    .example(
        "cadence fan-out --lead L --rooms-owner R --show",
        "what it would send now, sending and keeping nothing",
    )
    .option("--lead ADDRESS", "the session that leads them all")
    .option(
        "--rooms-owner ADDRESS",
        "who keeps the rooms and the seats' queue",
    )
    .option("--realm NAME", "the realm whose node is asked")
    .option("--no-room MACHINE", "a machine that is no room")
    .option("--seats PATH", "the record of the seats asked for")
    .option("--copies PATH", "where the rooms' records are copied")
    .option("--merges PATH", "the table of its merge requests")
    .option("--runs PATH", "the table of the runs asked for")
    .option(
        "--keeper RECORD=ADDRESS",
        "who keeps bookings, heads, shares, merges or runs",
    )
    .option("--show", "say what is due; send and keep nothing")
    .exit(
        Exit::Usage,
        "a flag it doesn't take, or no lead or rooms' owner",
    )
    .exit(Exit::Failed, "the node couldn't be read, or the state kept")
}

fn landed() -> Help {
    Help::new(
        "landed",
        "what landed in the last day, and what each gave Joel to see",
    )
    .example(
        "cadence landed",
        "each change that gave him something, then each run that gave him none",
    )
    .example("cadence landed --format json", "the same, for a script")
    .exit(Exit::Usage, "a word it doesn't take")
    .exit(
        Exit::Failed,
        "the mesh's messages couldn't be read, or the answer said",
    )
}

fn owe() -> Help {
    Help::new(
        "owe",
        "files a must in the loop's ledger, says one is met, or withdraws a finding",
    )
    .example(
        "cadence owe K --axis safety --owner A --says WORDS",
        "files K as A's while A's session takes turns",
    )
    .example(
        "cadence owe K --axis safety --owner A --due 2026-11-20T18:00 --says WORDS",
        "files K to beat an outside time, such as a lender's stop",
    )
    .example("cadence owe --done K", "closes the must K once it's met")
    .example(
        "cadence owe --done hour:rulings-unsourced:",
        "closes every open ask about a claim of his rule; only that family closes at once",
    )
    .example(
        "cadence owe --done K 'core #6000'",
        "the finding K fixed by core #6000, closing once its figure is back",
    )
    .example(
        "cadence owe --withdraw K 'a thin day read as a slowdown'",
        "closes the finding K at once as no finding, counted as no fix",
    )
    .argument("[key]", "the must's key")
    .option("--axis AXIS", "the axis it reads beside")
    .option("--owner ADDRESS", "who filed it, and closes it")
    .option(
        "--due WHEN",
        "only an outside time it must beat, as 2026-11-20T18:00; never a date of the owner's. \
         Filed again without it, one it had stays: --done it and file it anew to drop it",
    )
    .option("--says WORDS", "what it says is owed")
    .option("--kind KIND", "what it is; must by default")
    .option(
        "--done KEY",
        "the must to close, or the finding, followed by the change or why it's expected",
    )
    .option(
        "--withdraw KEY",
        "the finding of the day's to take back, followed by why it was no finding; its \
         keeper's to run, where nothing was fixed or is expected",
    )
    .exit(Exit::Usage, "a key, flag or value missing or wrong")
    .exit(
        Exit::NotFound,
        "no open must or finding is filed as that key, or under it, or no open finding \
         to withdraw",
    )
    .exit(Exit::Failed, "the ledger couldn't be kept")
}

#[cfg(test)]
mod tests {
    use super::help;
    use std::cell::RefCell;
    use terminal_kit::{Context, Ending, Environment, Exit, Failure};

    /// Runs `words` as cadence would, with `body` for what it does, in a
    /// home that isn't there, so nothing is read or kept.
    fn ran(words: &[&str], body: impl FnOnce(&Context) -> Result<(), Failure>) -> Ending {
        terminal_kit::run(
            &help(),
            "0.1.0",
            &Environment::of([false; 3], &[("HOME", "/nonexistent")]),
            words.iter().map(|word| (*word).to_owned()).collect(),
            body,
        )
    }

    /// The words each unit runs cadence with, as home.nix spells them,
    /// cadence-spec's ask for Spec's rows (spec/src/main.rs), and last the
    /// idle pass a machine a node made runs for its own sessions.
    const UNITS: [&[&str]; 8] = [
        &[
            "tick",
            "--watcher",
            "W",
            "--orchestrator",
            "O",
            "--owner",
            "crashes=A",
            "--restart",
            "pi --model provider/model",
            "--revive",
            "R",
            "--skip",
            "S",
            "--realm",
            "work",
        ],
        &[
            "day",
            "--orchestrator",
            "O",
            "--watcher",
            "W",
            "--owner",
            "review=A",
            "--rank",
            "keep what he's typing in working=switch.,A",
        ],
        &["review"],
        &[
            "hour",
            "--to",
            "O",
            "--checkout",
            "mycelium=/src/mycelium",
            "--realm",
            "work",
            "--owner",
            "hour:apps:=A",
            "--open-work",
            "/kept/open-work-counts.json",
        ],
        &["axes", "--served", "/run/words.json"],
        &[
            "fan-out",
            "--lead",
            "L",
            "--rooms-owner",
            "R",
            "--realm",
            "work",
            "--no-room",
            "main",
            "--seats",
            "/kept/seats-status.json",
            "--copies",
            "/kept/room-files",
            "--merges",
            "/kept/merge-asks.tsv",
            "--runs",
            "/kept/ask-runs.state.tsv",
            "--keeper",
            "bookings=B",
        ],
        &[
            "axes",
            "--asked",
            "/run/words.json",
            "--rank",
            "keep what he's typing in working=A",
        ],
        &["idle", "--realm", "work", "--home", "/home/worker"],
    ];

    #[test]
    fn a_units_words_reach_its_command_as_written() {
        for words in UNITS {
            let reached = RefCell::new(Vec::new());
            let ending = ran(words, |context| {
                reached.replace(context.args.clone());
                Ok(())
            });
            assert_eq!(ending.exit, Exit::Done, "{words:?}: {}", ending.stderr);
            assert_eq!(
                reached.into_inner(),
                words.to_vec(),
                "the kit changed a unit's words, so its command reads others"
            );
        }
    }

    #[test]
    fn every_flag_a_unit_passes_is_in_its_commands_help() {
        // The hour's unit passed `--realm`, which the hour read and its
        // help never named: nothing typed by hand could find it.
        for words in UNITS {
            let asked = ran(&[words[0], "--help"], |_| Ok(()));
            for flag in words.iter().filter(|word| word.starts_with("--")) {
                assert!(
                    asked.stdout.contains(&format!("  {flag} ")),
                    "cadence {} --help never names {flag}, which its unit passes: {}",
                    words[0],
                    asked.stdout
                );
            }
        }
    }

    #[test]
    fn a_ticks_unit_words_are_read_as_they_mean() {
        let words = UNITS[0][1..].iter().map(|word| (*word).to_owned());
        let Ok(asked) = crate::ticking(words) else {
            panic!("the tick's unit words were refused");
        };
        assert_eq!(asked.watcher.as_deref(), Some("W"), "--watcher");
        assert_eq!(asked.orchestrator.as_deref(), Some("O"), "--orchestrator");
        assert_eq!(
            asked.restart.as_deref(),
            Some("pi --model provider/model"),
            "--restart"
        );
        assert_eq!(asked.orchestrators, ["R"], "--revive");
        assert_eq!(asked.skip, ["S"], "--skip");
        assert_eq!(asked.realms, ["work"], "--realm");
        assert_eq!(
            asked.owners.get("crashes").map(String::as_str),
            Some("A"),
            "--owner"
        );
    }

    #[test]
    fn an_hours_unit_words_are_read_as_they_mean() {
        use crate::hour::measures::uncarried::Source;
        let words = |unit: &[&str]| -> std::vec::IntoIter<String> {
            let owned: Vec<String> = unit[1..].iter().map(|word| (*word).to_owned()).collect();
            owned.into_iter()
        };
        let Ok(asked) = crate::hour::asking(words(UNITS[3])) else {
            panic!("the hour's unit words were refused");
        };
        assert_eq!(
            asked,
            crate::hour::Asked {
                to: Some("O".to_owned()),
                checkouts: vec!["mycelium=/src/mycelium".to_owned()],
                realms: vec!["work".to_owned()],
                owning: vec![("hour:apps:".to_owned(), "A".to_owned())],
                open_work: Source::File("/kept/open-work-counts.json".to_owned()),
            },
            "a word the hour's unit passes was read as another, or dropped"
        );
        // The timer's hour on a machine that names no file is handed
        // `none`, and one typed by hand with no such flag is told nothing.
        let told = |unit: &[&str]| crate::hour::asking(words(unit)).map(|asked| asked.open_work);
        assert!(
            matches!(told(&["hour", "--open-work", "none"]), Ok(Source::Unkept))
                && matches!(told(&["hour", "--to", "O"]), Ok(Source::Untold)),
            "`none` wasn't read as no file kept, or no flag as nothing told"
        );
        // A flag with no value, one it doesn't take, or a word after
        // `--open-work` that is no path from the root ends the hour
        // before any card, so each is refused by the parse alone.
        for wrong in [
            &["hour", "--open-work"][..],
            &["hour", "--sideways", "x"],
            &["hour", "--open-work", "kept/counts.json"],
            &["hour", "--open-work", ""],
        ] {
            assert!(
                crate::hour::asking(words(wrong)).is_err(),
                "{wrong:?} was taken"
            );
        }
    }

    #[test]
    fn a_command_asked_wrongly_ends_64_naming_its_help() {
        for (words, named) in [
            (&[][..], "cadence --help"),
            (&["tock"], "try  cadence tick"),
            (&["tick", "--sideways", "x"], "cadence tick --help"),
            (&["day", "--to", "O"], "cadence day --help"),
            (&["idle", "--orchestrator", "O"], "cadence idle --help"),
            (&["idle", "--realm"], "cadence idle --help"),
            (&["units", "--at", "soon"], "cadence units --help"),
            (&["axes", "speed", "again"], "cadence axes"),
            // A flag of another command's that takes no value would
            // otherwise stand where an axis's name does.
            (&["axes", "--show"], "cadence axes --help"),
            (&["review", "--watcher", "W"], "cadence review --help"),
            // A flag another command declares reaches the command itself,
            // where a word alone is refused by the kit before it.
            (&["landed", "--to", "O"], "cadence landed --help"),
            (&["fan-out", "--lead", "L"], "cadence fan-out --help"),
            (&["owe", "K", "--axis"], "cadence owe --help"),
            (&["owe", "--done"], "cadence owe --help"),
            (&["owe", "--withdraw", "K"], "cadence owe --help"),
        ] {
            let ending = ran(words, crate::asked);
            assert_eq!(ending.exit, Exit::Usage, "{words:?}: {}", ending.stderr);
            assert!(
                ending.stderr.contains(named),
                "{words:?} didn't point at {named}: {}",
                ending.stderr
            );
            assert_eq!(ending.stdout, "", "{words:?} said something on stdout");
        }
    }
}
