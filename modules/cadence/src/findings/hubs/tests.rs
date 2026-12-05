use std::collections::BTreeSet;

use super::*;
use crate::findings::tests::{day, found};
use crate::findings::{tell, update};

/// What [`super::put_late`] puts, and the text of each line it says.
fn put_late(
    ledger: &mut [Entry],
    hubs: &[Hub],
    stands: impl Fn(&str) -> bool,
    takes: impl Fn(&str) -> bool,
    answers: impl Fn(&str) -> bool,
    now: i64,
) -> (Vec<Put>, Vec<String>) {
    let (put, lines) = super::put_late(ledger, hubs, stands, takes, answers, now);
    (put, lines.into_iter().map(|l| l.text).collect())
}

fn owners() -> BTreeMap<String, String> {
    [("crashes".to_owned(), "A".to_owned())].into()
}

/// A ledger of one open finding a day found on `d1`, held by A and due
/// two days in.
fn ledger(key: &str) -> Vec<Entry> {
    let mut ledger = Vec::new();
    update(
        &mut ledger,
        &day("d1", DAY),
        &[found(key)],
        &owners(),
        &BTreeSet::new(),
    );
    ledger
}

#[test]
fn a_late_finding_goes_to_its_narrowest_subjects_least_held_live_holder() {
    let mut ledger = ledger("crashes:chrome");
    ledger.extend(self::ledger("crashes:tec"));
    ledger[1].owner = Some("C".into());
    ledger[1].due = 10 * DAY;
    let hubs = [
        Hub::new("crashes", "H1", &["B"]),
        Hub::new("zzz:chrome", "H8", &["B"]),
        Hub::new("x.y:chrome", "H9", &["B"]),
        Hub::new("crashes:chrome", "H2", &["A", "E", "C", "D"]),
    ];
    let live = |a: &str| a != "E";
    let (put, lines) = put_late(&mut ledger, &hubs, live, live, |_| false, 2 * DAY + 1);
    assert_eq!(
        lines,
        Vec::<String>::new(),
        "a finding a hub took was said late"
    );
    assert_eq!(
        put,
        vec![Put {
            key: "crashes:chrome".into(),
            words: vec!["crashes".into(), "chrome".into()],
            hub: "H2".into(),
            fit: "D".into(),
        }],
        "not its owner A, not E gone though it holds none, not C holding one \
         already, nor a hub of fewer words or one with a word it lacks: D"
    );
    let moved = &ledger[0];
    assert_eq!(
        (moved.owner.as_deref(), moved.hub.as_deref(), moved.due),
        (Some("D"), Some("crashes:chrome"), 3 * DAY + 1),
        "its holder wasn't given it with a day to answer"
    );
    assert!(!moved.late && moved.told.is_none(), "{moved:?}");
    let told = tell(&mut ledger, "d3", None);
    assert!(
        told.iter().any(
            |(to, text)| to == "D" && text.contains("put to you as a holder of crashes:chrome")
        ),
        "its new holder wasn't told why it has it: {told:?}"
    );
    let mut given = Vec::new();
    for at in [4, 6, 8] {
        let (again, lines) = put_late(&mut ledger, &hubs, live, live, |_| false, at * DAY);
        given.extend(again.into_iter().map(|p| p.fit));
        given.extend(lines);
    }
    assert_eq!(
        given,
        [
            "C",
            "B",
            "Not on it: crashes:chrome got worse, open since d1, with B"
        ],
        "late again, it goes to each holder once, the broader hub's last, and then \
         to the orchestrator rather than round them again"
    );
    assert_eq!(ledger[0].put_to, ["A", "D", "C", "B"], "{:?}", ledger[0]);
}

#[test]
fn one_no_other_live_holder_takes_is_late_for_the_orchestrator() {
    let late = "Not on it: crashes:chrome got worse, open since d1, with A";
    for (hubs, why) in [
        (vec![], "no hub stands"),
        (
            vec![Hub::new("crashes:chrome", "H2", &["A"])],
            "its owner the only holder",
        ),
        (vec![Hub::new("crashes", "GONE", &["B"])], "its hub gone"),
        (
            vec![Hub::new("switch", "H3", &["B"])],
            "another subject's hub",
        ),
    ] {
        let mut ledger = ledger("crashes:chrome");
        let (put, lines) = put_late(
            &mut ledger,
            &hubs,
            |a| a != "GONE",
            |a| a != "GONE",
            |_| false,
            2 * DAY + 1,
        );
        assert!(put.is_empty(), "{why}: put {put:?}");
        assert_eq!(lines, [late], "{why}: not said late as before");
        assert!(ledger[0].late, "{why}: not marked late");
    }
}

