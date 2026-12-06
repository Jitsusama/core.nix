//! The Slack receptor over rounds made up here: which links name a change,
//! which owners are the realm's, and that nothing a message says reaches
//! mycelium but the name of a change it links to.

use super::*;
use crate::messages::{Done, Raised};
use crate::unreads::State as Asked;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicUsize, Ordering};

const NOW: u64 = 1_800_000_000_000;

/// The machine's declared owners: acme for work, jsama for the personal
/// realm, and shared listed for both, as one word.
const DECLARED: &str = "work=Acme,shared;personal=jsama,SHARED";

/// The review request of 24 November as a code-review bot wrote it, its
/// host and owner made up, as core must.
const REVIEW_ASKED: &str = ":eyes: *<https://people.example/users/1|A Person>* \
     (<@W01|A Person>) requested your review\n\
     *<https://code.example/acme/world/pull/2533597|some title>* \
     (<https://code.example/acme/world/pull/2533597|acme/world#2533597>)";

fn message(ts: &str, at: u64, text: &str) -> Raised {
    Raised {
        key: format!("slack-message:D1:{ts}"),
        channel: "D1".to_owned(),
        ts: ts.to_owned(),
        place: "Review Bot".to_owned(),
        who: "Review Bot".to_owned(),
        user: "U7".to_owned(),
        named: true,
        mine: false,
        first: crate::plain(text, &[]),
        text: crate::plain(text, &[]),
        at,
        link: String::new(),
        links: crate::links(text),
        team: "T1".to_owned(),
        done: None,
    }
}

fn said(state: Asked, messages: Vec<Raised>) -> Said {
    Said {
        state,
        conversations: Vec::new(),
        recent: Vec::new(),
        messages,
        marks: Vec::new(),
        seen: Vec::new(),
        whole: true,
    }
}

/// The work realm's receptor, run as `program`.
fn receptor(program: &str) -> Receptor {
    Receptor::named(
        Some(program.into()),
        Some("work".into()),
        Some("code.example".into()),
        Some(DECLARED.into()),
    )
    .expect("the declared receptor")
}

fn words(arguments: &[OsString]) -> Vec<&str> {
    arguments
        .iter()
        .map(|word| word.to_str().expect("every argument is text"))
        .collect()
}

/// How a round of one review asked a minute ago is counted to the work
/// realm by process 7: what a receptor says whether or not it names a
/// change after it.
const ONE_COUNTED: [&str; 17] = [
    "--realm",
    "work",
    "receptors",
    "say",
    "slack",
    "--state",
    "reading",
    "--hour",
    "1",
    "--today",
    "1",
    "--addressed",
    "1",
    "--every",
    "120",
    "--pid",
    "7",
];

#[test]
fn a_review_request_in_a_dm_is_fed_to_the_cell_claiming_its_change() {
    let round = said(
        Asked::Ok,
        vec![message("1.000100", NOW - 60_000, REVIEW_ASKED)],
    );
    let arguments = receptor("/bin/mycelium").arguments(&round, NOW, 7);
    let named = [
        "--owner",
        "Acme",
        "--owner",
        "acme",
        "--item",
        "acme/world#2533597",
    ];
    assert_eq!(
        words(&arguments),
        [&ONE_COUNTED[..], &named[..]].concat(),
        "the change alone is named, once, with its owner as the link spells it"
    );
}

#[test]
fn nothing_a_message_says_is_an_argument() {
    let round = said(Asked::Ok, vec![message("1.000100", NOW, REVIEW_ASKED)]);
    let arguments = receptor("/bin/mycelium").arguments(&round, NOW, 7);
    for word in words(&arguments) {
        for said in [
            "some title",
            "A Person",
            "W01",
            "U7",
            "D1",
            "Review Bot",
            "people",
        ] {
            assert!(
                !word.contains(said),
                "{said:?} reached mycelium in {word:?}"
            );
        }
    }
}

