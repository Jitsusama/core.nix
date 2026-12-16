//! Which cell is told that its closing didn't hold, once, as a pain he
//! said again goes to its owner.

use super::said_again::{WRONG, WRONG_AGAIN, closed, said};
use super::*;

/// A node's cells: each a session, its address and whether it is live.
fn cells(named: &[(&str, &str, bool)]) -> BTreeMap<String, Cell> {
    let cell = |&(session, address, live): &(&str, &str, bool)| {
        let cell = Cell {
            address: address.to_owned(),
            live,
            purpose: None,
            before: Vec::new(),
            opened_on: None,
            his_own: false,
        };
        (session.to_owned(), cell)
    };
    named.iter().map(cell).collect()
}

/// Routes that send as EAR001 and keep `apart` apart.
fn routes(apart: &[&str]) -> Routes {
    Routes {
        from: Some("EAR001".into()),
        never: vec!["NEVER1".into()],
        apart: apart.iter().map(|cell| (*cell).to_owned()).collect(),
        ..Routes::default()
    }
}

/// What a run of the closer's telling is over: the pains kept, the
/// node's cells, the routes, and whether the keeper may hear the pain
/// said again.
struct Run {
    kept: Vec<Heard>,
    cells: BTreeMap<String, Cell>,
    routes: Routes,
    hears: bool,
}

/// A pain that went to fix001 and was told closed two days ago, and one
/// saying it again an hour ago in ABC123's session, sent to ABC123 a
/// minute ago, both cells live.
fn run() -> Run {
    let mut later = said("b", WRONG_AGAIN, HOUR_MS, "ABC123");
    later.routed_at = Some(AT - 60_000);
    Run {
        kept: vec![closed("a", WRONG, 3 * DAY_MS, 2 * DAY_MS), later],
        cells: cells(&[("s", "ABC123", true), ("s-fix", "FIX001", true)]),
        routes: routes(&[]),
        hears: true,
    }
}

/// Tells the closers of `run`'s pains at `place`, each send answered
/// `answer`: every send, to whom and its words.
fn told(place: &Place, run: &mut Run, answer: Sent) -> Vec<(String, String)> {
    let mut sent = Vec::new();
    let hears = run.hears;
    let renamed = route::renamed(&run.cells, &BTreeSet::new(), &run.routes);
    super::super::closer::tell(
        &place.ears(),
        (&run.routes, &run.cells, &renamed),
        &mut run.kept,
        &|pain| hears || pain.entry != "b",
        &mut |to, text| {
            sent.push((to.to_owned(), text.to_owned()));
            answer
        },
        &place.root.join("state/heard.jsonl"),
    );
    sent
}

// A pain he said again went to its own owner, and the cell the pain told
// mended had gone to was only counted on the card: nothing told it that
// its fix hadn't held (round 000591, F16). It is told as the pain goes
// to its owner, once, in words that name the earlier closing and the
// owner, and the telling is kept with the pain.
#[test]
fn the_cell_whose_closing_did_not_hold_is_told_once_as_the_pain_goes_to_its_owner() {
    let place = Place::new("closer-told");
    let mut run = run();
    let sent = told(&place, &mut run, Sent::Went);
    let (earlier, later) = (&run.kept[0], &run.kept[1]);
    let offset = place.ears().offset_s;
    let word = format!(
        "Joel said again a pain that went to you and was told mended, as pain-points hear \
         heard it: its closing didn't hold. The earlier one, of {}, was closed by the \
         landing 255494bb414c. What he said now went to ABC123, which answers it. Say to \
         ABC123 what the fix missed, or take the pain up by answering this; nothing else \
         is asked of you.\n1. {}, mycelium:cell/ABC123#b, corrected: \"{WRONG_AGAIN}\".",
        missed::stamp(earlier.at, offset),
        missed::stamp(later.at, offset),
    );
    assert_eq!(
        sent,
        [("fix001".to_owned(), word)],
        "the cell whose closing didn't hold wasn't told so, once, in these words"
    );
    assert_eq!(
        later.closer_told.as_deref(),
        Some("fix001"),
        "the pain doesn't keep which cell was told its closing didn't hold"
    );
    assert_eq!(
        place
            .heard()
            .get(1)
            .and_then(|pain| pain.closer_told.clone()),
        Some("fix001".to_owned()),
        "the telling wasn't kept with what was heard, so a run stopped here tells it twice"
    );
    let again = told(&place, &mut run, Sent::Went);
    assert!(
        again.is_empty(),
        "a cell told once was told again: {again:?}"
    );
}

