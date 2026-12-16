//! Cases of a provider's list laid against a node's book: the machine
//! the list has and the book lacks, the one the book holds and the
//! list lacks, and how each is read, said, kept and told.

use super::*;

/// The time every case reads at.
fn now() -> jiff::Timestamp {
    "2026-12-16T12:00:00Z".parse().expect("a time")
}

/// `hours` before [`now`], as a record keeps a time.
fn ago(hours: i64) -> String {
    (now() - jiff::SignedDuration::from_hours(hours)).to_string()
}

/// A machine a program lists, running where `runs`.
fn rented(machine: &str, runs: bool) -> Rented {
    Rented {
        machine: machine.to_owned(),
        runs,
        asker: None,
    }
}

/// A book that made `made`, names `declared` for agents and lists
/// `listed`, each as the node holds it.
fn names(made: &[&str], declared: &[&str], listed: &[(&str, Linked)]) -> Names {
    let owned = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
    Names {
        made: owned(made),
        declared: owned(declared),
        listed: listed
            .iter()
            .map(|&(name, held)| (name.to_owned(), held))
            .collect(),
    }
}

/// The machines of `strays`, by name.
fn machines(strays: &[Stray]) -> Vec<&str> {
    strays.iter().map(|stray| stray.machine.as_str()).collect()
}

// The case that cost fourteen hours: a machine a hand outside the node
// started runs at its provider, and nothing the node keeps names it.
// Beside it, a machine the node holds as running that the provider no
// longer lists at all.
#[test]
fn a_machine_the_list_has_and_the_book_lacks_is_on_no_list_and_one_the_book_holds_alone_is_not_running()
 {
    let list = [rented("kestrel", true), rented("osprey", true)];
    let book = names(
        &["kestrel", "skiff"],
        &[],
        &[("kestrel", Linked::Running), ("skiff", Linked::Running)],
    );
    let found = compare(&list, &book, None, now());
    assert_eq!(
        machines(&found.running_on_no_list),
        ["osprey"],
        "the machine only the provider knows runs on no list: {found:?}"
    );
    assert_eq!(
        found.listed_not_running,
        ["skiff"],
        "the machine only the book holds as running isn't: {found:?}"
    );
    assert_eq!(
        (found.provider_running, found.book_running),
        (2, 2),
        "two run at the provider, and the book names two as running: {found:?}"
    );
    assert!(
        found.running_unlinked.is_empty() && found.stopped_on_no_list.is_empty(),
        "kestrel, which both hold as running, is said nowhere: {found:?}"
    );
    assert!(found.differs(), "and that is worth a line of its own");
}

// Each list of the book counts: a machine a make holds, one named for
// agents and one the node only lists are each on a list, so none of
// them is said as on none.
#[test]
fn a_machine_any_one_list_names_is_on_a_list() {
    let list = [
        rented("kestrel", true),
        rented("osprey", true),
        rented("skiff", true),
    ];
    let book = names(&["kestrel"], &["osprey"], &[("skiff", Linked::Running)]);
    let found = compare(&list, &book, None, now());
    assert!(
        found.running_on_no_list.is_empty(),
        "made, named for agents or listed, each is on a list: {found:?}"
    );
    assert_eq!(
        found.running_unlinked,
        ["kestrel", "osprey"],
        "but the two the node lists no link with run unlinked: {found:?}"
    );
}

// A machine that runs and that the node holds stopped, or out of
// reach, is paid for and takes no work, though a list names it; a
// stopped one on no list rents only its disks, and is said apart.
#[test]
fn a_running_machine_the_node_holds_stopped_is_unlinked_and_a_stopped_one_on_no_list_is_said_apart()
{
    let list = [
        rented("kestrel", true),
        rented("osprey", true),
        rented("skiff", false),
        rented("tern", false),
    ];
    let book = names(
        &[],
        &[],
        &[
            ("kestrel", Linked::Stopped),
            ("osprey", Linked::Unreachable),
            ("tern", Linked::Stopped),
        ],
    );
    let found = compare(&list, &book, None, now());
    assert_eq!(
        found.running_unlinked,
        ["kestrel", "osprey"],
        "each runs where the node holds it otherwise: {found:?}"
    );
    assert_eq!(
        found.stopped_on_no_list,
        ["skiff"],
        "the stopped one no list names: {found:?}"
    );
    assert!(
        found.running_on_no_list.is_empty() && found.listed_not_running.is_empty(),
        "tern, stopped on both sides, is said nowhere: {found:?}"
    );
    assert_eq!(
        (found.provider_running, found.book_running),
        (2, 0),
        "two run at the provider and the book names none as running: {found:?}"
    );
}