#[test]
fn the_change_is_taken_from_the_links_address_never_its_label() {
    let text = "<https://code.example/acme/world/pull/12|acme/world#99> and \
                <https://elsewhere.example/acme/world/pull/13|code.example/acme/world/pull/14>";
    let round = said(Asked::Ok, vec![message("1.000100", NOW, text)]);
    let hosts = Hosts::of("code.example");
    let owners = Owners::of(DECLARED, "work");
    assert_eq!(asked(&round, &hosts, &owners), ["acme/world#12"]);
}

#[test]
fn an_owner_not_the_realms_is_named_nowhere() {
    let text = "<https://code.example/jsama/kestrel/pull/3> \
                <https://code.example/shared/both/pull/4> \
                <https://code.example/osprey/nest/pull/5>";
    let round = said(Asked::Ok, vec![message("1.000100", NOW, text)]);
    let hosts = Hosts::of("code.example");
    assert_eq!(
        asked(&round, &hosts, &Owners::of(DECLARED, "work")),
        Vec::<String>::new(),
        "another realm's, one listed for two realms and one listed nowhere are all left out"
    );
}

#[test]
fn only_a_pull_request_by_its_number_is_a_change() {
    let hosts = Hosts::of("code.example,github.com");
    for link in [
        "https://code.example/acme/world/issues/3",
        "https://code.example/acme/world/pull/0",
        "https://code.example/acme/world/pull/03",
        "https://code.example/acme/world/pull/+3",
        "https://code.example/acme/world/pull/3/..",
        "https://code.example/acme/world/pull/3/../4",
        "https://code.example/acme/world/pull/3/files/more",
        "https://code.example/acme/world/pull/3/commits/not-a-commit",
        "https://code.example/acme/world/pull/3//",
        "https://code.example/acme/world/pull/3/commits//",
        "https://code.example/acme/-world/pull/3",
        "https://code.example/acme/../pull/3",
        "https://code.example:8443/acme/world/pull/3",
        "https://someone@code.example/acme/world/pull/3",
        "http://code.example/acme/world/pull/3",
    ] {
        assert_eq!(spelled(link, &hosts), None, "{link} named a change");
    }
    assert_eq!(
        spelled(
            "https://GitHub.com/acme/world/pull/3#issuecomment-1",
            &hosts
        ),
        Some("acme/world#3".to_owned())
    );
    for link in [
        "https://code.example/acme/world/pull/3/",
        "https://code.example/acme/world/pull/3/files",
        "https://code.example/acme/world/pull/3/files/",
        "https://code.example/acme/world/pull/3/checks",
        "https://code.example/acme/world/pull/3/commits",
        "https://code.example/acme/world/pull/3/commits/0a1b2c3d",
    ] {
        assert_eq!(
            spelled(link, &hosts),
            Some("acme/world#3".to_owned()),
            "{link}, one of the change's own tabs, didn't name it"
        );
    }
}

#[test]
fn with_no_host_or_no_owner_nothing_is_said() {
    let declared = |hosts: &str, owners: &str| {
        Receptor::named(
            Some("/bin/mycelium".into()),
            Some("work".into()),
            Some(hosts.into()),
            Some(owners.into()),
        )
    };
    for (hosts, owners) in [
        ("", DECLARED),
        ("code.example", ""),
        ("code.example", "personal=jsama"),
        ("code.example/acme", DECLARED),
        ("code.example, github.com", DECLARED),
    ] {
        assert!(
            declared(hosts, owners).is_none(),
            "hosts {hosts:?} and owners {owners:?} were taken as declared"
        );
    }
    assert!(
        declared("code.example", DECLARED).is_some(),
        "a host and this realm's owners weren't taken"
    );
}