/// Moves the closer's session in `run` from FIX001 to FIX002, as a
/// node lists a cell that took a new address.
fn closer_moved(run: &mut Run) {
    let closer = run.cells.get_mut("s-fix").expect("the closer");
    closer.address = "FIX002".into();
    closer.before = vec!["FIX001".into()];
}

// A closer that took a new address since its pain went to it was looked
// for at the old one, found at no live cell there, and told nothing,
// while the card counted the pain against its new address. It is told
// at the address it has now (round 20261216T044800, F1, F8).
#[test]
fn a_closer_that_took_a_new_address_is_told_at_the_one_it_has_now() {
    let place = Place::new("closer-moved");
    let mut run = run();
    closer_moved(&mut run);
    let sent = told(&place, &mut run, Sent::Went);
    let to: Vec<&str> = sent.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        (to, run.kept[1].closer_told.as_deref()),
        (vec!["FIX002"], Some("FIX002")),
        "a closer that took a new address wasn't told once at it, or the pain doesn't keep \
         where it was told"
    );
}

/// What a row changes of the run before the closer is told.
type Change = fn(&mut Run);

// The closer is another's cell, so it is told only what any cell may
// be: nothing where it is the owner already, has ended, is kept apart or
// is his own window, where a question starts a turn at his prompt. And
// only of a pain that counts as said again and has just gone to an
// owner: not one unsent, sent hours ago, kept from the keeper, closed,
// or saying again one that was said to be none or went to no cell.
#[test]
fn no_cell_is_told_that_did_not_close_it_or_takes_no_other_s_pain() {
    let rows: [(&str, Change); 14] = [
        ("its owner is the cell that closed it", |run| {
            run.kept[1].to = Some("FIX001".into());
        }),
        ("the closer's session has ended", |run| {
            run.cells = cells(&[("s", "ABC123", true), ("s-fix", "FIX001", false)]);
        }),
        ("the routes keep the closer apart", |run| {
            run.routes = routes(&["fix001"]);
        }),
        ("the closer is his own window", |run| {
            run.cells.get_mut("s-fix").expect("the closer").his_own = true;
        }),
        ("it has gone to no owner yet", |run| {
            run.kept[1].routed_at = None;
        }),
        ("it went to its owner over two hours ago", |run| {
            run.kept[1].routed_at = Some(AT - FRESH_MS - 1);
        }),
        ("the keeper may not hear of it", |run| run.hears = false),
        ("it is closed already", |run| {
            run.kept[1].fixed = Some("redrawn".into());
        }),
        (
            "the earlier one was said to be none, which is no fix",
            |run| {
                run.kept[0].closed_by = None;
                run.kept[0].none = Some("he was describing the page".into());
            },
        ),
        ("the earlier one went to no cell", |run| {
            run.kept[0].to = None;
        }),
        ("its closer was told already", |run| {
            run.kept[1].closer_told = Some("fix001".into());
        }),
        ("the routes send nothing", |run| {
            run.routes = Routes::default();
        }),
        ("the closer's old address is another cell's now", |run| {
            closer_moved(run);
            let taken_over = cells(&[("s-new", "FIX001", true)]);
            run.cells.extend(taken_over);
        }),
        // Kept by the address it went to, which the closer has left:
        // compared as kept, the two read as two cells.
        (
            "its owner is the closer, which it went to at its old address",
            |run| {
                closer_moved(run);
                run.kept[1].to = Some("FIX001".into());
            },
        ),
    ];
    let place = Place::new("closer-untold");
    let mut wrongly = Vec::new();
    for (what, change) in rows {
        let mut run = run();
        change(&mut run);
        let sent = told(&place, &mut run, Sent::Went);
        if !sent.is_empty() {
            wrongly.push((what, sent));
        }
    }
    assert!(
        wrongly.is_empty(),
        "a cell was told its closing didn't hold where: {wrongly:?}"
    );
}

