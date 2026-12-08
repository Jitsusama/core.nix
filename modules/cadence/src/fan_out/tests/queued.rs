//! The cases of the merge requests' table: which request costs its
//! writer, whom each is told to, and how the table and the heads' hubs
//! are read.

use std::fs;

use super::*;
use crate::fan_out::copies::{self, hubs, table};
use crate::fan_out::merges::{lines, record, unjudged_of};

const HEADER: &str = "change\tbranch\tasked\tended\tcode\tasked_head\thead\tblockers";

/// A request of `change` still standing, asked `ago` seconds before
/// [`NOW`], with `blockers` things barring its merge.
pub(super) fn standing(change: &str, ago: i64, blockers: &str) -> String {
    format!(
        "{change}\tb-{change}\t{}\t-\t\taaa\taaa\t{blockers}",
        at(ago)
    )
}

/// A request of `change` asked an hour before [`NOW`] at head `aaa`
/// and ended `ago` seconds before it for `code`, its change now at
/// `head`. Its number stands alone, as the table's reader writes it: a
/// row opening `#` is a note of its keeper's, and read as none.
fn ended(change: &str, ago: i64, code: &str, head: &str) -> String {
    format!(
        "{change}\tb-{change}\t{}\t{}\t{code}\taaa\t{head}\t-",
        at(3600),
        at(ago)
    )
}

pub(super) fn rows(requests: &[String]) -> Vec<copies::Row> {
    let text = format!("{HEADER}\n{}", requests.join("\n"));
    table(&text, "change").expect("the table reads")
}

/// Each of `changes` with HUBAAA as its hub.
pub(super) fn hubbed(changes: &[&str]) -> BTreeMap<String, String> {
    changes
        .iter()
        .map(|change| ((*change).to_owned(), "HUBAAA".to_owned()))
        .collect()
}

