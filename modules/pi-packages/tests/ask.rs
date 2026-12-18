//! What the command line asks for: help is never taken as a hold's reason,
//! a reason that reads as a flag is refused rather than held, and the
//! settings may be named anywhere, as the account's command names them
//! first. The kit answers `--help` and `-h` before these words are read.

use std::path::Path;
use std::time::Duration;

use pi_packages::ask::{Asked, Kept, Named, asked};
use pi_packages::run::Pace;
use terminal_kit::Exit;

const FILE: &str = "/home/someone/pi-packages.json";

/// The words as the account's command passes them, settings first.
fn told(words: &[&'static str]) -> Vec<&'static str> {
    let mut line = vec!["--config", FILE];
    line.extend_from_slice(words);
    line
}

#[test]
fn help_is_asked_for_by_name_or_after_hold() {
    for words in [&["help"][..], &["hold", "help"], &["hold", "help", "me"]] {
        assert_eq!(asked(&told(words)), Ok(Asked::Help), "{words:?}");
        assert_eq!(asked(words), Ok(Asked::Help), "{words:?} with no settings");
    }
}

#[test]
fn a_hold_whose_reason_reads_as_a_flag_is_refused() {
    for words in [
        &["hold", "--forever", "night"][..],
        &["hold", "-x"],
        &["hold", "--for", "90m", "--now"],
    ] {
        let failure = asked(&told(words)).expect_err(&format!("{words:?} was taken"));
        assert_eq!(
            failure.exit,
            Exit::Usage,
            "{words:?} said: {}",
            failure.what
        );
    }
}

#[test]
fn a_hold_says_why_and_may_say_for_how_long() {
    assert_eq!(
        asked(&told(&["hold", "a", "switch", "-", "now"])),
        Ok(Asked::Hold {
            file: Path::new(FILE),
            why: "a switch - now".to_owned(),
            length: None,
        }),
        "a hold until released"
    );
    assert_eq!(
        asked(&told(&["hold", "--for", "2h", "night"])),
        Ok(Asked::Hold {
            file: Path::new(FILE),
            why: "night".to_owned(),
            length: Some(Duration::from_mins(120)),
        }),
        "a hold for a time"
    );
    assert_eq!(
        asked(&told(&["hold", "--for=90m", "--", "-x", "marks", "it"])),
        Ok(Asked::Hold {
            file: Path::new(FILE),
            why: "-x marks it".to_owned(),
            length: Some(Duration::from_mins(90)),
        }),
        "a reason past -- may open with a dash"
    );
    for words in [
        &["hold", "--for", "soon", "night"][..],
        &["hold"],
        &["hold", "--for", "2h"],
    ] {
        assert!(asked(&told(words)).is_err(), "{words:?} was taken");
    }
}

#[test]
fn the_other_commands_are_read_as_before() {
    let file = Path::new(FILE);
    assert_eq!(asked(&told(&[])), Ok(Asked::Status(file)), "a bare line");
    assert_eq!(asked(&told(&["status"])), Ok(Asked::Status(file)), "status");
    assert_eq!(
        asked(&told(&["update"])),
        Ok(Asked::Update {
            file,
            pace: Pace::Spaced,
            at: None,
        }),
        "update"
    );
    assert_eq!(
        asked(&told(&["update", "--now"])),
        Ok(Asked::Update {
            file,
            pace: Pace::Now,
            at: None,
        }),
        "update --now"
    );
    assert_eq!(
        asked(&["update", "--config", FILE]),
        Ok(Asked::Update {
            file,
            pace: Pace::Spaced,
            at: None,
        }),
        "the settings after the command, as the unit names them"
    );
    assert_eq!(asked(&told(&["sweep"])), Ok(Asked::Sweep(file)), "sweep");
    assert_eq!(
        asked(&told(&["release"])),
        Ok(Asked::Release(file)),
        "release"
    );
}

const KEY: &str = "github.com/someone/harness";
const COMMIT: &str = "324419ad564919181936268e1b9ef8751d30022e";

#[test]
fn an_update_may_name_one_packages_commit_whole() {
    let file = Path::new(FILE);
    let named = Some(Named {
        key: Path::new(KEY),
        commit: COMMIT,
    });
    let at = format!("{KEY}={COMMIT}");
    let attached = format!("--at={at}");
    for words in [
        vec!["update", "--now", "--at", at.as_str()],
        vec!["update", "--now", attached.as_str()],
    ] {
        let line: Vec<&str> = ["--config", FILE]
            .into_iter()
            .chain(words.clone())
            .collect();
        assert_eq!(
            asked(&line),
            Ok(Asked::Update {
                file,
                pace: Pace::Now,
                at: named,
            }),
            "{words:?}"
        );
    }
}

#[test]
fn a_commit_named_short_or_with_no_package_is_refused() {
    let short = format!("{KEY}=324419ad");
    let upper = format!("{KEY}={}", COMMIT.to_uppercase());
    for at in [COMMIT.to_owned(), short, upper, format!("={COMMIT}")] {
        let line = ["--config", FILE, "update", "--now", "--at", at.as_str()];
        let failure = asked(&line).expect_err(&format!("--at {at} was taken"));
        assert_eq!(
            failure.exit,
            Exit::Usage,
            "--at {at} said: {}",
            failure.what
        );
    }
    let at = format!("{KEY}={COMMIT}");
    let failure = asked(&["--config", FILE, "status", "--at", at.as_str()])
        .expect_err("--at was taken by status");
    assert_eq!(failure.exit, Exit::Usage, "{}", failure.what);
}

#[test]
fn a_turn_back_names_one_packages_version_and_says_why() {
    let file = Path::new(FILE);
    let rebuilt = format!("{COMMIT}+1797622370");
    for version in [COMMIT, rebuilt.as_str()] {
        let to = format!("{KEY}={version}");
        assert_eq!(
            asked(&[
                "--config",
                FILE,
                "back",
                "--to",
                to.as_str(),
                "a",
                "host",
                "fell"
            ]),
            Ok(Asked::Back {
                file,
                to: Kept {
                    key: Path::new(KEY),
                    version,
                },
                why: "a host fell".to_owned(),
            }),
            "back to {version}"
        );
    }
}

#[test]
fn a_turn_back_with_no_version_or_no_reason_is_refused() {
    let to = format!("{KEY}={COMMIT}");
    let short = format!("{KEY}=324419ad");
    let stamped = format!("{KEY}={COMMIT}+soon");
    let aside = format!("{KEY}=../mirror.git");
    for words in [
        vec!["back"],
        vec!["back", "a", "host", "fell"],
        vec!["back", "--to", to.as_str()],
        vec!["back", "--to", COMMIT, "a", "host", "fell"],
        vec!["back", "--to", short.as_str(), "a", "host", "fell"],
        vec!["back", "--to", stamped.as_str(), "a", "host", "fell"],
        vec!["back", "--to", aside.as_str(), "a", "host", "fell"],
        vec!["back", "--now", "--to", to.as_str(), "a", "host", "fell"],
        vec!["update", "--to", to.as_str()],
    ] {
        let line: Vec<&str> = ["--config", FILE]
            .into_iter()
            .chain(words.clone())
            .collect();
        let failure = asked(&line).expect_err(&format!("{words:?} was taken"));
        assert_eq!(
            failure.exit,
            Exit::Usage,
            "{words:?} said: {}",
            failure.what
        );
    }
}

#[test]
fn a_line_asked_wrongly_is_a_usage_failure() {
    for words in [
        &["reboot"][..],
        &["sweep", "--now"],
        &["status", "--for", "2h"],
        &["release", "everything"],
    ] {
        let failure = asked(&told(words)).expect_err(&format!("{words:?} was taken"));
        assert_eq!(
            failure.exit,
            Exit::Usage,
            "{words:?} said: {}",
            failure.what
        );
    }
    let failure = asked(&["status"]).expect_err("no settings were named");
    assert_eq!(failure.exit, Exit::Usage, "{}", failure.what);
}