#[test]
fn a_receptor_of_counts_alone_says_how_it_stands_and_names_no_change() {
    let counting = Receptor::counting(Some("/bin/mycelium".into()), Some("work".into()))
        .expect("a mycelium and a realm are all it needs");
    let round = said(
        Asked::Ok,
        vec![message("1.000100", NOW - 60_000, REVIEW_ASKED)],
    );
    let arguments = counting.arguments(&round, NOW, 7);
    assert_eq!(
        words(&arguments),
        ONE_COUNTED,
        "the counts, and no owner or change though a message links one"
    );
    let failing = counting.arguments(&said(Asked::SignedOut, Vec::new()), NOW, 7);
    assert!(
        words(&failing).contains(&"failing"),
        "signed out, what reads for cells says itself failing: {failing:?}"
    );
    assert!(
        Receptor::counting(Some("mycelium".into()), Some("work".into())).is_none()
            && Receptor::counting(Some("/bin/mycelium".into()), None).is_none(),
        "with no mycelium by its path, or no realm, there is nowhere to say it"
    );
}

#[test]
fn how_reading_for_cells_went_is_how_the_receptor_stands() {
    let quiet = said(Asked::Ok, Vec::new());
    let waiting = said(
        Asked::Ok,
        vec![message("1.000100", NOW - 60_000, REVIEW_ASKED)],
    );
    let receptor = receptor("/bin/mycelium");
    let state = |round: &Said, cells: Went| {
        words(&receptor.arguments_after(round, NOW, 7, cells))[6].to_owned()
    };
    assert_eq!(
        (state(&quiet, Went::Idle), state(&waiting, Went::Idle)),
        ("quiet".to_owned(), "reading".to_owned()),
        "with nothing read for cells it stands as what waits on Joel does"
    );
    assert_eq!(
        state(&quiet, Went::Read),
        "reading",
        "a daemon reading a cell's unit reads, though nothing waits on Joel"
    );
    assert_eq!(
        (state(&quiet, Went::Failed), state(&waiting, Went::Failed)),
        ("failing".to_owned(), "failing".to_owned()),
        "one that read nothing it was asked to is failing, whatever waits on him"
    );
    let signed_out = said(Asked::SignedOut, Vec::new());
    assert_eq!(
        state(&signed_out, Went::Read),
        "failing",
        "and Slack unread is failing however the cells' round is said to have gone"
    );
    let named = receptor.arguments_after(&waiting, NOW, 7, Went::Failed);
    let named = words(&named);
    assert_eq!(
        (&named[7..17], &named[named.len() - 2..]),
        (&ONE_COUNTED[7..], &["--item", "acme/world#2533597"][..]),
        "the counts and the changes are still those of what waits on him, which the \
         round did read: {named:?}"
    );
}

#[test]
fn hosts_or_owners_declared_and_unusable_are_known_where_only_counts_are_said() {
    let declared = |hosts: Option<&str>, owners: Option<&str>, senses: bool| {
        Receptor::declared(
            Some("/bin/mycelium".into()),
            Some("work".into()),
            hosts.map(Into::into),
            owners.map(Into::into),
            senses,
        )
    };
    let whole = declared(Some("code.example"), Some(DECLARED), true).expect("declared whole");
    assert!(!whole.amiss(), "hosts and owners whole name changes");
    let plain = declared(None, None, true).expect("a receptor of counts alone");
    assert!(
        !plain.amiss(),
        "a machine that declares neither meant no change to be named"
    );
    for (hosts, owners) in [
        (Some("forge"), Some(DECLARED)),
        (Some("code.example"), Some("personal=jsama")),
        (Some("code.example"), None),
        (None, Some(DECLARED)),
    ] {
        let counting = declared(hosts, owners, true).expect("a receptor of counts alone");
        assert!(
            counting.amiss(),
            "hosts {hosts:?} and owners {owners:?} were meant to name changes and can't"
        );
        let round = said(
            Asked::Ok,
            vec![message("1.000100", NOW - 60_000, REVIEW_ASKED)],
        );
        assert_eq!(
            words(&counting.arguments(&round, NOW, 7)),
            ONE_COUNTED,
            "and it says its counts all the same, naming nothing"
        );
        assert!(
            declared(hosts, owners, false).is_none(),
            "where nothing is read for cells, no receptor is said, as before"
        );
    }
}

