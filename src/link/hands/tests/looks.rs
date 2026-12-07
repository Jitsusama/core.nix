//! Proves what two links to one machine leave of each other's
//! reasons: a look that finds the budget standing forgets every
//! reason such a look can see over, whichever link noted it, leaves
//! a key not had, which the next link to ask it whose own last look
//! didn't find it so says once more, and a link whose reason stands
//! keeps its machine's place among those a lender notes.

use super::*;

/// One link's handing: what it noted and what it said last.
type Link = (Noted, Option<Said>);

/// Two links to tern on `lender`, each having handed its budget.
async fn two_links_handed(lender: &Arc<Lender>) -> (Link, Link) {
    let mut links = (
        (Noted::of(lender.clone(), "tern"), None),
        (Noted::of(lender.clone(), "tern"), None),
    );
    for link in [&mut links.0, &mut links.1] {
        let handed = looks(lender, link, WITHIN).await;
        assert!(
            handed.is_some_and(|hands| !hands.is_taken_back()),
            "each link hands its budget"
        );
    }
    links
}

/// Whether `lender` notes anew that the lend isn't read, of `machine`,
/// a reason a look ends.
fn unread_noted(lender: &Lender, machine: &str) -> bool {
    lender.notes_anew(machine, "a lend isn't JSON", EndedBy::ALook)
}

/// A pace no look of a test is past.
const WITHIN: Duration = Duration::from_secs(3600);

/// What `link`'s look at tern says, handing again `every` so often.
async fn looks(lender: &Lender, link: &mut Link, every: Duration) -> Option<Hands> {
    to_say(lender.looks_at("tern"), &mut link.0, &mut link.1, every).await
}

/// How many lines of the log start with `words`.
fn said_starting(words: &str) -> usize {
    crate::lines::said()
        .iter()
        .filter(|said| said.starts_with(words))
        .count()
}

// A look that found the budget standing forgot whatever the lender
// noted wherever its own handing held any reason: so a key not had
// that another link noted since was forgotten, and said again at the
// next link-up.
#[tokio::test]
async fn a_look_that_finds_the_budget_standing_leaves_a_key_not_had_another_link_noted() {
    use crate::link::tests::{handing_tern, rewritten};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(handing_tern(dir.path()));
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    let (mut first, mut second) = two_links_handed(&lender).await;
    // The second link notes a lend that can't be read. It is mended as
    // the key's command starts to fail, and the first, its pace out,
    // asks the key.
    rewritten(&file, "{");
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    rewritten(&file, &lend);
    rewritten(&dir.path().join("key.sh"), "exit 1\n");
    assert!(looks(&lender, &mut first, Duration::ZERO).await.is_none());
    assert_eq!(
        said_starting("mycelium: tern is handed nothing new, and what it holds stands"),
        2,
        "the lend not read and the key not had are each said"
    );
    assert!(
        looks(&lender, &mut second, WITHIN).await.is_none() && second.0.why.is_none(),
        "the second's look finds the budget standing and asks no key"
    );
    let mut third = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut third, WITHIN).await.is_none());
    assert_eq!(
        said_starting("mycelium: tern is handed nothing, and nothing it may hold is taken back"),
        0,
        "the key not had is noted still, so a link that comes up says it no more"
    );
}

// A reason a link noted outlived the link wherever the other's look
// had noted none of its own: so the same fault, back after a mend,
// was never said again.
#[tokio::test]
async fn a_reason_a_look_sees_over_is_forgotten_though_a_link_now_gone_noted_it() {
    use crate::link::tests::{handing_tern, rewritten};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(handing_tern(dir.path()));
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    let standing =
        || said_starting("mycelium: tern is handed nothing new, and what it holds stands");
    let (mut first, mut second) = two_links_handed(&lender).await;
    rewritten(&file, "{");
    assert!(looks(&lender, &mut first, WITHIN).await.is_none());
    assert_eq!(standing(), 1, "the first link says the lend isn't read");
    // The link ends, which tells the lender nothing: only that the
    // second noted no reason of its own matters to what follows.
    drop(first);
    rewritten(&file, &lend);
    assert!(
        looks(&lender, &mut second, WITHIN).await.is_none(),
        "the second's look finds the budget standing, the lend read again"
    );
    rewritten(&file, "{");
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert_eq!(standing(), 2, "the fault that came back is said again");
}

