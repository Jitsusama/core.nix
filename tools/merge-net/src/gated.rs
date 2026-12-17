//! What a changed-checks run that passed at a commit already named as moved,
//! read from nix-offload's record of it, so `needs` at that commit asks
//! for no evaluation of its own.
//!
//! `needs` asks changed-checks which VM tests moved, an evaluation of every
//! check on a builder, and since #3654 most changes pay it. Over the 30
//! hours to 07:50 on 12 November it ran 169 times; 73 were at a commit a
//! gate had passed at too, 52 with the gate started first, a median of 15
//! minutes before, so the answer was already kept. With four sessions
//! asking at once those evaluations queued for eight minutes behind each
//! other, after their gates had passed.
//!
//! A run against an older base than the one asked about names more than
//! moved since that base, never less, so it's read too: it may ask for a VM
//! test the newer base would have spared, but never spares one it needs. A
//! run against a base that isn't the merge base or before it, such as a
//! branch it was stacked on, isn't.
//!
//! A head rebased over a main that moved none of its files has no run of
//! its own, but an earlier commit of the same change does, and `ready`
//! already merges it on that run (`ready::Before::Clean`). At 09:09 on 16
//! November `needs` at #5018, so rebased, evaluated for 534 seconds what
//! its earlier pass had named, so that run is read for it too. So is
//! the run of an earlier head whose second step `ready` lends the head
//! across pages and notes main has moved since, and `needs` then says
//! which head lent it and keeps it as `lender` in its line, which a
//! line no head lent holds no such name in (`ready/writers/lent.rs`).
//!
//! Each `needs` keeps a line in `needs.jsonl` under the net's state folder,
//! `{at, head, seconds, asked, list}`: when, the head, how long it took,
//! whether it read a gate's run (`gate`), an earlier commit's (`earlier`),
//! asked changed-checks (`changed`) or asked nothing (`none`), so the card
//! can say what `needs` costs, and the list of areas its program was
//! built with, as git names it, so `ready` knows what the answer knew
//! (`rules/heard.rs`). Beside them it keeps the tests it named, the
//! areas it asked a VM test be sent through (`there`) and whether
//! `ready` asked it itself (`ready`), so a step `ready` fetched and its
//! writer never read is refused by name (`ready/own/asks.rs`).

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// What a run that passed at the commit printed, from nix-offload's
/// `record` of it: the newest that named what moved for `system` from
/// `base`, or from a base `before` says came before it.
pub fn named(
    record: &str,
    base: &str,
    system: &str,
    before: &dyn Fn(&str) -> bool,
) -> Option<String> {
    record
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["dir"].is_null())
        .filter_map(|line| {
            let printed = line["printed"].as_str()?.to_owned();
            let run: Vec<String> = line["run"]
                .as_array()?
                .iter()
                .filter_map(|word| word.as_str().map(str::to_owned))
                .collect();
            let given = |flag: &str| {
                run.iter()
                    .position(|word| word == flag)
                    .and_then(|at| run.get(at + 1))
            };
            // A run that only kept its base named nothing.
            let named = !run.iter().any(|word| word == "--keep-base");
            let for_system = given("--system").is_none_or(|said| said == system);
            // A run given no base compared with its merge base then, which
            // a commit's merge base only ever moves on from.
            let from = given("--base").is_none_or(|from| from == base || before(from));
            (named && for_system && from).then_some(printed)
        })
        .last()
}

/// What a run that passed already named as moved from `base` for the
/// head, and whose run it was, when the working tree is `clean`, since a
/// run saw only the commit: the head's own `record`, or else the record
/// `earlier` finds of an earlier commit of the same change.
pub fn kept(
    record: &str,
    clean: bool,
    base: &str,
    before: &dyn Fn(&str) -> bool,
    earlier: impl FnOnce() -> Option<String>,
) -> Option<(String, Asked)> {
    if !clean {
        return None;
    }
    if let Some(said) = named(record, base, crate::SYSTEM, before) {
        return Some((said, Asked::Gate));
    }
    named(&earlier()?, base, crate::SYSTEM, before).map(|said| (said, Asked::Earlier))
}

/// The variable `ready` sets for a `needs` it asks itself
/// (`ready/own/asks.rs`): such a `needs` starts no evaluation, and its
/// line says who asked.
pub const ASKED_BY_READY: &str = "MERGE_NET_ASKED_BY_READY";

