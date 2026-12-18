//! A lent machine's word of a starter that another machine shows,
//! kept where that machine bears it out.
//!
//! A cell on one machine sprouts a lane on a lent machine beside it.
//! The lent machine says the cell started the lane, and a third
//! machine shows the cell's address on the first, so it kept none of
//! that word and read the lane as started by nobody. The cell's own
//! machine keeps the book that counted the start: it says, beside
//! the presence of the cell's session, the holds on other machines
//! its book names the cell the starter of, and the hearing end lays
//! them in that session's row. The lent machine's word is kept where
//! such a row lists it and its hold. The frames here are laid by
//! their words, as they cross, so these tests name nothing that came
//! with what they hold.

use super::*;

/// The name the holds a cell started elsewhere are kept under in a
/// presence's body, spelt here as it is ruled.
pub(super) const STARTED_ON_AS: &str = "startedOnAs";

/// The hold tern keeps the lane by, an id a hold could have.
pub(super) const HELD: &str = "aa000001";

/// Tern's presence of `lane`, held as [`HELD`], with OAR001 said to
/// have started it.
pub(super) fn lane_started() -> Frame {
    let said = json!({"Presence": {"session": "lane", "body": {"session": "lane"},
                                   "held": HELD, "started_by": "OAR001"}});
    serde_json::from_value(said).expect("a presence, as it crosses")
}

/// Kestrel's session `far`, going by OAR001, as a row lists `holds`
/// among those its cell started on other machines.
fn far_listing(holds: &Value) -> Value {
    json!({"session": "far", "addresses": ["OAR001"], "groups": [], STARTED_ON_AS: holds})
}

/// Keeps on `skiff` kestrel's row of `far` as [`far_listing`] says it.
pub(super) fn kestrel_lists(skiff: &Memory, holds: &Value) {
    skiff
        .put_presence("far", "kestrel", &far_listing(holds))
        .expect("kestrel's presence is kept");
}

// The starter's own machine lists the lent machine and the hold among
// those its session's cell started, so the lent machine's word of it
// is borne out by the book that counted the start, and is kept.
#[tokio::test]
async fn a_lent_machine_names_a_starter_whose_own_machine_lists_the_hold() {
    let skiff = Memory::default();
    kestrel_lists(&skiff, &json!([{"machine": "tern", "held": HELD}]));
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);

    tern_says(&mut far_writing, &["lane"], &[lane_started()]).await;

    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        json!("OAR001"),
        "wanted tern's word kept: kestrel shows the address and lists tern's hold"
    );
}

// The two words cross different links in no order, and an idle lane
// says its presence once. So a word not kept when it came is judged
// again as the rows move, and is kept once the starter's machine
// lists the hold.
#[tokio::test]
async fn a_starter_not_kept_at_first_is_kept_once_its_own_machine_lists_the_hold() {
    let skiff = Memory::default();
    kestrel_shows_the_address(&skiff);
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(&skiff);
    tern_says(&mut far_writing, &["lane"], &[lane_started()]).await;
    until(&skiff, |store| store.presences().len() == 2).await;
    assert_eq!(
        starter_kept(&skiff, "lane"),
        Value::Null,
        "wanted none kept while kestrel shows the address and lists no hold"
    );

    kestrel_lists(&skiff, &json!([{"machine": "tern", "held": HELD}]));

    until(&skiff, |store| {
        starter_kept(store, "lane") == json!("OAR001")
    })
    .await;
}

/// Skiff's end of a link that hears kestrel, a machine like any, on
/// `skiff`, and the far end's writing half once kestrel has said its
/// hello and that `far` lives.
pub(super) async fn hears_kestrel(
    skiff: &Memory,
) -> (
    tokio::task::JoinHandle<io::Result<Ending>>,
    ReadHalf<DuplexStream>,
    WriteHalf<DuplexStream>,
) {
    let (end, reading, mut writing) = skiff_over(skiff.clone(), |connection| connection, None);
    let opening = [
        Frame::Hello(realm("kestrel").hello()),
        Frame::Have {
            messages: Vec::new(),
            living: Some(vec!["far".to_owned()]),
        },
    ];
    says(&mut writing, &opening).await;
    (end, reading, writing)
}

/// Kestrel's presence of `far`, going by OAR001, with `beside` as
/// the frame's other words and `more` in its body.
pub(super) fn far_said(beside: &Value, more: &Value) -> Frame {
    let mut body = json!({"session": "far", "addresses": ["OAR001"], "groups": []});
    for (word, says) in more.as_object().into_iter().flatten() {
        body[word] = says.clone();
    }
    let mut said = json!({"session": "far", "body": body});
    for (word, says) in beside.as_object().into_iter().flatten() {
        said[word] = says.clone();
    }
    serde_json::from_value(json!({"Presence": said})).expect("a presence, as it crosses")
}

/// What `store` keeps in the row of `far` as the holds its cell
/// started elsewhere, or null where it keeps none.
pub(super) fn listed(store: &Memory) -> Value {
    (store.presences().into_iter())
        .find(|presence| presence.session == "far")
        .map_or(Value::Null, |presence| presence.body[STARTED_ON_AS].clone())
}

