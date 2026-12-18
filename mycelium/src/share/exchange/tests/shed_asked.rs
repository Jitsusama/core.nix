//! An ended quest's scratch on a machine whose sessions run as
//! another account than its node. Once the node's own taking of the
//! scratch has ended, that account is asked to take what is left, by
//! the quest's id: never while the scratch is in use and the quest
//! stays shared, and never where no such account is asked. Which
//! machine that is, the exchange that sweeps judges by who keeps the
//! scratches, so a link's own process asks as its node's does. One
//! that stayed while a session of its hypha was held here is asked
//! of again as that session goes. One that waits on a carry's
//! settling is `carry_waited`'s, below.

use std::collections::BTreeSet;
use std::os::unix::fs::MetadataExt;
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::share::shed::{self, Sheds};

#[test]
fn an_ended_quests_scratch_is_asked_of_the_sessions_account_once_this_nodes_taking_ends() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    let dir = tempfile::tempdir().expect("a folder");
    let sheds = Sheds::new(shed::stand_in(dir.path(), "exit 1"));
    let _asked = shed::in_this_case(&sheds);
    let working = Arc::new(AtomicBool::new(true));
    far.users = Box::new(Working(Arc::clone(&working)));
    // Skiff's own scratch stays in use throughout, so its taking never
    // ends and whatever is asked is asked of kestrel's.
    near.users = Box::new(Working(Arc::new(AtomicBool::new(true))));
    let skiffs = skiff.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(skiffs).expect("skiff's scratch is made");
    talk(&mut near, &mut far);
    let notes = kestrel.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(&notes).expect("kestrel's scratch is made");
    // A program never asked wrote nothing down, which reads as that.
    let given = || fs::read_to_string(dir.path().join("given")).unwrap_or_default();

    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    let in_use = given();

    working.store(false, Ordering::SeqCst);
    far.sweep_again.clear();
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    assert_eq!(
        (in_use, given(), notes.exists()),
        (String::new(), format!("shed {QUEST}\n"), false),
        "asked of nothing while the scratch is in use, and once, by the quest's id, \
         after this node took the scratch away"
    );
}

#[test]
fn a_scratch_that_stayed_is_asked_of_again_as_the_exchange_hears_its_hyphas_session_gone() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    let far = kestrel.exchange(&skiff);
    let scratch = kestrel.places.scratch.join(QUEST);
    fs::create_dir_all(&scratch).expect("kestrel's scratch is made");
    let dir = tempfile::tempdir().expect("a folder");
    let held = dir.path().join("held");
    fs::write(&held, "").expect("the mark is written");
    // It answers that the scratch stays while the mark lies there,
    // and that it is gone once the mark is.
    let body = format!(
        "did=gone; [ -e {} ] && did=stays\n\
         echo \"{{\\\"kind\\\":\\\"scratch\\\",\\\"path\\\":\\\"{}\\\",\
         \\\"did\\\":\\\"$did\\\"}}\"\nexit 0",
        held.display(),
        scratch.display()
    );
    let sheds = Sheds::new(shed::stand_in(dir.path(), &body));
    let _asked = shed::in_this_case(&sheds);
    // A program never asked wrote nothing down, which reads as that.
    let given = || fs::read_to_string(dir.path().join("given")).unwrap_or_default();
    let here = BTreeSet::from([QUEST.to_owned()]);

    far.held_here(&here);
    let last = sheds.asked(QUEST, &scratch, shed::ASKED_AT_MOST);
    far.held_here(&here);
    sheds.rests();
    let while_held = given();
    fs::remove_file(&held).expect("the mark is taken away");
    far.held_here(&BTreeSet::new());
    sheds.rests();
    assert_eq!(
        (last, while_held, given()),
        (
            shed::Next::Done,
            format!("shed {QUEST}\n"),
            format!("shed {QUEST}\nshed {QUEST}\n")
        ),
        "wanted nothing more asked while the exchange hears a session of the hypha held \
         here, and the scratch asked of once more as it hears that session gone"
    );
}

#[test]
fn an_ended_hyphas_scratch_this_account_keeps_is_asked_of_nobody() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    talk(&mut near, &mut far);
    let notes = kestrel.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(&notes).expect("kestrel's scratch is made");
    let scratches = fs::metadata(&kestrel.places.scratch).expect("the scratches are read");
    let dir = tempfile::tempdir().expect("a folder");
    let sheds = Sheds::new(shed::stand_in(dir.path(), "exit 1"));
    let _asked = shed::in_this_case_as(&sheds, scratches.uid());

    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    // A program never asked wrote nothing down, which reads as that.
    let given = fs::read_to_string(dir.path().join("given")).unwrap_or_default();
    assert_eq!(
        (given, notes.exists()),
        (String::new(), false),
        "wanted the scratch taken away by this end's own hand and no program asked, \
         since the account that sweeps keeps the scratches itself"
    );
}

mod carry_waited {
    //! An ended quest's scratch on a machine a session of it was carried
    //! from: it holds that carry's done file, which the machine's node
    //! lets the trees the carry left go by, so it stays, held as a
    //! scratch in use is, until the node has kept its answer; only where
    //! a person's end would take it, and where the node's lines can't be
    //! read it stays too. Kestrel is the machine left, skiff the one the
    //! session went to.

    use serde_json::json;

    use super::*;
    use crate::carry::settle::ended;
    use crate::carry::{ordered, through};

    /// The session kestrel carried to skiff.
    const SESSION: &str = "s-harbour";

