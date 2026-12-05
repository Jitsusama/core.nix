//! merge-net asked for its help, or asked wrongly: each answers at once in
//! the terminal kit's shape (docs/commands.md), before it reads git or the
//! net's state, so none of these touches either.

use std::process::{Command, Output, Stdio};

/// What merge-net says and ends with, run with `args` in a folder of its
/// own, so a run that reached git would find no repository.
fn ran(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_merge-net"))
        .args(args)
        .current_dir(std::env::temp_dir())
        .env("NO_COLOR", "1")
        .env(
            "MERGE_NET_STATE",
            std::env::temp_dir().join("merge-net-asked"),
        )
        .stdin(Stdio::null())
        .output()
        .expect("merge-net ran")
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn each_subcommand_answers_its_own_help_before_it_reads_a_word() {
    for (asked, title, names) in [
        (&["--help"][..], "merge-net", "ready"),
        (&["ready", "--help"], "merge-net ready", "COMMIT"),
        (&["needs", "--help"], "merge-net needs", "--base"),
        (&["watch", "--help"], "merge-net watch", "--follow"),
        (&["status", "--help"], "merge-net status", "status"),
        (&["run-again", "--help"], "merge-net run-again", "COMMIT"),
        (&["ride", "--help"], "merge-net ride", "train"),
    ] {
        let output = ran(asked);
        let help = said(&output.stdout);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{asked:?} ended {:?}, saying {}",
            output.status,
            said(&output.stderr)
        );
        assert!(
            help.starts_with(&format!("Usage:  {title}")),
            "{asked:?}'s help opened {help:?}"
        );
        assert!(help.contains(names), "{asked:?}'s help never named {names}");
        assert!(
            output.stderr.is_empty(),
            "{asked:?}'s help said {:?} on stderr",
            said(&output.stderr)
        );
    }
}

#[test]
fn a_mistyped_word_or_flag_is_refused_naming_the_nearest() {
    // A word is put right as the line to type, and a flag sent to the
    // help that lists it.
    for (asked, nearest, then) in [
        (&["stauts"][..], "did you mean status?", "merge-net status"),
        (
            &["watch", "--folow", "here"],
            "did you mean --follow?",
            "--help",
        ),
        (
            &["needs", "--bsae", "main"],
            "did you mean --base?",
            "--help",
        ),
    ] {
        let output = ran(asked);
        let why = said(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(64),
            "{asked:?} ended {:?}",
            output.status
        );
        assert!(why.contains(nearest), "{asked:?}'s refusal said {why:?}");
        assert!(
            why.contains(then),
            "{asked:?}'s refusal never said what to type: {why}"
        );
        assert!(
            output.stdout.is_empty(),
            "{asked:?}'s refusal said {:?} on stdout",
            said(&output.stdout)
        );
    }
}

#[test]
fn a_subcommand_short_of_its_word_or_given_one_too_many_is_refused() {
    for asked in [
        &[][..],
        &["ready"],
        &["run-again"],
        &["watch", "--from"],
        &["status", "now"],
        &["ride", "now"],
    ] {
        let output = ran(asked);
        assert_eq!(
            output.status.code(),
            Some(64),
            "{asked:?} ended {:?}, saying {}",
            output.status,
            said(&output.stderr)
        );
    }
}

#[test]
fn a_watch_says_its_count_in_its_log_before_it_reaches_git() {
    // A count the net can't keep once stopped it with a line on standard
    // error alone, each minute its unit started it again, and its own log
    // said nothing. Here the watch ends on a repository that isn't there,
    // after its log has the count.
    for (count, first, runs) in [
        ("2", "MERGE_NET_AT_ONCE is 2", "runs 3 VM tests at once"),
        ("6", "runs 6 VM tests at once", "runs 6 VM tests at once"),
    ] {
        let root = std::env::temp_dir().join(format!(
            "merge-net-asked-count-{count}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let output = Command::new(env!("CARGO_BIN_EXE_merge-net"))
            .args(["watch", "--once"])
            .current_dir(std::env::temp_dir())
            .env("MERGE_NET_STATE", &root)
            .env("MERGE_NET_AT_ONCE", count)
            .env("MERGE_NET_REPOSITORY", root.join("no-repository"))
            .stdin(Stdio::null())
            .output()
            .expect("merge-net ran");
        let log = std::fs::read_to_string(root.join("logs/net.log")).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            output.status.code(),
            Some(1),
            "a watch with no repository ended {:?}, saying {}",
            output.status,
            said(&output.stderr)
        );
        let lines: Vec<&str> = log.lines().collect();
        assert!(
            lines.first().is_some_and(|line| line.contains(first)),
            "at {count}, the log doesn't open with {first:?}: {log}"
        );
        assert!(
            lines.iter().any(|line| line.contains(runs)),
            "at {count}, the log never says {runs:?}: {log}"
        );
    }
}