// The holds a cell started elsewhere are its node's word and no
// session's, so they cross beside the presence and are laid from
// the frame alone: what the body says under the link's name is
// taken off. Each is kept only on another machine than the one that
// says it, by an id a hold could have, once, and sixty-four at the
// most.
#[tokio::test]
async fn the_holds_a_cell_started_elsewhere_are_laid_from_the_frame_alone() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = hears_kestrel(&skiff).await;
    let forged = json!({STARTED_ON_AS: [{"machine": "tern", "held": "ffffffff"}]});
    let mut said = vec![
        json!({"machine": "tern", "held": HELD}),
        json!({"machine": "kestrel", "held": "aa000002"}),
        json!({"machine": "tern", "held": "not an id"}),
        json!({"machine": "tern", "held": HELD}),
        json!("no hold"),
    ];

    let beside = json!({"started_on": said});
    says(&mut far_writing, &[far_said(&beside, &forged)]).await;

    until(&skiff, |store| !listed(store).is_null()).await;
    assert_eq!(
        listed(&skiff),
        json!([{"machine": "tern", "held": HELD}]),
        "wanted the one hold on another machine the frame said, and nothing the body did"
    );

    said.extend((0..70).map(|n| json!({"machine": "wren", "held": format!("bb0000{n:02}")})));
    let beside = json!({"started_on": said});
    says(&mut far_writing, &[far_said(&beside, &json!({"again": 1}))]).await;
    until(&skiff, |store| {
        listed(store)
            .as_array()
            .is_some_and(|holds| holds.len() > 1)
    })
    .await;
    assert_eq!(
        listed(&skiff).as_array().map(Vec::len),
        Some(64),
        "wanted sixty-four kept of the seventy-one it may say"
    );
}

// The list goes only when it moves, so a presence said with none
// leaves the one last said standing, and an empty one takes it back.
#[tokio::test]
async fn the_holds_last_said_stand_until_the_far_end_says_them_anew() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = hears_kestrel(&skiff).await;
    let beside = json!({"started_on": [{"machine": "tern", "held": HELD}]});
    says(&mut far_writing, &[far_said(&beside, &json!({}))]).await;
    until(&skiff, |store| !listed(store).is_null()).await;

    let again = |store: &Memory, nth: u64| {
        (store.presences().iter()).any(|presence| presence.body["again"] == json!(nth))
    };
    says(
        &mut far_writing,
        &[far_said(&json!({}), &json!({"again": 1}))],
    )
    .await;
    until(&skiff, |store| again(store, 1)).await;
    assert_eq!(
        listed(&skiff),
        json!([{"machine": "tern", "held": HELD}]),
        "wanted the list last said kept with a presence that said none"
    );

    let none = json!({"started_on": []});
    says(&mut far_writing, &[far_said(&none, &json!({"again": 2}))]).await;
    until(&skiff, |store| again(store, 2)).await;
    assert_eq!(
        listed(&skiff),
        Value::Null,
        "wanted an empty list to take back the one last said"
    );
}

/// The body `skiff` holds of the session `lane`, as it reads it.
fn lanes_row(skiff: &store::folders::Folders) -> Option<Value> {
    (skiff.presences().iter())
        .find(|presence| presence.session == "lane")
        .map(|presence| Value::clone(&presence.body))
}

/// Waits until `holds` is so of `skiff`, woken by each change it
/// tells of.
async fn until_folders(
    skiff: &store::folders::Folders,
    holds: impl Fn(&store::folders::Folders) -> bool,
) {
    let mut changes = skiff.changes().expect("a folder store tells its changes");
    let waited = tokio::time::timeout(PATIENCE, async {
        while !holds(skiff) {
            changes.changes.recv().await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "the folders didn't come to hold it within {PATIENCE:?}"
    );
}

// A word judged again has its lane's row put back as the store reads
// it. A store of folders reads a row as its file holds it, with what
// the store wrote beside the link's own words, so over one the row
// put again is the row that stood with the starter named, and no
// other word of it moved, gone or added.
#[tokio::test]
async fn a_starter_kept_later_over_a_store_of_folders_moves_no_other_word_of_its_row() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = store::folders::Folders::open(&dir.path().join("mesh"), &dir.path().join("claims"))
        .expect("the folders open");
    let shows = json!({"session": "far", "addresses": ["OAR001"], "groups": []});
    skiff
        .put_presence("far", "kestrel", &shows)
        .expect("kestrel's presence is kept");
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let store = skiff.clone();
    let _skiff_end = tokio::spawn(async move {
        let lent = Connection {
            worker: true,
            ..connection(reading, writing)
        };
        run(store, &realm("skiff"), lent, None, None).await
    });
    let (_far_reading, mut far_writing) = tokio::io::split(far);
    tern_says(&mut far_writing, &["lane"], &[lane_started()]).await;
    until_folders(&skiff, |store| lanes_row(store).is_some()).await;
    let stood = lanes_row(&skiff).expect("the lane's row");
    assert_eq!(
        stood.get("startedByAs"),
        None,
        "wanted none kept while kestrel shows the address and lists no hold: {stood}"
    );

    let lists = far_listing(&json!([{"machine": "tern", "held": HELD}]));
    skiff
        .put_presence("far", "kestrel", &lists)
        .expect("kestrel's presence is kept");

    let named = |row: &Value| row.get("startedByAs").is_some();
    until_folders(&skiff, |store| {
        lanes_row(store).is_some_and(|row| named(&row))
    })
    .await;
    let mut wanted = stood;
    wanted["startedByAs"] = json!("OAR001");
    assert_eq!(
        lanes_row(&skiff),
        Some(wanted),
        "wanted the row that stood, with its starter named and no other word moved"
    );
}
