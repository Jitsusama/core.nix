//! What merge-net and each of its subcommands say they are, take and end
//! with, as `--help` shows it (docs/commands.md), and what it was asked,
//! read from the words before any of it runs, so a word asked wrongly is
//! refused before git or the net's state is touched.

use std::path::PathBuf;

use terminal_kit::{Exit, Failure, Help, flags};

/// The base `needs` compares with unless `--base` names another.
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

/// The flags every command takes, which the kit takes before these words
/// reach a subcommand: one left in the words of a subcommand that takes
/// none was mistyped, and the nearest of these is what was meant.
const SHARED: [&str; 5] = ["--help", "--version", "--json", "--format", "--color"];

/// What it was asked to do.
pub enum Asked {
    /// Follow a branch of origin, a round at a time.
    Watch {
        from: Option<String>,
        branch: String,
        once: bool,
        follow: Option<PathBuf>,
    },
    /// Say whether the change runs VM tests before it merges, or, asked
    /// what it has `touched`, only the VM tests whose area or files it
    /// touches, which takes no evaluation.
    Needs { base: String, touched: bool },
    /// Say whether a commit may merge.
    Ready { commit: String },
    /// Say where the net is.
    Status,
    /// Run changed-checks again at a commit, as `ready` starts it.
    RunAgain { commit: String },
    /// Write that a his-side reader has read a commit, with the id of
    /// the message that says so (`ready/pull/his_side.rs`).
    Read {
        commit: String,
        id: String,
        no: bool,
    },
    /// Write a reader's yes on a commit by carrying it from the commit
    /// it was written on, where the listed files the head moves are
    /// as they were read (`ready/pull/his_side/carry.rs`).
    Carry {
        commit: String,
        id: String,
        from: String,
    },
}

/// merge-net's help, with each subcommand's under it.
pub fn help() -> Help {
    Help::new(
        "merge-net",
        "the net under main: runs the checks each merge moved, and says one that breaks",
    )
    .example(
        "merge-net needs",
        "says whether this change runs VM tests before it merges",
    )
    .example(
        "merge-net ready $(git rev-parse HEAD)",
        "says whether this head may merge, or what to run first",
    )
    .example("merge-net status", "says where the net is")
    .exit(
        Exit::Failed,
        "not so, or it couldn't find out; stderr says which",
    )
    .subcommand(watch())
    .subcommand(needs())
    .subcommand(ready())
    .subcommand(status())
    .subcommand(run_again())
    .subcommand(his_side_read())
}

fn watch() -> Help {
    Help::new(
        "watch",
        "follows origin's main, running what each merge moved",
    )
    .example(
        "merge-net watch --follow ~/.nix-profile/bin/merge-net",
        "as its unit runs it, ending once another build is installed there",
    )
    .example("merge-net watch --once", "runs one round, then ends")
    .option(
        "--from COMMIT",
        "starts at COMMIT when nothing has passed yet",
    )
    .option(
        "--branch NAME",
        "follows NAME rather than main, listing tests there",
    )
    .option("--once", "runs one round and ends")
    .option(
        "--follow PATH",
        "ends after its round once PATH is another merge-net",
    )
    .exit(
        Exit::Failed,
        "a round with --once failed, or the net couldn't start",
    )
}

fn needs() -> Help {
    Help::new(
        "needs",
        "says whether this change runs VM tests before it merges, and which",
    )
    .example("merge-net needs", "against origin's main")
    .example("merge-net needs --base origin/next", "against another base")
    .example(
        "merge-net needs --touched",
        "while a gate runs: the VM tests the change touches, at once",
    )
    .option(
        "--touched",
        "where no gate has passed at the head, names each VM test whose area or files the \
         change touches, moved from main or not, and evaluates nothing",
    )
    .option(
        "--base REF",
        "compares with REF's merge base; origin's main unless named",
    )
    .exit(Exit::Failed, "it couldn't find out; stderr says why")
}

fn ready() -> Help {
    Help::new(
        "ready",
        "says whether COMMIT may merge, or what to run first",
    )
    .example(
        "merge-net ready $(git rev-parse HEAD)",
        "asked before the head merges",
    )
    .argument("COMMIT", "the head about to merge")
    .exit(
        Exit::Failed,
        "it may not merge yet, or already has; stderr says which, and what it did here",
    )
}