#[test]
fn a_message_done_counts_nowhere_and_names_nothing() {
    let mut done = message("1.000100", NOW, REVIEW_ASKED);
    done.done = Some(Done {
        how: "read",
        at: String::new(),
        millis: NOW,
    });
    let round = said(Asked::Ok, vec![done]);
    let arguments = receptor("/bin/mycelium").arguments(&round, NOW, 7);
    let words = words(&arguments);
    assert_eq!(words[6], "quiet");
    assert_eq!(words[10], "0");
    assert_eq!(
        &words[17..],
        ["--owner", "Acme"],
        "the owners alone, so mycelium clears what it kept"
    );
}

#[test]
fn while_slack_cant_be_read_it_is_failing_and_names_no_change() {
    for state in [Asked::SignedOut, Asked::Unreachable] {
        let round = said(state, vec![message("1.000100", NOW, REVIEW_ASKED)]);
        let arguments = receptor("/bin/mycelium").arguments(&round, NOW, 7);
        let words = words(&arguments);
        assert_eq!(words[6], "failing");
        assert_eq!(words.len(), 17, "no owner and no item: {words:?}");
    }
}

#[test]
fn a_round_slack_only_partly_answered_still_names_what_it_holds() {
    let receptor = receptor("/bin/mycelium");
    // Past the restart's hold, once a whole round was taken.
    receptor.took(&said(Asked::Ok, Vec::new()), State::Quiet);
    let mut round = said(Asked::Ok, vec![message("1.000100", NOW, REVIEW_ASKED)]);
    round.whole = false;
    let arguments = receptor.arguments(&round, NOW, 7);
    let words = words(&arguments);
    assert_eq!(
        words.last(),
        Some(&"acme/world#2533597"),
        "a conversation too long to read whole mustn't hide the change: {words:?}"
    );
}

/// A round Slack answered only in part, linking the change of 24 November.
fn part_round() -> Said {
    let mut round = said(Asked::Ok, vec![message("1.000100", NOW, REVIEW_ASKED)]);
    round.whole = false;
    round
}

/// Whether `receptor` names the change of 24 November for `round`, its
/// item last, or else names nothing at all after the counts, not even the
/// owners, since owners said alone would clear what mycelium kept.
fn names_it(receptor: &Receptor, round: &Said) -> bool {
    let arguments = receptor.arguments(round, NOW, 7);
    let words = words(&arguments);
    let named = words.last() == Some(&"acme/world#2533597");
    assert!(
        named || words.len() == 17,
        "a round held back said more than its counts: {words:?}"
    );
    named
}

/// How many times a say is tried again while another test's child, forked
/// while a stand-in was still open for writing, holds it busy.
const BUSY_TRIES: usize = 1000;

