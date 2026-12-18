//! What a link says and keeps of sworn carries where the worker at
//! its far end is one this node's own dial reached at a place that
//! is the worker's name, which no make of its node's booked.
//!
//! A node dials each machine a line of its ways names so and books
//! none of them: said no key, such a worker swears nothing, and the
//! machine that dialled two of them never learns of a carry between
//! them once the one a session left is gone.
//!
//! The key such a worker is said is hashed here as it is written,
//! under words of this file's own, so the cases hold the key to
//! what a machine running other code than this says.

use super::*;

/// What the key of a worker at a place of its name is derived
/// under, of a machine's secret.
const PLACED_CONTEXT: &str =
    "mycelium 2026-12-18 the key a worker at a place of its name swears its carries by";

/// The way [`placed_by_its_name`] is dialled over: a program's file
/// name, a space and the place, which is the name sand-box-1.
pub(super) const PLACED_WAY: &str = "provider sand-box-1";

/// The key a machine whose secret is `secret` says `worker`, one
/// its own dial reached at a place that is its name and no make
/// booked, as it is written: the worker's name after its length in
/// eight bytes, least first, hashed under what the secret derives
/// for such a worker.
pub(super) fn placed_key(secret: &str, worker: &str) -> String {
    let secret = blake3::Hash::from_hex(secret).expect("a secret is 64 hex digits");
    let under = blake3::derive_key(PLACED_CONTEXT, secret.as_bytes());
    let mut hasher = blake3::Hasher::new_keyed(&under);
    hasher.update(&(worker.len() as u64).to_le_bytes());
    hasher.update(worker.as_bytes());
    hasher.finalize().to_hex().to_string()
}

/// What skiff says over `lines` until it says a key: the frame
/// that says it, and the key.
pub(super) async fn until_a_key(
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
) -> (Frame, String) {
    let says_a_key = |frame: &Frame| of_kind(frame, "SwearBy").is_some();
    let mut heard = heard_until(lines, says_a_key).await;
    let said = heard.pop().expect("a key was said");
    let key = of_kind(&said, "SwearBy").expect("the last heard says a key")["key"].take();
    let key = key.as_str().expect("a key is text").to_owned();
    (said, key)
}

/// The secret skiff keeps under `kept`.
pub(super) fn secret_kept(kept: &std::path::Path) -> String {
    let secret = places_in(kept).state.join("sworn-secret");
    let kept = std::fs::read_to_string(secret).expect("skiff keeps a secret");
    kept.trim().to_owned()
}

// A node dials each machine a line of its ways names at a place
// that is the machine's name, and books none of them: the place
// held such a worker to its name before it said one, as a make's
// booking does. Said no key, it swore nothing, and the machine
// that dialled two such workers never learned of a carry between
// them once the one a session left was gone. Its key is of its
// name alone, under words no make's key is derived under, since
// its node keeps no make to read a way from once it is gone.
#[tokio::test(start_paused = true)]
async fn a_worker_at_a_place_of_its_name_is_said_a_key_of_its_name_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let placed = (placed_by_its_name as Shaped, true);
    let (end, mut lines, writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, placed).await;
    let (said, key) = until_a_key(&mut lines).await;
    let secret = secret_kept(dir.path());
    assert_eq!(
        key,
        placed_key(&secret, "sand-box-1"),
        "the key is skiff's secret hashed with the worker's name alone"
    );
    assert_ne!(
        key,
        key_over(&secret, "sand-box-1", PLACED_WAY),
        "and is no key a make of that name at that place is said"
    );
    let shown = format!("{said:?}");
    assert!(
        !shown.contains(&key),
        "the frame as a log shows it holds the key: {shown}"
    );
    // A minute's catch-up says the key no second time over the link.
    let caught_up = through_keeps(&mut lines, 3).await;
    assert!(
        !said_of_sworn(&caught_up),
        "a key is said once a link: {caught_up:?}"
    );
    // The secret stays: linked again, the worker is said the same key.
    drop((lines, writing));
    hung_up(end).await;
    let (_end, mut lines, _writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, placed).await;
    let (_, again) = until_a_key(&mut lines).await;
    assert_eq!(again, key, "the worker linked again is said the key it was");
    let withheld = crate::lines::said_holding("is said no key to swear its carries by");
    assert!(
        withheld.is_empty(),
        "the log says a key was withheld of a worker at a place of its name: {withheld:?}"
    );
    // Neither the key nor the secret it is of is written to the log,
    // said or told.
    let written = crate::lines::written();
    for (kept, what) in [(&key, "the key"), (&secret, "the secret")] {
        let holds = |write: &&Vec<u8>| String::from_utf8_lossy(write).contains(kept.as_str());
        let shown = written.iter().filter(holds).count();
        assert_eq!(shown, 0, "{what} stands in {shown} writes of the log");
    }
}

// What a worker tells of the lines sworn to it is kept under its
// name by the machine that dialled it at a place of that name, as
// what one a make booked tells is, and only lines of carries to
// that worker: it tells of what came to it.
#[tokio::test(start_paused = true)]
async fn a_worker_at_a_place_of_its_name_has_the_sworn_lines_it_tells_of_kept_under_its_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let line = sworn("tern", "sand-box-1", CARRIED, "s1");
    // What an earlier link told under the name is let go as this
    // one opens.
    let earlier = json!([sworn("tern", "sand-box-1", &quest(7), "s1")]);
    lays(dir.path(), "sworn-told/sand-box-1", &earlier.to_string());
    let placed = (placed_by_its_name as Shaped, true);
    let (_end, _lines, mut writing) =
        skiff_linking_as(&skiff, (dir.path(), false), MADE, placed).await;
    assert_eq!(
        kept_in(dir.path(), "sworn-told/sand-box-1"),
        None,
        "a worker's link opens with nothing told under its name"
    );
    // A line of a carry to another machine told beside a true line,
    // then the true line alone, then none: each telling with what
    // stands kept under the worker's name once skiff heard it.
    let elsewhere = sworn("tern", "gull", CARRIED, "s1");
    let tellings = [
        ("elsewhere", json!([line.clone(), elsewhere]), None),
        ("told", json!([line.clone()]), Some(json!([line]))),
        ("none", json!([]), None),
    ];
    for (mark, carries, kept) in tellings {
        says_written(&mut writing, &json!({"Sworn": {"carries": carries}})).await;
        heard_saying(&skiff, &mut writing, mark).await;
        assert_eq!(
            kept_in(dir.path(), "sworn-told/sand-box-1"),
            kept,
            "what stands kept of sand-box-1 after the telling marked {mark}"
        );
    }
}
