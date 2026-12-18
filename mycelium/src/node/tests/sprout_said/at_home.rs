//! A sprout whose start a machine won't begin at home, asked at the
//! node's own socket: that machine refuses it as it refuses any
//! start, ending on the call a start names its folder by, and the
//! node says the sprout's own call in its place, since its asker
//! made a sprout and no start. Tern's refusal is a stand-in's, said
//! in the words tern says it in.

use super::*;
use crate::placement::tests::taken::heard_at;

/// How tern opens its refusal of a start it won't begin at home, up
/// to the call it ends on.
const AT_HOME: &str = "tern would begin this start at home, which its strict fence won't let \
                       it write, so the start must name the folder of the work it's for: ";

// The machine that refuses is told a start alone, so it names the
// start that names a folder, a call whoever asked a sprout never
// made and whose words no sprout takes. The node the sprout was asked
// of knows it asked for a sprout, and says so.
#[tokio::test]
async fn a_sprout_refused_a_home_beside_is_told_the_sprout_that_names_a_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = forking_skiff(dir.path(), &[], By::Person);
    // Skiff holds tern's record, heard now, so its start is asked of
    // the link that reaches tern.
    let beside = placement::tests::machine("tern", "linux", 60, &[]);
    let beside = heard_at(beside, jiff::Timestamp::now());
    skiff
        .store
        .put_machine(&beside)
        .expect("its record is kept");
    let a_starts = format!("{AT_HOME}`mycelium start --folder DIR -- COMMAND`");
    let tern = skiff.asks.refusing_starts_as("tern", &a_starts);
    let sprout = Sprout {
        on: Some("tern".to_owned()),
        ..sprout_on_skiff(dir.path())
    };
    let refused = answered(&skiff, sprout).await;
    let Answer::Err(why) = refused else {
        panic!("tern refuses its start: {refused:?}");
    };
    assert!(
        !tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked the sprout's start: {why}"
    );
    assert!(
        why.contains(&format!("{AT_HOME}`mycelium sprout --in DIR -- WORDS`")),
        "it is told tern's refusal ending on the sprout that names a folder: {why}"
    );
    assert!(
        !why.contains("mycelium start"),
        "and no call its asker never made: {why}"
    );
}