// A reason that takes back went the way of one that leaves what was
// handed standing, though no test crossed two links with one: a lend
// that hands nothing, said by a link since gone, is forgotten
// at the other's look that finds the budget standing, so it is said
// again when it comes back.
#[tokio::test]
async fn a_reason_that_took_back_is_forgotten_where_a_look_finds_the_budget_standing() {
    use crate::link::tests::{handing_tern, rewritten};

    let refused = || said_starting("mycelium: tern is handed no lend:");
    // A lend that names nothing to hand, and one that names a budget
    // its file doesn't hold: each takes back, by a road of its own.
    let faults: [fn(&str) -> String; 2] = [
        |lend| lend.replace("\"hands\":\"room\",", ""),
        |lend| lend.replace("\"hands\":\"room\"", "\"hands\":\"gone\""),
    ];
    for (before, fault) in faults.into_iter().enumerate() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let lender = Arc::new(handing_tern(dir.path()));
        let file = dir.path().join("lends.json");
        let lend = std::fs::read_to_string(&file).expect("the lend as written");
        let faulted = fault(&lend);
        assert_ne!(faulted, lend, "the lend names what it hands");
        let (mut first, mut second) = two_links_handed(&lender).await;
        rewritten(&file, &faulted);
        assert!(
            looks(&lender, &mut first, WITHIN)
                .await
                .is_some_and(|hands| hands.is_taken_back()),
            "a lend that hands nothing takes back what the first link handed"
        );
        assert_eq!(refused(), 2 * before + 1, "and the first link says why");
        // The link ends, which tells the lender nothing.
        drop(first);
        rewritten(&file, &lend);
        assert!(
            looks(&lender, &mut second, WITHIN).await.is_none(),
            "the second's look finds the budget standing"
        );
        rewritten(&file, &faulted);
        assert!(looks(&lender, &mut second, WITHIN).await.is_some());
        assert_eq!(
            refused(),
            2 * before + 2,
            "the refusal that came back is said again"
        );
    }
}

// The lender keeps one reason a machine, so a key not had lasts there
// only until another reason is said in its place: a look that finds
// the budget standing ends that one, and the lender then holds nothing
// of a machine whose key is still not had. The link that asked the key
// says nothing, its own reason standing, and the next to ask it whose
// own last look didn't find it so, here one that comes up, says it
// once more.
#[tokio::test]
async fn a_key_not_had_is_said_once_more_after_another_reason_took_its_place_and_ended() {
    use crate::link::tests::{handing_tern, rewritten};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(handing_tern(dir.path()));
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    let standing =
        || said_starting("mycelium: tern is handed nothing new, and what it holds stands");
    let (mut first, mut second) = two_links_handed(&lender).await;
    rewritten(&dir.path().join("key.sh"), "exit 1\n");
    assert!(looks(&lender, &mut first, Duration::ZERO).await.is_none());
    assert_eq!(
        standing(),
        1,
        "the first link, its pace out, says the key not had"
    );
    // The lend can't be read for one look of the second link alone.
    rewritten(&file, "{");
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert_eq!(standing(), 2, "the second says the lend isn't read");
    rewritten(&file, &lend);
    assert!(
        looks(&lender, &mut second, WITHIN).await.is_none() && second.0.why.is_none(),
        "the second's look finds the budget standing, the lend read again"
    );
    assert!(looks(&lender, &mut first, Duration::ZERO).await.is_none());
    assert_eq!(
        standing(),
        2,
        "the first, its key not had still, says what it said last no more"
    );
    let mut third = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut third, WITHIN).await.is_none());
    assert_eq!(
        said_starting("mycelium: tern is handed nothing, and nothing it may hold is taken back"),
        1,
        "a link that comes up says the key not had once more"
    );
    let mut fourth = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut fourth, WITHIN).await.is_none());
    assert_eq!(
        said_starting("mycelium: tern is handed nothing, and nothing it may hold is taken back"),
        1,
        "and the next says it no more, the lender noting it again"
    );
}

// A link asked the lender only as its reason changed, so one that
// stood for weeks with one reason was asked of once and, past the
// most, forgotten before a machine that linked once a day later.
#[tokio::test]
async fn a_link_whose_reason_stands_keeps_its_machines_place_at_each_look() {
    use crate::lend::lender::NOTED_MOST;
    use crate::link::tests::{handing_tern, rewritten};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(handing_tern(dir.path()));
    rewritten(&dir.path().join("lends.json"), "{");
    let unread =
        || said_starting("mycelium: tern is handed nothing, and nothing it may hold is taken back");
    let mut here = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut here, WITHIN).await.is_none());
    assert_eq!(unread(), 1, "the link says the lend isn't read");
    for kept in 1..NOTED_MOST {
        assert!(unread_noted(&lender, &format!("wren-{kept}")));
    }
    assert!(looks(&lender, &mut here, WITHIN).await.is_none());
    assert!(
        unread_noted(&lender, "skiff"),
        "a machine past the most is noted in another's place"
    );
    let mut later = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut later, WITHIN).await.is_none());
    assert_eq!(
        unread(),
        1,
        "which isn't the machine a link looked at since: another link to it says nothing"
    );
    assert!(
        unread_noted(&lender, "wren-1"),
        "but the one asked of longest ago"
    );
}

