//! A link that stands, and a rest asked of its machine while
//! something is asked of it: the rest is taken back and the link is
//! neither dropped nor dialled again. Nor is one whose way is named
//! afresh while it stands.
//! And a rest two ways wait on, where one is kept no longer.

use super::rest_marks::Ways;
use super::*;

/// Why the node lets a link rest, as the row's rest is asked.
const WHY: &str = "nothing is on it, and a room beside names it";

/// Waits until `holds`, as long as a test waits.
async fn until_it(holds: impl Fn() -> bool, what: &str) {
    let waiting = async {
        while !holds() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, waiting).await.is_ok(),
        "{what}: {:?}",
        crate::lines::said()
    );
}

// Council 000019 on the head that keeps a rest honest (F2, F6, F18):
// the test named for it played a way whose far end closes, so no
// link stood to be lost, and it read its dials once. Here wren's own
// end answers over a pipe and the link stands.
#[tokio::test(start_paused = true)]
async fn a_link_that_stands_is_kept_and_not_dialled_again_by_a_rest_taken_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let (near, far) = (Memory::default(), Memory::default());
    let way = WayToWren::over(dir.path(), &far, ("the way", true), &dialled);
    let refusals = Refusals::default();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        near.clone(),
        membership,
        (None, starting_in(dir.path()), refusals.clone()),
        Whose::Given(Named::for_good()),
        || false,
    ));
    let linked = near.clone();
    until_it(
        move || linked.admitted_at("wren").is_some(),
        "wren's link stands",
    )
    .await;
    let minute = Duration::from_secs(60);
    assert_eq!(dialled_within(&mut dials, minute).await, ["the way"]);

    let at_rest = refusals.at_rest.clone();
    let asked = at_rest.asked_of("wren");
    assert!(at_rest.ask("wren", WHY), "its rest is asked");
    let line = "wren's link is not let rest: something is asked of it now";
    until_it(
        || crate::lines::said().iter().any(|one| one == line),
        "the rest is taken back",
    )
    .await;
    assert_eq!(
        dialled_within(&mut dials, minute * 10).await,
        Vec::<&str>::new(),
        "the link stands under what is asked: nothing dials it again"
    );
    assert_eq!(
        (near.endings("wren", 0), at_rest.of_machine("wren")),
        (0, None),
        "no ending is counted and it rests not"
    );

    drop(asked);
    assert!(at_rest.ask("wren", WHY), "asked again, nothing asked of it");
    let rested = at_rest.clone();
    until_it(
        move || rested.of_machine("wren").is_some(),
        "its way takes the rest",
    )
    .await;
    keeping.abort();
}

// A machine started at need links by its line in the links file
// while the note under that line says stopped still. Minutes on the
// note says started, which names the line afresh under a link that
// stands: a link cut there would cut work begun on the machine.
#[tokio::test(start_paused = true)]
async fn a_link_that_stands_is_kept_and_not_dialled_again_as_its_way_is_named_afresh() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let (near, far) = (Memory::default(), Memory::default());
    let way = WayToWren::over(dir.path(), &far, ("the way", true), &dialled);
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        near.clone(),
        membership,
        (None, starting_in(dir.path()), Refusals::default()),
        Whose::Given(named),
        || false,
    ));
    let admitted = || near.admitted_at("wren");
    until_it(|| admitted().is_some(), "wren's link stands").await;
    let (minute, stood) = (Duration::from_secs(60), admitted());
    let first = dialled_within(&mut dials, minute).await;

    naming.afresh(2);

    assert_eq!(
        (first, dialled_within(&mut dials, minute).await),
        (vec!["the way"], Vec::new()),
        "dialled once to link, and no more as it is named afresh under a link that stands"
    );
    assert_eq!(
        (near.endings("wren", 0), admitted()),
        (0, stood),
        "no ending is counted, and wren is admitted as it was: the link is the one that stood"
    );
    keeping.abort();
}

// What `Forgets` does where two ways reach one machine (VTE40Q on
// the head that keeps a rest honest): a way kept no longer forgets
// the rest the other waits on, so the other dials at once. The
// machine is linked again early, and nothing acts on a rest that no
// way holds.
#[tokio::test(start_paused = true)]
async fn a_way_kept_no_longer_ends_the_rest_the_other_way_waits_on_which_dials() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
    let mut two = two.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(two.dialled_within(minute).await.len(), 1);
    assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
    two.dialled_within(minute).await;
    assert!(two.at_rest.rests("wren"), "it rests");

    two.keeping[0].abort();
    assert_eq!(
        two.dialled_within(minute).await,
        ["another"],
        "the way still kept dials it"
    );
    assert_eq!(two.at_rest.of_machine("wren"), None, "and it rests not");
}