fn status() -> Help {
    Help::new("status", "says where the net is: its heads, holds and runs")
        .example("merge-net status", "what it's running and what it holds")
}

fn run_again() -> Help {
    Help::new(
        "run-again",
        "runs changed-checks again at COMMIT, as ready starts it in a tree",
    )
    .example(
        "merge-net run-again $(git rev-parse HEAD)",
        "what ready runs when main moved under a pass",
    )
    .argument("COMMIT", "the head whose pass went stale")
    .exit(Exit::Failed, "changed-checks failed at COMMIT")
}

fn his_side_read() -> Help {
    Help::new(
        "his-side-read",
        "writes that a his-side reader has read SHA",
    )
    .example(
        "merge-net his-side-read $(git rev-parse HEAD) 2f95756a",
        "once the head is read, with the id of the message that says so",
    )
    .argument("SHA", "the commit read, by its forty hex digits")
    .argument("ID", "the id of the reader's message, kept in the status")
    .option("--no", "writes the reader's no, taking back a yes on SHA")
    .option(
        "--carried OLD",
        "carries the yes OLD bears to SHA, a head made again whose listed files are as read",
    )
    .exit(Exit::Failed, "the status wasn't written; stderr says why")
}

/// What the words after `his-side-read` name: the commit read, whole,
/// and the id of the message that says so. A commit named short of its
/// forty digits is refused, since a status is written on a whole name
/// and `ready` reads it there.
fn reading(words: &[&str]) -> Result<Asked, Failure> {
    let sub = "his-side-read";
    let no = words.contains(&"--no");
    let carried = words.iter().position(|word| *word == "--carried");
    let old = carried.and_then(|at| words.get(at + 1).copied());
    let kept = words.iter().copied().enumerate().filter(|(at, word)| {
        *word != "--no" && carried.is_none_or(|carried| *at != carried && *at != carried + 1)
    });
    let words: Vec<&str> = kept.map(|(_, word)| word).collect();
    if let Some(flag) = words.iter().find(|word| word.starts_with('-')) {
        let known = [SHARED.as_slice(), ["--no", "--carried"].as_slice()].concat();
        return Err(unknown(flag, &known, sub));
    }
    let [commit, id] = words.as_slice() else {
        let needs = "his-side-read needs two words: the SHA read and the ID of the message";
        return Err(short_of(needs, sub));
    };
    let hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'a'..=b'f');
    if commit.len() != 40 || !commit.bytes().all(hex) {
        let needs = "his-side-read needs SHA whole, as its forty hex digits in small letters";
        return Err(short_of(needs, sub));
    }
    if id.is_empty() || id.chars().count() > 140 {
        let needs = "his-side-read needs an ID of 1 to 140 characters";
        return Err(short_of(needs, sub));
    }
    let (commit, id) = ((*commit).to_owned(), (*id).to_owned());
    if carried.is_none() {
        return Ok(Asked::Read { commit, id, no });
    }
    // A status says its id and the commit it was carried from, and
    // GitHub keeps so many characters of it and no more.
    let within = crate::ready::pull::his_side::carry::id_within();
    let old = old.filter(|old| old.len() == 40 && old.bytes().all(hex));
    let needs = match old {
        _ if no => "his-side-read carries a yes alone, so --carried goes with no --no",
        Some(_) if id.chars().count() > within => {
            "his-side-read --carried needs an ID short enough to be kept with OLD's name"
        }
        Some(old) => {
            let from = old.to_owned();
            return Ok(Asked::Carry { commit, id, from });
        }
        None => "--carried needs OLD whole, as its forty hex digits in small letters",
    };
    Err(short_of(needs, sub))
}

/// What the words after `needs` ask: the base to compare with, and
/// whether only what the change touched is asked.
fn needing(rest: &[&str]) -> Result<Asked, Failure> {
    let touched = rest.contains(&"--touched");
    let rest: Vec<&str> = rest
        .iter()
        .copied()
        .filter(|word| *word != "--touched")
        .collect();
    let base = match rest.as_slice() {
        [] => ORIGIN_MAIN,
        ["--base", base] => base,
        ["--base"] => return Err(short_of("--base needs a ref", "needs")),
        [word, ..] => return Err(unknown(word, &["--base", "--touched"], "needs")),
    };
    Ok(Asked::Needs {
        base: base.to_owned(),
        touched,
    })
}

