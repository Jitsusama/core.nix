//! What marks a machine out of reach as its link is let rest, where
//! more than one way reaches it, or its claim can't be asked for or
//! its record written.
//!
//! Long because the ways it drives by hand and the tests of what a
//! rest marks, says and dials go through that one kit.

use super::*;

/// Why the node lets a link rest, as the row's rest is asked.
const WHY: &str = "nothing is on it, and a room beside names it";

/// Skiff's node keeping wren linked over `ways`, all of one node,
/// with what it rests links by.
pub(super) struct Ways {
    pub(super) keeping: Vec<tokio::task::JoinHandle<Linked>>,
    dials: mpsc::UnboundedReceiver<&'static str>,
    over: Vec<Arc<WayToWren>>,
    near: Memory,
    pub(super) at_rest: link::at_rest::AtRest,
}

impl Drop for Ways {
    fn drop(&mut self) {
        for kept in &self.keeping {
            kept.abort();
        }
    }
}

impl Ways {
    /// Each of `ways` made, none yet kept.
    pub(super) fn over(dir: &Path, ways: &[&'static str]) -> (Self, Refusals) {
        let (dialled, dials) = mpsc::unbounded_channel();
        let (near, far, refusals) = (Memory::default(), Memory::default(), Refusals::default());
        let over = ways
            .iter()
            .map(|way| Arc::new(WayToWren::over(dir, &far, (*way, true), &dialled)))
            .collect();
        let made = Self {
            keeping: Vec::new(),
            dials,
            over,
            near,
            at_rest: refusals.at_rest.clone(),
        };
        (made, refusals)
    }

    /// Keeps wren linked over each way, in the order given.
    pub(super) fn kept(mut self, dir: &Path, refusals: &Refusals) -> Self {
        for way in &self.over {
            let membership = Realm {
                name: "work".to_owned(),
                machine: "skiff".to_owned(),
            };
            self.keeping.push(tokio::spawn(keep_linked(
                Arc::clone(way),
                self.near.clone(),
                membership,
                (None, starting_in(dir), refusals.clone()),
                Whose::Given(Named::for_good()),
                || false,
            )));
        }
        self
    }

    /// How skiff reads wren now.
    fn wren(&self) -> Option<Readiness> {
        let machines = self.near.machines();
        let wren = machines.iter().find(|one| one.name == "wren")?;
        Some(wren.state)
    }

    /// The ways dialled in the next `within`, in order.
    pub(super) async fn dialled_within(&mut self, within: Duration) -> Vec<&'static str> {
        dialled_within(&mut self.dials, within).await
    }
}

// Council 000018 on the head that lets links rest (F4, F19): two
// ways to one machine are one link, and the first way to hear the
// rest took it and marked; where that was the way that had given
// way, the claim was the other's still, nothing was marked, and the
// way that then dropped the link marked nothing either. Wren read
// ready with no link for as long as it rested. Each way is tried as
// the one that carries.
//
// That much is from the council's reading: on main's code the
// machine read out of reach in each of thirty runs of this test with
// the dial's assertion set aside (9 December 2026), so the mark each
// way makes is held here and was not seen to fail. What failed there
// was the dial: the way that gave way looked at its link before it
// heard the rest, or after, by a toss at each rest, and dialled for
// a moment where it looked first. So each way carries twelve times:
// a toss in twenty-four lost shows (council 000023: F5, F11; council
// 000025: F31).
#[tokio::test(start_paused = true)]
async fn a_machine_two_ways_reach_reads_out_of_reach_whichever_way_takes_its_rest() {
    for carries in ["the first", "another"].into_iter().cycle().take(24) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
        // The way that isn't to carry can't be dialled at first.
        let other = two.over.iter().find(|way| way.way != carries);
        let other = Arc::clone(other.expect("the other way"));
        other
            .broken
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let mut two = two.kept(dir.path(), &refusals);
        let minute = Duration::from_secs(60);
        let first = two.dialled_within(minute).await;
        assert!(first.contains(&carries), "{carries} is dialled: {first:?}");
        other
            .broken
            .store(false, std::sync::atomic::Ordering::SeqCst);
        two.dialled_within(minute * 10).await;
        assert_eq!(two.wren(), Some(Readiness::Ready), "its link stands");

        assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
        let dialled = two.dialled_within(minute).await;
        assert_eq!(dialled, Vec::<&str>::new(), "neither way dials it");
        assert!(two.at_rest.rests("wren"), "it rests");
        assert_eq!(
            two.wren(),
            Some(Readiness::Unreachable),
            "and reads out of reach, where {carries} carried it: {:?}",
            crate::lines::said()
        );
    }
}

