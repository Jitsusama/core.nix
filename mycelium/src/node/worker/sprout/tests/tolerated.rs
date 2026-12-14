//! What a sprout from a worker's session says it tolerates: a taint of
//! the machine its lane begins on, by its key. The machine that takes
//! only work tolerating a key refuses the sprout that names it and
//! says none, ending on the flag that says one, and takes the sprout
//! that says it; no key a session says lifts what no toleration
//! lifts; and a sprout that names more taints than one may, or a
//! longer one, is refused before any machine is asked. And how many
//! lines the log says of sprouts that started nothing: sixty in the
//! hour from the first, then one that says at most one a minute is.

use std::time::SystemTime;

use super::super::super::super::Shared;
use super::beside::{skiff_beside_machines, sprouts};
use super::refused_early::ends_said;
use super::*;
use crate::declared::{Declared, Effect, Kind, Taint};
use crate::placement::{LACKS_FOLDER, LIFTS_FENCE, LOOSER_GROUND, RUNS_NOTHING, WORKER};

/// Why tern takes only work that tolerates `stepping`.
const STEPPING: &str = "not yet keyed and at main";

/// Keeps tern's record on `skiff` with `change` made to what it
/// declares.
fn tern_declares(skiff: &Shared<Memory>, change: impl FnOnce(&mut Declared)) {
    let mut tern = (skiff.store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("tern's record");
    change(tern.declared.as_mut().expect("it declares"));
    skiff.store.put_machine(&tern).expect("its record is kept");
}

/// A sprout on tern, in a zone a cut may be given, saying it
/// tolerates `keys`, or saying no word of that where there are none.
fn on_tern_tolerating(keys: &[&str]) -> Value {
    let mut asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
    if !keys.is_empty() {
        asked["tolerates"] = json!(keys);
    }
    asked
}

// A machine that takes only work tolerating a key refused the sprout
// a session named it in, ending "ask again with --tolerate KEY", and
// the worker socket took no such word: the session was told a call
// that nothing took. The socket takes the keys now and lays them on
// the start's work, so the one judge that refused it weighs them, and
// the machine is asked a start that says them too.
#[tokio::test]
async fn a_sprout_beside_that_tolerates_its_machines_taint_is_asked_of_it_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    tern_declares(&skiff, |said| {
        said.taints.push(Taint {
            key: "stepping".to_owned(),
            effect: Effect::Never,
            why: STEPPING.to_owned(),
        });
    });

    let refused = sprouts(&skiff, on_tern_tolerating(&[]))
        .await
        .expect_err("tern takes only work that tolerates its taint");

    assert_eq!(
        refused,
        format!(
            "nowhere: tern takes only work that tolerates stepping, since {STEPPING}: ask \
             again with --tolerate stepping"
        ),
        "a sprout that says no key is told tern's taint, why, and the flag that asks again"
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing for the sprout it would refuse"
    );

    let sprouted = sprouts(&skiff, on_tern_tolerating(&["stepping"]))
        .await
        .expect("a sprout that tolerates tern's taint is taken");

    assert_eq!(sprouted.machine, "tern", "it began on the machine it named");
    let asked = tern.lock().expect("what tern was asked").clone();
    let tolerated: Vec<_> = asked.iter().map(|start| &start.work.tolerates).collect();
    assert_eq!(
        tolerated,
        [&["stepping"]],
        "tern is asked one start, whose work tolerates what its asker said"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
    let said = crate::lines::said_holding(" sprouted ");
    let [plain, tolerating] = &said[..] else {
        panic!("two lines, one a sprout: {said:?}");
    };
    assert!(
        plain.ends_with(&format!(" sprouted nothing: {refused}")),
        "the log says of a sprout that said no key what it said before, and no key: {plain}"
    );
    assert!(
        tolerating.ends_with(&format!(
            " sprouted {} on tern, tolerating \"stepping\"",
            sprouted.held
        )),
        "the log says the key the sprout that was taken said: {tolerating}"
    );
}

// One judge weighs what a sprout tolerates, and it lays the refusals
// no toleration lifts whatever the work says. So a session that says
// each of their keys is refused as one that says none, in the same
// words: here by a machine whose agent fence opens a forge its own
// doesn't, where its lane would land looser than it stands.
#[tokio::test]
async fn a_key_no_toleration_lifts_lifts_nothing_said_from_a_workers_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    tern_declares(&skiff, |said| {
        let fences = said.fence.as_mut().expect("its fences");
        let agent = fences.get_mut(&Kind::Fence).expect("an agent fence");
        agent.forges.insert("forge".to_owned());
    });

    let plain = sprouts(&skiff, on_tern_tolerating(&[]))
        .await
        .expect_err("a fence opening more than skiff's");

    assert!(
        plain.ends_with("which skiff's doesn't, so the session would land looser"),
        "a sprout that says no key is refused where it would land looser: {plain}"
    );

    let never = [
        WORKER,
        LOOSER_GROUND,
        RUNS_NOTHING,
        LIFTS_FENCE,
        LACKS_FOLDER,
    ];
    let tolerant = sprouts(&skiff, on_tern_tolerating(&never))
        .await
        .expect_err("no key lifts where it would land");

    assert_eq!(
        tolerant, plain,
        "one that says every key no toleration lifts is refused in the same words"
    );
    let asked = tern.lock().expect("what tern was asked").len();
    assert_eq!(asked, 0, "tern is asked nothing for either sprout");
    assert!(!given.exists(), "and nothing was started on skiff");
    let said = crate::lines::said_holding(" sprouted nothing");
    let [_, refused] = &said[..] else {
        panic!("two lines, one a sprout: {said:?}");
    };
    assert!(
        refused.ends_with(&format!(
            " sprouted nothing, tolerating {}: {tolerant}",
            never.map(|key| format!("{key:?}")).join(", ")
        )),
        "the log says each key a refused sprout said, before why it was refused: {refused}"
    );
}