/// What the words, past the kit's own flags, ask it to do.
///
/// # Errors
///
/// Asked wrongly, 64: no subcommand, a flag it doesn't take, a flag short
/// of its value, or a subcommand short of its word.
pub fn asked(words: &[String]) -> Result<Asked, Failure> {
    let Some((first, rest)) = words.split_first() else {
        return Err(Failure::new(Exit::Usage, "merge-net needs a subcommand")
            .because("watch, needs, ready, status, run-again or his-side-read")
            .try_this("merge-net --help"));
    };
    let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
    match first.as_str() {
        "watch" => watching(&rest),
        "needs" => needing(&rest),
        "ready" => commit(&rest, "ready").map(|commit| Asked::Ready { commit }),
        "run-again" => commit(&rest, "run-again").map(|commit| Asked::RunAgain { commit }),
        "his-side-read" => reading(&rest),
        // The kit refuses a word a subcommand with no arguments doesn't
        // take, so only a flag reaches here.
        "status" => match rest.as_slice() {
            [] => Ok(Asked::Status),
            [word, ..] => Err(unknown(word, &SHARED, "status")),
        },
        // The kit refuses a word no subcommand answers to before this.
        other => {
            Err(flags::unknown("command", other, &help().command_names())
                .try_this("merge-net --help"))
        }
    }
}

/// What `watch` was asked to follow, from the words after it.
fn watching(words: &[&str]) -> Result<Asked, Failure> {
    let (mut from, mut branch, mut once, mut follow) = (None, "main".to_owned(), false, None);
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let mut value = |what: &str| {
            words
                .next()
                .map(|value| (*value).to_owned())
                .ok_or_else(|| short_of(&format!("{word} needs {what}"), "watch"))
        };
        match *word {
            "--from" => from = Some(value("a commit")?),
            "--branch" => branch = value("a name")?,
            "--follow" => follow = Some(PathBuf::from(value("a path")?)),
            "--once" => once = true,
            other => {
                return Err(unknown(
                    other,
                    &["--from", "--branch", "--once", "--follow"],
                    "watch",
                ));
            }
        }
    }
    Ok(Asked::Watch {
        from,
        branch,
        once,
        follow,
    })
}

/// The one commit a subcommand is asked about.
fn commit(words: &[&str], sub: &str) -> Result<String, Failure> {
    match words {
        [commit] if !commit.starts_with('-') => Ok((*commit).to_owned()),
        [] => Err(short_of(&format!("{sub} needs the COMMIT to judge"), sub)),
        [word, ..] => Err(unknown(word, &SHARED, sub)),
    }
}

fn short_of(what: &str, sub: &str) -> Failure {
    Failure::new(Exit::Usage, what).try_this(format!("merge-net {sub} --help"))
}