// Council 000018 (F22): a rest whose machine can't be marked left it
// reading ready with no link, for an hour. Its link is dropped by
// then, so the rest is taken back and the way dials again, said.
#[tokio::test(start_paused = true)]
async fn a_rest_whose_machine_cant_be_marked_is_taken_back_and_its_way_dials_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (one, refusals) = Ways::over(dir.path(), &["the way"]);
    let mut one = one.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);
    assert_eq!(one.wren(), Some(Readiness::Ready), "its link stands");

    one.near.fail_claims(true);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    let dialled = one.dialled_within(minute).await;
    assert!(
        dialled.contains(&"the way"),
        "its way dials again at once: {:?}",
        crate::lines::said()
    );
    assert_eq!(one.at_rest.of_machine("wren"), None, "and it rests not");
    let line = "wren's link, let rest, is dialled again: it could not be marked out of reach";
    let said = crate::lines::said();
    assert!(said.iter().any(|one| one == line), "said so: {said:?}");
}

// Council 000023 (F1, F8, F14, F18): only a claim that couldn't be
// asked for took the rest back. Where the claim was given and the
// machine's record couldn't be written, the write's failure was said
// and the rest stood, the machine reading ready with no link, the
// log saying it read out of reach.
#[tokio::test(start_paused = true)]
async fn a_rest_whose_record_cant_be_written_is_taken_back_and_its_way_dials_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (one, refusals) = Ways::over(dir.path(), &["the way"]);
    let mut one = one.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);
    assert_eq!(one.wren(), Some(Readiness::Ready), "its link stands");

    one.near.fail_machines(true);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    let dialled = one.dialled_within(minute).await;
    assert!(
        dialled.contains(&"the way"),
        "its way dials again at once: {:?}",
        crate::lines::said()
    );
    assert_eq!(one.at_rest.of_machine("wren"), None, "and it rests not");
    let said = crate::lines::said();
    let rested = said.iter().any(|one| one.contains("it reads out of reach"));
    assert!(!rested, "and none says it reads out of reach: {said:?}");
}

// Council 000025 (F26, F38, F41) and VTE40Q's row: a rest that
// can't be marked is taken back after its link is dropped, and
// nothing kept it from being asked again at the next look that
// found it due, so a store that failed for an hour had a standing
// link cut and dialled again every ten minutes.
#[tokio::test(start_paused = true)]
async fn a_rest_that_couldnt_be_marked_is_asked_no_more_for_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (one, refusals) = Ways::over(dir.path(), &["the way"]);
    let mut one = one.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);

    one.near.fail_claims(true);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    let dialled = one.dialled_within(minute).await;
    assert!(dialled.contains(&"the way"), "and taken back: {dialled:?}");
    assert!(
        !one.at_rest.ask("wren", WHY),
        "no rest is asked of it ten minutes on"
    );
    tokio::time::advance(minute * 61).await;
    assert!(one.at_rest.ask("wren", WHY), "and one is, an hour on");
}

/// Wren's word of itself, ready.
fn wren_ready() -> facts::Machine {
    let mut wren = facts::measure("wren", &facts::Sources::nowhere());
    wren.state = Readiness::Ready;
    wren
}

// Council 000026 (F50): two ways to one machine each mark as they
// drop. The way that took no rest asks a claim it needn't have, and
// where that failed once it took back the rest the other way had
// marked, cutting a link that rested as it should.
#[test]
fn a_way_whose_claim_fails_takes_back_no_rest_another_way_marked() {
    let store = Memory::default();
    store.put_machine(&wren_ready()).expect("its word is kept");
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        "it reads out of reach, with no ending counted",
        "the way that carried it marks"
    );
    store.fail_claims(true);
    assert_ne!(
        rest_marked(&store, "wren", 7000),
        UNMARKED,
        "the other way finds it marked, whatever its own claim does"
    );
}