/// What [`another_reason_said_and_ended`] leaves: the lender, the
/// link that said the key not had, the link that said the lend not
/// read, and that reason as the second said it.
type SaidAndEnded = (Arc<Lender>, Link, Link, String);

/// Two links to tern on a lender in `dir`, each having handed its
/// budget, the first then saying the key not had, its pace out, and
/// the second the lend not read for one look, which a look of its own
/// then finds read again and the budget standing.
async fn another_reason_said_and_ended(dir: &std::path::Path) -> SaidAndEnded {
    use crate::link::tests::{handing_tern, rewritten};

    let lender = Arc::new(handing_tern(dir));
    let file = dir.join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    let (mut first, mut second) = two_links_handed(&lender).await;
    rewritten(&dir.join("key.sh"), "exit 1\n");
    assert!(
        looks(&lender, &mut first, Duration::ZERO).await.is_none() && first.0.why.is_some(),
        "the first link, its pace out, finds the key not had"
    );
    rewritten(&file, "{");
    assert!(
        looks(&lender, &mut second, WITHIN).await.is_none(),
        "the second finds the lend not read, and hands nothing new"
    );
    let unread = second.0.why.clone().expect("which it holds as its reason");
    rewritten(&file, &lend);
    assert!(
        looks(&lender, &mut second, WITHIN).await.is_none(),
        "the second's look finds the budget standing, the lend read again"
    );
    (lender, first, second, unread)
}

/// Whether the log's last word of tern says `why`.
fn said_last_of_tern(why: &str) -> bool {
    crate::lines::said()
        .iter()
        .rev()
        .find(|said| said.starts_with("mycelium: tern is handed"))
        .is_some_and(|said| said.ends_with(why))
}

/// How many times the log says tern is handed nothing, its hand
/// standing or none of it taken back.
fn said_of_tern() -> usize {
    said_starting("mycelium: tern is handed nothing new, and what it holds stands")
        + said_starting("mycelium: tern is handed nothing, and nothing it may hold is taken back")
}

// The test of a key not had said once more held its counts whether
// or not the look that found the budget standing forgot the other
// reason at the lender: one kept there differs from the key not had
// too, so the next link said it all the same. Asked in the words the
// link itself said, the lender answers anew only where it forgot.
#[tokio::test]
async fn a_reason_said_in_place_of_a_key_not_had_is_forgotten_where_a_look_ends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (lender, _first, second, unread) = another_reason_said_and_ended(dir.path()).await;
    assert!(
        second.0.why.is_none(),
        "the link that said the lend not read holds that reason no more"
    );
    assert!(
        lender.notes_anew("tern", &unread, EndedBy::ALook),
        "and neither does the lender, which notes it anew in the words it was said"
    );
}

// PROTOCOL said only a link that comes up says the key not had once
// more. A link still up asks the key as its pace runs out, which is
// sooner wherever one stands, and nothing held that it is the one to
// say so, nor that a link coming up after it says nothing, nor that
// the log's last word until then is the reason since ended.
#[tokio::test]
async fn a_link_still_up_says_a_key_not_had_once_more_as_its_pace_runs_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let standing =
        || said_starting("mycelium: tern is handed nothing new, and what it holds stands");
    let (lender, mut first, mut second, unread) = another_reason_said_and_ended(dir.path()).await;
    let key_not_had = first
        .0
        .why
        .clone()
        .expect("the key not had, as the first holds it");
    assert_eq!(standing(), 2, "the key not had and the lend not read");
    assert!(looks(&lender, &mut first, Duration::ZERO).await.is_none());
    assert_eq!(
        standing(),
        2,
        "the link that said the key not had says no more"
    );
    assert!(
        said_last_of_tern(&unread),
        "so the log's last word of tern is the reason since ended"
    );
    assert!(looks(&lender, &mut second, Duration::ZERO).await.is_none());
    assert_eq!(
        standing(),
        3,
        "the other, its pace out, asks the key and says it not had once more"
    );
    assert!(said_last_of_tern(&key_not_had), "in the key's own words");
    assert!(looks(&lender, &mut second, Duration::ZERO).await.is_none());
    let mut third = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut third, WITHIN).await.is_none());
    assert_eq!(
        standing()
            + said_starting(
                "mycelium: tern is handed nothing, and nothing it may hold is taken back"
            ),
        3,
        "and neither its next look nor a link that comes up says it again"
    );
}

