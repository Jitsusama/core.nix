//! Proves what two links to one machine leave of each other's
//! reasons: a look that finds the budget standing forgets every
//! reason such a look can see over, whichever link noted it, leaves
//! a key not had, and a link whose reason stands keeps its machine's
//! place among those a lender notes.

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
        looks(&lender, &mut second, WITHIN).await.is_none(),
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

// A link asked the lender only as its reason changed, so one that
// stood for weeks with one reason was asked of once and, past the
// most, forgotten before a machine that linked once a day later.
#[test]
fn a_link_whose_reason_stands_keeps_its_machines_place_at_each_look() {
    use crate::lend::lender::NOTED_MOST;

    let lender = Arc::new(Lender::handed(false, false));
    let mut here = Noted::of(lender.clone(), "skiff");
    here.note("a lend isn't JSON");
    for kept in 1..NOTED_MOST {
        assert!(lender.notes_anew(&format!("wren-{kept}"), "a lend isn't JSON"));
    }
    here.note("a lend isn't JSON");
    assert!(
        lender.notes_anew("tern", "a lend isn't JSON"),
        "a machine past the most is noted in another's place"
    );
    assert!(
        !lender.notes_anew("skiff", "a lend isn't JSON"),
        "which isn't the machine a link looked at since"
    );
    assert!(
        lender.notes_anew("wren-1", "a lend isn't JSON"),
        "but the one asked of longest ago"
    );
}