// Council 000026 (F54): the read-back took a machine as marked
// wherever no row read ready, so a record that couldn't be read at
// that moment passed as one out of reach, and the machine rested
// reading ready once its record read again.
#[test]
fn a_record_that_cant_be_read_is_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    store.put_machine(&wren_ready()).expect("its word is kept");
    assert_eq!(store.machines().len(), 1, "its record reads");
    fs::write(claims.join("wren.machine"), "no record").expect("its record is spoilt");
    assert_eq!(store.machines().len(), 0, "and reads no longer");
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        UNMARKED,
        "nothing read says it is out of reach"
    );
}

// Council 000026 (F46, F49, F58): the test of two ways above pins
// the dial alone. That each way marks as it drops, whichever took
// the rest, could be taken out with every test green, since the way
// that takes the rest there may be the one that carries. Here the
// rest is taken before either way hears it, so both drop having
// taken none, and the mark is the one each way makes as it drops.
#[tokio::test(start_paused = true)]
async fn each_way_marks_as_it_drops_where_neither_took_the_rest() {
    for carries in ["the first", "another"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
        let other = two.over.iter().find(|way| way.way != carries);
        let other = Arc::clone(other.expect("the other way"));
        other
            .broken
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let mut two = two.kept(dir.path(), &refusals);
        let minute = Duration::from_secs(60);
        let first = two.dialled_within(minute).await;
        assert!(first.contains(&carries), "{carries} is dialled: {first:?}");
        other
            .broken
            .store(false, std::sync::atomic::Ordering::SeqCst);
        two.dialled_within(minute * 10).await;
        assert_eq!(two.wren(), Some(Readiness::Ready), "its link stands");

        assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
        (two.at_rest.taken("wren", 7)).expect("and taken before a way hears of it");
        let dialled = two.dialled_within(minute).await;
        assert_eq!(dialled, Vec::<&str>::new(), "neither way dials it");
        assert_eq!(
            two.wren(),
            Some(Readiness::Unreachable),
            "it reads out of reach, where {carries} carried it: {:?}",
            crate::lines::said()
        );
    }
}

// Council 000031 (F1, F16, F19): forgetting a rest forgot the dial
// out of it too, also where a second way to the machine was kept
// and bringing its link, so what named the machine in that minute
// was refused where it had waited.
#[tokio::test(start_paused = true)]
async fn a_way_kept_no_longer_leaves_the_dial_another_way_brings_awaited() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
    let mut two = two.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    two.dialled_within(minute * 10).await;
    assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
    two.dialled_within(minute).await;
    assert!(two.at_rest.rests("wren"), "it rests");
    assert!(
        two.at_rest.dial("wren", "a start names it"),
        "and is dialled"
    );
    let gone = two.keeping.remove(0);
    gone.abort();
    assert!(gone.await.is_err(), "the first way is kept no longer");
    assert!(
        two.at_rest.awaited("wren"),
        "what names it waits for the link the other way brings"
    );
}

// Council 000031 (F15): the read-back went by the first record of
// the machine's name, where every reader that asks whether a
// machine is ready goes by any. A session may write a record under
// any name, and one written unready ahead of the machine's own had
// the machine rest while its own record read ready.
#[test]
fn a_machine_one_record_reads_ready_of_is_not_marked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    let mut unready = wren_ready();
    unready.state = Readiness::Unreachable;
    store.put_machine(&unready).expect("its word is kept");
    fs::copy(claims.join("wren.machine"), claims.join("a.machine")).expect("a second record");
    store
        .put_machine(&wren_ready())
        .expect("its own word is kept");
    let read: Vec<Readiness> = (store.machines().iter())
        .filter(|one| one.name == "wren")
        .map(|one| one.state)
        .collect();
    assert_eq!(
        read,
        [Readiness::Unreachable, Readiness::Ready],
        "two records of the name are read, the one written beside it first"
    );
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        UNMARKED,
        "its own record reads ready still"
    );
    // Council 000034 (F4, F14): nothing is written here, an unready
    // record read first, and the record is why all the same.
    let said = crate::lines::said();
    assert!(
        said.iter().any(|one| one.contains("2 records here")),
        "and the record beside it is said as why: {said:?}"
    );
}

