//! A seat told one carry at a time, whoever asked it.
//!
//! A room's seat is carried by its own asking and by a program's on
//! the machine that made its room. Each road looked only for its own
//! kind of carry on its way: a program's asking read the carries the
//! node made for a program or to ease itself, and a seat's own asking
//! read none. So a seat told a carry by one road was told a second by
//! the other before the first had landed, and two carries were kept
//! of one session. These tests hold both roads to every carry of the
//! session from here that hasn't landed, failed or stood stuck.

use super::carried_beside::as_its_links_end;
use super::carries_itself::{asks as seat_asks, carry_to};
use super::seated::QUEST;
use super::weighed::{asks_heron, heron_given, skiff_seated};
use super::*;

/// How many carries skiff's node keeps, all `dir` holds of them:
/// carries, not lines, since a carry that failed since is kept by a
/// second line of its own.
fn carries_kept(dir: &Path) -> usize {
    let since = jiff::Timestamp::UNIX_EPOCH;
    kept::read(&dir.join("carries.jsonl"), since).map_or(0, |kept| kept.len())
}

/// What `dir`'s stand-in for `/proc` says of this process, to put
/// back ([`put_back`]): a test asks as the end of a link by having
/// it say so ([`as_its_links_end`]), and as the seat again by what
/// it said before.
fn said_of_itself(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let own = dir.join("proc").join(std::process::id().to_string());
    let kept = |file: &str| (own.join(file), fs::read(own.join(file)).ok());
    ["status", "cgroup"].into_iter().map(kept).collect()
}

/// Has the stand-in say of this process what it `said`.
fn put_back(said: &[(PathBuf, Option<Vec<u8>>)]) {
    for (file, held) in said {
        match held {
            Some(held) => fs::write(file, held).expect("what it said is put back"),
            None => drop(fs::remove_file(file)),
        }
    }
}

/// Has the seat's session refuse the carry it was told, as the
/// harness writes it: whole, beside its name, and renamed into
/// place.
fn its_session_refuses(dir: &Path) {
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let scratch = dir.join("places").join("scratch");
    let handover = through::handover(&scratch, QUEST, &host);
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "01b2", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("01b2.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("01b2.refused.json")).expect("put in place");
}

// Only a carry of the seat's own session holds it. A program's carry
// to heron is told, and the line kept of it is written again as
// another session's, as fresh as it was: the seat's own asking is
// let, as it was before either road read the other's carries.
#[tokio::test]
async fn a_carry_of_another_session_on_its_way_holds_no_seat_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated(dir.path(), &store).await;
    let _stops = Stops(room.stopped.clone());
    heron_given(dir.path());
    let seat = said_of_itself(dir.path());
    let end = as_its_links_end(dir.path(), &room);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry to heron is made: {told:?}"
    );
    put_back(&seat);
    let carries = dir.path().join("carries.jsonl");
    let kept = fs::read_to_string(&carries).expect("the carry kept");
    assert!(kept.contains("\"01b2\""), "kept as the seat's: {kept}");
    fs::write(&carries, kept.replace("\"01b2\"", "\"01c3\"")).expect("kept as another's");
    let said = seat_asks(&room, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Ok": {"Carrying": {"quest": QUEST, "to": "tern"}}}),
        "its own carry is made, the one on its way being another session's"
    );
}

// A carry the seat's own session refused is on its way no more, as
// the person reads it at once. The seat's own carry to tern is told
// and its session refuses it: a program's asking is let then, as it
// was before a program's asking read a seat's own carries.
#[tokio::test]
async fn a_seats_own_carry_its_session_refused_holds_no_programs_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let room = skiff_seated(dir.path(), &store).await;
    let _stops = Stops(room.stopped.clone());
    heron_given(dir.path());
    let said = seat_asks(&room, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    its_session_refuses(dir.path());
    let end = as_its_links_end(dir.path(), &room);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry is made once the seat's own was refused: {told:?}"
    );
    assert_eq!(carries_kept(dir.path()), 2, "each carry is kept");
}