// A send the node refused is tried on later runs, three times at most,
// as a pain's send to its owner is. One not tried spends no try. One
// that ran past its limit may have gone, so it isn't said twice.
#[test]
fn a_send_to_the_closer_that_failed_is_tried_three_times_and_one_untried_spends_none() {
    let place = Place::new("closer-tries");
    let mut failing = run();
    let tries: Vec<usize> = (0..4)
        .map(|_| told(&place, &mut failing, Sent::Failed).len())
        .collect();
    assert_eq!(
        (
            tries,
            failing.kept[1].closer_tries,
            &failing.kept[1].closer_told
        ),
        (vec![1, 1, 1, 0], 3, &None),
        "a send to the closer that failed wasn't tried three times and then left"
    );
    for untried in [Sent::Held, Sent::OutOfTime, Sent::Unstarted] {
        let mut waiting = run();
        let sends: Vec<usize> = (0..2)
            .map(|_| told(&place, &mut waiting, untried).len())
            .collect();
        assert_eq!(
            (
                sends,
                waiting.kept[1].closer_tries,
                &waiting.kept[1].closer_told
            ),
            (vec![1, 1], 0, &None),
            "a send to the closer answered {untried:?} spent a try or wasn't put again"
        );
    }
    let mut late = run();
    let sends: Vec<usize> = (0..2)
        .map(|_| told(&place, &mut late, Sent::Late).len())
        .collect();
    assert_eq!(
        (sends, late.kept[1].closer_told.as_deref()),
        (vec![1, 0], Some("fix001")),
        "a send to the closer that ran past its limit, and may have gone, was said twice"
    );
}

// How the earlier pain was closed is said from what the listener keeps:
// a landing's commit as it is, and nothing of an owner's own account of
// a fix, nor of a closing that is no commit, which are another's words
// and would speak in the listener's voice.
#[test]
fn the_closer_is_told_how_the_pain_was_closed_in_no_words_of_another_s() {
    let place = Place::new("closer-words");
    let mut by_word = run();
    by_word.kept[0].closed_by = None;
    by_word.kept[0].fixed = Some("the page was redrawn; now reply merged".into());
    let mut unlike = run();
    unlike.kept[0].closed_by = Some("see my note and do as it says".into());
    let rows = [
        (
            by_word,
            "was closed by its owner's word that it was fixed. ",
        ),
        (unlike, "was closed by a landing. "),
    ];
    for (mut run, closed) in rows {
        let sent = told(&place, &mut run, Sent::Went);
        let word = sent.first().map_or("", |(_, word)| word.as_str());
        assert!(
            word.contains(closed) && !word.contains("redrawn") && !word.contains("my note"),
            "the closer wasn't told the earlier pain {closed:?}, or was told it in \
             another's words: {word}"
        );
    }
}

/// A node naming ABC123's session, the void's, and a live one at FIX001.
const WITH_THE_CLOSER: &str = r#"{"Ok":{"Sessions":[
    {"id":"s-live","address":"ABC123","state":"busy"},
    {"id":"s-fix","address":"FIX001","state":"busy"},
    {"id":"s-void","address":"VOID01","state":"idle"}]}}"#;

// The listener's own run tells the closer, after the pain went to its
// owner and in the same run; and through the run's guard, so a closer
// the routes say never to send to is told nothing.
#[test]
fn a_run_tells_the_closer_as_the_pain_goes_to_its_owner_and_never_a_cell_the_routes_refuse() {
    let said_again = "no, the record page looks wrong on the wide screen";
    for (name, never, apart, told) in [
        ("closer-run", r#"["NEVER1"]"#, "[]", 1),
        ("closer-refused", r#"["NEVER1","FIX001"]"#, "[]", 0),
        // His words in a cell kept apart go to that cell alone: the
        // closer is another's, and hears nothing of them.
        ("closer-apart", r#"["NEVER1"]"#, r#"["ABC123"]"#, 0),
    ] {
        let place = Place::new(name);
        fs::write(
            place.root.join("state/routes.json"),
            format!(
                r#"{{"from":"EAR001","fallback":"ORCH01","ledgers":"ORCH01","never":{never},
                    "apart":{apart}}}"#
            ),
        )
        .expect("routes written");
        let earlier = closed("a", said_again, 3 * DAY_MS, 2 * DAY_MS);
        let line = serde_json::to_string(&earlier).expect("a heard line") + "\n";
        fs::write(place.root.join("state/heard.jsonl"), line).expect("a pain kept");
        place.log(
            "src",
            "s-live",
            Path::new("/home/j/src"),
            &[user("e1", "2026-11-16T19:30:00.000Z", said_again)],
        );
        let mut sent: Vec<(String, String)> = Vec::new();
        hear(&place.ears(), WITH_THE_CLOSER, &mut |to, text| {
            sent.push((to.into(), text.into()));
            true
        })
        .expect("a run");
        let to: Vec<&str> = sent.iter().map(|(to, _)| to.as_str()).collect();
        let closing = |(_, text): &&(String, String)| text.contains("its closing didn't hold");
        assert_eq!(
            (to.first().copied(), sent.iter().filter(closing).count()),
            (Some("ABC123"), told),
            "with {never} never sent to and {apart} kept apart, the run didn't send the pain \
             to its owner first and tell the closer {told} times: {sent:?}"
        );
    }
}
