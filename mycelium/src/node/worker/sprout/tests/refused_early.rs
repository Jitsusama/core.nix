//! What the node's log says of a sprout a worker socket refuses
//! before it reads who asks: one line, naming the socket and why, no
//! key and no word its asker typed; and sixty such lines in the hour
//! from the first, then one that says at most one a minute is said
//! until when.

use std::time::SystemTime;

use super::beside::{skiff_beside_machines, sprouts};
use super::*;

/// The line the log says of a sprout refused at a worker socket for
/// `why`.
fn line_of(why: &str) -> String {
    format!("a sprout is refused at a worker socket: {why}")
}

/// The line that follows the sixtieth of the kind `opening` names in
/// an hour whose first was said as the machine's clock read `first`:
/// the minute it says is the whole one at or after that hour's end.
pub(super) fn ends_said(opening: &str, first: SystemTime) -> String {
    let ends = first + Duration::from_secs(3600);
    let since = ends
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("a time since 1970");
    let minutes = since.as_nanos().div_ceil(60_000_000_000);
    format!(
        "{opening}: at most one such line a minute is said until {:02}:{:02}Z, 60 having been \
         said in the hour from the first; each ask is still answered its refusal",
        minutes / 60 % 24,
        minutes % 60
    )
}

// `ADDRESS in HOLD sprouted nothing` is said only of a sprout whose
// start was asked, so no line after says one refused before its
// asker's hold is read, and whoever keeps the machine would read
// nothing of a session asking sprouts that are each refused. Each of
// the seven kinds refused so early says one line, which names the
// socket and then the refusal's own words where those hold only
// counts and the realm, and a clause in their place where they say a
// typed word back.
#[tokio::test]
async fn a_sprout_refused_before_its_askers_hold_is_read_says_one_line_and_no_typed_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let on_tern = |more: Value| {
        let mut asked = json!({"words": ["hello"], "on": "tern", "zone": "areas/rows"});
        let said = asked.as_object_mut().expect("an object");
        said.extend(more.as_object().expect("an object").clone());
        asked
    };
    let keys: Vec<String> = (0..33).map(|n| format!("stepping-{n}")).collect();
    let typed = "Typed;By its asker";
    let whole = None;
    for (asked, kind, in_its_place) in [
        (on_tern(json!({"words": ["  "]})), "no words", whole),
        (
            on_tern(json!({"words": ["x".repeat(8193)]})),
            "words too long",
            whole,
        ),
        // The node here proves who asks by its hold, so an asker said
        // is refused in a fixed line, whatever its shape, and none of
        // its word is said back.
        (on_tern(json!({"asker": typed})), "an asker said", whole),
        (
            on_tern(json!({"from": typed})),
            "no cell",
            Some("the cell it says its work comes from isn't a cell"),
        ),
        (
            on_tern(json!({"quest": typed})),
            "no quest's id",
            Some("the quest it names isn't a quest's id"),
        ),
        (
            on_tern(json!({"tolerates": keys})),
            "too many taints",
            whole,
        ),
        (
            on_tern(json!({"tolerates": ["e".repeat(65)]})),
            "a taint too long",
            whole,
        ),
    ] {
        let before = crate::lines::said_holding("sprout").len();
        let refused = sprouts(&skiff, asked).await.expect_err(kind);
        let said = crate::lines::said_holding("sprout");
        assert_eq!(
            said[before..],
            [line_of(in_its_place.unwrap_or(&refused))],
            "{kind}: the log says one line, the socket and why, as its asker heard it or \
             the clause in its place"
        );
        assert_eq!(
            in_its_place.is_some(),
            refused.contains(typed),
            "{kind}: a clause stands in place of the refusal only where it says the typed \
             word back: {refused}"
        );
        assert!(
            !said[before].contains("Typed") && !said[before].contains("stepping"),
            "{kind}: the line says no word its asker typed and no key: {}",
            said[before]
        );
    }
    assert!(
        tern.lock().expect("what tern was asked").is_empty() && !given.exists(),
        "nothing is started for a sprout refused so, on tern or here"
    );
}

// The line is said once an ask, and a session may ask as often as
// it likes, so one asking without end would fill the journal. Sixty
// are said in the hour from the first, then one line that says at
// most one a minute is said and until when. The sixty-first, asked
// with them, is said nowhere, and its asker is answered as the
// sixty before it were. The hour is not stepped here: the sixty-one
// are asked at once, and the case reads the machine's clock before
// the first and after the last, taking the line made of either
// reading.
#[tokio::test]
async fn the_sixty_first_sprout_refused_early_in_an_hour_is_answered_and_says_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let asked = || json!({"words": ["  "], "on": "tern", "zone": "areas/rows"});
    let early = SystemTime::now();
    let mut heard = Vec::new();
    for _ in 0..61 {
        heard.push(sprouts(&skiff, asked()).await.expect_err("no words"));
    }
    let late = SystemTime::now();

    assert!(
        heard.iter().all(|why| *why == heard[0]),
        "wanted each of the sixty-one answered the one refusal: {heard:?}"
    );
    let opening = "a sprout is refused at a worker socket";
    let said = crate::lines::said_holding(opening);
    assert_eq!(
        said.get(..60),
        Some(&vec![line_of(&heard[0]); 60][..]),
        "wanted each of the first sixty said, the socket and why"
    );
    let wanted = [ends_said(opening, early), ends_said(opening, late)];
    assert!(
        said.len() == 61 && wanted.contains(&said[60]),
        "wanted one line after the sixtieth, {:?}, and none of the sixty-first, and the log \
         says after it {:?}",
        wanted[0],
        said.get(60..)
    );
}