/// A hub stands while its cell runs, though the cell takes no turns,
/// and only a holder at work takes from it, the cell among them.
#[test]
fn a_hub_stands_by_its_cell_and_hands_work_only_to_holders_at_work() {
    let mut ledger = ledger("crashes:chrome");
    let hubs = [Hub::new("crashes:chrome", "H2", &["H2", "B"])];
    let at_work = |a: &str| a != "H2";
    let (put, lines) = put_late(
        &mut ledger,
        &hubs,
        |_| true,
        at_work,
        |_| false,
        2 * DAY + 1,
    );
    let fits: Vec<&str> = put.iter().map(|p| p.fit.as_str()).collect();
    assert_eq!(
        (fits, lines),
        (vec!["B"], Vec::<String>::new()),
        "a quiet cell dropped its hub, or a holder not at work took a finding"
    );
}

/// A case of A keeping a finding: what it is, what marks it, when it's
/// read and whether one on it keeps it then.
type Case<'a> = (&'a str, &'a dyn Fn(&mut Entry), i64, bool);

/// Makes `entry` a must A filed at `at`, due `due`, with an outside time
/// to beat or none.
fn must(entry: &mut Entry, outside: bool, at: i64, due: i64) {
    entry.kind = Some("hole".into());
    entry.evidence = format!(
        "filed by A with `cadence owe`{}",
        if outside {
            ""
        } else {
            ", with no outside time"
        }
    );
    entry.last_to = at;
    entry.due = due;
}

/// Joel's lanes take what they hold in his order of importance, not by
/// a date (4 December), so one held by a session that answers stays
/// with it however long it's open, and one whose owner's session is
/// parked, quiet or gone goes on; a must past its outside time is said
/// whatever, and one with an outside time ahead is checked a day after
/// its filing rather than only once that time has passed.
#[test]
fn an_owner_on_it_keeps_it_past_its_window_and_one_not_on_it_doesnt() {
    let hubs = [Hub::new("crashes:chrome", "H2", &["D"])];
    let cases: [Case<'_>; 4] = [
        ("a finding past its window", &|_| {}, 10 * DAY, true),
        (
            "a must with no outside time",
            &|e| must(e, false, DAY, DAY),
            10 * DAY,
            true,
        ),
        (
            "an outside time ahead",
            &|e| must(e, true, DAY, 20 * DAY),
            10 * DAY,
            true,
        ),
        (
            "an outside time past",
            &|e| must(e, true, DAY, 9 * DAY),
            10 * DAY,
            false,
        ),
    ];
    for (why, mark, now, kept) in cases {
        for runs in [true, false] {
            let mut ledger = ledger("crashes:chrome");
            mark(&mut ledger[0]);
            let (put, lines) = put_late(
                &mut ledger,
                &hubs,
                |_| true,
                |_| true,
                |a| runs && a == "A",
                now,
            );
            let stayed = put.is_empty() && lines.is_empty() && !ledger[0].late;
            assert_eq!(
                stayed,
                kept && runs,
                "{why}, its owner's session running {runs}: {put:?} {lines:?}"
            );
        }
    }
}

