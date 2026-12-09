//! What marks a machine out of reach as its link is let rest, where
//! more than one way reaches it, or its claim can't be asked for or
//! its record written.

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