/// The work realm's receptor, run as a stand-in for mycelium that takes
/// every say, or refuses each, as mycelium does while it restarts.
fn standing_in(takes: bool) -> Receptor {
    static MADE: AtomicUsize = AtomicUsize::new(0);
    let made = MADE.fetch_add(1, Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("slack-receptor-{}-{made}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the test's folder is made");
    let program = folder.join("mycelium");
    let answer = if takes { "true" } else { "false" };
    std::fs::write(&program, format!("#!/bin/sh\n{answer}\n")).expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    receptor(program.to_str().expect("the temporary folder is text"))
}

/// Says `round` through `receptor`, trying again while the stand-in is
/// busy, as `standing_in` says.
fn said_through(receptor: &Receptor, round: &Said) -> Result<bool, String> {
    let mut said = receptor.say(round, NOW, 7);
    for _ in 0..BUSY_TRIES {
        match &said {
            Err(why) if why.contains("os error 26") => {
                std::thread::yield_now();
                said = receptor.say(round, NOW, 7);
            }
            _ => break,
        }
    }
    said
}

#[test]
fn after_a_start_part_rounds_name_nothing_for_a_while_and_then_name_it() {
    let receptor = receptor("/bin/mycelium");
    let round = part_round();
    for taken in 0..HELD_ROUNDS {
        assert!(
            !names_it(&receptor, &round),
            "part round {taken} since the start named, clearing what mycelium kept"
        );
        receptor.took(&round, State::Reading);
    }
    assert!(
        names_it(&receptor, &round),
        "a conversation read in part for good held a review request back past the hold"
    );
}

#[test]
fn a_whole_round_names_at_once_and_ends_the_hold_for_good() {
    let receptor = receptor("/bin/mycelium");
    let whole = said(Asked::Ok, vec![message("1.000100", NOW, REVIEW_ASKED)]);
    assert!(names_it(&receptor, &whole), "a whole round was held back");
    receptor.took(&whole, State::Reading);
    assert!(
        names_it(&receptor, &part_round()),
        "a part round after a whole one was held back"
    );
}

#[test]
fn rounds_mycelium_refused_or_slack_couldnt_answer_dont_end_the_hold() {
    let receptor = standing_in(false);
    let round = part_round();
    let mut failing = said(
        Asked::Unreachable,
        vec![message("1.000100", NOW, REVIEW_ASKED)],
    );
    failing.whole = false;
    for taken in 0..=HELD_ROUNDS {
        assert!(
            said_through(&receptor, &round).is_err(),
            "the refusing stand-in took round {taken}"
        );
        receptor.took(&failing, State::Failing);
    }
    assert!(
        !names_it(&receptor, &round),
        "rounds mycelium refused, or that named nothing, counted toward the hold"
    );
}

#[test]
fn the_crowding_a_say_answers_is_never_of_a_round_held_back() {
    let link = |number: usize| format!("<https://code.example/acme/world/pull/{number}|x> ");
    let text: String = (1..=MOST_ITEMS + 1).map(link).collect();
    let mut round = said(Asked::Ok, vec![message("1.000100", NOW, &text)]);
    round.whole = false;
    let receptor = standing_in(true);
    for taken in 0..HELD_ROUNDS {
        assert_eq!(
            said_through(&receptor, &round),
            Ok(false),
            "held round {taken}, naming nothing, was said as crowded"
        );
    }
    assert_eq!(
        said_through(&receptor, &round),
        Ok(true),
        "the first round naming past the most wasn't said as crowded"
    );
}

#[test]
fn at_most_the_most_changes_are_named_each_once_in_the_order_linked() {
    let link = |number: usize| format!("<https://code.example/acme/world/pull/{number}|x> ");
    // Each change linked twice running, as a bot that links a change by its
    // title and its button does, so a cap counted before repeats are
    // dropped would name half as many.
    let text: String = (1..=MOST_ITEMS + 50)
        .flat_map(|number| [number, number])
        .map(link)
        .collect();
    let round = said(Asked::Ok, vec![message("1.000100", NOW, &text)]);
    let named = asked(
        &round,
        &Hosts::of("code.example"),
        &Owners::of(DECLARED, "work"),
    );
    let expected: Vec<String> = (1..=MOST_ITEMS)
        .map(|number| format!("acme/world#{number}"))
        .collect();
    assert_eq!(
        named, expected,
        "the first {MOST_ITEMS} changes weren't named once each, in the order linked"
    );
}

#[test]
fn more_changes_than_are_named_are_said_as_crowded_and_repeats_are_not() {
    let link = |number: usize| format!("<https://code.example/acme/world/pull/{number}|x> ");
    let hosts = Hosts::of("code.example");
    let owners = Owners::of(DECLARED, "work");
    let crowded_by = |text: String| {
        reading(
            &said(Asked::Ok, vec![message("1.000100", NOW, &text)]),
            &hosts,
            &owners,
        )
        .1
    };
    let cases = [
        (
            "the most, each once",
            (1..=MOST_ITEMS).map(link).collect::<String>(),
            false,
        ),
        (
            "the most, then repeats of them",
            (1..=MOST_ITEMS).chain(1..=10).map(link).collect::<String>(),
            false,
        ),
        (
            "one past the most",
            (1..=MOST_ITEMS + 1).map(link).collect::<String>(),
            true,
        ),
        // As a bot links a change by its title and its button, so a
        // reading that stopped at the first repeat would miss the one past.
        (
            "one past the most, each linked twice running",
            (1..=MOST_ITEMS + 1)
                .flat_map(|number| [number, number])
                .map(link)
                .collect::<String>(),
            true,
        ),
    ];
    for (case, text, expected) in cases {
        assert_eq!(
            crowded_by(text),
            expected,
            "{case} was said wrongly as crowded or not"
        );
    }
}

#[test]
fn refusals_are_said_as_they_start_and_as_they_end_and_never_between() {
    let (down, gone) = ("mycelium didn't answer", "running mycelium: not found");
    for (rounds, told) in [
        (
            vec![
                None,
                Some(down),
                Some(down),
                Some(down),
                None,
                None,
                Some(down),
            ],
            vec![
                Some(Turn::Taken),
                Some(Turn::Refused(down)),
                None,
                None,
                Some(Turn::Taken),
                None,
                Some(Turn::Refused(down)),
            ],
        ),
        // A start while mycelium is down says so on its first round.
        (
            vec![Some(down), Some(down), None],
            vec![Some(Turn::Refused(down)), None, Some(Turn::Taken)],
        ),
        // A start while mycelium takes it says so too, ending what a run
        // before it may have last said, a refusal.
        (vec![None, None], vec![Some(Turn::Taken), None]),
        // A second fault behind the first is said, not read as it.
        (
            vec![Some(down), Some(gone), Some(gone), Some(down)],
            vec![
                Some(Turn::Refused(down)),
                Some(Turn::Refused(gone)),
                None,
                Some(Turn::Refused(down)),
            ],
        ),
    ] {
        let mut refusals = Refusals::default();
        let said: Vec<Option<Turn>> = rounds.iter().map(|why| refusals.after(*why)).collect();
        assert_eq!(
            said, told,
            "over {rounds:?}, refusals weren't said once as each began and once as it ended"
        );
    }
}

#[test]
fn crowding_is_said_as_it_starts_and_again_only_once_it_has_ended() {
    let mut crowding = Crowding::default();
    let rounds = [false, true, true, false, true, true];
    let said: Vec<bool> = rounds.map(|crowded| crowding.starts(crowded)).to_vec();
    assert_eq!(
        said,
        [false, true, false, false, true, false],
        "crowding wasn't said once each time it started"
    );
}

#[test]
fn a_round_naming_nothing_is_never_crowded() {
    let link = |number: usize| format!("<https://code.example/acme/world/pull/{number}|x> ");
    let text: String = (1..=MOST_ITEMS + 1).map(link).collect();
    let crowded =
        |receptor: &Receptor, round: &Said| receptor.naming(round, told(round, NOW).state).1;
    let receptor = receptor("/bin/mycelium");
    let mut part = said(Asked::Ok, vec![message("1.000100", NOW, &text)]);
    part.whole = false;
    assert!(
        !crowded(&receptor, &part),
        "a part round held back after the start was said as crowded"
    );
    receptor.took(&said(Asked::Ok, Vec::new()), State::Quiet);
    for state in [Asked::Ok, Asked::SignedOut, Asked::Unreachable] {
        let round = said(state, vec![message("1.000100", NOW, &text)]);
        assert_eq!(
            crowded(&receptor, &round),
            state == Asked::Ok,
            "{state:?} was said wrongly as crowded or not"
        );
    }
}

#[test]
fn the_hour_counts_only_what_came_within_it() {
    let round = said(
        Asked::Ok,
        vec![
            message("2.000100", NOW - 1_000, "new"),
            message("1.000100", NOW - HOUR, "old"),
        ],
    );
    let told = told(&round, NOW);
    assert_eq!((told.hour, told.today, told.addressed), (1, 2, 2));
}
