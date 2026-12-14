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
use super::carries_itself::{
    asks as session_asks, carry_to, skiff_given_a_session_alone, told_its_session,
};
use super::run_whole::QUEST;
use super::weighed::{
    WEIGHED, asks_heron, handed, heron_given, refused, skiff_given_a_session, weighs_beside,
    weighs_when_told,
};
use super::*;
use crate::node::asked_carry::OnWay;

/// How a carry refused for one on its way ends.
const NO_OTHER: &str = "so it is told no other yet";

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
async fn a_carry_of_another_session_on_its_way_holds_no_session_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let session = said_of_itself(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry to heron is made: {told:?}"
    );
    put_back(&session);
    let carries = dir.path().join("carries.jsonl");
    let kept = fs::read_to_string(&carries).expect("the carry kept");
    assert!(kept.contains("\"01b2\""), "kept as the seat's: {kept}");
    fs::write(&carries, kept.replace("\"01b2\"", "\"01c3\"")).expect("kept as another's");
    let said = session_asks(&machine, carry_to("tern")).await;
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
async fn a_sessions_own_carry_that_it_refused_holds_no_programs_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    its_session_refuses(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry is made once the seat's own was refused: {told:?}"
    );
    assert_eq!(carries_kept(dir.path()), 2, "each carry is kept");
}

// The same refusal read on the seat's own road. Its own asking again
// is paced by its hold's count first, whatever its carries read, so
// what is held here is the reading that lets it once that count has:
// its own carry to tern, told, reads on its way, and once its session
// refused it no carry of the seat does.
#[tokio::test]
async fn a_sessions_own_carry_that_it_refused_reads_on_its_way_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    assert!(
        matches!(machine.none_on_way("01b2", "7WRKR1"), Err(OnWay::Told(_))),
        "told and neither gone nor refused, it is on its way"
    );
    its_session_refuses(dir.path());
    assert!(
        machine.none_on_way("01b2", "7WRKR1").is_ok(),
        "refused by its session, it is on its way no more"
    );
}

/// Has every line skiff's node keeps of a carry be what `as_kept`
/// makes of it, timed as it was kept unless `as_kept` says
/// otherwise.
fn kept_as(dir: &Path, as_kept: impl Fn(&mut Value)) {
    let carries = dir.join("carries.jsonl");
    let kept = fs::read_to_string(&carries).expect("the carries kept");
    let mut again = String::new();
    for line in kept.lines() {
        let mut line: Value = serde_json::from_str(line).expect("a line kept whole");
        as_kept(&mut line);
        again.push_str(&line.to_string());
        again.push('\n');
    }
    fs::write(&carries, again).expect("kept as made");
}

/// Has every line skiff's node keeps of a carry say it was ordered
/// five minutes ago, before the node of this test began, and be
/// what `as_kept` makes of it besides.
fn ordered_before(dir: &Path, as_kept: impl Fn(&mut Value)) {
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(5);
    kept_as(dir, |line| {
        line["at"] = json!(before.to_string());
        as_kept(line);
    });
}

/// Has every line skiff's node keeps of a carry read as one kept
/// by a node since stopped: ordered five minutes ago, and by a run
/// that is not this node's.
fn kept_by_a_node_before(dir: &Path) {
    ordered_before(dir, |line| line["run"] = json!(1));
}

/// Has every line skiff's node keeps of a carry read as one a
/// build from before a line said its run kept: ordered five
/// minutes ago, and saying no run.
fn kept_by_a_build_before(dir: &Path) {
    ordered_before(dir, |line| {
        if let Some(line) = line.as_object_mut() {
            line.remove("run");
        }
    });
}

/// Has every line skiff's node keeps of a carry read as this
/// node's own after its clock was set back: ordered five minutes
/// before the node began, by what else the line says.
fn timed_before_its_node(dir: &Path) {
    ordered_before(dir, |_| {});
}

// A carry told is carried on from the memory of the node that told
// it, and by nothing once that node has stopped: its session, still
// here, is waited on by no one. A node started since read it as on
// its way all the same until it stood stuck, half an hour after it
// was ordered, and refused every asking of the seat until then. The
// seat's own carry to tern is told and kept as a node before this
// one kept it: a program's asking is let.
#[tokio::test]
async fn a_carry_told_before_this_node_began_and_never_left_holds_no_asking_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    kept_by_a_node_before(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry is made, nothing carrying the one before on: {told:?}"
    );
    assert_eq!(carries_kept(dir.path()), 2, "each carry is kept");
}

// A line kept by a build from before a line said its run says none,
// so whether this node told it is read by its time alone: ordered
// before the node began, it holds no asking back.
#[tokio::test]
async fn a_carry_whose_line_says_no_run_is_read_by_when_it_was_ordered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    kept_by_a_build_before(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry is made, the line read by its time: {told:?}"
    );
}