#[test]
fn a_request_standing_forty_minutes_with_nothing_to_approve_is_said_once_to_its_hub() {
    let scene = Scene::new();
    let hubs = hubbed(&["201", "202", "203", "204"]);
    let asked = rows(&[
        standing("201", 2500, "0"),
        standing("202", 2500, "1"),
        standing("203", 600, "0"),
        standing("204", 2500, "-"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &asked, &hubs, &mut state);
    assert_eq!(told(&due), ["HUBAAA"], "{due:?}");
    assert!(
        due[0].text.contains(
            "merge requests of your changes costing their writers now, 1: #201 (b-201) stands \
             41 min."
        ) && due[0].text.contains("read what its batch waits on"),
        "{}",
        due[0].text
    );
    for waits in ["#202", "#203", "#204"] {
        assert!(
            !due[0].text.contains(waits),
            "one waiting on an approval, asked ten minutes ago, or with its bars unread was \
             said: {}",
            due[0].text
        );
    }
    let again = lines(&scene.look(NOW + 600), &asked, &hubs, &mut state);
    assert_eq!(again, Vec::new(), "a request already said was said again");
    // A read that leaves its bars unread says nothing either way: the
    // request stays said, and isn't said again once they read anew.
    let unread = rows(&[standing("201", 2500, "-")]);
    let blind = lines(&scene.look(NOW + 660), &unread, &hubs, &mut state);
    let seen = lines(&scene.look(NOW + 720), &asked, &hubs, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "a request said before was said again once its bars read anew"
    );
    // Asked again ten minutes on: another request, due once it too has
    // stood forty minutes.
    let anew = rows(&[standing("201", -600, "0")]);
    let early = lines(&scene.look(NOW + 1200), &anew, &hubs, &mut state);
    assert_eq!(early, Vec::new(), "a request ten minutes old was said");
    assert!(
        state.merges.is_empty(),
        "a request gone from the table stayed kept: {:?}",
        state.merges
    );
    let late = lines(&scene.look(NOW + 3600), &anew, &hubs, &mut state);
    assert_eq!(
        told(&late),
        ["HUBAAA"],
        "a new request of a change said before went unsaid: {late:?}"
    );
}

#[test]
fn a_request_refused_and_left_thirty_minutes_goes_to_its_hub_or_the_keeper_of_merges() {
    let mut scene = Scene::new();
    let mut hubs = hubbed(&["215"]);
    hubs.insert("216".to_owned(), "GONE00".to_owned());
    let asked = rows(&[
        ended("211", 2000, "admission_failed", "aaa"),
        ended("212", 2000, "admission_failed", "bbb"),
        ended("213", 2000, "user_dequeue", "aaa"),
        ended("214", 600, "admission_failed", "aaa"),
        ended("215", 2000, "-", "aaa"),
        ended("216", 2000, "ci_failure", "aaa"),
        ended("217", 90_000, "ci_failure", "aaa"),
        // Neither head read: nothing says its writer left it.
        ended("218", 2000, "ci_failure", "-").replace("\taaa\t-\t-", "\t-\t-\t-"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &asked, &hubs, &mut state);
    assert_eq!(
        told(&due),
        ["HUBAAA"],
        "with no keeper of merges, one with no hub under the lead was told: {due:?}"
    );
    assert!(
        due[0]
            .text
            .contains("now, 1: #215 (b-215) ended refused 33 min ago.")
            && due[0]
                .text
                .contains("ask again once its required checks pass"),
        "{}",
        due[0].text
    );
    assert_eq!(
        state.merges.len(),
        1,
        "one told to nobody was kept as said: {:?}",
        state.merges
    );
    scene
        .who
        .keepers
        .insert("merges".to_owned(), "MERGE1".to_owned());
    let due = lines(&scene.look(NOW + 600), &asked, &hubs, &mut state);
    assert_eq!(told(&due), ["MERGE1"], "{due:?}");
    assert!(
        due[0].text.contains(
            "now, 2, whose changes the heads' table gives no hub under LEAD01, so each one's \
             writer is yours to tell: #211 (b-211) ended admission_failed 43 min ago; #216 \
             (b-216) ended ci_failure 43 min ago."
        ),
        "{}",
        due[0].text
    );
    for theirs in ["#212", "#213", "#214", "#217", "#218"] {
        assert!(
            !due[0].text.contains(theirs),
            "one with a new head or its heads unread, taken out by its writer, or ended ten \
             minutes or a day ago was said: {}",
            due[0].text
        );
    }
    // A read that leaves a said refusal's head unread says nothing
    // either way: it stays said, and isn't said again once it reads.
    let unread = rows(&[
        ended("211", 2000, "admission_failed", "-"),
        ended("215", 2000, "-", "aaa").replace("\taaa\taaa\t-", "\t-\taaa\t-"),
        ended("216", 2000, "ci_failure", "aaa"),
    ]);
    let blind = lines(&scene.look(NOW + 660), &unread, &hubs, &mut state);
    let seen = lines(&scene.look(NOW + 720), &asked, &hubs, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "a refusal said before was said again once its heads read anew"
    );
}

#[test]
fn three_requests_standing_at_once_are_said_to_the_lead_once_while_three_stand() {
    let scene = Scene::new();
    let hubs = BTreeMap::new();
    let three = rows(&[
        standing("221", 2500, "0"),
        standing("222", 3000, "0"),
        standing("223", 9000, "0"),
    ]);
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &three, &hubs, &mut state);
    assert_eq!(
        told(&due),
        ["LEAD01"],
        "with no hub and no keeper, more than the lead's line was due: {due:?}"
    );
    assert!(
        due[0].text.contains(
            "3 merge requests have stood in the queue forty minutes or more with nothing left \
             to approve: #221 (b-221) stands 41 min; #222 (b-222) stands 50 min; #223 (b-223) \
             stands 150 min."
        ),
        "{}",
        due[0].text
    );
    let again = lines(&scene.look(NOW + 600), &three, &hubs, &mut state);
    assert_eq!(again, Vec::new(), "the queue's spell was said twice");
    // One's bars unread for a read: it may stand still, so the spell
    // holds and isn't said again once they read anew.
    let unread = rows(&[
        standing("221", 2500, "0"),
        standing("222", 3000, "0"),
        standing("223", 9000, "-"),
    ]);
    let blind = lines(&scene.look(NOW + 660), &unread, &hubs, &mut state);
    let seen = lines(&scene.look(NOW + 720), &three, &hubs, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "a spell said was said again after a read that left one's bars unread"
    );
    let two = rows(&[standing("221", 2500, "0"), standing("222", 3000, "0")]);
    let fewer = lines(&scene.look(NOW + 1200), &two, &hubs, &mut state);
    assert_eq!(fewer, Vec::new(), "two standing were said to the lead");
    let anew = lines(&scene.look(NOW + 1800), &three, &hubs, &mut state);
    assert_eq!(
        told(&anew),
        ["LEAD01"],
        "a spell begun again after it ended went unsaid: {anew:?}"
    );
}

// When a said request was asked, or when a said refusal ended, unread
// for one read: its key holds the first and its age the second, and
// neither is let go. Both are counted for the run's own line.
#[test]
fn a_request_said_stays_said_while_its_asked_or_its_end_reads_as_no_time() {
    let scene = Scene::new();
    let hubs = hubbed(&["201", "215"]);
    let whole = rows(&[standing("201", 2500, "0"), ended("215", 2000, "-", "aaa")]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &whole, &hubs, &mut state);
    assert_eq!(told(&first), ["HUBAAA"], "{first:?}");
    assert_eq!(
        state.merges.len(),
        2,
        "the one standing and the one refused weren't both said: {:?}",
        state.merges
    );
    let partial = rows(&[
        standing("201", 2500, "0").replace(&at(2500), "-"),
        ended("215", 2000, "-", "aaa").replace(&at(2000), "soon"),
    ]);
    assert_eq!(
        (unjudged_of(&whole), unjudged_of(&partial)),
        (0, 2),
        "the rows with a part unread weren't counted as they are"
    );
    let blind = lines(&scene.look(NOW + 600), &partial, &hubs, &mut state);
    let seen = lines(&scene.look(NOW + 1200), &whole, &hubs, &mut state);
    assert_eq!(
        (blind, seen),
        (Vec::new(), Vec::new()),
        "a request said before was said again once its times read anew"
    );
}

// The queue's spell is held by a request that may have stood long
// with its bars unread, not by one asked ten minutes ago nor by one
// that ended with a head unread. A spell over a day old isn't ended
// by one read gone blind: rows unread hold it a day from the first
// read that left it to them, and no longer.
#[test]
fn the_queues_spell_is_held_only_by_one_that_may_stand_long_and_for_a_day() {
    let scene = Scene::new();
    let hubs = BTreeMap::new();
    let both = [standing("221", 2500, "0"), standing("222", 3000, "0")];
    let with = |third: String| rows(&[both[0].clone(), both[1].clone(), third]);
    let three = with(standing("223", 9000, "0"));
    let mut state = State::default();
    let mut now = NOW;
    for third in [
        standing("224", 600, "-"),
        ended("225", 2000, "ci_failure", "-"),
    ] {
        let due = lines(&scene.look(now), &three, &hubs, &mut state);
        assert_eq!(
            told(&due),
            ["LEAD01"],
            "three standing went unsaid: {due:?}"
        );
        let fewer = lines(&scene.look(now + 600), &with(third), &hubs, &mut state);
        assert!(
            fewer.is_empty() && state.queue_stood.is_none(),
            "one that can't have stood long held the spell: {fewer:?}"
        );
        now += 1200;
    }
    let stuck = with(standing("223", 9000, "-"));
    let due = lines(&scene.look(now), &three, &hubs, &mut state);
    assert_eq!(
        told(&due),
        ["LEAD01"],
        "three standing went unsaid: {due:?}"
    );
    // Two days into the spell, one read gone blind, then all three read.
    let blind = lines(&scene.look(now + 172_800), &stuck, &hubs, &mut state);
    let seen = lines(&scene.look(now + 173_400), &three, &hubs, &mut state);
    assert!(
        blind.is_empty() && seen.is_empty() && state.queue_unproven.is_none(),
        "a spell over a day old was said again after one read gone blind, or the hold \
         outlived that read: {blind:?} {seen:?}"
    );
    let base = now + 174_000;
    let held = lines(&scene.look(base), &stuck, &hubs, &mut state);
    let still = lines(&scene.look(base + 86_399), &stuck, &hubs, &mut state);
    assert!(
        held.is_empty() && still.is_empty() && state.queue_stood.is_some(),
        "a row unread under a day ended the spell, or a line was due: {held:?} {still:?}"
    );
    let over = lines(&scene.look(base + 86_400), &stuck, &hubs, &mut state);
    assert!(
        over.is_empty() && state.queue_stood.is_none() && state.queue_unproven.is_none(),
        "a row that never reads held the spell past a day: {over:?}"
    );
    let anew = lines(&scene.look(base + 86_460), &three, &hubs, &mut state);
    assert_eq!(
        told(&anew),
        ["LEAD01"],
        "three standing a day on went unsaid: {anew:?}"
    );
}

// A request standing whose `asked` went unread, or whose change did,
// may be one of three: it holds the queue's spell, where one barred
// by an approval holds none whatever else of it went unread.
#[test]
fn a_request_with_its_asked_or_its_change_unread_holds_the_queues_spell() {
    let scene = Scene::new();
    let hubs = BTreeMap::new();
    let third = |blockers: &str| standing("233", 9000, blockers);
    let with = |last: String| rows(&[standing("231", 2500, "0"), standing("232", 3000, "0"), last]);
    let three = with(third("0"));
    let mut state = State::default();
    let due = lines(&scene.look(NOW), &three, &hubs, &mut state);
    assert_eq!(
        told(&due),
        ["LEAD01"],
        "three standing went unsaid: {due:?}"
    );
    let mut now = NOW;
    for unread in [
        third("0").replace(&at(9000), "-"),
        third("0").replacen("233", "-", 1),
    ] {
        now += 600;
        let blind = lines(&scene.look(now), &with(unread), &hubs, &mut state);
        assert!(
            blind.is_empty() && state.queue_stood.is_some(),
            "a request that may stand, a part of it unread, ended the queue's spell: {blind:?}"
        );
    }
    let seen = lines(&scene.look(now + 600), &three, &hubs, &mut state);
    assert_eq!(
        seen,
        Vec::new(),
        "the queue's spell was said again once every part read anew"
    );
    let barred = rows(&[
        standing("231", 2500, "0"),
        standing("232", 3000, "0"),
        third("2").replace(&at(9000), "-"),
        third("2").replacen("233", "-", 1),
    ]);
    let fewer = lines(&scene.look(now + 1200), &barred, &hubs, &mut state);
    assert!(
        fewer.is_empty() && state.queue_stood.is_none(),
        "a request barred by an approval, its asked or its change unread, held the spell: \
         {fewer:?}"
    );
}

// The `:` after a change's number keeps a row with its asked unread
// from holding what was said of a change whose number opens the same.
#[test]
fn a_row_with_its_asked_unread_holds_only_its_own_changes_requests() {
    let scene = Scene::new();
    let hubs = hubbed(&["1", "12"]);
    let said = rows(&[ended("12", 2000, "-", "aaa")]);
    let mut state = State::default();
    let first = lines(&scene.look(NOW), &said, &hubs, &mut state);
    assert!(
        told(&first) == ["HUBAAA"] && state.merges.len() == 1,
        "a refusal left half an hour went unsaid or unkept: {first:?}"
    );
    let other = rows(&[standing("1", 2500, "0").replace(&at(2500), "-")]);
    let later = lines(&scene.look(NOW + 600), &other, &hubs, &mut state);
    assert!(
        later.is_empty() && state.merges.is_empty(),
        "change 1's row, its asked unread, held what was said of change 12: {:?}",
        state.merges
    );
    // A row that names no change may be any of them, and holds all.
    let again = lines(&scene.look(NOW + 1200), &said, &hubs, &mut state);
    let nameless = rows(&[ended("12", 2000, "-", "aaa").replacen("12", "-", 1)]);
    let blind = lines(&scene.look(NOW + 1800), &nameless, &hubs, &mut state);
    assert!(
        told(&again) == ["HUBAAA"] && blind.is_empty() && state.merges.len() == 1,
        "a row that names no change let go what was said: {again:?} {:?}",
        state.merges
    );
}

// What the run says of its own read on stderr counts the rows a part
// of which went unread, one that names no change among them.
#[test]
fn the_runs_own_line_counts_the_requests_with_a_part_unread() {
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("merge-asks.tsv");
    let requests = [
        standing("201", 2500, "0"),
        standing("202", 2500, "-"),
        standing("203", 2500, "0").replacen("203", "-", 1),
    ];
    fs::write(&path, format!("{HEADER}\n{}\n", requests.join("\n"))).expect("the table");
    fs::write(
        folder.path().join("merge-asks.tsv.read"),
        "2026-12-07T05:40:00Z\n",
    )
    .expect("the stamp");
    let scene = Scene::new();
    let mut state = State::default();
    let unit = Asked {
        merges: Some(path),
        ..Asked::default()
    };
    let (_, read_as) = further(&unit, &scene.look(NOW), &mut state, Err("unasked"));
    assert!(
        read_as
            .iter()
            .any(|read| read == "3 merge requests read, 2 of them with a part unread"),
        "the run's line didn't count the requests with a part unread: {read_as:?}"
    );
}

#[test]
fn the_table_is_read_by_its_stamp_and_a_changes_hub_from_the_heads_copy() {
    let folder = tempfile::tempdir().expect("a folder");
    let at_path = |name: &str| folder.path().join(name);
    let asks = at_path("merge-asks.tsv");
    assert_eq!(record(&asks, NOW), Ok(None), "no table yet");
    fs::write(&asks, format!("{HEADER}\n{}\n", standing("201", 60, "0"))).expect("the table");
    fs::write(at_path("merge-asks.tsv.read"), "2026-12-07T05:40:00Z\n").expect("the stamp");
    let read = record(&asks, NOW).expect("a fresh table reads");
    assert_eq!(
        read.map(|rows| rows.len()),
        Some(1),
        "the table's one request went unread"
    );
    assert_eq!(
        record(&asks, NOW + 900),
        Err("it was last copied 17 min ago".to_owned()),
        "a table three rounds old was read"
    );
    assert_eq!(
        hubs(folder.path(), NOW),
        BTreeMap::new(),
        "hubs were read with no heads' copy there"
    );
    fs::write(
        at_path("trust-heads.tsv"),
        "sha\tchange\tzone\treader\tstate\tsince\twaits_on\thub\n\
         aaa\t#2641686\tareas/x\tREADR1\thanded\t2026-12-07T05:00Z\t\tHUBAAA\n\
         bbb\t2641143\tareas/y\tREADR1\treading\t2026-12-07T05:00Z\t\t\n",
    )
    .expect("the heads");
    fs::write(at_path("trust-heads.tsv.read"), "2026-12-07T05:40:00Z\n").expect("the stamp");
    assert_eq!(
        hubs(folder.path(), NOW),
        BTreeMap::from([("2641686".to_owned(), "HUBAAA".to_owned())]),
        "a change's hub went unread, or one with no hub was given one"
    );
}