// A machine the node holds as running that its provider lists as
// stopped isn't running, and one the node lists that no provider rents
// and no make holds, as the person's own, is no provider's to say
// anything of.
#[test]
fn a_machine_held_as_running_that_the_list_says_stopped_is_not_running_and_the_persons_own_is_left_out()
 {
    let list = [rented("kestrel", false)];
    let book = names(
        &[],
        &[],
        &[("kestrel", Linked::Running), ("tern", Linked::Running)],
    );
    let found = compare(&list, &book, None, now());
    assert_eq!(
        found.listed_not_running,
        ["kestrel"],
        "the node holds as running what its provider stopped: {found:?}"
    );
    assert_eq!(
        found.book_running, 1,
        "tern, which no provider rents, isn't counted: {found:?}"
    );
}

// The time a machine was first read on no list is kept from read to
// read, so a finding can wait on two hours of it; one that left the
// list and came back starts again.
#[test]
fn a_machine_still_on_no_list_keeps_when_it_was_first_read_so() {
    let before = Unlisted {
        running_on_no_list: vec![Stray {
            machine: "osprey".to_owned(),
            since: ago(3),
            asker: None,
        }],
        ..Unlisted::default()
    };
    let list = [rented("osprey", true), rented("skiff", true)];
    let found = compare(&list, &Names::default(), Some(&before), now());
    let since: Vec<(&str, &str)> = found
        .running_on_no_list
        .iter()
        .map(|stray| (stray.machine.as_str(), stray.since.as_str()))
        .collect();
    assert_eq!(
        since,
        [
            ("osprey", ago(3).as_str()),
            ("skiff", now().to_string().as_str())
        ],
        "osprey since three hours ago, skiff since this read"
    );
}

// The hour's line, in the words it was asked in: the counts, then each
// kind with its machines, the asker and the time beside one on no
// list.
#[test]
fn the_sentence_says_the_counts_and_each_kind_with_its_machines() {
    let found = Unlisted {
        at: now().to_string(),
        provider_running: 3,
        book_running: 2,
        running_on_no_list: vec![Stray {
            machine: "osprey".to_owned(),
            since: ago(1),
            asker: Some("pur3w9".to_owned()),
        }],
        running_unlinked: vec!["kestrel".to_owned()],
        stopped_on_no_list: vec!["skiff".to_owned()],
        listed_not_running: vec!["tern".to_owned()],
    };
    assert_eq!(
        said(&found, now()),
        "the provider reads 3 running, the book names 2; \
         running on no list: osprey (asked by pur3w9, since 11:00Z); \
         running but not linked: kestrel; stopped on no list: skiff; \
         listed but not running: tern",
        "each kind is named with its machines"
    );
    let agreed = Unlisted {
        at: now().to_string(),
        provider_running: 2,
        book_running: 2,
        ..Unlisted::default()
    };
    assert_eq!(
        said(&agreed, now()),
        "the provider reads 2 running, the book names 2",
        "where they agree only the counts are said"
    );
    assert!(!agreed.differs(), "and that is worth no line of its own");
}

// A machine its provider names no asker for is nobody's the node can
// name: said so in the hour's line and in its finding, never passed
// over as though the asker were only left out.
#[test]
fn a_machine_its_provider_names_no_asker_for_is_said_so() {
    let found = Unlisted {
        at: now().to_string(),
        provider_running: 2,
        running_on_no_list: vec![
            Stray {
                machine: "osprey".to_owned(),
                since: ago(3),
                asker: None,
            },
            Stray {
                machine: "skiff".to_owned(),
                since: ago(3),
                asker: Some("pur3w9".to_owned()),
            },
        ],
        ..Unlisted::default()
    };
    assert_eq!(
        said(&found, now()),
        "the provider reads 2 running, the book names 0; running on no list: \
         osprey (no asker said, since 09:00Z), skiff (asked by pur3w9, since 09:00Z)",
        "the one of no asker says so beside the one of an asker"
    );
    let due = findings(&found, "home", now());
    assert!(
        due[0].said.starts_with(
            "osprey runs at its provider, which names no asker for it, and is on no list \
             of the home realm's node, read so each hour since 09:00Z:"
        ),
        "the finding says no asker is named: {}",
        due[0].said
    );
    assert!(
        due[1]
            .said
            .starts_with("skiff runs at its provider, asked for by pur3w9, and is on no"),
        "and the one of an asker reads as it did: {}",
        due[1].said
    );
}