// Whether this node told a carry was read by two readings of its
// clock, the line's time against when the node began, so a carry
// told once the clock was set back to before the node began read
// as one from before it, and a second asking of the seat was let
// while the first was carried on. The seat's own carry to tern is
// told, and its line then reads as ordered before the node began:
// a program's asking is refused all the same, the line saying this
// node's run.
#[tokio::test]
async fn a_carry_this_node_told_holds_its_session_though_timed_before_the_node_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    timed_before_its_node(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    let why = refused(&told);
    assert!(
        why.contains("7WRKR1 was told a carry to tern") && why.ends_with(NO_OTHER),
        "the program's asking is refused for the carry this node carries on: {told:?}"
    );
    assert_eq!(carries_kept(dir.path()), 1, "and one carry is kept");
}

/// What a program's asking of skiff's seat is told once the seat's
/// own carry to tern is told and each line kept of it is what
/// `as_kept` makes of it, given when the node's run began; and how
/// many carries are kept then. The line's time is left as it was
/// kept: since the node began.
async fn asked_once_kept_as(as_kept: impl Fn(&mut Value, i64)) -> (Answer, usize) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    let began = machine.run.began;
    kept_as(dir.path(), |line| as_kept(line, began));
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    (told, carries_kept(dir.path()))
}

/// Whether `told` refuses a program's asking for the carry to tern
/// that skiff's seat was told and that is on its way still.
fn refused_for_the_one_told(told: &Answer) -> bool {
    let why = refused(told);
    why.contains("7WRKR1 was told a carry to tern") && why.ends_with(NO_OTHER)
}

// Which run told a carry is read off its line's `run` and not off
// the clock: a line that says another run holds no asking back
// though it is timed since this node began, as one a node since
// stopped told reads where the clock was set back before the next
// began. The run it says is the millisecond before this node's,
// then the one after, then the first there could be: none is this
// run's, on either side of it.
#[tokio::test]
async fn a_carry_another_run_told_holds_no_asking_back_though_timed_since_this_node_began() {
    let others: [fn(i64) -> i64; 3] = [|began| began - 1, |began| began + 1, |_| 1];
    for other in others {
        let as_kept = |line: &mut Value, began: i64| line["run"] = json!(other(began));
        let (told, kept) = Box::pin(asked_once_kept_as(as_kept)).await;
        assert!(
            matches!(&told, Answer::Ok(Response::Carried(_))),
            "the program's carry is made, another run having told the first: {told:?}"
        );
        assert_eq!(kept, 2, "each carry is kept");
    }
}

// A line that says no run is read by its time on both sides: one
// ordered since this node began reads as this run's, and holds its
// seat's next asking back as every line did before one said its
// run.
#[tokio::test]
async fn a_carry_whose_line_says_no_run_holds_its_session_where_ordered_since_the_node_began() {
    let no_run = |line: &mut Value, _| {
        if let Some(line) = line.as_object_mut() {
            line.remove("run");
        }
    };
    let (told, kept) = Box::pin(asked_once_kept_as(no_run)).await;
    assert!(
        refused_for_the_one_told(&told),
        "the program's asking is refused, the line read by its time: {told:?}"
    );
    assert_eq!(kept, 1, "and one carry is kept");
}

// A `run` the node can't read as a whole number of its own kind is
// read as no run, by the line's time: a text, a fraction, a whole
// value written with a point and a whole number past what the node
// counts a run's beginning in each hold the seat where the line
// was ordered since this node began, and hold no asking back where
// it was ordered before. Read as another run's, each would let the
// first asking; read as this run's, each would refuse the second.
#[tokio::test]
async fn a_carry_whose_run_the_node_cant_read_as_a_number_is_read_by_its_time() {
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(5);
    for run in [json!("x"), json!(1.5), json!(1.0), json!(u64::MAX)] {
        let since = |line: &mut Value, _| line["run"] = run.clone();
        let (told, kept) = Box::pin(asked_once_kept_as(since)).await;
        assert!(
            refused_for_the_one_told(&told),
            "the program's asking is refused, the run {run} read as none: {told:?}"
        );
        assert_eq!(kept, 1, "and one carry is kept");
        let earlier = |line: &mut Value, _| {
            line["run"] = run.clone();
            line["at"] = json!(before.to_string());
        };
        let (told, kept) = Box::pin(asked_once_kept_as(earlier)).await;
        assert!(
            matches!(&told, Answer::Ok(Response::Carried(_))),
            "the program's carry is made, the run {run} read as none and the line as \
             ordered before the node began: {told:?}"
        );
        assert_eq!(kept, 2, "each carry is kept");
    }
}

