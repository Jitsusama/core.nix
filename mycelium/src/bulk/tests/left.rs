//! That what a carry which failed left behind doesn't lie for good:
//! a part staged or laid and written to by nothing for a day is taken
//! away as the next stream from its machine opens, and nothing else
//! there is.

use std::fs;
use std::time::{Duration, SystemTime};

use super::super::LEFT_FOR;
use super::super::lines::Answered;
use super::{Tern, bytes, stream};

#[tokio::test]
async fn a_part_nothing_wrote_to_for_a_day_is_taken_away_as_a_stream_opens() {
    let tern = Tern::new();
    let held = bytes(1000);
    let part = tern.done("kestrel", &[&held]).remove(0);
    let folder = tern.bulk("kestrel");
    fs::create_dir_all(&folder).expect("its folder is made");
    let old = SystemTime::now() - LEFT_FOR - Duration::from_secs(60);
    let lies = |name: &str, written: SystemTime| {
        let path = folder.join(name);
        fs::write(&path, b"left").expect("it is laid");
        let file = fs::File::options()
            .write(true)
            .open(&path)
            .expect("it is opened");
        file.set_modified(written).expect("its time is set");
        path
    };
    let staged_long_ago = lies("0190-zz.scratch.1.tar.partial", old);
    let laid_long_ago = lies("0190-zz.scratch.2.tar", old);
    let staged_today = lies(
        "0191-yy.scratch.1.tar.partial",
        SystemTime::now() - LEFT_FOR + Duration::from_secs(3600),
    );
    // A scratch is its sessions' to write: what one laid there under
    // a name no part bears is its own, however old.
    let a_sessions_own = [
        lies("notes.txt", old),
        lies("0190-zz.scratch.tar", old),
        lies("0190-zz.scratch.01.tar", old),
        lies("0190-zz.scratch.1.tar.partial.bak", old),
    ];
    // Osprey's are osprey's streams' to take.
    fs::create_dir_all(tern.bulk("osprey")).expect("another machine's folder");
    let ospreys = tern.bulk("osprey").join("0190-zz.scratch.1.tar.partial");
    fs::write(&ospreys, b"left").expect("it is laid");
    fs::File::options()
        .write(true)
        .open(&ospreys)
        .and_then(|file| file.set_modified(old))
        .expect("its time is set");

    let answered = stream(&tern, "kestrel", async |mut end| end.part(&part).await).await;

    assert_eq!(answered, Answered::Staged(0), "the stream goes on");
    assert!(
        !staged_long_ago.exists() && !laid_long_ago.exists(),
        "each a day unwritten is gone"
    );
    assert!(staged_today.exists(), "one written within the day stays");
    assert!(ospreys.exists(), "and another machine's is left to its own");
    for kept in a_sessions_own {
        assert!(kept.exists(), "{} is no part, and stays", kept.display());
    }
    assert_eq!(
        crate::lines::said_holding("took away").len(),
        2,
        "each said in the log: {:?}",
        crate::lines::said()
    );
}