// A read missed, as a unit resting on battery misses them, leaves what
// was found standing: said then as of when it was read, never as now.
#[test]
fn what_was_found_longer_ago_than_an_hour_and_a_half_is_said_as_of_when_it_was_read() {
    let found = Unlisted {
        at: ago(2),
        provider_running: 1,
        book_running: 1,
        ..Unlisted::default()
    };
    assert!(found.old(now()), "two hours is old");
    assert_eq!(
        said(&found, now()),
        "the provider's list was last read at 10:00Z, when it read 1 running, the book names 1",
        "an old read says when it was read"
    );
    let fresh = Unlisted {
        at: ago(1),
        ..found
    };
    assert!(!fresh.old(now()), "an hour isn't old");
}

// A sentence names a handful and counts the rest, so fifty stopped
// machines on no list don't make the hour's line unread.
#[test]
fn a_sentence_names_four_of_a_kind_and_counts_the_rest() {
    let found = Unlisted {
        at: now().to_string(),
        stopped_on_no_list: (1..=6).map(|at| format!("tern{at}")).collect(),
        ..Unlisted::default()
    };
    assert_eq!(
        said(&found, now()),
        "the provider reads 0 running, the book names 0; \
         stopped on no list: tern1, tern2, tern3, tern4, 2 more",
        "four named, two counted"
    );
}

// Two hours on no list is a finding, told once by whoever sends it; an
// hour is not yet one, since a machine being made is on no list for a
// moment by the nature of making it.
#[test]
fn a_machine_on_no_list_for_two_hours_is_a_finding_and_one_for_an_hour_is_not() {
    let found = Unlisted {
        at: now().to_string(),
        running_on_no_list: vec![
            Stray {
                machine: "osprey".to_owned(),
                since: ago(2),
                asker: Some("pur3w9".to_owned()),
            },
            Stray {
                machine: "skiff".to_owned(),
                since: ago(1),
                asker: None,
            },
        ],
        ..Unlisted::default()
    };
    let due = findings(&found, "home", now());
    assert_eq!(
        due.iter()
            .map(|one| one.machine.as_str())
            .collect::<Vec<_>>(),
        ["osprey"],
        "only the one two hours on no list: {due:?}"
    );
    assert!(
        due[0].said.starts_with(
            "osprey runs at its provider, asked for by pur3w9, and is on no list of the \
             home realm's node, read so each hour since 10:00Z:"
        ),
        "the finding names the machine, its asker, the realm and since when: {}",
        due[0].said
    );
    assert!(
        due[0].said.contains("Nothing stops it by this"),
        "and says it stops nothing: {}",
        due[0].said
    );
}

// A provider lists every machine under its name's opening, and some do
// another's work: a hand made them for it and the node was never to
// give them any. So the finding says a machine takes no work of this
// node's, which is all the node can know, never that it takes none.
#[test]
fn a_finding_says_the_machine_takes_no_work_of_this_node_s() {
    let found = Unlisted {
        at: now().to_string(),
        running_on_no_list: vec![Stray {
            machine: "osprey".to_owned(),
            since: ago(2),
            asker: None,
        }],
        ..Unlisted::default()
    };
    let due = findings(&found, "home", now());
    assert!(
        due[0]
            .said
            .contains("so it takes no work of this node's and is paid for."),
        "the work it lacks is this node's: {}",
        due[0].said
    );
}