    /// Where `machine` keeps its mark that its scratch of the quest waits
    /// on a carry.
    fn mark(machine: &Machine) -> PathBuf {
        let marks = machine.places.state.join("settles-ended");
        marks.join(format!("{QUEST}.jsonl"))
    }

    /// Lays in `machine`'s scratch of the quest the done file of
    /// [`SESSION`], as a session leaving `machine` on a carry does, and
    /// answers where it lies.
    fn left(machine: &Machine) -> PathBuf {
        let handover = through::handover(&machine.places.scratch, QUEST, machine.name);
        fs::create_dir_all(&handover).expect("the handover is made");
        let done = handover.join(format!("{SESSION}{}", through::DONE));
        fs::write(&done, json!({"session": SESSION}).to_string()).expect("the done file is laid");
        done
    }

    /// Has `machine` have carried [`SESSION`] to `to` a minute ago, its
    /// done file in the scratch: the carry's id and where the done file
    /// lies.
    fn carried_off(machine: &Machine, to: &str) -> (String, PathBuf) {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(1);
        let carry = json!({"at": at.to_string(), "session": SESSION, "address": "HARBOR",
                           "quest": QUEST, "from": machine.name, "to": to});
        let carries = machine.places.state.join(ended::CARRIES);
        ordered::keep(&carries, &carry).expect("the carry is kept");
        (format!("{SESSION}:{at}"), left(machine))
    }

    /// Skiff and kestrel sharing the quest, live, and each one's end of
    /// their link, having talked.
    fn sharing() -> (Machine, Machine, Exchange, Exchange) {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        (skiff, kestrel, near, far)
    }

    /// The quest ended at skiff while kestrel's scratch of it holds the
    /// done file of a carry no settling has answered: the two machines,
    /// kestrel's end of their link, held, the carry's id and where its
    /// done file lies.
    fn ended_with_a_carry_waited() -> (Machine, Machine, Exchange, Exchange, String, PathBuf) {
        let (skiff, kestrel, mut near, mut far) = sharing();
        let (carry, done) = carried_off(&kestrel, "skiff");
        skiff.write("README.md", &shared_readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            done.exists(),
            "the scratch stays, the done file in it, while the carry's settling is unanswered"
        );
        assert!(
            far.sweep_again.contains_key(QUEST) && kestrel.places.ledgers().shares(QUEST),
            "held as a scratch in use is: tried again a minute on, the quest shared meanwhile"
        );
        assert!(
            mark(&kestrel).exists(),
            "and kestrel's node is left a mark to settle the carry by"
        );
        (skiff, kestrel, near, far, carry, done)
    }

    // A session carried on from a machine, its hypha ended within the
    // day, would leave its trees there for good were the hypha's scratch
    // to go the minute it ended at both ends: the done file a settling
    // reads would go with it. So the sweep waits for the settling's
    // answer.
    #[test]
    fn an_ended_quests_scratch_stays_until_the_settling_of_a_carry_from_here_is_answered() {
        let (skiff, kestrel, mut near, mut far, carry, done) = ended_with_a_carry_waited();
        let answer = json!({"carry": carry, "did": "settled", "let": 1,
                            "at": jiff::Timestamp::now().to_string()});
        let settles = kestrel.places.state.join(ended::SETTLES);
        fs::write(settles, format!("{answer}\n")).expect("the node keeps its answer");
        talk(&mut near, &mut far);
        assert!(done.exists(), "it isn't tried again within the minute");

        far.sweep_again.clear();
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !kestrel.places.scratch.join(QUEST).exists() && !mark(&kestrel).exists(),
            "once the answer is kept the next try takes the scratch away, and the mark"
        );
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "and neither end shares the quest"
        );
    }

    // A quest a worker's writing ended stops with none of this machine's
    // scratch taken at that worker's word, so nothing there waits on a
    // carry: no mark is laid for it, and no settling is hurried by a
    // worker's README.
    #[test]
    fn a_quest_a_workers_writing_ended_waits_on_no_carry() {
        drop(ended_with_a_carry_waited());
        let (skiff, tern, notes) = written_by_tern();
        let (_, done) = carried_off(&skiff, "tern");
        tern.write("README.md", &shared_readme("concluded"));
        taken_unlooked(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST) && notes.exists() && done.exists(),
            "the quest is shared no longer and its scratch here is kept, as a worker's end \
             leaves it"
        );
        assert!(
            !mark(&skiff).exists() && !near.sweep_again.contains_key(QUEST),
            "with no mark laid and no sweep tried again: the carry keeps its day"
        );
    }

    // Where the node's record of its carries can't be read, whether one
    // waits can't be told, and the done file may be all its trees can be
    // let go by: the scratch stays, and the log says so once.
    #[test]
    fn an_ended_quests_scratch_stays_where_the_nodes_carries_cant_be_read() {
        let (skiff, kestrel, mut near, mut far) = sharing();
        let done = left(&kestrel);
        let carries = kestrel.places.state.join(ended::CARRIES);
        fs::create_dir_all(carries).expect("a folder where the carries are read");
        let before = crate::lines::said().len();
        skiff.write("README.md", &shared_readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        let held = done.exists() && far.sweep_again.contains_key(QUEST);
        far.sweep_again.clear();
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        let said: Vec<String> = crate::lines::said().split_off(before);
        let said: Vec<&String> = (said.iter())
            .filter(|line| line.contains("can't be read"))
            .collect();
        assert_eq!(
            (held, done.exists(), said.len()),
            (true, true, 1),
            "kept at the first try and at the one after, the log saying why once: {said:?}"
        );
    }
}
