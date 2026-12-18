//! A unit the maker shut, let go while a cell here is refused it, is
//! asked of the maker at once and its cell told nothing meanwhile.
//!
//! A let-go used to forget the unit, so the next gathering took it
//! from its cell and that asked the maker: the cell read a taken
//! record on a word its maker never gave, and a refused one again at
//! the maker's answer. Kept and due at once, the unit is asked of by
//! what asks the maker with no gathering between, which this pins
//! over the link: a let-go that only moved when the unit is due, and
//! woke nothing that reads it, would leave the unit unasked until
//! something else moved.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use super::unread::made_by_wren;
use super::*;
use crate::node::asker::Proof;
use crate::node::sensing::Sensing;
use crate::sense::Open;

/// A change of tern, which [`tern_open`]'s table opens to every cell.
const TWELVE: &str = "changes/git.example/jsama/tern/12";

/// A table kept under `dir` that opens tern's changes to every cell,
/// as a node reads it.
fn tern_open(dir: &Path) -> Open {
    let folder = dir.join("table");
    fs::create_dir(&folder).expect("its folder is made");
    let file = folder.join("senses.json");
    let text = json!({"open": ["changes/git.example/jsama/tern"]});
    fs::write(&file, text.to_string()).expect("written");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    open
}

/// The cell AAAAAA of `skiff` saying its one sense, of [`TWELVE`].
fn senses_twelve(skiff: &Shared<Memory>) {
    let presence = json!({
        "session": "aaaaaa",
        "addresses": ["AAAAAA"],
        "at": "2026-12-04T19:00:00Z",
        "owner": null,
        "wanting": [{"id": "sense@0", "kind": "sense", "since": "0", "said": TWELVE}],
    });
    skiff.store.start_here("aaaaaa", presence, true);
}

/// How the one sense of the cell AAAAAA of `skiff` stands.
fn stands(skiff: &Shared<Memory>) -> Value {
    let read = skiff.sensing.tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone);
    assert_eq!(read.len(), 1, "the cell reads its one sense: {read:?}");
    read[0]["state"].clone()
}

/// The next ask of what a machine senses the link's end hears: its
/// number and the units it names.
async fn asked(hears: &mut Hears) -> (u64, Value) {
    let asked: Value = serde_json::from_str(&heard(hears).await).expect("it reads");
    let ask = asked.get("ask").and_then(Value::as_u64);
    (
        ask.expect("the ask's number"),
        asked["asked"]["Senses"]["units"].clone(),
    )
}

/// Answers the ask numbered `ask` with `reply`, as wren's end does.
async fn answers(answering: &mut WriteHalf<DuplexStream>, ask: u64, reply: Value) {
    let line = format!("{}\n", json!({"ask": ask, "reply": reply}));
    let said = answering.write_all(line.as_bytes()).await;
    said.expect("the link answers");
}

#[tokio::test]
async fn a_unit_let_go_while_its_cell_is_refused_is_asked_of_its_maker_with_no_gathering() {
    let dir = tempfile::tempdir().expect("a folder");
    let skiff = made_by_wren(dir.path());
    let open = tern_open(dir.path());
    senses_twelve(&skiff);
    skiff.gather_senses_once(&open).await;
    assert_eq!(stands(&skiff), json!("taken"), "the gathering took it");
    let Carried {
        skiff,
        mut hears,
        mut answering,
        carrying: _carrying,
    } = carried_to_wren(skiff).await;
    let reading = tokio::spawn(skiff.clone().read_through_maker());

    let (ask, units) = asked(&mut hears).await;
    assert_eq!(units, json!([TWELVE]), "wren is asked of it");
    let shut = json!({"Ok": {"MachineSensed": {"lines": [], "count": 0, "shut": [TWELVE]}}});
    answers(&mut answering, ask, shut).await;
    let kept = async {
        while skiff.sensing.shut_asked_again_at().is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let kept = tokio::time::timeout(PATIENCE, kept).await;
    kept.expect("wren's word that it is shut is kept in time");
    skiff.gather_senses_once(&open).await;
    assert_eq!(stands(&skiff), json!("refused"), "so its cell is refused");
    let (none, units) = asked(&mut hears).await;
    assert_eq!(
        units,
        json!([]),
        "and wren is told to keep none of the source, its one unit shut"
    );
    answers(&mut answering, none, json!({"Err": "wren holds no ask"})).await;

    skiff.shut_let_go("wren", "wren answers again");
    // The link holds an ask of a source back a minute after the one
    // before it, which the clock is put past, not waited out.
    tokio::time::pause();
    tokio::time::advance(crate::link::starts::SENSES_AGAIN_AFTER).await;
    let (_, units) = asked(&mut hears).await;
    assert_eq!(
        units,
        json!([TWELVE]),
        "let go, it is asked of wren again though no gathering was made"
    );
    assert_eq!(
        stands(&skiff),
        json!("refused"),
        "and its cell is refused still, told nothing till wren answers"
    );
    reading.abort();
}

// What rests through a start rests under the machine that shut it, and
// only that machine's answer opens it. A room whose maker is another
// machine now would hold its cell refused for good on the old one's
// word, so it is forgotten as what asks the maker starts.
#[tokio::test]
async fn a_unit_rested_as_shut_by_a_machine_that_made_this_one_no_more_is_forgotten() {
    let dir = tempfile::tempdir().expect("a folder");
    let receptors = dir.path().join("receptors");
    let rests = receptors.with_file_name("sensed").join("shut.json");
    fs::create_dir_all(rests.parent().expect("its folder")).expect("made");
    let ospreys = json!({"maker": "osprey", "fence": "none", "refused": "strict"});
    fs::write(&rests, json!({"shut": {(TWELVE): ospreys}}).to_string()).expect("written");
    let mut skiff = made_by_wren(dir.path());
    skiff.sensing = Arc::new(Sensing::at(None).resting_in(Some(&receptors)));
    let open = tern_open(dir.path());
    senses_twelve(&skiff);
    skiff.gather_senses_once(&open).await;
    assert_eq!(
        stands(&skiff),
        json!("refused"),
        "what rested refuses its cell at the first gathering"
    );
    let Carried {
        skiff,
        mut hears,
        answering: _answering,
        carrying: _carrying,
    } = carried_to_wren(skiff).await;
    let reading = tokio::spawn(skiff.clone().read_through_maker());

    let taken = async {
        while stands(&skiff) != json!("taken") {
            tokio::time::sleep(Duration::from_millis(10)).await;
            skiff.gather_senses_once(&open).await;
        }
    };
    let taken = tokio::time::timeout(PATIENCE, taken).await;
    taken.expect("osprey's word is forgotten in time, so the cell senses the unit");
    let rested = fs::read(&rests).expect("what is kept still rests");
    assert_eq!(
        serde_json::from_slice::<Value>(&rested).expect("as an object"),
        json!({"shut": {}}),
        "and the gathering that took it wrote it out of what rests"
    );
    let (_, units) = asked(&mut hears).await;
    assert_eq!(
        units,
        json!([TWELVE]),
        "and wren, its maker now, is asked of it"
    );
    reading.abort();
}