/// Whether `ready` asked this `needs` itself.
pub fn asked_by_ready() -> bool {
    std::env::var_os(ASKED_BY_READY).is_some_and(|set| set == "1")
}

/// What moved from `base` at the head, and how it was learned: from what
/// a run that passed `kept`, and otherwise by `asking` changed-checks.
/// A `needs` asked `by_ready` never asks changed-checks: that evaluates
/// the tree, with no limit, ahead of a refusal `ready` gives at once
/// (16 minutes on 7 December), so it says so and answers nothing.
pub fn moved(
    kept: Option<(String, Asked)>,
    by_ready: bool,
    asking: impl FnOnce() -> Option<String>,
) -> Result<(Option<String>, Asked), String> {
    match kept {
        Some((said, how)) => Ok((Some(said), how)),
        None if by_ready => Err(
            "ready asked this needs itself, and no run kept here as passed, at the head or \
             at an earlier commit of its change, names what moved: answering takes an \
             evaluation, which a needs asked by ready never starts"
                .to_owned(),
        ),
        None => Ok((asking(), Asked::Changed)),
    }
}

/// How a `needs` learned what moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// From a run that passed at the head.
    Gate,
    /// From a run that passed at an earlier commit of the same change.
    Earlier,
    /// From changed-checks, which evaluated.
    Changed,
    /// It asked nothing, needing no answer.
    Nothing,
}

impl Asked {
    fn said(self) -> &'static str {
        match self {
            Self::Gate => "gate",
            Self::Earlier => "earlier",
            Self::Changed => "changed",
            Self::Nothing => "none",
        }
    }
}

/// The VM tests a `needs` named to run before the merge, which `ready`
/// holds a pass of each against (`ready/passes.rs`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Named {
    /// Those to run whole.
    pub whole: Vec<String>,
    /// Those owed by the subtests that reach what the change touched.
    pub subtests: Vec<String>,
}

/// What a `needs` line says of the answer it keeps.
#[derive(Debug, Default, Clone, Copy)]
pub struct Said<'a> {
    /// The list of areas it was answered from, by git's name for it.
    pub list: Option<&'a str>,
    /// The program that answered, by git's name for what it was built
    /// from (`ready/built.rs`).
    pub by: Option<&'a str>,
    /// The tests it named, or nothing where it was asked of a tree with
    /// edits or against another base than origin's main, whose answer
    /// isn't the head's.
    pub named: Option<&'a Named>,
    /// The areas it asked a VM test be sent through, end to end: a step
    /// no pass is held against.
    pub there: &'a [String],
    /// Whether `ready` asked it itself, so its writer has yet to read
    /// what it answered.
    pub ready: bool,
    /// The head whose run it was read from, where that head lends the
    /// one asked of its second step (`ready/writers/lent.rs`).
    pub lender: Option<&'a str>,
}

/// The line kept for a `needs` on `head` at `at` that took `seconds`,
/// with what it `said`.
pub fn line(at: u64, head: &str, seconds: u64, asked: Asked, said: Said) -> String {
    let mut kept = serde_json::json!({
        "at": at,
        "head": head,
        "seconds": seconds,
        "asked": asked.said(),
        "list": said.list,
        "by": said.by,
        "tests": said.named.map(|named| &named.whole),
        "subtests": said.named.map(|named| &named.subtests),
        "there": said.there,
        "ready": said.ready,
    });
    if let (Some(lender), Some(names)) = (said.lender, kept.as_object_mut()) {
        names.insert("lender".to_owned(), lender.into());
    }
    format!("{kept}\n")
}

/// Keep a `needs` that began at `began`, `named` these tests and asked
/// a VM test be sent through each area of `there`, saying so when it
/// can't be, since its answer stands either way. With how it `asked`
/// goes the head that lent it the run it read, where one did.
pub fn keep(
    head: &str,
    began: u64,
    (asked, lender): (Asked, Option<&str>),
    named: Option<&Named>,
    there: &[String],
) {
    let root = crate::state::State::from_env().root;
    let now = crate::state::now();
    let list = crate::rules::heard::answered_from();
    let by = crate::ready::built::program();
    if list.is_none() {
        eprintln!(
            "merge-net: git gave this build's list of areas no name, so this needs is kept \
             naming no list and speaks for no merge: ask again where git runs"
        );
    }
    let kept = line(
        now,
        head,
        now.saturating_sub(began),
        asked,
        Said {
            list: list.as_deref(),
            by: by.as_deref(),
            named,
            there,
            ready: asked_by_ready(),
            lender,
        },
    );
    if let Err(error) = keep_in(&root, &kept) {
        eprintln!(
            "merge-net: this needs wasn't kept in {}: {error}",
            root.display()
        );
    }
}