// A machine's name is whatever its cloud holds for it, written by
// whoever may make one there. One that is no machine's name is none
// the node could hold, so the program is read as having failed, in
// words that hold the name's length and none of its bytes.
#[test]
fn a_line_whose_name_is_no_machine_s_fails_the_whole_list() {
    let long = "k".repeat(65);
    for name in [long.as_str(), "kes trel", "kes/trel", "kes\\u001btrel"] {
        let line = format!(r#"{{"machine":"{name}","state":"running"}}"#);
        let refused = read("/bin/cell", &line).expect_err("no machine's name");
        assert!(
            refused.contains("/bin/cell listed a machine whose name")
                && refused.contains("is no machine's name"),
            "{name} is refused as no machine's name: {refused}"
        );
        assert!(
            refused.len() < 200 && !refused.contains('\u{1b}'),
            "in few words, none of them the name's own: {refused}"
        );
    }
    let longest = "k".repeat(64);
    let line = format!(r#"{{"machine":"{longest}","state":"running"}}"#);
    assert_eq!(
        read("/bin/cell", &line).expect("a name of 64 bytes reads")[0].machine,
        longest,
        "the longest name a machine may bear is read"
    );
}

// An asker is a label whoever made the machine wrote. It is only said,
// so one longer than a name may be is cut where it is read and said as
// cut, and the machine is still read.
#[test]
fn an_asker_longer_than_a_name_may_be_is_cut_where_it_is_read() {
    let line = format!(
        r#"{{"machine":"osprey","state":"running","asker":"{}é{}"}}"#,
        "a".repeat(63),
        "b".repeat(40)
    );
    let read = read("/bin/cell", &line).expect("the machine reads");
    assert_eq!(
        read[0].asker.as_deref(),
        Some(format!("{}…", "a".repeat(63)).as_str()),
        "cut at 64 bytes, before the letter that would straddle them"
    );
    let fits = format!(
        r#"{{"machine":"osprey","state":"running","asker":"{}"}}"#,
        "a".repeat(64)
    );
    assert_eq!(
        super::read("/bin/cell", &fits).expect("it reads")[0]
            .asker
            .as_deref(),
        Some("a".repeat(64).as_str()),
        "one of 64 bytes is said whole"
    );
}

// A line that doesn't read is said in the refusal, and it is as long
// as its writer made it: the refusal says its opening alone, with no
// byte that would move a terminal.
#[test]
fn a_line_that_does_not_read_is_said_by_its_opening_alone() {
    let line = format!("kestrel\u{1b}[2J {}", "x".repeat(5000));
    let refused = read("/bin/cell", &line).expect_err("no JSON");
    assert!(
        refused.len() < 400 && !refused.contains('\u{1b}') && refused.contains("kestrel"),
        "the opening, escaped, and no more: {} bytes",
        refused.len()
    );
}

// What a provider's program writes: a JSON line a machine, with keys of
// its own beside the three read here. Every state but `stopped` rents
// its cores, and a name standing in two places runs where either does.
#[test]
fn a_programs_list_is_read_a_line_a_machine_and_runs_unless_it_says_stopped() {
    let text = concat!(
        r#"{"place":"kestrel","machine":"kestrel","zone":"a","state":"running","asker":"pur3w9","cores":96}"#,
        "\n",
        r#"{"machine":"osprey","state":"stopped","asker":null}"#,
        "\n\n",
        r#"{"machine":"skiff","state":"making"}"#,
        "\n",
        r#"{"machine":"tern","zone":"a","state":"stopped"}"#,
        "\n",
        r#"{"machine":"tern","zone":"b","state":"stopping","asker":"gec99m"}"#,
        "\n",
    );
    let read = read("/bin/cell", text).expect("a list reads");
    let said: Vec<(&str, bool, Option<&str>)> = read
        .iter()
        .map(|one| (one.machine.as_str(), one.runs, one.asker.as_deref()))
        .collect();
    assert_eq!(
        said,
        [
            ("kestrel", true, Some("pur3w9")),
            ("osprey", false, None),
            ("skiff", true, None),
            ("tern", true, Some("gec99m")),
        ],
        "each machine once, by name, running unless stopped"
    );
    assert_eq!(
        super::read("/bin/cell", "").expect("no line reads"),
        [],
        "a program renting nothing lists none"
    );
}

// A list cut short would read as machines gone, so a line that isn't a
// machine fails the whole list, naming the program and the line.
#[test]
fn a_line_that_is_no_machine_fails_the_whole_list() {
    for (line, why) in [
        (r#"{"machine":"kestrel"}"#, "a machine with no state"),
        (r#"{"state":"running"}"#, "a state with no machine"),
        (r#"{"machine":" ","state":"running"}"#, "a blank name"),
        ("kestrel running", "no JSON at all"),
    ] {
        let text = format!("{}\n{line}\n", r#"{"machine":"osprey","state":"running"}"#);
        let refused = read("/bin/cell", &text).expect_err(why);
        assert!(
            refused.starts_with("/bin/cell listed ") && refused.contains(line),
            "{why} is refused naming the program and the line: {refused}"
        );
    }
}

// The makes that stand, of every realm's node on the machine, as the
// one book they share keeps them: a release lets go the make at its
// place, and a line cut short is passed over.
#[test]
fn the_makes_that_stand_are_those_of_any_realm_that_no_release_let_go() {
    let book = concat!(
        r#"{"at":"2026-12-16T09:00:00Z","realm":"home","made":{"machine":"kestrel","place":"kestrel","provider":"/bin/cell"}}"#,
        "\n",
        r#"{"at":"2026-12-16T09:01:00Z","realm":"work","made":{"machine":"osprey","place":"osprey"}}"#,
        "\n",
        r#"{"at":"2026-12-16T09:02:00Z","made":{"machine":"skiff","place":"skiff"}}"#,
        "\n",
        r#"{"at":"2026-12-16T09:03:00Z","realm":"home","released":{"machine":"kestrel","place":"kestrel","why":"done"}}"#,
        "\n",
        r#"{"at":"2026-12-16T09:04:00Z","realm":"home","made":{"machine":"tern","pl"#,
        "\n",
    );
    assert_eq!(
        standing(book).into_iter().collect::<Vec<_>>(),
        ["osprey", "skiff"],
        "another realm's and one naming no realm stand; the released and the cut short don't"
    );
}

// How a node holds a machine it lists: one that holds the node off for
// a while, or whose link the node let rest, runs still, where one its
// provider said is stopped doesn't.
#[test]
fn a_listed_machine_runs_unless_its_way_in_said_stopped_or_no_link_reaches_it() {
    let stopped = |by: &str| Stopped {
        since: 0,
        said: 0,
        by: by.to_owned(),
    };
    let rests = stopped(crate::link::at_rest::SAID);
    let by_provider = stopped("the instance is TERMINATED");
    for (state, stopped, held) in [
        (Readiness::Ready, None, Linked::Running),
        (Readiness::Unreachable, None, Linked::Unreachable),
        (Readiness::Stopped, Some(&rests), Linked::Running),
        (Readiness::Stopped, Some(&by_provider), Linked::Stopped),
        (Readiness::Stopped, None, Linked::Stopped),
    ] {
        assert_eq!(
            Linked::of(state, stopped),
            held,
            "{state:?}, stopped by {stopped:?}"
        );
    }
}

// What was found is kept whole and read back, so a read of the balance
// says it between the hours; a folder that keeps none says none.
#[test]
fn what_was_found_is_kept_whole_and_read_back() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    assert_eq!(kept(folder.path()), None, "nothing was kept yet");
    let found = compare(&[rented("osprey", true)], &Names::default(), None, now());
    keep(folder.path(), &found).expect("it is kept");
    assert_eq!(kept(folder.path()), Some(found), "read back as it was kept");
}

// What a read prints beside its own: the record flat, the sentence,
// whether it is old or differs, and each finding due.
#[test]
fn a_read_prints_what_was_found_beside_its_own_words() {
    let found = Unlisted {
        at: now().to_string(),
        provider_running: 1,
        running_on_no_list: vec![Stray {
            machine: "osprey".to_owned(),
            since: ago(2),
            asker: None,
        }],
        ..Unlisted::default()
    };
    let shown = Shown::of(found, "home", now());
    let reading = serde_json::json!({ "hours": 1 });
    let line = serde_json::to_value(With {
        read: &reading,
        unlisted: Some(&shown),
    })
    .expect("it is said as JSON");
    assert_eq!(line["hours"], 1, "the read's own words stand: {line}");
    assert_eq!(
        line["unlisted"]["running_on_no_list"][0]["machine"], "osprey",
        "the record is said flat under its name: {line}"
    );
    assert_eq!(
        (
            &line["unlisted"]["differs"],
            &line["unlisted"]["old"],
            &line["unlisted"]["findings"][0]["machine"],
        ),
        (
            &serde_json::json!(true),
            &serde_json::json!(false),
            &serde_json::json!("osprey")
        ),
        "with whether it differs, is old, and the finding due: {line}"
    );
    assert_eq!(
        line["unlisted"]["said"],
        "the provider reads 1 running, the book names 0; \
         running on no list: osprey (no asker said, since 10:00Z)",
        "and the sentence: {line}"
    );
    let alone = serde_json::to_value(With {
        read: &reading,
        unlisted: None,
    })
    .expect("it is said as JSON");
    assert_eq!(
        alone, reading,
        "a machine that asks no provider says nothing more"
    );
}