/// On a day nobody is at work, a must past its outside time is still
/// said, once, and nothing else is said or moved: no late mark is
/// cleared or set on what no one's work was judged for.
#[test]
fn with_no_one_judged_only_a_must_past_its_outside_time_is_said() {
    let mut ledger = ledger("crashes:chrome");
    ledger.extend(self::ledger("crashes:tec"));
    ledger.extend(self::ledger("crashes:nix"));
    ledger.extend(self::ledger("crashes:biome"));
    must(&mut ledger[0], true, DAY, 9 * DAY);
    must(&mut ledger[1], true, DAY, 20 * DAY);
    must(&mut ledger[2], false, DAY, DAY);
    ledger[3].late = true;
    // Past its outside time too, but closed, back with its figure in, or
    // waiting on its change going live; and one said past an earlier
    // outside time, refiled with a later one now past too.
    for key in ["crashes:a", "crashes:b", "crashes:c", "crashes:d"] {
        ledger.extend(self::ledger(key));
    }
    for entry in &mut ledger[4..] {
        must(entry, true, DAY, 9 * DAY);
    }
    ledger[4].open = false;
    ledger[5].back = Some("d2".into());
    ledger[6].shown.word = Some(crate::findings::shown::Word {
        said: crate::findings::shown::Said::Change {
            text: "core #1".to_owned(),
            live: crate::findings::shown::Live::Merged,
        },
        at: 10 * DAY - 60,
    });
    ledger[7].said_past = Some(5 * DAY);
    let now = 10 * DAY;
    let first = past_outside_alone(&mut ledger, now);
    let again = past_outside_alone(&mut ledger, now + 1);
    let marks: Vec<(bool, Option<i64>)> = ledger.iter().map(|e| (e.late, e.said_past)).collect();
    assert_eq!(
        (first.len(), again.len(), marks),
        (
            2,
            0,
            vec![
                (true, Some(9 * DAY)),
                (false, None),
                (false, None),
                (true, None),
                (false, None),
                (false, None),
                (false, None),
                (true, Some(9 * DAY)),
            ],
        ),
        "a must past its outside time wasn't said once, or one closed, back or \
         awaiting a switch was said, or another was said or its mark moved: {first:?}"
    );
    assert!(
        first[0].text.starts_with("Past its outside time: "),
        "it wasn't said as past its outside time: {first:?}"
    );
}

/// A must past its outside time is said as that, not as its owner not
/// on it, since its owner may well be.
#[test]
fn a_must_past_its_outside_time_is_said_as_past_it() {
    let mut ledger = ledger("crashes:chrome");
    must(&mut ledger[0], true, DAY, 9 * DAY);
    let (_, lines) = put_late(&mut ledger, &[], |_| true, |_| true, |a| a == "A", 10 * DAY);
    assert_eq!(
        lines,
        ["Past its outside time: crashes:chrome got worse, open since d1, with A"],
        "a must past its time was said as its owner not on it"
    );
    let (_, again) = put_late(&mut ledger, &[], |_| true, |_| true, |a| a == "A", 11 * DAY);
    assert!(
        ledger[0].late && again.is_empty(),
        "a must said past its time lost its mark once its owner was on it, or was said again"
    );
}

/// `late` reads as the last day's word on its owner, so one back on it
/// is late no more and is said again once they leave it; a must said
/// late is said once more as its outside time passes, then not each
/// day.
#[test]
fn one_said_late_whose_owner_is_back_on_it_is_said_again_once_they_leave() {
    let mut ledger = ledger("crashes:chrome");
    ledger.extend(self::ledger("crashes:tec"));
    must(&mut ledger[1], true, DAY, 3 * DAY);
    for entry in &mut ledger {
        entry.late = true;
    }
    let (put, lines) = put_late(&mut ledger, &[], |_| true, |_| true, |a| a == "A", 4 * DAY);
    let late: Vec<bool> = ledger.iter().map(|e| e.late).collect();
    assert_eq!(
        (late, put.is_empty(), lines),
        (
            vec![false, true],
            true,
            vec!["Past its outside time: crashes:tec got worse, open since d1, with A".to_owned()]
        ),
        "one back on it stayed late, or one said late wasn't said past its outside time"
    );
    let (_, lines) = put_late(&mut ledger, &[], |_| true, |_| true, |_| false, 5 * DAY);
    assert_eq!(
        lines,
        ["Not on it: crashes:chrome got worse, open since d1, with A"],
        "one whose owner left it again wasn't said again, or one past its time was"
    );
}

#[test]
fn a_must_is_never_put_to_a_hub() {
    let mut ledger = ledger("crashes:chrome");
    ledger[0].kind = Some("hole".into());
    let hubs = [Hub::new("crashes:chrome", "H2", &["D"])];
    let (put, lines) = put_late(
        &mut ledger,
        &hubs,
        |_| true,
        |_| true,
        |_| false,
        2 * DAY + 1,
    );
    assert!(
        put.is_empty(),
        "a must left the quest that filed it: {put:?}"
    );
    assert_eq!(lines.len(), 1, "a must its owner isn't on wasn't said");
}