/// A `needs` that was asked of a change and still speaks for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heard {
    /// The commit it was asked at.
    pub head: String,
    /// The VM tests it named to run before the merge, or nothing where
    /// its line keeps none this program can hold: another merge-net
    /// answered, or it was asked of a tree with edits or another base.
    pub named: Option<Named>,
}

/// The names `list`, a line's array, holds.
fn names(list: &serde_json::Value) -> Option<Vec<String>> {
    list.as_array().map(|tests| {
        tests
            .iter()
            .filter_map(|test| test.as_str().map(str::to_owned))
            .collect()
    })
}

/// The newest `needs` asked at any of `commits`, by the lines kept in
/// `needs.jsonl`'s text `kept`, whose answer still `speaks` for the
/// change, given the head it was asked at and the list its line names.
/// On 15 November #4653 merged with its gate passed but `needs` never
/// asked, though it moved the laptop's initrd, which needs would have
/// answered with the boot and hibernation tests. Its names are read only
/// from a line the program named `by` answered: round 1 of #8124 found
/// that an older merge-net's answer still spoke once `ready` was asked
/// with main's.
pub fn heard_at(
    kept: &str,
    commits: &[&str],
    by: Option<&str>,
    speaks: &dyn Fn(&str, Option<&str>) -> bool,
) -> Option<Heard> {
    kept.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter_map(|line| {
            let head = line["head"].as_str()?;
            let ours = by.is_some() && line["by"].as_str() == by;
            (commits.contains(&head) && speaks(head, line["list"].as_str())).then(|| Heard {
                head: head.to_owned(),
                named: ours
                    .then(|| {
                        Some(Named {
                            whole: names(&line["tests"])?,
                            subtests: names(&line["subtests"])?,
                        })
                    })
                    .flatten(),
            })
        })
        .last()
}

/// The areas the newest `needs` asked at any of `commits`, by the lines
/// `kept`, asked a VM test be sent through, where `ready` asked that
/// `needs` itself and its answer still `speaks`: a step no pass is held
/// against, which its writer has yet to read. A `needs` he asks by
/// hand keeps a line of its own, which says he read the areas it
/// names: those stay read where `ready` asks again after it, as it
/// does of a line whose names are patterns, so the refusal can't come
/// back each time he does what it tells him.
pub fn unread_at(
    kept: &str,
    commits: &[&str],
    speaks: &dyn Fn(&str, Option<&str>) -> bool,
) -> Vec<String> {
    let lines: Vec<serde_json::Value> = kept
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter(|line: &serde_json::Value| {
            line["head"]
                .as_str()
                .is_some_and(|head| commits.contains(&head) && speaks(head, line["list"].as_str()))
        })
        .collect();
    let Some(newest) = lines.last().filter(|line| line["ready"] == true) else {
        return Vec::new();
    };
    let read: Vec<String> = lines
        .iter()
        .filter(|line| line["ready"] != true)
        .filter_map(|line| names(&line["there"]))
        .flatten()
        .collect();
    let mut there = names(&newest["there"]).unwrap_or_default();
    there.retain(|area| !read.contains(area));
    there
}

/// The steps of [`unread_at`], by what is kept on this machine.
pub fn unread(commits: &[&str], speaks: &dyn Fn(&str, Option<&str>) -> bool) -> Vec<String> {
    let root = crate::state::State::from_env().root;
    // No file kept is no line kept, so nothing unread.
    let kept = fs::read_to_string(root.join("needs.jsonl")).unwrap_or_default();
    unread_at(&kept, commits, speaks)
}

/// The newest `needs` asked at any of `commits` on this machine, with
/// an answer that still `speaks` for the change.
pub fn heard(commits: &[&str], speaks: &dyn Fn(&str, Option<&str>) -> bool) -> Option<Heard> {
    let root = crate::state::State::from_env().root;
    heard_at(
        &fs::read_to_string(root.join("needs.jsonl")).unwrap_or_default(),
        commits,
        crate::ready::built::program().as_deref(),
        speaks,
    )
}

