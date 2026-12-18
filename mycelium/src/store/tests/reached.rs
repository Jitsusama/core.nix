//! A machine back in reach over a new link: its record reads as ready
//! again, but says no word its node alone says until that node says the
//! machine again.

use crate::facts::{ArrivalFence, Attended, Readiness, TakesHyph};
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
    let _ = reached(&store, "tern");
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
    out_of_reach(&store, "tern", 7, None, i64::MAX);
    let _ = reached(&store, "tern");
    // The whole record, so no other word of it goes by a slip (round
    // 000057, F5): what it declares is kept, without which no carry
    // lands there at all.
    let back = crate::facts::Machine {
        attended: Attended::Untold,
        arrival_fence: ArrivalFence::Strict,
        ..tern.clone()
    };
    assert_eq!(
        store.machines().into_iter().find(|one| one.name == "tern"),
        Some(back),
        "back in reach it says all it said but those two words"
    );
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

/// Which machine made it is its node's word alone too, and names it a
/// worker beside one the same machine made: put back as ready it says
/// none, so no lane is asked of a node that stays silent on a word
/// from before its link dropped, until that node says it again.
#[test]
fn a_record_reached_again_says_no_maker_until_its_node_says_it_again() {
    let store = memory::Memory::default();
    let made_by = |store: &memory::Memory| {
        let tern = store.machines().into_iter().find(|one| one.name == "tern");
        let said = serde_json::to_value(tern.expect("its record")).expect("it writes");
        said.get("made_by").cloned()
    };
    let tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    let mut said = serde_json::to_value(&tern).expect("it writes");
    said["made_by"] = serde_json::json!("kestrel");
    let tern: crate::facts::Machine = serde_json::from_value(said).expect("it reads");
    store.put_machine(&tern).expect("kept");
    let kestrel = Some(serde_json::json!("kestrel"));
    assert_eq!(made_by(&store), kestrel, "as its node said it");
    let _ = reached(&store, "tern");
    assert_eq!(made_by(&store), kestrel, "one that stood ready is left so");
    out_of_reach(&store, "tern", 7, None, i64::MAX);
    let _ = reached(&store, "tern");
    assert_eq!(made_by(&store), None, "back in reach it says none");
    store.put_machine(&tern).expect("said again");
    assert_eq!(made_by(&store), kestrel, "its node's next word stands");
}

/// Whether its node's build reads a hypha's id is its node's word
/// alone too: put back as ready it says no yes, so no record is
/// renamed there on a yes from before its link dropped, which the
/// node that runs there now, on an older build, may not read, until
/// that node says it again.
#[test]
fn a_record_reached_again_says_no_yes_of_a_hyphas_id_until_its_node_says_it_again() {
    let store = memory::Memory::default();
    let takes = |store: &memory::Memory| {
        let tern = store.machines().into_iter().find(|one| one.name == "tern");
        tern.expect("its record").takes_hyph
    };
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.takes_hyph = TakesHyph::Read;
    store.put_machine(&tern).expect("kept");
    assert_eq!(takes(&store), TakesHyph::Read, "as its node said it");
    let _ = reached(&store, "tern");
    assert_eq!(
        takes(&store),
        TakesHyph::Read,
        "one that stood ready is left so"
    );
    out_of_reach(&store, "tern", 7, None, i64::MAX);
    let _ = reached(&store, "tern");
    assert_eq!(
        takes(&store),
        TakesHyph::Unread,
        "back in reach it says no yes"
    );
    store.put_machine(&tern).expect("said again");
    assert_eq!(
        takes(&store),
        TakesHyph::Read,
        "its node's next word stands"
    );
}

/// Which node it takes as its emptier is its node's word alone too,
/// kept by that node in memory: put back as ready it names none, so
/// no node begins to move its sessions on a name the run before its
/// link dropped said, until its node says it again. Our council on
/// the change that brought the word (judge 000002, F39) found it
/// left standing.
#[test]
fn a_record_reached_again_names_no_emptier_until_its_node_says_it_again() {
    let store = memory::Memory::default();
    let emptier = |store: &memory::Memory| {
        let tern = store.machines().into_iter().find(|one| one.name == "tern");
        tern.expect("its record").emptied_by
    };
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.emptied_by = Some("kestrel".to_owned());
    store.put_machine(&tern).expect("kept");
    let kestrel = Some("kestrel".to_owned());
    let _ = reached(&store, "tern");
    assert_eq!(emptier(&store), kestrel, "one that stood ready is left so");
    out_of_reach(&store, "tern", 7, None, i64::MAX);
    let _ = reached(&store, "tern");
    assert_eq!(emptier(&store), None, "back in reach it names none");
    store.put_machine(&tern).expect("said again");
    assert_eq!(emptier(&store), kestrel, "its node's next word stands");
}

/// As a machine marked out of reach is reached again, no line is
/// said that it is back in reach: its link is only then let in,
/// before its node can say anything, and were a line said then
/// every link made again with a current node would say it.
#[test]
fn a_record_put_back_says_no_line_of_the_words_it_drops() {
    let store = memory::Memory::default();
    let mut tern = crate::placement::tests::machine("tern", "linux", 32, &[]);
    tern.attended = Attended::ByNone;
    tern.arrival_fence = ArrivalFence::AsDeclared;
    store.put_machine(&tern).expect("kept");
    out_of_reach(&store, "tern", 7, None, i64::MAX);
    let _ = reached(&store, "tern");
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("back in reach"))
        .collect();
    assert_eq!(
        said,
        Vec::<String>::new(),
        "whether its node stays silent isn't known as its link is let in"
    );
}