// The worker socket laid every key a session said on the start it
// asked, however many and however long. A sprout names 32 taints at
// most, each in 64 characters at most: one past either is refused in
// words that end on the call, the count judged first, before any
// machine is asked a start, and no line of the log says it sprouted
// nothing; one at both edges is taken, and tern is asked a start that
// tolerates each key whole.
#[tokio::test]
async fn a_sprout_naming_more_taints_or_a_longer_one_than_it_may_is_refused_and_asks_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let names = format!(
        "`mycelium --realm {} sprout --tolerate KEY -- WORDS`",
        skiff.realm
    );
    let too_many = format!(
        "a sprout names at most 32 taints its work tolerates, and this one names 33: name \
         only those the machine it is meant for declares, as {names}"
    );
    let too_long = format!(
        "a taint a sprout tolerates is named in at most 64 characters, and one here takes 65: \
         name it as its machine declares it, as {names}"
    );
    let widest = "\u{e9}".repeat(64);
    let longer = format!("{widest}f");
    let keys = |first: &str, count: usize| -> Vec<String> {
        let rest = (1..count).map(|n| format!("key-{n}"));
        std::iter::once(first.to_owned()).chain(rest).collect()
    };
    for (said, refusal) in [
        (keys("stepping", 33), &too_many),
        (keys(&longer, 1), &too_long),
        (keys(&longer, 33), &too_many),
    ] {
        let said: Vec<&str> = said.iter().map(String::as_str).collect();
        let refused = sprouts(&skiff, on_tern_tolerating(&said))
            .await
            .expect_err("a sprout naming more or longer than it may");
        assert_eq!(
            &refused,
            refusal,
            "{} keys, the first of {} characters, are refused in the words whole",
            said.len(),
            said[0].chars().count()
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing for a sprout refused so"
    );
    assert!(
        crate::lines::said_holding(" sprouted ").is_empty(),
        "and the log says of none that it sprouted nothing"
    );

    let most = keys(&widest, 32);
    let said: Vec<&str> = most.iter().map(String::as_str).collect();
    let sprouted = sprouts(&skiff, on_tern_tolerating(&said))
        .await
        .expect("a sprout naming 32 taints, one of 64 characters, is taken");

    assert_eq!(sprouted.machine, "tern", "it began on the machine it named");
    let asked = tern.lock().expect("what tern was asked").clone();
    let tolerated: Vec<_> = asked.iter().map(|start| &start.work.tolerates).collect();
    assert_eq!(
        tolerated,
        [&most],
        "tern is asked one start, whose work tolerates each key whole"
    );
    assert!(!given.exists(), "and nothing was started on skiff");
}

// A sprout that started nothing says a line of why, once an ask,
// and a session may ask as often as it likes, so one asking without
// end would fill the journal. Sixty are said in the hour from the
// first, then one line that says at most one a minute is said and
// until when; the sixty-first, asked with them, is said nowhere and
// its asker is answered as the others were. The hour is not stepped
// here: the case reads the machine's clock before the first and
// after the last, taking the line made of either reading.
#[tokio::test]
async fn the_sixty_first_sprout_that_started_nothing_in_an_hour_is_answered_and_says_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    tern_declares(&skiff, |said| {
        said.taints.push(Taint {
            key: "stepping".to_owned(),
            effect: Effect::Never,
            why: STEPPING.to_owned(),
        });
    });
    let early = SystemTime::now();
    let mut heard = Vec::new();
    for _ in 0..61 {
        let refused = sprouts(&skiff, on_tern_tolerating(&[])).await;
        heard.push(refused.expect_err("tern takes only work that tolerates its taint"));
    }
    let late = SystemTime::now();

    assert!(
        heard.iter().all(|why| *why == heard[0]),
        "wanted each of the sixty-one answered the one refusal: {heard:?}"
    );
    let opening = "sprouted nothing";
    let said = crate::lines::said_holding(opening);
    let ending = format!(" {opening}: {}", heard[0]);
    assert!(
        said.len() >= 60 && said[..60].iter().all(|line| line.ends_with(&ending)),
        "wanted each of the first sixty said, each ending {ending:?}: {said:?}"
    );
    let wanted = [ends_said(opening, early), ends_said(opening, late)];
    assert!(
        said.len() == 61 && wanted.contains(&said[60]),
        "wanted one line after the sixtieth, {:?}, and none of the sixty-first, and the log \
         says after it {:?}",
        wanted[0],
        said.get(60..)
    );
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "wanted tern asked nothing for a sprout it would refuse"
    );
}
