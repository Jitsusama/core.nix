//! pi-keys' command line: what `pi-keys --help` says, and the settings a
//! run of `sample` is asked for. Its timer runs `pi-keys sample
//! --call-check PROGRAM`, so that line reads as it always has.

use std::path::PathBuf;

use terminal_kit::{Exit, Failure, Help, flags};

/// The flags `sample` takes, each with a value.
const FLAGS: [&str; 3] = ["--minutes", "--wait", "--call-check"];

/// What one sample is asked to do.
#[derive(Debug, PartialEq)]
pub struct Settings {
    /// How many minutes at pi windows it samples.
    pub minutes: f64,
    /// How many minutes it waits for a pi window to hold the focus.
    pub wait: f64,
    /// A program that exits 0 while a call is on.
    pub call_check: Option<PathBuf>,
}

/// What `pi-keys --help` says: `sample`, which its timer runs.
pub fn help() -> Help {
    Help::new("pi-keys", "samples what a key typed into pi waits on")
        .group()
        .example(
            "pi-keys sample",
            "ten minutes at pi windows, kept in today's file",
        )
        .subcommand(
            Help::new("sample", "samples the keys at pi windows, once")
                .example(
                    "pi-keys sample --call-check PROGRAM",
                    "as its timer runs it, stopping for a call",
                )
                .option("--minutes N", "minutes at pi windows to sample; 10")
                .option("--wait N", "minutes to wait for a pi window; 60")
                .option(
                    "--call-check PROGRAM",
                    "exits 0 during a call, which stops it",
                )
                .exit(Exit::Failed, "the sample couldn't be kept"),
        )
}

/// The settings `args` ask a sample for. The kit has walked them,
/// answered a bare `pi-keys` with its help and refused words past `--`
/// that no command stands before, so the first word is `sample`. It's
/// checked all the same: a sample runs for minutes and writes a file, so
/// nothing but its own word may start one.
pub fn asked(args: &[String]) -> Result<Settings, Failure> {
    if args.first().map(String::as_str) != Some("sample") {
        return Err(Failure::new(Exit::Usage, "pi-keys takes its command first")
            .because("sample is the one it has, and it wasn't the first word")
            .try_this("pi-keys sample --help"));
    }
    let flagged = args.get(1..).unwrap_or_default();
    let mut settings = Settings {
        minutes: 10.0,
        wait: 60.0,
        call_check: None,
    };
    let mut flagged = flagged.iter();
    while let Some(arg) = flagged.next() {
        let (flag, value) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (arg.as_str(), None),
        };
        if !FLAGS.contains(&flag) {
            return Err(flags::unknown("option", flag, &FLAGS));
        }
        let value = value
            .or_else(|| flagged.next().map(String::as_str))
            .ok_or_else(|| {
                Failure::new(Exit::Usage, format!("{flag} needs a value"))
                    .try_this("pi-keys sample --help")
            })?;
        match flag {
            "--minutes" => settings.minutes = minutes(flag, value)?,
            "--wait" => settings.wait = minutes(flag, value)?,
            _ => settings.call_check = Some(PathBuf::from(value)),
        }
    }
    Ok(settings)
}

/// A count of minutes past none, as `--minutes` and `--wait` take.
fn minutes(flag: &str, value: &str) -> Result<f64, Failure> {
    value
        .parse::<f64>()
        .ok()
        .filter(|minutes| minutes.is_finite() && *minutes > 0.0)
        .ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{flag} takes minutes, as 10"))
                .because(format!("{value} isn't a count of minutes past none"))
                .try_this("pi-keys sample --help")
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use terminal_kit::{Environment, Pen, Room};

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    fn refused(line: &str) -> Failure {
        match asked(&words(line)) {
            Err(failure) => failure,
            Ok(settings) => panic!("{line:?} was taken, as {settings:?}"),
        }
    }

    fn said(failure: &Failure) -> String {
        failure.text(&Pen::plain(), Room::Cells(80), false)
    }

    #[test]
    fn its_timers_line_reads_as_it_always_has() {
        let settings = asked(&words("sample --call-check /run/calls")).expect("its line is taken");
        assert_eq!(
            settings,
            Settings {
                minutes: 10.0,
                wait: 60.0,
                call_check: Some(PathBuf::from("/run/calls")),
            },
            "its timer's line should sample ten minutes, waiting an hour"
        );
    }

    #[test]
    fn minutes_and_wait_are_taken_either_way_theyre_written() {
        let settings = asked(&words("sample --minutes 2 --wait=0.5")).expect("both are taken");
        assert_eq!(
            (settings.minutes, settings.wait),
            (2.0, 0.5),
            "--minutes 2 and --wait=0.5 should both be read"
        );
    }

    #[test]
    fn nothing_but_sample_as_the_first_word_asks_for_a_sample() {
        for line in ["", "-- --minutes 1", "--minutes 1 sample"] {
            let failure = refused(line);
            assert_eq!(failure.exit, Exit::Usage, "{line:?} should end 64");
        }
    }

    #[test]
    fn only_sample_typed_reaches_the_body() {
        // A bare pi-keys answers its help, and words past -- with no
        // command before them are refused, so neither samples for ten
        // minutes unasked.
        let environment = Environment::of([false; 3], &[]);
        for (line, exit, reaches) in [
            ("", Exit::Done, false),
            ("-- --minutes 1", Exit::Usage, false),
            ("-- sample", Exit::Usage, false),
            ("sample --minutes 1", Exit::Done, true),
        ] {
            let mut reached = false;
            let ending = terminal_kit::run(&help(), "1.0", &environment, words(line), |_| {
                reached = true;
                Ok(())
            });
            assert_eq!(
                (ending.exit, reached),
                (exit, reaches),
                "{line:?} ended otherwise: {}{}",
                ending.stdout,
                ending.stderr
            );
        }
    }

    #[test]
    fn a_flag_it_doesnt_know_is_refused_with_the_nearest() {
        let failure = refused("sample --minute 2");
        assert_eq!(failure.exit, Exit::Usage, "an unknown flag should end 64");
        assert!(
            said(&failure).contains("--minutes"),
            "it should name --minutes: {}",
            said(&failure)
        );
    }

    #[test]
    fn a_number_that_isnt_one_is_refused_rather_than_read_as_the_default() {
        for line in [
            "sample --minutes ten",
            "sample --wait -1",
            "sample --minutes 0",
        ] {
            let failure = refused(line);
            assert_eq!(failure.exit, Exit::Usage, "{line:?} should end 64");
        }
    }

    #[test]
    fn a_flag_with_no_value_is_refused() {
        let failure = refused("sample --call-check");
        assert_eq!(
            failure.exit,
            Exit::Usage,
            "a flag with no value should end 64"
        );
        assert!(
            said(&failure).contains("--call-check"),
            "it should name the flag: {}",
            said(&failure)
        );
    }

    #[test]
    fn its_help_names_sample_and_what_its_timer_hands_it() {
        let text = help().text(&Pen::plain(), Room::Cells(60));
        assert!(
            text.starts_with("Usage:  pi-keys"),
            "help should open with the line to type: {text}"
        );
        let help = help();
        let sample = help.subs.iter().find(|sub| sub.name == "sample");
        let sample = sample.expect("help should name sample");
        let flags: Vec<&str> = sample
            .options
            .iter()
            .map(|entry| entry.name.as_str())
            .collect();
        assert!(
            FLAGS
                .iter()
                .all(|flag| flags.iter().any(|named| named.starts_with(flag))),
            "sample's help should name each flag it takes: {flags:?}"
        );
    }
}
