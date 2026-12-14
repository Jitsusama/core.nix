//! A gathering whose reading of presence is whole but read a file
//! still there as none, each a case of `super`: the cell of that
//! file senses as it did, and every other cell is judged.

use super::*;

// A reading that read one presence file as none, its file still
// there, was judged as all there was, since only a short one stopped
// the gathering: the cell of that file read as gone, and all it
// sensed was lowered.
#[tokio::test]
async fn a_cell_a_whole_reading_read_as_none_senses_as_it_did() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = sensing_node(dir.path());
    let (open, _) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    let (one, two) = (format!("{TERN}/1"), format!("{TERN}/2"));
    let store = &shared.store;
    store.start_here("aaaaaa", presence("AAAAAA", None, &[&one]), true);
    store.start_here("bbbbbb", presence("BBBBBB", None, &[&two]), true);
    shared.gather_senses_once(&open).await;
    let held = [format!("wanted:{one}"), format!("wanted:{two}")];
    assert_eq!(covered(&shared.sensing), held, "each cell's sense is held");
    // BBBBBB's presence reads as none, its file still there, and
    // AAAAAA says another sense meanwhile.
    store.give_up_presences(&["bbbbbb"]);
    let three = format!("{TERN}/3");
    store.start_here("aaaaaa", presence("AAAAAA", None, &[&three]), true);
    shared.gather_senses_once(&open).await;
    let now = [format!("wanted:{two}"), format!("wanted:{three}")];
    assert_eq!(
        covered(&shared.sensing),
        now,
        "the cell read as none senses as it did, and the other's change is taken"
    );
    let lowered = format!("mycelium: BBBBBB no longer senses {two} (sense@0)");
    assert!(
        !crate::lines::said().contains(&lowered),
        "so it is never said lowered: {:?}",
        crate::lines::said()
    );
    store.give_up_presences(&[]);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        now,
        "and read again, it senses as it said all along"
    );
}