/// Append `line` to `needs.jsonl` in `root`, in one write.
fn keep_in(root: &Path, line: &str) -> io::Result<()> {
    fs::create_dir_all(root)?;
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("needs.jsonl"))?
        .write_all(line.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "bbbb";

    /// Only `aaaa` came before the base.
    fn before(commit: &str) -> bool {
        commit == "aaaa"
    }

    fn run(words: &str, printed: &str) -> String {
        format!("{{\"dir\":null,\"printed\":\"{printed}\",\"run\":[{words}]}}\n")
    }

    #[test]
    fn a_gate_that_passed_at_the_head_says_what_moved() {
        let record = format!(
            "{{\"check\":\"checks.x86_64-linux.b\",\"dir\":null}}\n{}{}",
            run("\"--system\",\"x86_64-linux\"", "changed  vm-a\\n"),
            run("\"--base\",\"aaaa\",\"--name-only\"", "changed  vm-b\\n"),
        );
        assert_eq!(
            named(&record, BASE, "x86_64-linux", &before).as_deref(),
            Some("changed  vm-b\n"),
            "the newest run that named what moved wasn't read"
        );
    }

    #[test]
    fn a_run_that_named_nothing_or_from_elsewhere_says_nothing() {
        let record = [
            run("\"--keep-base\",\"--system\",\"x86_64-linux\"", ""),
            run("\"--system\",\"aarch64-darwin\"", "changed  vm-a\\n"),
            run("\"--base\",\"cccc\",\"--name-only\"", "changed  vm-a\\n"),
        ]
        .concat();
        assert_eq!(
            named(&record, BASE, "x86_64-linux", &before),
            None,
            "a kept base, another system's run or one from a base after the merge base was read"
        );
        assert_eq!(
            named("", BASE, "x86_64-linux", &before),
            None,
            "nothing passed, yet something was read"
        );
    }

    #[test]
    fn a_clean_head_a_gate_passed_at_asks_for_no_evaluation() {
        let record = run("\"--system\",\"x86_64-linux\"", "changed  vm-a\\n");
        let mut asked = 0;
        let at_head = kept(&record, true, BASE, &before, || None);
        let (said, how) = moved(at_head, false, || {
            asked += 1;
            Some("changed  vm-z\n".to_owned())
        })
        .unwrap();
        assert_eq!(
            (said.as_deref(), how, asked),
            (Some("changed  vm-a\n"), Asked::Gate, 0),
            "changed-checks was asked to evaluate what the gate at the head already named"
        );
        let edited = kept(&record, false, BASE, &before, || Some(record.clone()));
        let (said, how) = moved(edited, false, || Some("changed  vm-z\n".to_owned())).unwrap();
        assert_eq!(
            (said.as_deref(), how),
            (Some("changed  vm-z\n"), Asked::Changed),
            "a tree with edits the gate never saw was answered from the gate"
        );
    }

    #[test]
    fn a_rebased_head_is_answered_by_its_change_s_earlier_pass() {
        // On 16 November #5018's gate passed at f8b9be72; rebased over
        // main moving none of its files, needs at the new head had no run
        // of its own and evaluated every check again for nine minutes.
        let earlier = run("\"--system\",\"x86_64-linux\"", "changed  vm-a\\n");
        let mut asked = 0;
        let rebased = kept("", true, BASE, &before, || Some(earlier.clone()));
        let (said, how) = moved(rebased, true, || {
            asked += 1;
            Some("changed  vm-z\n".to_owned())
        })
        .unwrap();
        assert_eq!(
            (said.as_deref(), how, asked),
            (Some("changed  vm-a\n"), Asked::Earlier, 0),
            "a rebased head evaluated what its change's earlier pass already named"
        );
        let none_earlier = kept("", true, BASE, &before, || None);
        assert_eq!(
            moved(none_earlier, false, || Some("changed  vm-z\n".to_owned())),
            Ok((Some("changed  vm-z\n".to_owned()), Asked::Changed)),
            "a head with no pass of its change's wasn't asked of changed-checks"
        );
    }

    #[test]
    fn a_needs_ready_asked_starts_no_evaluation() {
        let mut asked = 0;
        let refused = moved(None, true, || {
            asked += 1;
            None
        });
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("never starts")),
            "a needs ready asked, with no passed run to read, didn't refuse: {refused:?}"
        );
        assert_eq!(asked, 0, "a needs ready asked had changed-checks evaluate");
    }

    #[test]
    fn a_step_ready_s_own_ask_named_is_unread_until_a_newer_line_is_kept() {
        let there = ["nix-offload".to_owned()];
        let step = |ready| Said {
            list: Some("l"),
            there: &there,
            ready,
            ..Said::default()
        };
        let any = |_: &str, _: Option<&str>| true;
        let by_ready = line(10, "h1", 1, Asked::Gate, step(true));
        assert_eq!(
            unread_at(&by_ready, &["h1"], &any),
            ["nix-offload"],
            "the step ready's own ask named isn't read as unread"
        );
        assert!(
            unread_at(&by_ready, &["h2"], &any).is_empty(),
            "a step named at another commit was read as this one's"
        );
        assert!(
            unread_at(&by_ready, &["h1"], &|_, _| false).is_empty(),
            "a step was read from a line that no longer speaks"
        );
        let by_hand = [by_ready, line(20, "h1", 1, Asked::Gate, step(false))].concat();
        assert!(
            unread_at(&by_hand, &["h1"], &any).is_empty(),
            "a step stays unread once its writer asked needs by hand"
        );
        // Ready asks again after him, as it does of names that are
        // patterns: what he read stays read, and only a step named
        // since is his to read.
        let again = [by_hand, line(30, "h1", 1, Asked::Gate, step(true))].concat();
        assert!(
            unread_at(&again, &["h1"], &any).is_empty(),
            "a step its writer read by hand came back unread once ready asked again"
        );
        let more = ["nix-offload".to_owned(), "lenders".to_owned()];
        let wider = Said {
            list: Some("l"),
            there: &more,
            ready: true,
            ..Said::default()
        };
        let wider = [again, line(40, "h1", 1, Asked::Gate, wider)].concat();
        assert_eq!(
            unread_at(&wider, &["h1"], &any),
            ["lenders"],
            "a step named since he read the first isn't the one left unread"
        );
        // A line ready asked that names no step, and one kept before
        // lines said either.
        let stepless = line(10, "h1", 1, Asked::Gate, Said::default());
        let older = "{\"asked\":\"gate\",\"at\":5,\"head\":\"h1\",\"list\":\"l\"}\n";
        assert!(
            unread_at(&stepless, &["h1"], &any).is_empty()
                && unread_at(older, &["h1"], &any).is_empty(),
            "a line that names no step was read as naming one"
        );
    }

    #[test]
    fn only_a_needs_asked_at_one_of_the_commits_counts() {
        let kept = [
            line(10, "h1", 3, Asked::Gate, Said::default()),
            "not a line\n".to_owned(),
            line(20, "h2", 0, Asked::Nothing, from("old")),
            line(30, "h2", 0, Asked::Nothing, from("new")),
        ]
        .concat();
        let asked_at =
            |kept: &str, commits: &[&str], speaks: &dyn Fn(&str, Option<&str>) -> bool| {
                heard_at(kept, commits, None, speaks).is_some()
            };
        let any = |_: &str, _: Option<&str>| true;
        assert!(
            asked_at(&kept, &["h9", "h2"], &any),
            "a needs asked at the change's earlier commit wasn't seen"
        );
        assert!(
            !asked_at(&kept, &["h3"], &any),
            "a change needs was never asked of was taken as asked"
        );
        assert!(
            !asked_at("", &["h1"], &any),
            "no needs was kept, yet one was seen"
        );
        // Each line is held by the list it names: asked again with a
        // newer build, the later line speaks where the first doesn't.
        let named = |list: &'static str| move |_: &str, named: Option<&str>| named == Some(list);
        assert!(
            asked_at(&kept, &["h2"], &named("new")),
            "a needs asked again from a newer list wasn't heard"
        );
        assert!(
            !asked_at(&kept, &["h2"], &named("newest")),
            "a needs was heard though no line of it speaks"
        );
        assert!(
            !asked_at(&kept, &["h1"], &|_, named| named.is_some()),
            "a line naming no list was read as naming one"
        );
    }

    /// What a line answered from `list` says, by no program, of no test.
    fn from(list: &str) -> Said<'_> {
        Said {
            list: Some(list),
            ..Said::default()
        }
    }

    #[test]
    fn the_newest_needs_that_speaks_says_which_tests_it_named() {
        let tests = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        let named = Named {
            whole: tests(&["vm-a", "vm-b"]),
            subtests: tests(&["vm-c"]),
        };
        let none = Named::default();
        let by = |program: &'static str, named: &'static Named| Said {
            list: Some("l"),
            by: Some(program),
            named: Some(named),
            ..Said::default()
        };
        let named: &'static Named = Box::leak(Box::new(named));
        let none: &'static Named = Box::leak(Box::new(none));
        let kept = [
            // From a merge-net that kept no names.
            "{\"asked\":\"gate\",\"at\":5,\"head\":\"h0\",\"list\":\"l\",\"seconds\":1}\n"
                .to_owned(),
            line(10, "h1", 3, Asked::Gate, by("us", named)),
            line(20, "h1", 3, Asked::Gate, by("us", none)),
            line(
                30,
                "h2",
                3,
                Asked::Gate,
                Said {
                    list: Some("other"),
                    ..by("us", named)
                },
            ),
            // Answered by another build, and asked of a tree with edits.
            line(40, "h3", 3, Asked::Gate, by("them", none)),
            line(
                50,
                "h4",
                3,
                Asked::Gate,
                Said {
                    named: None,
                    ..by("us", none)
                },
            ),
        ]
        .concat();
        let speaks = |_: &str, list: Option<&str>| list == Some("l");
        let heard = |kept: &str, commits: &[&str]| heard_at(kept, commits, Some("us"), &speaks);
        assert_eq!(
            heard(&kept, &["h1", "h2"]),
            Some(Heard {
                head: "h1".to_owned(),
                named: Some(Named::default()),
            }),
            "the newest needs that speaks wasn't the one heard"
        );
        assert_eq!(
            heard(
                &kept[..kept.find("{\"asked\":\"gate\",\"at\":20").unwrap_or(0)],
                &["h1"]
            )
            .and_then(|heard| heard.named),
            Some(named.clone()),
            "the tests a needs named weren't read back from its line"
        );
        for (head, why) in [
            ("h0", "a line that kept no names"),
            ("h3", "another build's answer"),
            ("h4", "an answer of a tree with edits"),
        ] {
            assert_eq!(
                heard(&kept, &[head]),
                Some(Heard {
                    head: head.to_owned(),
                    named: None,
                }),
                "{why} was read as naming tests this program holds"
            );
        }
        assert_eq!(
            heard_at(&kept, &["h1"], None, &speaks).and_then(|heard| heard.named),
            None,
            "a program git gave no name read a line as its own"
        );
    }

    #[test]
    fn each_needs_is_kept_with_how_long_it_took() {
        let root = std::env::temp_dir().join(format!("merge-net-needs-{}", std::process::id()));
        let named = Named {
            whole: vec!["vm-a".to_owned()],
            subtests: vec!["vm-b".to_owned()],
        };
        let there = ["nix-offload".to_owned()];
        let first = Said {
            list: Some("abc"),
            by: Some("def"),
            named: Some(&named),
            there: &there,
            ready: true,
            lender: None,
        };
        let lent = Said {
            lender: Some("h0"),
            ..Said::default()
        };
        keep_in(&root, &line(10, "h1", 3, Asked::Gate, first)).expect("the first wasn't kept");
        keep_in(&root, &line(20, "h2", 480, Asked::Changed, Said::default()))
            .expect("the second wasn't kept");
        keep_in(&root, &line(30, "h3", 1, Asked::Earlier, lent)).expect("the third wasn't kept");
        let kept = fs::read_to_string(root.join("needs.jsonl")).expect("nothing was kept");
        fs::remove_dir_all(&root).expect("the folder wasn't cleared");
        assert_eq!(
            kept,
            "{\"asked\":\"gate\",\"at\":10,\"by\":\"def\",\"head\":\"h1\",\"list\":\"abc\",\
             \"ready\":true,\"seconds\":3,\"subtests\":[\"vm-b\"],\"tests\":[\"vm-a\"],\
             \"there\":[\"nix-offload\"]}\n\
             {\"asked\":\"changed\",\"at\":20,\"by\":null,\"head\":\"h2\",\"list\":null,\
             \"ready\":false,\"seconds\":480,\"subtests\":null,\"tests\":null,\"there\":[]}\n\
             {\"asked\":\"earlier\",\"at\":30,\"by\":null,\"head\":\"h3\",\"lender\":\"h0\",\
             \"list\":null,\"ready\":false,\"seconds\":1,\"subtests\":null,\"tests\":null,\
             \"there\":[]}\n",
            "a needs wasn't kept a line after the last, or one read from a head that \
             lent it didn't keep that head, or one no head lent kept a lender"
        );
    }
}