#[test]
fn the_hours_red_lines_gone_late_are_said_as_one_count() {
    let mut ledger = ledger("crashes:chrome");
    ledger[0].kind = Some("hole".into());
    for (key, owner, red) in [
        ("hour:a", "B", true),
        ("hour:b", "C", true),
        ("hour:c", "B", true),
        ("hour:miss:the host crashed", "D", false),
        ("hour:date", "E. Answer me first", false),
    ] {
        let mut drag = self::ledger(key).remove(0);
        drag.kind = Some("drag".into());
        drag.red = red;
        drag.owner = Some(owner.into());
        drag.words = key.to_owned();
        ledger.push(drag);
    }
    let (_, lines) = put_late(&mut ledger, &[], |_| true, |_| true, |_| false, 2 * DAY + 1);
    assert_eq!(
        lines,
        [
            "Not on it: crashes:chrome got worse, open since d1, with A",
            "Not on it: hour:miss:the host crashed, open since d1, with D",
            "Not on it: hour:date, open since d1, with an owner that reads as no address",
            "Not on it: 3 of the hour's red lines asked of their owners, with B, C"
        ],
        "the hour's red lines took a line each, the must or Joel's miss lost its own, or \
         an owner carrying words was said"
    );
    assert!(ledger.iter().all(|e| e.late), "one wasn't marked late");
}

/// Each line carries what Joel's order ranks it by: its finding's key,
/// and its owner while no hub round has moved it, never a holder a hub
/// chose; the red count carries each red line's, and counts one a
/// session filed over besides; and a must a session filed itself
/// carries nothing, whatever key and owner it chose, with an outside
/// time to beat or none, before that time and past it.
#[test]
fn each_line_for_the_orchestrator_carries_what_the_order_ranks_it_by() {
    let mut ledger = ledger("crashes:chrome");
    ledger.extend(self::ledger("crashes:tec"));
    let mut forged = self::ledger("switch.forged").remove(0);
    must(&mut forged, false, DAY, 2 * DAY);
    let mut timed = self::ledger("switch.timed").remove(0);
    must(&mut timed, true, DAY, 3 * DAY);
    // A red line a session filed over, as `cadence owe` on its key does.
    let mut taken = self::ledger("hour:c").remove(0);
    must(&mut taken, false, DAY, 2 * DAY);
    taken.red = true;
    ledger.extend([forged, timed, taken]);
    for (key, owner) in [("hour:a", "B"), ("hour:b", "C")] {
        let mut drag = self::ledger(key).remove(0);
        drag.kind = Some("drag".into());
        drag.evidence = format!("filed by cadence's hour from its {key} measure");
        drag.red = true;
        drag.owner = Some(owner.into());
        ledger.push(drag);
    }
    // Only crashes:tec has a hub, whose one holder takes it and then
    // isn't on it either, so the second read says it with no hub left,
    // and the timed must again, by then past its outside time.
    let hubs = [Hub::new("crashes:tec", "H", &["D"])];
    let mut carried = Vec::new();
    for at in [2 * DAY + 1, 4 * DAY] {
        let (_, lines) = super::put_late(&mut ledger, &hubs, |_| true, |_| true, |_| false, at);
        carried.extend(lines.into_iter().map(|l| (l.parts, l.counts)));
    }
    let part = |key: &str, owner: Option<&str>| Part {
        key: key.into(),
        owner: owner.map(str::to_owned),
    };
    assert_eq!(
        carried,
        [
            (vec![part("crashes:chrome", Some("A"))], 1),
            (vec![], 1),
            (vec![], 1),
            (
                vec![part("hour:a", Some("B")), part("hour:b", Some("C"))],
                3
            ),
            (vec![part("crashes:tec", None)], 1),
            (vec![], 1),
        ],
        "a line lost its finding's key, kept the holder a hub chose as its owner, the \
         red count lost one of its lines' or counted fewer than it says, or a session's \
         own must took a rank"
    );
}

