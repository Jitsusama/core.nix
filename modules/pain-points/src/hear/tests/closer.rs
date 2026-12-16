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
/// node's cells, the routes, whether the keeper may hear the pain said
/// again, and what its last telling said it gave up on.
struct Run {
    kept: Vec<Heard>,
    cells: BTreeMap<String, Cell>,
    routes: Routes,
    hears: bool,
    gave_up: Option<String>,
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
        gave_up: None,
    }
}

/// Tells the closers of `run`'s pains at `place`, each send answered
/// `answer`: every send, to whom and its words.
fn told(place: &Place, run: &mut Run, answer: Sent) -> Vec<(String, String)> {
    let mut sent = Vec::new();
    let hears = run.hears;
    let renamed = route::renamed(&run.cells, &BTreeSet::new(), &run.routes);
    run.gave_up = super::super::closer::tell(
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
         ABC123 what the fix missed; nothing else is asked of you.\n\
         1. {}, mycelium:cell/ABC123#b, corrected: \"{WRONG_AGAIN}\".",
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

// The owner was named as the pain kept it, by the address it went to: a
// closer asked to say what its fix missed was sent to an address its
// owner had left (round 20261216T065003337, F21). It is named by the
// address its cell has now.
#[test]
fn the_closer_is_told_the_owner_by_the_address_it_has_now() {
    let place = Place::new("closer-owner-moved");
    let mut run = run();
    let owner = run.cells.get_mut("s").expect("the owner");
    owner.address = "ABC456".into();
    owner.before = vec!["ABC123".into()];
    let sent = told(&place, &mut run, Sent::Went);
    let word = sent.first().map_or("", |(_, word)| word.as_str());
    assert!(
        word.contains("went to ABC456, which answers it. Say to ABC456 what the fix missed")
            && !word.contains("ABC123"),
        "the closer was told the owner by an address it has left: {word}"
    );
}

// Each pain that said a closed one again put its closer a question of
// its own, so three repeats were three turns, each numbered «1.»
// (round 20261216T044800, F2, F7, F22). A closer is told once of a
// closing that didn't hold, by the first pain kept that says it again,
// on that run and on every later one.
#[test]
fn a_closer_is_told_once_of_a_closing_however_many_pains_say_it_again() {
    let place = Place::new("closer-once-a-closing");
    let mut run = run();
    for (entry, ago) in [("c", HOUR_MS / 2), ("d", HOUR_MS / 4)] {
        let mut repeat = said(entry, WRONG_AGAIN, ago, "ABC123");
        repeat.routed_at = Some(AT - 60_000);
        run.kept.push(repeat);
    }
    let first = told(&place, &mut run, Sent::Went).len();
    let later = told(&place, &mut run, Sent::Went).len();
    let told_of: Vec<Option<&str>> = run.kept[1..]
        .iter()
        .map(|pain| pain.closer_told.as_deref())
        .collect();
    assert_eq!(
        (first, later, told_of),
        (1, 0, vec![Some("fix001"), None, None]),
        "three pains saying one closing again didn't tell its closer once, by the first"
    );
    // A closer that took a new address since it was told is the same
    // cell, and is told nothing more of that closing.
    closer_moved(&mut run);
    let moved = told(&place, &mut run, Sent::Went);
    assert!(
        moved.is_empty(),
        "a closer told once was told again at its new address: {moved:?}"
    );
}

// One window of his own that has ended, at the address a live cell of
// another's has now, is no prompt of his to start a turn at: the live
// cell is told (round 20261216T044800, F4, F9).
#[test]
fn a_closer_live_beside_an_ended_window_of_his_own_at_its_address_is_told() {
    let place = Place::new("closer-beside-ended");
    let mut run = run();
    run.cells.extend(cells(&[("s-his", "FIX001", false)]));
    run.cells.get_mut("s-his").expect("his window").his_own = true;
    let sent = told(&place, &mut run, Sent::Went);
    assert_eq!(
        sent.len(),
        1,
        "a live closer wasn't told because a window of his own once had its address"
    );
}

/// What a row changes of the run before the closer is told.
type Change = fn(&mut Run);

// The closer is another's cell, so it is told only what any cell may
// be: nothing where it is the owner already, has ended, is kept apart or
// is his own window, where a question starts a turn at his prompt. And
// only of a pain that counts as said again and has just gone to an
// owner: not one unsent, sent hours ago, kept from the keeper, closed,
// or saying again one that was said to be none or went to no cell. Nor
// is one he said to the void, which counts in nothing said again, nor a
// stall, nor one marked as said in a cell kept apart. The fallback and
// the ledgers' keeper are told nothing either: each is sent a pain no
// owner has, and a turn there for one an owner answers is one more of
// his words where none was asked (round 20261216T044800, F23).
#[test]
fn no_cell_is_told_that_did_not_close_it_or_takes_no_other_s_pain() {
    let rows: [(&str, Change); 20] = [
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
        ("the closer is the ledgers' keeper", |run| {
            run.routes.ledgers = Some("fix001".into());
        }),
        ("the closer is the fallback", |run| {
            run.routes.fallback = Some("FIX001".into());
        }),
        (
            "a window of his own is live at the closer's address too",
            |run| {
                run.cells.extend(cells(&[("s-his", "FIX001", true)]));
                run.cells.get_mut("s-his").expect("his window").his_own = true;
            },
        ),
        ("he said it to the void", |run| run.kept[1].void = true),
        ("it is a stall and no words of his", |run| {
            run.kept[1].kinds = vec![stalled::KIND.to_owned()];
        }),
        ("it is marked as said in a cell kept apart", |run| {
            run.kept[1].apart_at = Some(AT);
        }),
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
// that ran past its limit may have gone, so it isn't said twice. The
// tries are kept with what was heard, and the run that spends the last
// says so once: three failed sends ended with nothing said anywhere
// (round 20261216T044800, F11, F24).
#[test]
fn a_send_to_the_closer_that_failed_is_tried_three_times_and_one_untried_spends_none() {
    let place = Place::new("closer-tries");
    let mut failing = run();
    let tries: Vec<(usize, Option<String>)> = (0..4)
        .map(|_| {
            let sends = told(&place, &mut failing, Sent::Failed).len();
            (sends, failing.gave_up.take())
        })
        .collect();
    let gave_up = "gave up telling 1 cells their closing didn't hold, as the node never took \
                   it after 3 sends each";
    assert_eq!(
        (
            tries,
            failing.kept[1].closer_tries,
            &failing.kept[1].closer_told
        ),
        (
            vec![
                (1, None),
                (1, None),
                (1, Some(gave_up.to_owned())),
                (0, None)
            ],
            3,
            &None
        ),
        "a send to the closer that failed wasn't tried three times and then left, said once \
         by the run that left it"
    );
    assert_eq!(
        place.heard().get(1).map(|pain| pain.closer_tries),
        Some(3),
        "the tries weren't kept with what was heard, so a run started again tries anew"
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
    // An empty one is every hex letter it has, and was said as a commit.
    let mut empty = run();
    empty.kept[0].closed_by = Some(String::new());
    let rows = [
        (
            by_word,
            "was closed by its owner's word that it was fixed. ",
        ),
        (unlike, "was closed by a landing. "),
        (empty, "was closed by a landing. "),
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

/// A place named `name` whose routes never send to `never` and keep
/// `apart` apart, holding a pain that went to fix001 and was told closed
/// two days ago, and s-live's log, where he says it again.
fn said_again_at(name: &str, never: &str, apart: &str) -> Place {
    let said_again = "no, the record page looks wrong on the wide screen";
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
    place
}

// Three sends to a closer that the node refused ended with nothing said
// anywhere (round 20261216T044800, F24). The run that spends the last
// try says so in the hour's troubles, once.
#[test]
fn a_run_that_gives_up_telling_a_closer_says_so_once_in_the_hours_troubles() {
    let place = said_again_at("closer-given-up", r#"["NEVER1"]"#, "[]");
    let said: Vec<bool> = (0..4)
        .map(|_| {
            let hour = hear(&place.ears(), WITH_THE_CLOSER, &mut |_, text| {
                !text.contains("its closing didn't hold")
            })
            .expect("a run");
            hour.troubles
                .iter()
                .any(|trouble| trouble.starts_with("gave up telling 1 cells their closing"))
        })
        .collect();
    assert_eq!(
        said,
        [false, false, true, false],
        "the run that spent the closer's last try didn't say it gave up, once"
    );
}

// The listener's own run tells the closer, after the pain went to its
// owner and in the same run; and through the run's guard, so a closer
// the routes say never to send to is told nothing.
#[test]
fn a_run_tells_the_closer_as_the_pain_goes_to_its_owner_and_never_a_cell_the_routes_refuse() {
    for (name, never, apart, told) in [
        ("closer-run", r#"["NEVER1"]"#, "[]", 1),
        ("closer-refused", r#"["NEVER1","FIX001"]"#, "[]", 0),
        // His words in a cell kept apart go to that cell alone: the
        // closer is another's, and hears nothing of them.
        ("closer-apart", r#"["NEVER1"]"#, r#"["ABC123"]"#, 0),
    ] {
        let place = said_again_at(name, never, apart);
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
