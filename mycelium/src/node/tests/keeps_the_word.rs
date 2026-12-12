//! The tests of a start that says nobody attends its session, as
//! this node places it: it goes only to a machine that has said its
//! node keeps that word, the need it is so placed by goes to no
//! machine with it, and where the word alone kept it from a machine
//! its refusal says what mends that and whose it is to mend.

use super::far::skiff_asking_tern;
use super::*;
use crate::guarded::Guarded;
use crate::offer::{Costs, Offer, Shape};
use crate::placement::Loads;
use crate::placement::tests::{machine, pressed};

/// The word a machine's record keeps of its node, and the need a
/// start is placed by, as each is written.
const WORD: &str = "keeps_unattended";

/// `said` as a node from before the word says its machine: nothing
/// of whether it keeps a start as one nobody attends.
fn before_the_word(said: &facts::Machine) -> facts::Machine {
    let mut record = serde_json::to_value(said).expect("a machine is JSON");
    let fields = record.as_object_mut().expect("a record is an object");
    fields.remove(WORD);
    serde_json::from_value(record).expect("a record reads without the word")
}

/// `name` as it says itself now: reaching basin, heard with room,
/// with `free` GiB of its 64 available and its processors pressed
/// `cpu` percent.
fn heard_now(name: &str, free: u64, cpu: f64) -> facts::Machine {
    let mut one = machine(name, "linux", free, &["basin"]);
    let room = one.room.as_mut().expect("a room");
    room.said_at = jiff::Timestamp::now().to_string();
    pressed(one, cpu)
}

/// A start of pi for work needing `needs`, which says nobody attends
/// its session where `unattended`.
fn asking(needs: Vec<Need>, unattended: bool) -> Start {
    Start {
        work: work(needs),
        command: vec!["pi".to_owned()],
        unattended: unattended.into(),
        ..bare_start()
    }
}

/// Work that needs a machine reaching basin, which skiff doesn't.
fn reaching() -> Vec<Need> {
    vec![Need::Reach("basin".to_owned())]
}

/// Where `asked` goes among `realm` as this node places it, each
/// machine carrying nothing beyond what it says, or each machine's
/// reasons where it goes nowhere.
fn placed_among(asked: &Start, realm: &[facts::Machine]) -> Result<String, String> {
    let placed = placement::place(&placed_as(asked), realm, &Loads::new(), &Guarded::of(&[]));
    match placed {
        Placement::Placed { machine, .. } => Ok(machine),
        Placement::Pending { misses } | Placement::Refused { misses } => {
            Err(placement::said(&misses))
        }
    }
}

// The lead's ruling of 12 December 2026: a node placing a start that
// says nobody attends its session passes over a machine that hasn't
// said its node keeps that word, so the start goes where it is kept
// so in place of the link's refusal once the machine is chosen. A
// start that says nothing of it goes to the idle machine, as it did
// before the word: that row holds on a build from before this too.
// By hand: with the need left off the work a start is placed by,
// the first row fails.
#[test]
fn a_start_nobody_attends_passes_over_a_machine_that_hasnt_said_it_keeps_the_word() {
    let realm = [
        before_the_word(&heard_now("harbour", 60, 0.0)),
        heard_now("tern", 4, 70.0),
    ];
    for (unattended, goes) in [(true, "tern"), (false, "harbour")] {
        let asked = asking(reaching(), unattended);
        assert_eq!(
            placed_among(&asked, &realm),
            Ok(goes.to_owned()),
            "harbour is idle and hasn't said it keeps the word, tern is loaded and has: \
             a start saying nobody attends it ({unattended}) goes elsewhere"
        );
    }
}

// What the asker reads of a machine so passed over, whole: that it
// hasn't said so, never that it doesn't keep the word, since a
// record not heard since its node began says nothing either.
#[test]
fn a_machine_passed_over_for_the_word_is_said_not_to_have_said_it() {
    let realm = [before_the_word(&heard_now("harbour", 60, 0.0))];
    assert_eq!(
        placed_among(&asking(reaching(), true), &realm),
        Err("harbour hasn't said its node keeps a start as one nobody attends".to_owned()),
        "a start nobody attends, with only a machine that hasn't said the word to take it"
    );
}