// VTE40Q's row dcf62caf: where the claim couldn't be asked for and
// the machine had said nothing of itself here, the rest stood as
// one that «reads out of reach already», though nothing marked it
// and no other way was shown to have.
#[test]
fn a_way_whose_claim_fails_keeps_no_rest_of_a_machine_no_record_is_read_of() {
    let store = Memory::default();
    store.fail_claims(true);
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        UNMARKED,
        "no record read shows another way marked it"
    );
}

// Council 000031 (F3, F8, F18, F22): the test of the hour above
// asks again within a minute and then past the hour, so it passed
// with any hold longer than a moment: main's loop came back at five
// minutes with every test green. Here the rest is refused a minute
// short of the hour and asked a minute past it.
#[tokio::test(start_paused = true)]
async fn a_rest_that_couldnt_be_marked_is_asked_no_more_until_the_hour_is_out() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (one, refusals) = Ways::over(dir.path(), &["the way"]);
    let mut one = one.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);

    one.near.fail_claims(true);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    let dialled = one.dialled_within(minute).await;
    assert!(dialled.contains(&"the way"), "and taken back: {dialled:?}");
    tokio::time::advance(minute * 58).await;
    assert!(
        !one.at_rest.ask("wren", WHY),
        "no rest is asked of it a minute short of the hour"
    );
    tokio::time::advance(minute * 2).await;
    assert!(one.at_rest.ask("wren", WHY), "and one is, a minute past it");
}

// Council 000031 (F6): a machine that said nothing of itself here
// reads as no ready machine to any reader, so the way that holds
// its claim counts it marked. Nothing held that.
#[test]
fn a_machine_that_said_nothing_of_itself_here_counts_as_marked() {
    let store = Memory::default();
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        "it reads out of reach, with no ending counted",
        "nothing reads of it"
    );
}

// Council 000032 (F19): only a way that heard a rest was counted
// as kept, and where the rest can't be marked the way that takes it
// dials again before the other hears of it. That way going then
// forgot the hour in which no rest is asked, though the other kept
// the machine linked, and its standing link was cut again at the
// next look. Each way is the one let go in turn, since either may
// be the one that took the rest.
#[tokio::test(start_paused = true)]
async fn a_way_gone_leaves_the_hour_standing_while_another_way_is_kept() {
    for gone in [0, 1] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
        let mut two = two.kept(dir.path(), &refusals);
        let minute = Duration::from_secs(60);
        two.dialled_within(minute * 10).await;

        two.near.fail_claims(true);
        assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
        two.dialled_within(minute).await;
        assert!(!two.at_rest.rests("wren"), "and taken back");
        let gone = two.keeping.remove(gone);
        gone.abort();
        assert!(gone.await.is_err(), "one way is kept no longer");
        assert!(
            !two.at_rest.ask("wren", WHY),
            "no rest is asked of it still: the other way links it"
        );
    }
}

// Council 000032 (F2, F7, F13, F18, F20): a way let go while its
// machine rests ends the rest, and the other way dials at once. No
// line said that dial, where each dial is one line saying why, and
// nothing held that what names the machine meanwhile waits.
#[tokio::test(start_paused = true)]
async fn a_way_gone_while_its_machine_rests_has_the_other_ways_dial_said_and_awaited() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
    let mut two = two.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    two.dialled_within(minute * 10).await;
    assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
    two.dialled_within(minute).await;
    assert!(two.at_rest.rests("wren"), "it rests");

    let gone = two.keeping.remove(0);
    gone.abort();
    assert!(gone.await.is_err(), "the first way is kept no longer");
    assert!(!two.at_rest.rests("wren"), "it rests no longer");
    assert!(
        two.at_rest.awaited("wren"),
        "what names it waits for the link the other way brings"
    );
    assert_eq!(two.dialled_within(minute).await, ["another"], "which dials");
    let line = "wren's link, let rest, is dialled again: a way to it is kept no longer, and \
                another brings its link";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| *one == line).count(),
        1,
        "said so, once: {said:?}"
    );
}

