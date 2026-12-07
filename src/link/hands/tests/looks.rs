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
// says nothing, its own reason standing, and one that comes up says it
// once more, so the log's last word of the machine is the fault that
// stands and never one mended since.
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