fn unknown(word: &str, known: &[&str], sub: &str) -> Failure {
    flags::unknown("option", word, known).try_this(format!("merge-net {sub} --help"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking(words: &[&str]) -> Asked {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        let Ok(asked) = asked(&words) else {
            panic!("{words:?} was refused, though a caller asks it so");
        };
        asked
    }

    /// Whether `his-side-read` refuses the `words` after it.
    fn refused(words: &[&str]) -> bool {
        let words: Vec<String> = std::iter::once(&"his-side-read")
            .chain(words)
            .map(|word| (*word).to_owned())
            .collect();
        asked(&words).is_err()
    }

    /// The words the net's unit, the merge gate and ready's rerun ask with
    /// today, which each must keep taking as they are.
    #[test]
    fn every_callers_words_are_taken_as_they_were() {
        let watched = asking(&["watch", "--follow", "/profile/bin/merge-net"]);
        assert!(
            matches!(&watched, Asked::Watch { from: None, branch, once: false, follow: Some(path) }
                if branch == "main" && path == &PathBuf::from("/profile/bin/merge-net")),
            "the unit's watch --follow PATH wasn't taken as following main from PATH"
        );
        let once = asking(&["watch", "--once", "--from", "c1", "--branch", "next"]);
        assert!(
            matches!(&once, Asked::Watch { from: Some(from), branch, once: true, follow: None }
                if from == "c1" && branch == "next"),
            "watch --once --from c1 --branch next lost one of its words"
        );
        assert!(
            matches!(asking(&["needs"]),
                Asked::Needs { base, touched: false } if base == ORIGIN_MAIN),
            "a bare needs didn't compare with origin's main, evaluating where it must"
        );
        assert!(
            matches!(asking(&["needs", "--base", "r1"]),
                Asked::Needs { base, touched: false } if base == "r1"),
            "needs --base r1 didn't compare with r1"
        );
        assert!(
            matches!(asking(&["needs", "--touched"]),
                Asked::Needs { base, touched: true } if base == ORIGIN_MAIN),
            "needs --touched didn't ask what the change touched against origin's main"
        );
        assert!(
            matches!(asking(&["needs", "--base", "r1", "--touched"]),
                Asked::Needs { base, touched: true } if base == "r1"),
            "needs --base r1 --touched lost one of its words"
        );
        assert!(
            matches!(asking(&["ready", "abc123"]),
                Asked::Ready { commit } if commit == "abc123"),
            "ready COMMIT didn't judge COMMIT"
        );
        assert!(
            matches!(asking(&["run-again", "c1"]), Asked::RunAgain { commit } if commit == "c1"),
            "run-again COMMIT, as ready starts it, didn't run COMMIT"
        );
        assert!(
            matches!(asking(&["status"]), Asked::Status),
            "status wasn't taken"
        );
    }

    /// A reader's yes is written on a commit named whole and no other,
    /// since `ready` reads the status by that name.
    #[test]
    fn a_read_is_taken_only_of_a_commit_named_whole_with_its_messages_id() {
        let whole = "0123456789abcdef0123456789abcdef01234567";
        assert!(
            matches!(asking(&["his-side-read", whole, "2f95756a"]),
                Asked::Read { commit, id, no: false } if commit == whole && id == "2f95756a"),
            "his-side-read SHA ID didn't take the commit and the id as they were given"
        );
        assert!(
            matches!(asking(&["his-side-read", whole, "--no", "2f95756a"]),
                Asked::Read { commit, id, no: true } if commit == whole && id == "2f95756a"),
            "his-side-read SHA ID --no didn't take the reader's no with the commit and id"
        );
        let (capitals, long) = (whole.to_uppercase(), "i".repeat(141));
        let rows: [&[&str]; 8] = [
            &[],
            &[whole],
            &[&whole[..39], "2f95756a"],
            &[capitals.as_str(), "2f95756a"],
            &[whole, ""],
            &[whole, long.as_str()],
            &[whole, "2f95756a", "more"],
            &[whole, "2f95756a", "--yes"],
        ];
        assert_eq!(
            rows.map(refused),
            [true; 8],
            "his-side-read took no commit, no id, a commit short of forty hex digits or in \
             capitals, an empty id, one past 140 characters, a third word or an option it \
             doesn't know"
        );
    }

    /// A carry names the commit the yes comes from, whole, since its
    /// status is read there; it writes a yes alone; and its id is
    /// short enough for GitHub to keep with that commit's name.
    #[test]
    fn a_carry_is_taken_only_with_the_commit_its_yes_comes_from_named_whole() {
        let new = "0123456789abcdef0123456789abcdef01234567";
        let old = "89abcdef0123456789abcdef0123456789abcdef";
        let (kept, long) = ("i".repeat(85), "i".repeat(86));
        let carry = asking(&["his-side-read", new, "--carried", old, kept.as_str()]);
        assert!(
            matches!(&carry, Asked::Carry { commit, id, from }
                if commit == new && *id == kept && from == old),
            "his-side-read SHA --carried OLD ID didn't take the two commits and an id GitHub \
             keeps whole beside OLD's name"
        );
        let capitals = old.to_uppercase();
        let rows: [&[&str]; 7] = [
            &[new, "2f95756a", "--carried"],
            &[new, "2f95756a", "--carried", &old[..39]],
            &[new, "2f95756a", "--carried", capitals.as_str()],
            &[new, "2f95756a", "--carried", old, "--no"],
            &[new, long.as_str(), "--carried", old],
            &[new, "--carried", old],
            &[new, "2f95756a", "--carried", old, "more"],
        ];
        assert_eq!(
            rows.map(refused),
            [true; 7],
            "his-side-read --carried took no commit to carry from, one short of forty hex \
             digits or in capitals, a no, an id GitHub would cut, no id or a third word"
        );
    }
}
