//! What the cases of a carry HARBOR's session refuses, and of an
//! order of another's carry, share: the refusal as the harness
//! writes it, and skiff's node sharing HARBOR's hypha.

use super::*;

/// HARBOR's session refuses its carry, as the harness writes it: whole,
/// beside its name, and renamed into place.
pub(super) fn refuses(places: &Path) {
    let handover = through::handover(&places.join("scratch"), "QEST-20261115-HARBOR", "skiff");
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "s-harbour", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("s-harbour.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("s-harbour.refused.json")).expect("put in place");
}

/// What holds a node up for a test's length.
type Held = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
    Speaking,
);

/// Skiff's node sharing HARBOR's quest from `dir`, the steward having
/// told it what it orchestrates as WCJQSG; what it answers on, where
/// its quests lie, and what holds it up.
pub(super) async fn claimed(dir: &Path, store: &Memory) -> (PathBuf, PathBuf, Held) {
    let socket = dir.join("skiff").join("work.sock");
    let places = dir.join("places");
    let sharing = Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    };
    let held = harbour_sharing(
        store,
        &socket,
        (&orchestrations(), &[]),
        ("strict", STRICT),
        Some(sharing),
    )
    .await;
    steward_claims(&socket).await;
    (socket, places, held)
}