/// What skiff's node answers `asked`, a start that says nobody
/// attends its session, asked as the person's, where its store keeps
/// tern and each of `others` as machines that haven't said the word,
/// each of `apart` as one that hasn't and reaches nowhere besides:
/// its refusal, or none where it began.
async fn refused_for_the_word(asked: Start, others: &[&str], apart: &[&str]) -> Option<String> {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_asking_tern(dir.path(), &store, &["5e55aa01"]).await;
    let tern = (store.machines().into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff's store keeps tern once linked");
    let older = before_the_word(&tern);
    store.put_machine(&older).expect("its word is kept");
    for name in others {
        let mut other = older.clone();
        (*name).clone_into(&mut other.name);
        store.put_machine(&other).expect("its word is kept");
    }
    for name in apart {
        let mut other = older.clone();
        (*name).clone_into(&mut other.name);
        let declared = other.declared.as_mut().expect("tern declares its reach");
        declared.reach.clear();
        store.put_machine(&other).expect("its word is kept");
    }
    let by = (By::Person, None);
    let began = Box::pin(skiff.counted(by, asked, 0, Whither::Placed, None)).await;
    began.err()
}

/// What mends a start kept from a machine by the word alone, and
/// who is told, as its refusal ends after naming each such machine.
const MENDS: &str = "its node keeps that word, and a node that doesn't would read the start \
    without it and start a session that asks as an attended one does, so none was asked. What \
    mends it is a node there that says it keeps the word, as a build of mycelium at skiff's \
    or later does, which is for whoever keeps that machine to bring about. No call starts \
    it there until then: a session that meets this tells its orchestrator, as a finding";

// The refusals' rule: a refusal no asker mends says what would mend
// it and whose that is, that no call works until then, and who is
// told. The lead's words of 12 December 2026, whole, for one machine
// the word alone kept the start from, for two and for three.
#[tokio::test]
async fn a_start_only_the_word_kept_from_a_machine_is_told_what_mends_it_and_who_is_told() {
    for (others, nowhere, named) in [
        (
            &[][..],
            "tern hasn't said its node keeps a start as one nobody attends",
            "tern: tern hasn't said",
        ),
        (
            &["harbour"][..],
            "harbour hasn't said its node keeps a start as one nobody attends; tern hasn't \
             said its node keeps a start as one nobody attends",
            "harbour and tern: neither has said",
        ),
        (
            &["harbour", "wren"][..],
            "harbour hasn't said its node keeps a start as one nobody attends; tern hasn't \
             said its node keeps a start as one nobody attends; wren hasn't said its node \
             keeps a start as one nobody attends",
            "harbour, tern and wren: none of harbour, tern and wren has said",
        ),
    ] {
        let whole = format!(
            "nowhere: skiff lacks reach basin; {nowhere}. Only the word that nobody attends \
             it kept this start from {named} {MENDS}"
        );
        assert_eq!(
            refused_for_the_word(asking(reaching(), true), others, &[]).await,
            Some(whole),
            "a start nobody attends, with tern and {others:?} yet to say the word"
        );
    }
}

// Only a machine that would have taken the start but for the word is
// named so: one that lacks what the start needs as well reads among
// the reasons and is no machine the word alone kept it from, since
// a node there that keeps the word would mend nothing. By hand: with
// a machine named where any of its reasons is the word, this fails.
#[tokio::test]
async fn a_machine_that_lacks_more_than_the_word_is_not_named_as_kept_off_by_it_alone() {
    let whole = format!(
        "nowhere: skiff lacks reach basin; osprey lacks reach basin, hasn't said its node \
         keeps a start as one nobody attends; tern hasn't said its node keeps a start as one \
         nobody attends. Only the word that nobody attends it kept this start from tern: tern \
         hasn't said {MENDS}"
    );
    assert_eq!(
        refused_for_the_word(asking(reaching(), true), &[], &["osprey"]).await,
        Some(whole),
        "a start nobody attends, with tern yet to say the word and osprey reaching nowhere too"
    );
}

// The arrival of a carried session is a start as any, counted by the
// node of the machine it leaves and placed by it, so one that says
// nobody attends its session, as that node has it say off its
// carry's line, is asked of no machine that hasn't said the word
// either, and is refused in the same words.
#[tokio::test]
async fn the_arrival_of_a_carry_nobody_attends_is_asked_of_no_machine_that_hasnt_said_the_word() {
    let one = crate::carry::Done {
        session: "s-kelp".to_owned(),
        started_before: None,
    };
    let arrival = Start {
        once: None,
        unattended: true.into(),
        ..crate::carry::arriving("QEST-20261107-HARBOR", "skiff", "tern", &one, None)
    };
    let whole = format!(
        "nowhere: tern hasn't said its node keeps a start as one nobody attends; no flag \
         asks past that, and work that names no machine goes wherever one takes it. Only the \
         word that nobody attends it kept this start from tern: tern hasn't said {MENDS}"
    );
    assert_eq!(
        refused_for_the_word(arrival, &[], &[]).await,
        Some(whole),
        "the arrival on tern of a session nobody attends, with tern yet to say the word"
    );
}

// The need a start nobody attends is placed by is this node's own:
// the work asked of the machine chosen says nothing of it, since a
// node from before the need reads no work that names it. It holds
// on a build from before the need, which adds none. By hand: with
// the need said to cross, this fails.
#[test]
fn the_need_a_start_nobody_attends_is_placed_by_goes_to_no_machine_with_it() {
    let asked = asking(reaching(), true);
    let there = placed_as(&asked).into_owned().asked_there();
    assert_eq!(
        serde_json::to_value(&there.needs).expect("needs are JSON"),
        json!([{"reach": "basin"}]),
        "the work asked of the machine chosen names more than its start did"
    );
}

// What a machine not yet made would run is unknown, and the link to
// one made refuses the start where its node proves too old, so an
// offer is read as meeting the need and a machine is still made for
// such a start. It holds on a build from before the need. By hand:
// with an offer read as not having said it, this fails.
#[test]
fn an_offer_is_read_as_a_machine_whose_node_will_keep_the_word() {
    let offers = [Offer {
        provider: "lender".to_owned(),
        shape: "small".to_owned(),
        facts: Shape {
            system: Some("linux".to_owned()),
            arch: Some("x86_64".to_owned()),
            declared: heard_now("small", 60, 0.0).declared,
            ..Shape::default()
        },
        costs: Costs {
            hourly: "0.50".to_owned(),
            currency: "USD".to_owned(),
        },
        lasts: None,
    }];
    let asked = asking(reaching(), true);
    let made = placement::to_make(&placed_as(&asked), false, &offers, &[], &Guarded::of(&[]));
    assert_eq!(
        made.map(|offer| offer.shape.as_str())
            .map_err(|misses| placement::said(&misses)),
        Ok("small"),
        "the one offer reaching basin isn't taken for a start nobody attends"
    );
}