// Council 000032 (F3, F9, F12, F17): the mark writes a machine's own
// record alone, so where a second record of its name reads ready
// the rest can't be marked for as long as that record stands, and
// no line said why: the link was cut each hour with nothing naming
// the cause.
#[test]
fn a_machine_a_second_record_reads_ready_of_says_why_it_cant_be_marked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    store.put_machine(&wren_ready()).expect("its word is kept");
    fs::copy(claims.join("wren.machine"), claims.join("a.machine")).expect("a second record");
    assert_eq!(rest_marked(&store, "wren", 7000), UNMARKED);
    let line = "wren is said by 2 records here, and one reads ready still: its rest can't be \
                marked while a record under its name stands beside its own";
    let said = crate::lines::said();
    assert!(said.iter().any(|one| one == line), "said so: {said:?}");
}

// Council 000032 (F1, F8): a lone way's own count must be let go
// before its rest is forgotten, or the dial and the hour stand for
// a machine no way is left to bring. Nothing held that order.
#[tokio::test(start_paused = true)]
async fn a_lone_way_gone_leaves_neither_the_hour_nor_a_dial_awaited() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (one, refusals) = Ways::over(dir.path(), &["the way"]);
    let mut one = one.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);

    one.near.fail_claims(true);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    tokio::time::timeout(minute, one.at_rest.up("wren"))
        .await
        .expect("its rest is taken back");
    assert!(!one.at_rest.rests("wren"), "it is taken back");
    assert!(one.at_rest.awaited("wren"), "its dial awaited");
    assert!(!one.at_rest.ask("wren", WHY), "and no rest asked of it");
    let gone = one.keeping.remove(0);
    gone.abort();
    assert!(gone.await.is_err(), "the way is kept no longer");
    assert!(
        !one.at_rest.awaited("wren"),
        "nothing waits for a link no way brings"
    );
    assert!(
        one.at_rest.ask("wren", WHY),
        "and one made again under the name rests as any"
    );
}

// VTE40Q's row 9fa1043a (b): the line of several records was said
// wherever they were read, so a way whose claim couldn't be asked
// for, which is said and is why nothing was marked, had a record
// named as why beside it.
#[test]
fn a_way_whose_claim_fails_names_no_record_as_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    store.put_machine(&wren_ready()).expect("its word is kept");
    fs::copy(claims.join("wren.machine"), claims.join("a.machine")).expect("a second record");
    fs::create_dir(claims.join("wren.lock")).expect("its claim can't be asked for");
    assert_eq!(rest_marked(&store, "wren", 7000), UNMARKED);
    let said = crate::lines::said();
    let claim = "couldn't claim wren to mark it out of reach";
    assert!(
        said.iter().any(|one| one.starts_with(claim)),
        "the claim is said: {said:?}"
    );
    assert!(
        !said.iter().any(|one| one.contains("records here")),
        "and no record is named as why: {said:?}"
    );
}

// Council 000033 (F3, F10, F14, F20): a mark whose write failed is
// said by the store, and is why the machine reads ready still. The
// line of several records was said beside it, of a record that kept
// nothing unmarked.
#[test]
fn a_mark_that_cant_be_written_names_no_record_as_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    store.put_machine(&wren_ready()).expect("its word is kept");
    fs::rename(claims.join("wren.machine"), claims.join("a.machine")).expect("one record");
    fs::copy(claims.join("a.machine"), claims.join("b.machine")).expect("a second record");
    let held = claims.join("wren.machine").join("held");
    fs::create_dir_all(held).expect("a folder where its own record is written");
    let read = store.machines();
    assert_eq!(
        read.iter().filter(|one| one.name == "wren").count(),
        2,
        "two records of the name are read: {read:?}"
    );
    assert_eq!(rest_marked(&store, "wren", 7000), UNMARKED);
    let said = crate::lines::said();
    let write = "couldn't mark wren out of reach";
    assert!(
        said.iter().any(|one| one.starts_with(write)),
        "the write is said: {said:?}"
    );
    assert!(
        !said.iter().any(|one| one.contains("records here")),
        "and no record is named as why: {said:?}"
    );
}