// PROTOCOL said the next link to ask the key that didn't say so last
// says it once more. What a link goes by is what its own last look
// found, said or not: one that came up while the lender noted the
// key not had said nothing, and says nothing after either. Each look
// here is one a handing of one pace makes: the second is within its
// pace throughout, and the others hold no hand.
#[tokio::test]
async fn a_link_that_found_a_key_not_had_unsaid_says_nothing_of_it_after() {
    use crate::link::tests::rewritten;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (lender, _first, mut second, _) = another_reason_said_and_ended(dir.path()).await;
    let mut said_it = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut said_it, WITHIN).await.is_none());
    assert_eq!(
        said_of_tern(),
        3,
        "a link that comes up says the key not had"
    );
    // Another comes up and finds the key not had, which the lender
    // notes already: it says nothing.
    let mut found_it = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut found_it, WITHIN).await.is_none());
    assert_eq!(said_of_tern(), 3, "the next to come up says nothing");
    // The lend isn't read for one look of the second once more, and
    // its next look ends that, so the lender holds nothing again.
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    rewritten(&file, "{");
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert_eq!(said_of_tern(), 4, "the lend not read is said again");
    rewritten(&file, &lend);
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert!(looks(&lender, &mut found_it, WITHIN).await.is_none());
    assert_eq!(
        said_of_tern(),
        4,
        "the link that found it unsaid asks the key, holding no hand, and says nothing"
    );
    let mut comes_up = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut comes_up, WITHIN).await.is_none());
    assert_eq!(
        said_of_tern(),
        5,
        "and a link that comes up says it once more"
    );
}

// PROTOCOL says a link still up that holds no hand says the key not
// had once more at its next look, and the tests held only one such
// link staying silent, which a look that asked no key would be too.
// Here one whose last look found the lend not read, said already,
// says the key not had at its very next look, whatever its pace.
#[tokio::test]
async fn a_link_holding_no_hand_says_a_key_not_had_at_its_next_look() {
    use crate::link::tests::rewritten;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let (lender, first, mut second, _) = another_reason_said_and_ended(dir.path()).await;
    let key_not_had = first.0.why.expect("the key not had, as the first holds it");
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    rewritten(&file, "{");
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert_eq!(said_of_tern(), 3, "the second says the lend not read again");
    let mut holds_none = (Noted::of(lender.clone(), "tern"), None);
    assert!(looks(&lender, &mut holds_none, WITHIN).await.is_none());
    assert_eq!(
        said_of_tern(),
        3,
        "a link that comes up finds the lend not read, said already, and says nothing"
    );
    rewritten(&file, &lend);
    assert!(looks(&lender, &mut second, WITHIN).await.is_none());
    assert_eq!(said_of_tern(), 3, "the second's look ends that reason");
    assert!(looks(&lender, &mut holds_none, WITHIN).await.is_none());
    assert_eq!(
        said_of_tern(),
        4,
        "the link that holds no hand asks the key at its next look, and says it not had"
    );
    assert!(said_last_of_tern(&key_not_had), "in the key's own words");
}

// PROTOCOL listed a link that holds a hand as saying the key not had
// once more only as its pace runs out. One whose pace ran out long
// ago asks the key at every look, and a look of its own that finds
// the lend not read takes the key's place as what it found last: so
// the one link an operator most often has says the key not had again
// at its next look, the lend read once more.
#[tokio::test]
async fn a_link_past_its_pace_says_a_key_not_had_again_after_its_own_look_found_another_reason() {
    use crate::link::tests::{handing_tern, rewritten};

    let dir = tempfile::tempdir().expect("a temporary folder");
    let lender = Arc::new(handing_tern(dir.path()));
    let file = dir.path().join("lends.json");
    let lend = std::fs::read_to_string(&file).expect("the lend as written");
    let mut only = (Noted::of(lender.clone(), "tern"), None);
    assert!(
        looks(&lender, &mut only, Duration::ZERO)
            .await
            .is_some_and(|hands| !hands.is_taken_back()),
        "the one link hands its budget"
    );
    rewritten(&dir.path().join("key.sh"), "exit 1\n");
    assert!(looks(&lender, &mut only, Duration::ZERO).await.is_none());
    let key_not_had = only.0.why.clone().expect("the key not had, as it holds it");
    assert_eq!(said_of_tern(), 1, "its pace out, it says the key not had");
    rewritten(&file, "{");
    assert!(looks(&lender, &mut only, Duration::ZERO).await.is_none());
    assert_eq!(
        said_of_tern(),
        2,
        "then the lend not read, which asks no key"
    );
    assert!(!said_last_of_tern(&key_not_had));
    rewritten(&file, &lend);
    assert!(looks(&lender, &mut only, Duration::ZERO).await.is_none());
    assert_eq!(
        said_of_tern(),
        3,
        "and, the lend read again, the key not had once more at its next look"
    );
    assert!(said_last_of_tern(&key_not_had), "in the key's own words");
    assert!(looks(&lender, &mut only, Duration::ZERO).await.is_none());
    assert_eq!(said_of_tern(), 3, "and no more while it stands");
}
