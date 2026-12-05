//! A machine back in reach over a new link: its record reads as ready
//! again, but says no word its node alone says until that node says the
//! machine again.

use crate::facts::{ArrivalFence, Attended, Readiness};
use crate::store::{Store, memory, out_of_reach, reached};

/// A record put back as ready over a new link says neither word its
/// node alone says, who works there and how it starts an arrival,
/// until that node says the machine again: what it said before the
/// link dropped may be another run's, and the link's end may be
/// measuring alone. One that never read out of reach keeps both.
#[test]
fn a_record_reached_again_says_no_word_of_its_nodes_until_said_again() {
    let store = memory::Memory::default();
    let words = |store: &memory::Memory| {
        store
            .machines()
            .into_iter()
            .find(|one| one.name == "tern")
            .map(|one| (one.state, one.attended, one.arrival_fence, one.fences_held))
    };
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.attended = Attended::ByAPerson;
    tern.arrival_fence = ArrivalFence::AsDeclared;
    tern.fences_held = true;
    store.put_machine(&tern).expect("kept");
    reached(&store, "tern");
    assert_eq!(
        words(&store),
        Some((
            Readiness::Ready,
            Attended::ByAPerson,
            ArrivalFence::AsDeclared,
            true
        )),
        "one that stood ready is left as its node said it"
    );
    out_of_reach(&store, "tern", 7, None);
    reached(&store, "tern");
    assert_eq!(
        words(&store),
        Some((
            Readiness::Ready,
            Attended::Untold,
            ArrivalFence::Strict,
            true
        )),
        "back in reach it says neither word, and keeps the rest it said"
    );
    store.put_machine(&tern).expect("said again");
    assert_eq!(
        words(&store).map(|(_, attended, arrival, _)| (attended, arrival)),
        Some((Attended::ByAPerson, ArrivalFence::AsDeclared)),
        "its node's next word of it stands"
    );
}