// Council 000033 (F1, F18): the dial another way makes as a rest is
// forgotten was said as the rest was forgotten, by the way that
// went. At a node's stop each way goes in turn, and where both
// lines of a machine are taken out at once: the first to go said a
// dial of a way that went a moment on and dialled nothing.
#[tokio::test(start_paused = true)]
async fn both_ways_gone_while_their_machine_rests_say_no_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
    let mut two = two.kept(dir.path(), &refusals);
    let minute = Duration::from_secs(60);
    two.dialled_within(minute * 10).await;
    assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
    two.dialled_within(minute).await;
    assert!(two.at_rest.rests("wren"), "it rests");

    for gone in &two.keeping {
        gone.abort();
    }
    for gone in two.keeping.drain(..) {
        assert!(gone.await.is_err(), "each way is kept no longer");
    }
    assert!(!two.at_rest.awaited("wren"), "no way is left to bring it");
    let said = crate::lines::said();
    assert!(
        !said
            .iter()
            .any(|one| one.contains("another brings its link")),
        "no dial is said that nothing makes: {said:?}"
    );
}

// VTE40Q's row 9fa1043a (a): a way named no longer while its machine
// rests forgets the rest from where it waits, and only then ends.
// Its own count must not read there as another way's, or a dial
// nothing makes is said and awaited. Nothing held that.
#[tokio::test(start_paused = true)]
async fn a_lone_way_named_no_longer_as_its_machine_rests_has_no_dial_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut one, refusals) = Ways::over(dir.path(), &["the way"]);
    let (naming, named) = link::discovery::naming(1);
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let keeping = tokio::spawn(keep_linked(
        Arc::clone(&one.over[0]),
        one.near.clone(),
        membership,
        (None, starting_in(dir.path()), refusals.clone()),
        Whose::Given(named),
        || false,
    ));
    let minute = Duration::from_secs(60);
    assert_eq!(one.dialled_within(minute).await, ["the way"]);
    assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
    one.dialled_within(minute).await;
    assert!(one.at_rest.rests("wren"), "it rests");

    naming.unname();
    let ended = tokio::time::timeout(minute, keeping)
        .await
        .expect("named no more, its link ends")
        .expect("the link's task ends well");
    assert!(matches!(ended, Linked::Unnamed), "as one nothing names");
    assert!(!one.at_rest.rests("wren"), "it rests no longer");
    assert!(
        !one.at_rest.awaited("wren"),
        "nothing waits for a link no way brings"
    );
    let said = crate::lines::said();
    assert!(
        !said
            .iter()
            .any(|one| one.contains("another brings its link")),
        "and no dial is said of a way that isn't: {said:?}"
    );
}

// Council 000033 (F10): the line of several records was held only
// where it is said. One record whose write fails, and two that both
// read unready, name no record.
#[test]
fn one_record_or_none_ready_names_no_record_as_why() {
    let lone = Memory::default();
    lone.put_machine(&wren_ready()).expect("its word is kept");
    lone.fail_machines(true);
    assert_eq!(rest_marked(&lone, "wren", 7000), UNMARKED);

    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    let mut unready = wren_ready();
    unready.state = Readiness::Unreachable;
    store.put_machine(&unready).expect("its word is kept");
    fs::copy(claims.join("wren.machine"), claims.join("a.machine")).expect("a second record");
    assert_eq!(
        rest_marked(&store, "wren", 7000),
        "it reads out of reach, with no ending counted"
    );
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|one| one.contains("records here")),
        "no record is named as why: {said:?}"
    );
}

// Council 000034 (F1, F8, F17, F21) and VTE40Q's row 1a3e0364: that
// a write failed was read from the records standing as they did,
// which they also do where the mark is written again onto a record
// unready already. That is what the first refused mark leaves, and
// a link made again leaves it so where the far node says nothing of
// its machine: each hour after the first cut the link with no line
// of why.
#[test]
fn a_mark_written_again_onto_an_unready_record_names_the_record_as_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    store.put_machine(&wren_ready()).expect("its word is kept");
    fs::copy(claims.join("wren.machine"), claims.join("a.machine")).expect("a second record");
    let line = "wren is said by 2 records here, and one reads ready still: its rest can't be \
                marked while a record under its name stands beside its own";
    for tried in 1..=3 {
        assert_eq!(rest_marked(&store, "wren", 7000), UNMARKED);
        let said = crate::lines::said();
        assert_eq!(
            said.iter().filter(|one| *one == line).count(),
            tried,
            "said at each try: {said:?}"
        );
    }
    let read: Vec<Readiness> = (store.machines().iter())
        .filter(|one| one.name == "wren")
        .map(|one| one.state)
        .collect();
    assert_eq!(
        read,
        [Readiness::Ready, Readiness::Unreachable],
        "its own record written unready, the one beside it ready still"
    );
}