// The line a node keeps of a carry it tells says its run as when
// that run began, in milliseconds since the epoch: the value the
// node holds for its run, which lies between when this test began
// and when the line is read.
#[tokio::test]
async fn a_carry_this_node_tells_is_kept_saying_when_its_run_began() {
    let before = jiff::Timestamp::now().as_millisecond();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(said.get("Ok").is_some(), "its own carry is made: {said}");
    let kept = fs::read_to_string(dir.path().join("carries.jsonl")).expect("the carries kept");
    let runs: Vec<Value> = (kept.lines())
        .map(|line| serde_json::from_str::<Value>(line).expect("a line kept whole"))
        .filter(|line| line.get("session").is_some())
        .map(|line| line["run"].clone())
        .collect();
    assert_eq!(
        runs,
        [json!(machine.run.began)],
        "the one line of the carry says this node's run"
    );
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(
        (before..=now).contains(&machine.run.began),
        "which is when it began, in milliseconds: {} in {before}..={now}",
        machine.run.began
    );
}

// Where the carries kept here can't be read, which of the seat's are
// on their way can't be told, so it is told nothing. Its answer names
// none of this node's files, which the node's log alone does: a seat
// in a fence is told nothing of where its node keeps what.
#[tokio::test]
async fn a_session_is_told_no_carry_where_those_kept_cant_be_read_nor_where_they_are() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    fs::create_dir_all(dir.path().join("carries.jsonl")).expect("a folder where they are kept");
    let said = session_asks(&machine, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Err": "which carries of 7WRKR1 are on their way can't be read now, as this \
                       node's log says why, so it isn't carried"}),
        "it is refused, in words that name no file of the node's"
    );
    assert!(
        told_its_session(dir.path()).is_empty(),
        "its seat is told nothing"
    );
}

// A program's carry of the seat to heron is told and on its way. The
// seat's own asking read no carry on its way, so it was told a second
// to tern and two were kept.
#[tokio::test]
async fn a_session_told_a_programs_carry_is_told_none_of_its_own_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let session = said_of_itself(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry to heron is made: {told:?}"
    );
    put_back(&session);
    let said = session_asks(&machine, carry_to("tern")).await;
    let why = said["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("7WRKR1 was told a carry to heron") && why.ends_with(NO_OTHER),
        "its own asking is refused for the carry on its way: {said}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its seat is told once"
    );
    assert_eq!(carries_kept(dir.path()), 1, "and one carry is kept");
}

// The other way about: the seat's own carry to tern is told and on
// its way. A program's asking read only the carries made for a
// program or to ease the room, so the seat was told a second to
// heron.
#[tokio::test]
async fn a_session_told_its_own_carry_is_told_no_programs_meanwhile() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let said = session_asks(&machine, carry_to("tern")).await;
    assert_eq!(
        said,
        json!({"Ok": {"Carrying": {"quest": QUEST, "to": "tern"}}}),
        "its own carry to tern is made"
    );
    let end = as_its_links_end(dir.path(), &machine);
    let told = answered(&end, Ok(asks_heron())).await;
    let why = refused(&told);
    assert!(
        why.contains("7WRKR1 was told a carry to tern") && why.ends_with(NO_OTHER),
        "the program's asking is refused for the carry on its way: {told:?}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its seat is told once"
    );
    assert_eq!(carries_kept(dir.path()), 1, "and one carry is kept");
}

// A seat's own carry is judged again once its room has said yes, and
// what happened while that room was asked must be seen then too. A
// program's carry of the seat to heron is made while tern holds its
// answer, so tern's yes lets nothing.
#[tokio::test]
async fn a_yes_to_a_sessions_own_carry_lets_none_once_a_programs_was_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    heron_given(dir.path());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    drop(weighs_beside(&machine, "heron", Some(WEIGHED)).await);
    let first = session_asks(&machine, carry_to("tern"));
    tokio::pin!(first);
    let asked = tokio::select! {
        asked = handed(&mut asks) => asked,
        early = &mut first => panic!("its own asking waits on tern: {early}"),
    };
    assert!(asked.is_some(), "tern is asked, and holds its answer");
    let session = said_of_itself(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    let told = tokio::select! {
        told = answered(&end, Ok(asks_heron())) => told,
        early = &mut first => panic!("its own asking still waits on tern: {early}"),
    };
    assert!(
        matches!(&told, Answer::Ok(Response::Carried(_))),
        "the program's carry to heron is made meanwhile: {told:?}"
    );
    put_back(&session);
    says.send(WEIGHED).expect("tern says yes");
    let first = first.await;
    let why = first["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains("7WRKR1 was told a carry to heron") && why.ends_with(NO_OTHER),
        "judged again with tern's yes, it is refused for the carry made since: {first}"
    );
    assert_eq!(
        told_its_session(dir.path()).len(),
        1,
        "its seat is told once"
    );
    assert_eq!(carries_kept(dir.path()), 1, "and one carry is kept");
}