/// The holder a finding was put to is on it while their session
/// answers, as its owner was.
#[test]
fn a_holder_whose_session_answers_keeps_a_finding_put_to_it() {
    let hubs = [Hub::new("crashes:chrome", "H2", &["D"])];
    for runs in [true, false] {
        let mut ledger = ledger("crashes:chrome");
        let (put, _) = put_late(
            &mut ledger,
            &hubs,
            |_| true,
            |_| true,
            |_| false,
            2 * DAY + 1,
        );
        assert_eq!(put.len(), 1, "not put to its hub: {ledger:?}");
        let (put, lines) = put_late(
            &mut ledger,
            &hubs,
            |_| true,
            |_| true,
            |a| runs && a == "D",
            3 * DAY + 2,
        );
        let stayed = put.is_empty() && lines.is_empty() && !ledger[0].late;
        assert_eq!(
            stayed, runs,
            "its holder's session running {runs}: {lines:?}"
        );
    }
}

#[test]
fn a_put_finding_stays_with_its_holder_until_it_reopens() {
    let mut ledger = ledger("crashes:chrome");
    let hubs = [Hub::new("crashes:chrome", "H2", &["D"])];
    let _ = put_late(
        &mut ledger,
        &hubs,
        |_| true,
        |_| true,
        |_| false,
        2 * DAY + 1,
    );
    let found_again = [found("crashes:chrome")];
    update(
        &mut ledger,
        &day("d2", 2 * DAY + 2),
        &found_again,
        &owners(),
        &BTreeSet::new(),
    );
    assert_eq!(
        ledger[0].owner.as_deref(),
        Some("D"),
        "the owner lines took back a finding put to a hub"
    );
    ledger[0].open = false;
    update(
        &mut ledger,
        &day("d5", 5 * DAY),
        &found_again,
        &owners(),
        &BTreeSet::new(),
    );
    assert_eq!(
        (ledger[0].owner.as_deref(), ledger[0].hub.as_deref()),
        (Some("A"), None),
        "a reopened finding went to its hub's holder rather than its owner"
    );
    assert!(
        ledger[0].put_to.is_empty(),
        "reopened, it may go to each again"
    );
}

#[test]
fn one_whose_holder_went_goes_back_to_its_owner_and_names_no_flag() {
    let mut ledger = ledger("crashes:chrome");
    let hubs = [Hub::new("crashes:chrome", "H2", &["D", "E"])];
    let _ = put_late(
        &mut ledger,
        &hubs,
        |_| true,
        |_| true,
        |_| false,
        2 * DAY + 1,
    );
    let gone: BTreeSet<String> = ["D".to_owned()].into();
    assert_eq!(
        super::super::gone::to_flag(&owners(), &ledger, &gone),
        BTreeSet::new(),
        "a hub's holder that went was named as a flag to change"
    );
    super::super::gone::update_without(
        &mut ledger,
        &day("d2", 2 * DAY + 2),
        &[found("crashes:chrome")],
        &owners(),
        &BTreeSet::new(),
        &gone,
    );
    let back = &ledger[0];
    assert_eq!(
        (back.owner.as_deref(), back.hub.as_deref()),
        (Some("A"), None),
        "it stayed with a holder that went: {back:?}"
    );
    let (again, _) = put_late(
        &mut ledger,
        &hubs,
        |a| a != "D",
        |a| a != "D",
        |_| false,
        5 * DAY,
    );
    assert_eq!(
        again.iter().map(|p| p.fit.as_str()).collect::<Vec<_>>(),
        ["E"],
        "late again, it went back to one that had it"
    );
}

#[test]
fn each_late_finding_put_is_a_need_of_cadences() {
    let put = [
        Put {
            key: "crashes:chrome".into(),
            words: vec!["chrome".into()],
            hub: "H2".into(),
            fit: "D".into(),
        },
        Put {
            key: "cadence".into(),
            words: vec!["cadence".into()],
            hub: "D".into(),
            fit: "D".into(),
        },
    ];
    // 01:25:46 on 19 November 2026, UTC.
    let needs = needs(&put, "CADENCE", 1_795_051_546_000, 130);
    assert_eq!(
        needs
            .iter()
            .map(|n| (n.id.as_str(), n.path.clone(), n.words.clone()))
            .collect::<Vec<_>>(),
        [
            (
                "CADENCE/mwmvcdcg.0",
                vec!["H2".to_owned(), "D".to_owned()],
                vec!["chrome".to_owned()]
            ),
            (
                "CADENCE/mwmvcdcg.1",
                vec!["D".to_owned()],
                vec!["cadence".to_owned()]
            ),
        ],
        "a put wasn't its need, by its place, its hub and holder and its subject's words"
    );
}
