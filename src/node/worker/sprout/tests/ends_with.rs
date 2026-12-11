//! Which sprouts end with the hold they came from.
//!
//! No node runs in these: each case makes the node's sweep itself
//! and waits it out ([`swept`]), so what stands is read after a
//! sweep and never before one.

use super::beside::skiff_beside_rooms;
use super::*;
use crate::node::Shared;

/// When the starts below were asked, in milliseconds since the epoch.
const AT: i64 = 1_795_000_000_000;

/// Holds `id` in `room`: a record whose holder runs, begun at `since`,
/// and a file where its socket would be, so an end of it signals
/// nothing and only takes them away. The record is laid whole, by a
/// name of its own first.
fn held_since(room: &Shared<Memory>, id: &str, since: &str) {
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: room.held.clone(),
        holder: std::process::id(),
        pid: P5151,
        parked: false,
        since: since.to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    let part = room.held.join(format!(".{id}.json.tmp"));
    fs::write(&part, record).expect("its record is written");
    fs::rename(&part, room.held.join(format!("{id}.json"))).expect("its record is laid");
    fs::write(room.held.join(format!("{id}.sock")), "").expect("its socket stands");
}

/// [`held_since`], begun before any case runs.
fn held(room: &Shared<Memory>, id: &str) {
    held_since(room, id, "2026-11-28T06:00:00Z");
}

/// Holds `child` in `room` as a lane its book says 4UHC5Q sprouted
/// here from the hold `parent`.
fn lane(room: &Shared<Memory>, child: &str, parent: &str) {
    held(room, child);
    let line = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "4UHC5Q",
                      "sprouted_from": parent});
    let kept: crate::node::starts::Kept =
        serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = room.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), child.to_owned()));
    room.starts.keep(admitted, landed, 0);
}

/// The record of the hold `id` in `room`.
fn record(room: &Shared<Memory>, id: &str) -> PathBuf {
    room.held.join(format!("{id}.json"))
}

/// Ends the hold `id` in `room` as the person's own login asks its
/// node's own socket to, the stand-in for /proc in `dir` saying this
/// process is a shell in the person's terminal from here on.
async fn person_ends(room: &Shared<Memory>, dir: &Path, id: &str) {
    let client = dir.join("proc").join(std::process::id().to_string());
    fs::write(client.join("status"), "Name:\tsh\nPPid:\t1\n").expect("its status is written");
    fs::write(
        client.join("cgroup"),
        "0::/user.slice/user-1000.slice/user@1000.service/session.slice/kitty.scope\n",
    )
    .expect("its group is written");
    let mut person = room.clone();
    person.client = i32::try_from(std::process::id()).ok();
    let ended = person.end(id, None).await;
    assert!(
        !record(room, id).exists(),
        "the person's end took {id} away: {ended:?}"
    );
}

/// One sweep of `room`'s sprouts, as its node makes one as what is
/// held changes and each minute, waited out.
async fn swept(room: &Shared<Memory>) {
    let sweeping = Arc::new(AtomicBool::new(false));
    end_orphans(room, &sweeping);
    let over = async {
        while sweeping.load(Ordering::Acquire) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), over)
        .await
        .expect("the sweep ends");
}

// What stood and stays: the person ends a hold, and what it sprouted
// ends with it, however deep.
#[tokio::test]
async fn the_persons_end_of_a_hold_ends_what_it_sprouted_and_nothing_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _given, _book) = skiff_beside_rooms(dir.path());
    lane(&room, "c1c1c1c1", "b0b0d1ce");
    lane(&room, "c2c2c2c2", "c1c1c1c1");
    lane(&room, "c3c3c3c3", "5e551011");

    person_ends(&room, dir.path(), "b0b0d1ce").await;
    swept(&room).await;

    for id in ["c1c1c1c1", "c2c2c2c2"] {
        assert!(
            !record(&room, id).exists(),
            "{id}, sprouted below the hold the person ended, stands"
        );
    }
    for id in ["5e551011", "c3c3c3c3"] {
        assert!(
            record(&room, id).exists(),
            "{id}, no sprout of the hold ended, was ended with it"
        );
    }
}