// Council 000034 (F2, F9, F11): two lines to a machine taken out at
// once are no stop: each way is named no longer and leaves from
// where it waits. The first forgets the rest and wakes the second,
// which then hears both that it is named no longer and that its
// machine is up. Heard in the other order it said a dial and
// dialled nothing, by a toss, and no test played it: so two dozen
// times here, where a lost toss shows.
#[tokio::test(start_paused = true)]
async fn two_ways_named_no_longer_at_once_as_their_machine_rests_say_no_dial() {
    let minute = Duration::from_secs(60);
    for _ in 0..24 {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut two, refusals) = Ways::over(dir.path(), &["the first", "another"]);
        let mut namings = Vec::new();
        let mut keeping = Vec::new();
        for way in &two.over {
            let (naming, named) = link::discovery::naming(1);
            namings.push(naming);
            let membership = Realm {
                name: "work".to_owned(),
                machine: "skiff".to_owned(),
            };
            keeping.push(tokio::spawn(keep_linked(
                Arc::clone(way),
                two.near.clone(),
                membership,
                (None, starting_in(dir.path()), refusals.clone()),
                Whose::Given(named),
                || false,
            )));
        }
        two.dialled_within(minute * 10).await;
        assert!(two.at_rest.ask("wren", WHY), "its rest is asked");
        two.dialled_within(minute).await;
        assert!(two.at_rest.rests("wren"), "it rests");

        for naming in &namings {
            naming.unname();
        }
        for kept in keeping {
            let ended = tokio::time::timeout(minute, kept)
                .await
                .expect("named no more, its link ends")
                .expect("the link's task ends well");
            assert!(matches!(ended, Linked::Unnamed), "as one nothing names");
        }
        assert!(!two.at_rest.awaited("wren"), "no way is left to bring it");
        let said = crate::lines::said();
        assert!(
            !said
                .iter()
                .any(|one| one.contains("another brings its link")),
            "no dial is said that nothing makes: {said:?}"
        );
        let dialled = two.dialled_within(minute).await;
        assert!(dialled.is_empty(), "and none is made: {dialled:?}");
    }
}

// Council 000035 (F1): a way named no longer while its machine
// rests forgot the rest and went round to keep its link up once
// more, where that nothing names it and the dial were heard by a
// toss. Half the time it dialled first, a provider's program
// started for a line taken out, and only then ended. Two dozen
// times here, since the fault is a toss.
#[tokio::test(start_paused = true)]
async fn a_way_named_no_longer_as_its_machine_rests_dials_nothing() {
    let minute = Duration::from_secs(60);
    for _ in 0..24 {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut one, refusals) = Ways::over(dir.path(), &["the way"]);
        let (naming, named) = link::discovery::naming(1);
        let membership = Realm {
            name: "work".to_owned(),
            machine: "skiff".to_owned(),
        };
        let keeping = tokio::spawn(keep_linked(
            Arc::clone(&one.over[0]),
            one.near.clone(),
            membership,
            (None, starting_in(dir.path()), refusals.clone()),
            Whose::Given(named),
            || false,
        ));
        assert_eq!(one.dialled_within(minute).await, ["the way"]);
        assert!(one.at_rest.ask("wren", WHY), "its rest is asked");
        one.dialled_within(minute).await;
        assert!(one.at_rest.rests("wren"), "it rests");

        naming.unname();
        let ended = tokio::time::timeout(minute, keeping)
            .await
            .expect("named no more, its link ends")
            .expect("the link's task ends well");
        assert!(matches!(ended, Linked::Unnamed), "as one nothing names");
        let dialled = one.dialled_within(minute).await;
        assert!(
            dialled.is_empty(),
            "nothing dials for a line taken out: {dialled:?}"
        );
    }
}
