//! A quest whose ledger is there and can't be read, as a link's
//! looks meet it: each look passes the quest by and stands, so the
//! fault of one ledger costs the sharing of no other quest.

use super::ended_unread::{Unread, lay_unread};
use super::*;

/// The quest whose ledger can't be read.
pub(super) const FIRST: &str = "QEST-20261212-PASSD1";

/// Another, shared beside it.
pub(super) const SECOND: &str = "QEST-20261212-PASSD2";

/// A third, shared after the two.
const THIRD: &str = "QEST-20261212-PASSD3";

/// Tern and skiff with tern's end and skiff's of a link between
/// them, each of `quests` shared on tern with a README and talked
/// over until skiff shares it too.
pub(super) fn sharing(quests: &[&str]) -> (Machine, Machine, Exchange, Exchange) {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    for id in quests {
        shared(&tern, id, "# Shared\n");
    }
    let (mut near, mut far) = (tern.exchange(&skiff), skiff.exchange(&tern));
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    (tern, skiff, near, far)
}

/// Where `machine` keeps the ledger of `quest`.
pub(super) fn ledger_of(machine: &Machine, quest: &str) -> PathBuf {
    let shared = machine.places.state.join("shared");
    shared.join(format!("{quest}.json"))
}

/// Has `near` hear that the other end shares `top` as a quest above
/// others, and none under it, and look: only this machine's own
/// share of one under it then keeps it.
pub(super) fn shared_there_only_as_above(near: &mut Exchange, top: &str) {
    let above = BTreeSet::from([top.to_owned()]);
    near.theirs = Some(Theirs {
        quests: above.clone(),
        above,
        ..Theirs::default()
    });
    near.above_again = true;
    near.look().expect("the look stands");
}

/// The lines the log was said since its first `before` of a quest
/// its looks begin to pass by.
fn passed_by(before: usize) -> Vec<String> {
    said_since(before, "passes it by and says")
}

/// Tern, skiff and tern's end of a link made anew, where the ledger
/// of [`FIRST`] can't be read and no look has said it: its first
/// look stands and names it by its id, beside [`SECOND`].
pub(super) fn named_alone() -> (Machine, Machine, Exchange) {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    shared(&tern, SECOND, "# Shared\n");
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    let says = near.look().expect("the look stands");
    let both = [FIRST, SECOND].map(str::to_owned).to_vec();
    assert_eq!(named(&says), Some(both), "the control: it is named");
    (tern, skiff, near)
}

/// Skiff and its end of a link to kestrel, a worker given [`FIRST`],
/// whose looks pass the quest by: said before its ledger went unread.
pub(super) fn passed_by_at_a_worker() -> (Machine, Exchange) {
    let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
    shared(&skiff, FIRST, "# Shared\n");
    let given = skiff.places.give("kestrel", FIRST);
    given.expect("the quest given");
    let mut near = skiff.exchange(&kestrel).for_worker();
    near.look().expect("the look stands");
    lay_unread(&skiff, FIRST, Unread::Text);
    near.look().expect("the look stands");
    (skiff, near)
}

/// The quests `says`, a look's, name as shared, where it says which
/// are.
pub(super) fn named(says: &[Say]) -> Option<Vec<String>> {
    says.iter().find_map(|say| match say {
        Say::Shares { quests, .. } => Some(quests.clone()),
        _ => None,
    })
}

// Before a look passed such a quest by, one ledger that couldn't be
// read failed each look of every link that served its quest whole,
// each second: no quest's change was said on any of them.
#[test]
fn a_quest_whose_ledger_cant_be_read_costs_the_sharing_of_no_other() {
    let (tern, skiff, mut near, mut far) = sharing(&[FIRST, SECOND]);
    lay_unread(&tern, FIRST, Unread::Text);
    let second = |path: &str| format!("{SECOND}/{path}");
    let (ours, theirs) = (&tern.places.quests, &skiff.places.quests);
    put(ours, &second("README.md"), "# Changed\n");
    put(theirs, &second("attachments/theirs.md"), "skiff's\n");
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        at_home(&skiff, SECOND, "README.md").as_deref(),
        Some("# Changed\n"),
        "what changed of the other quest here crosses"
    );
    assert_eq!(
        at_home(&tern, SECOND, "attachments/theirs.md").as_deref(),
        Some("skiff's\n"),
        "and what the other end changed of it is asked for and taken"
    );
}

// A look says every quest it shares or none, and the other end
// takes one left out as shared no longer: a quest passed by is
// said as the last look that stood said it.
#[test]
fn the_quests_shared_are_said_with_one_passed_by_among_them() {
    let (tern, skiff, mut near, mut far) = sharing(&[FIRST, SECOND]);
    lay_unread(&tern, FIRST, Unread::Text);
    // Newly shared, so this look says which quests are shared.
    shared(&tern, THIRD, "# Shared\n");
    near.watch.hear_anything();
    let says = near.look().expect("the look stands");
    let shares = |say: &Say| match say {
        Say::Shares { quests, ended, .. } => Some((quests.clone(), ended.clone())),
        _ => None,
    };
    let said: Vec<(Vec<String>, BTreeSet<String>)> = says.iter().filter_map(shares).collect();
    let all = [FIRST, SECOND, THIRD].map(str::to_owned).to_vec();
    assert_eq!(
        said,
        [(all, BTreeSet::new())],
        "the quests shared are said once, the one passed by among them and not as ended"
    );
    carry(says, &mut near, &mut far);
    let theirs = skiff.places.ledgers();
    assert!(
        theirs.shares(FIRST) && theirs.shares(THIRD),
        "so the other end shares it still, and takes up the new one"
    );
}

// A quest no look of the link has said is named by its id alone,
// as one above others, while its ledger can't say more, and said
// whole once it reads: here the ledger put back holds its files as
// they stand, so only a quest said anew names them.
#[test]
fn a_quest_no_look_of_the_link_has_said_is_said_whole_once_its_ledger_reads() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    shared(&tern, SECOND, "# Shared\n");
    let kept = format!("{SECOND}/attachments/kept.md");
    put(&tern.places.quests, &kept, "kept\n");
    // A link before this one looked, so each ledger holds its files.
    tern.exchange(&skiff).look().expect("an earlier link looks");
    let lies = ledger_of(&tern, SECOND);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, SECOND, Unread::Text);
    let (mut near, mut far) = (tern.exchange(&skiff), skiff.exchange(&tern));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert!(
        skiff.places.ledgers().shares(FIRST),
        "the other quest is taken up at the other end"
    );
    assert_eq!(
        at_home(&skiff, SECOND, "README.md"),
        None,
        "and nothing comes of the one whose ledger can't say"
    );
    fs::write(&lies, stood).expect("the ledger put back");
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        at_home(&skiff, SECOND, "README.md").as_deref(),
        Some("# Shared\n"),
        "it is said, and crosses, once its ledger reads"
    );
    assert_eq!(
        at_home(&skiff, SECOND, "attachments/kept.md").as_deref(),
        Some("kept\n"),
        "whole, as a quest shared in its own right is"
    );
}

// A quest shared only as one above others crosses as its README
// alone. Named as shared in its own right while its ledger can't
// say, it would be taken up so at the other end for good, and its
// whole record carried: it is named as one above, and said as it
// is once its ledger reads.
#[test]
fn a_quest_above_no_look_of_the_link_has_said_is_taken_up_in_its_own_right_by_no_end() {
    const TOP: &str = "---\nparent: null\n---\n# Top\n";
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    let beside = format!("{top}/attachments/beside.md");
    put(&kestrel.places.quests, &beside, "kestrel's\n");
    // A link before this one looked, so each ledger holds its README.
    kestrel
        .exchange(&skiff)
        .look()
        .expect("an earlier link looks");
    let lies = ledger_of(&kestrel, top);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&kestrel, top, Unread::Text);
    let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    let theirs = skiff.places.ledgers();
    let above = |quest: &str| theirs.look(quest).expect("its ledger reads").above;
    let own = |quest: &str| theirs.shares(quest) && !above(quest);
    assert!(own(child), "the quest under it is taken up");
    assert!(!own(top), "and the one above in its own right by no end");
    fs::write(&lies, stood).expect("the ledger put back");
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        at_home(&skiff, top, "README.md").as_deref(),
        Some(TOP),
        "its README crosses once its ledger reads"
    );
    assert_eq!(
        at_home(&skiff, top, "attachments/beside.md"),
        None,
        "and nothing else of it, as of any quest above"
    );
    assert!(!own(top), "which it stays");
}

// What naming it as one above costs: an end that holds, only as one
// above others, a quest shared here in its own right, with nothing
// under it there, stops it as spent while this end's ledger can't
// say. Its files stay, and it is taken up again, whole, once the
// ledger reads.
#[test]
fn an_end_that_holds_it_only_as_above_stops_it_and_takes_it_up_again_whole() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    let kept = format!("{FIRST}/attachments/kept.md");
    put(&tern.places.quests, &kept, "kept\n");
    // Skiff holds it only as one above others, with none under it.
    let theirs = skiff.places.ledgers();
    let mut held = theirs.hold(FIRST).expect("its ledger held");
    held.ledger.above = true;
    held.keep().expect("kept so");
    drop(held);
    let (mut near, mut far) = (tern.exchange(&skiff), skiff.exchange(&tern));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    let theirs_kept = || at_home(&skiff, FIRST, "attachments/kept.md");
    assert_eq!(
        theirs_kept().as_deref(),
        Some("kept\n"),
        "shared in its own right here, it crosses whole"
    );
    assert!(theirs.shares(FIRST), "and shared there, as one above");
    drop((near, far));
    let lies = ledger_of(&tern, FIRST);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, FIRST, Unread::Text);
    let (mut near, mut far) = (tern.exchange(&skiff), skiff.exchange(&tern));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert!(
        !theirs.shares(FIRST),
        "named as one above, with none under it there, it is stopped as spent"
    );
    assert_eq!(
        theirs_kept().as_deref(),
        Some("kept\n"),
        "and no file of it is lost"
    );
    fs::write(&lies, stood).expect("the ledger put back");
    written(&tern, FIRST, "# Changed\n");
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    let own = theirs.shares(FIRST) && !theirs.look(FIRST).expect("its ledger reads").above;
    assert!(own, "it is taken up again, in its own right");
    assert_eq!(
        at_home(&skiff, FIRST, "README.md").as_deref(),
        Some("# Changed\n"),
        "and what changed here meanwhile crosses"
    );
    assert_eq!(
        theirs_kept().as_deref(),
        Some("kept\n"),
        "beside the file it held all along"
    );
}

// A link made anew while the ledger can't be read has never said
// the quest. Left out of the quests it names, the quest reads to
// the other end as shared here no longer: an end made there would
// stop it there, let go what was kept to hear of it here, and
// never cross.
#[test]
fn an_end_made_at_the_other_end_crosses_a_link_made_anew_once_the_ledger_reads() {
    const ENDED: &str = "---\nstatus: concluded\n---\n# Ended\n";
    let (tern, skiff, near, far) = sharing(&[FIRST, SECOND]);
    drop((near, far));
    let lies = ledger_of(&tern, FIRST);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, FIRST, Unread::Text);
    written(&skiff, FIRST, ENDED);
    let (mut near, mut far) = (tern.exchange(&skiff), skiff.exchange(&tern));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert!(
        skiff.places.ledgers().shares(FIRST),
        "the other end stops nothing of a quest named by its id alone"
    );
    assert!(
        near.refused_holds.contains_key(FIRST),
        "and what it says it holds of it is kept here to hear"
    );
    fs::write(&lies, stood).expect("the ledger put back");
    near.take_up_again = Some(Instant::now());
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        at_home(&tern, FIRST, "README.md").as_deref(),
        Some(ENDED),
        "the end crosses once the ledger reads"
    );
}

#[test]
fn a_ledger_that_cant_be_read_is_said_once_a_wait_with_where_it_lies() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    let before = crate::lines::said().len();
    lay_unread(&tern, FIRST, Unread::Text);
    for _ in 0..4 {
        near.look().expect("the look stands");
    }
    let said = passed_by(before);
    assert_eq!(said.len(), 1, "said once over four looks: {said:?}");
    let lies = ledger_of(&tern, FIRST);
    let at = lies.to_str().expect("a path in words");
    assert!(
        said[0].contains(FIRST) && said[0].contains("skiff"),
        "naming the quest and the other end: {said:?}"
    );
    let named = said[0].matches(at).count();
    assert_eq!(named, 1, "and where its ledger lies, once: {said:?}");
    let failed = said_since(before, "sharing quests with");
    assert!(failed.is_empty(), "and no look failed: {failed:?}");

    fs::remove_file(&lies).expect("the ledger taken away");
    share(&tern, FIRST);
    near.look().expect("the look stands");
    let said = passed_by(before);
    assert_eq!(said.len(), 1, "one that reads is said no more: {said:?}");
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    near.look().expect("the look stands");
    let said = passed_by(before);
    assert_eq!(said.len(), 2, "and one unread anew, once anew: {said:?}");
}

// The read of a ledger that names a file no ledger names fails in
// words that say where the ledger lies.
#[test]
fn a_ledger_whose_fault_says_where_it_lies_is_named_there_once() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST]);
    let lies = ledger_of(&tern, FIRST);
    let text = fs::read(&lies).expect("the ledger read");
    let mut ledger: serde_json::Value = serde_json::from_slice(&text).expect("a ledger");
    ledger["apart"] = 3.into();
    fs::write(&lies, ledger.to_string()).expect("written naming a third file");
    let before = crate::lines::said().len();
    near.look().expect("the look stands");
    let said = passed_by(before);
    assert_eq!(said.len(), 1, "the quest is passed by: {said:?}");
    let at = lies.to_str().expect("a path in words");
    let named = said[0].matches(at).count();
    assert_eq!(named, 1, "its place said by the fault alone: {said:?}");
}

// What the watch heard while the quest was passed by says nothing
// of what the ledger holds once it reads: here one put back as it
// stood before a file was written, with nothing heard to change.
#[test]
fn a_quest_passed_by_is_walked_whole_by_the_look_that_finds_its_ledger_read() {
    const NOTE: &str = "attachments/note.md";
    let (tern, skiff, mut near, mut far) = sharing(&[FIRST]);
    let lies = ledger_of(&tern, FIRST);
    let beside = lies.with_extension("since");
    let older = fs::read(&lies).expect("the ledger as it stood");
    let older_beside = fs::read(&beside).ok();
    let journal = lies.with_file_name("ledgers.since");
    let older_journal = fs::read(&journal).ok();
    put(&tern.places.quests, &format!("{FIRST}/{NOTE}"), "a note\n");
    talk(&mut near, &mut far);
    assert_eq!(
        at_home(&skiff, FIRST, NOTE).as_deref(),
        Some("a note\n"),
        "the control: the file crossed, so no look has it to say"
    );
    near.look().expect("the look stands");
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    fs::write(&lies, older).expect("the older ledger put back");
    // With what stood beside it, and in the node's journal, of
    // what had moved in it by then, or nothing there where
    // nothing stood.
    for (stood, older) in [(&beside, older_beside), (&journal, older_journal)] {
        match older {
            Some(text) => fs::write(stood, text).expect("its lines put back"),
            None => {
                let _ = fs::remove_file(stood);
            }
        }
    }
    let says = near.look().expect("the look stands");
    let held = |say: &Say| -> Vec<String> {
        match say {
            Say::Holds { quest, files } if quest == FIRST => files.keys().cloned().collect(),
            _ => Vec::new(),
        }
    };
    let said: Vec<String> = says.iter().flat_map(held).collect();
    assert_eq!(
        said,
        [format!("record/{NOTE}")],
        "the file the ledger put back holds nothing of is found and said, alone"
    );
}

// A quest shared only as one above others is stopped as spent once
// none under it is shared, and a ledger that can't be read can't
// say whether its quest is shared in its own right.
#[test]
fn a_quest_above_isnt_spent_for_one_under_it_whose_ledger_cant_be_read() {
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    lay_unread(&kestrel, child, Unread::Text);
    let mut near = kestrel.exchange(&skiff);
    near.look().expect("the look stands");
    shared_there_only_as_above(&mut near, top);
    let ledgers = kestrel.places.ledgers();
    assert!(
        ledgers.shares(top),
        "the quest above is kept while the ledger of the one under it can't say"
    );
    fs::remove_file(ledger_of(&kestrel, child)).expect("the ledger taken away");
    near.look().expect("the look stands");
    assert!(
        !ledgers.shares(top),
        "the control: with the quest under it shared no longer, it is spent"
    );
}

// A look that passes a quest by stands, and says nothing it holds
// of the quest: a machine told this one had handed over would let
// it go with what was written of the quest since, the only copy.
#[test]
fn a_machine_about_to_leave_keeps_its_word_back_while_a_quest_is_passed_by() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    assert!(!near.keeps_unsaid(), "the control: all it holds is said");
    let lies = ledger_of(&tern, FIRST);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&tern, FIRST, Unread::Text);
    let before = crate::lines::said().len();
    near.look().expect("the look stands");
    assert!(
        near.keeps_unsaid() && near.keeps_unsaid(),
        "what it holds of the quest passed by is unsaid"
    );
    let said = said_since(before, "that it has handed over");
    assert_eq!(said.len(), 1, "why is said once: {said:?}");
    assert!(
        said[0].contains(FIRST) && said[0].contains("skiff"),
        "naming the quest passed by and the end not told: {said:?}"
    );
    fs::write(&lies, stood).expect("the ledger put back");
    near.look().expect("the look stands");
    assert!(!near.keeps_unsaid(), "once its ledger reads, all is said");
}

// A quest named by its id alone is among what the link last told,
// and a look says which quests are shared only where that differs
// from what it gathers: one that left the looks' passing by with
// nothing of it to say would stay named at the other end for good.
#[test]
fn a_quest_named_by_its_id_alone_is_named_no_longer_once_its_ledger_is_gone() {
    let (tern, _skiff, mut near) = named_alone();
    fs::remove_file(ledger_of(&tern, FIRST)).expect("the ledger taken away");
    let says = near.look().expect("the look stands");
    let one = vec![SECOND.to_owned()];
    assert_eq!(named(&says), Some(one), "and named no longer");
}

// The same where its ledger reads and the look says nothing of the
// quest: here one shared only for those under it, withheld from the
// other end since.
#[test]
fn a_quest_named_by_its_id_alone_is_named_no_longer_once_it_reads_and_is_withheld() {
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    // A link before this one looked, so each ledger holds its README.
    kestrel
        .exchange(&skiff)
        .look()
        .expect("an earlier link looks");
    let lies = ledger_of(&kestrel, top);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&kestrel, top, Unread::Text);
    let mut near = kestrel.exchange(&skiff);
    let says = near.look().expect("the look stands");
    let both = [top, child].map(str::to_owned).to_vec();
    assert_eq!(named(&says), Some(both), "the control: it is named");
    fs::write(&lies, stood).expect("the ledger put back");
    near.withhold_above(true);
    let says = near.look().expect("the look stands");
    let one = vec![child.to_owned()];
    assert_eq!(named(&says), Some(one), "and named no longer");
}

// An end sent no quest above others is still said a quest its link
// has said: what was told of it stands, and the look passes it by.
#[test]
fn a_quest_said_before_is_passed_by_on_a_link_sent_no_quest_above() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    near.withhold_above(true);
    lay_unread(&tern, FIRST, Unread::Text);
    let before = crate::lines::said().len();
    for _ in 0..3 {
        near.look().expect("the look stands");
    }
    let said = passed_by(before);
    assert_eq!(said.len(), 1, "said once over three looks: {said:?}");
}

// Each quest passed by is asked of its own ledger at each look, and
// a machine about to leave says how many it holds unsaid.
#[test]
fn two_quests_passed_by_are_each_said_once_and_counted_in_what_is_unsaid() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND, THIRD]);
    lay_unread(&tern, FIRST, Unread::Text);
    lay_unread(&tern, SECOND, Unread::Text);
    let before = crate::lines::said().len();
    for _ in 0..3 {
        near.look().expect("the look stands");
    }
    let said = passed_by(before);
    assert_eq!(said.len(), 2, "each said once in three looks: {said:?}");
    assert!(near.keeps_unsaid(), "what it holds of them is unsaid");
    let why = said_since(before, "that it has handed over");
    let both = format!(
        "its looks pass {FIRST} and 1 more by, whose ledgers can't be read, so what it \
         holds of them is unsaid"
    );
    assert!(
        why.len() == 1 && why[0].contains(&both),
        "why is said once, counting both: {why:?}"
    );
}

// What the last look that stood said of a quest is said of it
// whole while it is passed by: here with a folder of its scratch
// told, which a quest named by its id alone would lose.
#[test]
fn a_quest_said_before_is_said_whole_as_the_last_look_that_stood_said_it() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    let folders = BTreeSet::from(["notes".to_owned()]);
    let told = near.told.get_mut(FIRST).expect("the quest was said");
    told.folders.clone_from(&folders);
    lay_unread(&tern, FIRST, Unread::Text);
    // Newly shared, so this look says which quests are shared.
    shared(&tern, THIRD, "# Shared\n");
    near.watch.hear_anything();
    let says = near.look().expect("the look stands");
    let of_first = |say: &Say| match say {
        Say::Shares { scratch, above, .. } => {
            Some((scratch.get(FIRST).cloned(), above.contains(FIRST)))
        }
        _ => None,
    };
    let said: Vec<_> = says.iter().filter_map(of_first).collect();
    assert_eq!(
        said,
        [(Some(folders), false)],
        "its scratch is named still, and it as shared in its own right"
    );
}

// A quest withheld from the other end is passed over, and named in
// nothing said: passed by, it stays unnamed, and is said once its
// ledger reads and it is withheld no longer.
#[test]
fn a_quest_passed_over_stays_unnamed_while_it_is_passed_by() {
    const TOP: &str = "---\nparent: null\n---\n# Top\n";
    let (kestrel, skiff) = (Machine::new("kestrel"), Machine::new("skiff"));
    let (top, child) = child_of_top_offered(&kestrel);
    let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
    near.withhold_above(true);
    talk(&mut near, &mut far);
    talk(&mut near, &mut far);
    assert!(near.passed_over.contains(top), "the control: passed over");
    let lies = ledger_of(&kestrel, top);
    let stood = fs::read(&lies).expect("the ledger as it stood");
    lay_unread(&kestrel, top, Unread::Text);
    // Newly shared, so this look says which quests are shared.
    shared(&kestrel, THIRD, "# Shared\n");
    near.watch.hear_anything();
    let says = near.look().expect("the look stands");
    let two = [child, THIRD].map(str::to_owned).to_vec();
    assert_eq!(named(&says), Some(two), "it is named in nothing said");
    assert!(near.passed_over.contains(top), "and passed over still");
    carry(says, &mut near, &mut far);
    fs::write(&lies, stood).expect("the ledger put back");
    near.withhold_above(false);
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    assert_eq!(
        at_home(&skiff, top, "README.md").as_deref(),
        Some(TOP),
        "its README crosses once it reads and is withheld no longer"
    );
}

// A look that stands lets go what it said of each quest: what an
// earlier look marked to say of a quest this one passed by, it
// never said.
#[test]
fn what_a_quest_passed_by_is_owed_a_saying_of_is_owed_it_still() {
    let (tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    let keys = BTreeSet::from(["record/attachments/kept.md".to_owned()]);
    let stayed = Home {
        keys: keys.clone(),
        said: true,
        ..Home::default()
    };
    near.spent_owed.insert(FIRST.to_owned(), keys);
    near.home.insert(FIRST.to_owned(), stayed);
    lay_unread(&tern, FIRST, Unread::Text);
    near.look().expect("the look stands");
    assert!(
        near.spent_owed.contains_key(FIRST),
        "a file spent no longer is owed its saying still"
    );
    assert!(
        near.home.contains_key(FIRST),
        "and what stayed home is held still"
    );
}

// A quest given to a worker and taken back is served to it no
// longer, its ledger unread or not: its link's looks pass it by no
// more, or what the link holds of it would stay unsaid for good, and
// a machine about to leave would never say it has handed over.
#[test]
fn a_quest_served_no_longer_is_passed_by_no_longer() {
    let (skiff, mut near) = passed_by_at_a_worker();
    assert!(
        near.keeps_unsaid(),
        "the control: passed by, what it holds of the quest is unsaid"
    );
    let taken = skiff.places.take_back("kestrel", FIRST);
    taken.expect("the quest taken back");
    near.look().expect("the look stands");
    assert!(
        !near.keeps_unsaid(),
        "served no longer, nothing of it is held unsaid"
    );
}

#[test]
fn a_look_of_ledgers_that_read_passes_no_quest_by() {
    let (_tern, _skiff, mut near, _far) = sharing(&[FIRST, SECOND]);
    let before = crate::lines::said().len();
    for _ in 0..3 {
        near.look().expect("looks");
    }
    let said = passed_by(before);
    assert!(said.is_empty(), "and none is passed by: {said:?}");
}

// A quest no look of the link has said can be named only by its
// id, as one above others, and an end sent no quest above others,
// as a worker is, may be told of none: there the look fails whole.
#[test]
fn a_quest_no_look_has_said_fails_the_look_of_a_link_sent_no_quest_above() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    shared(&tern, SECOND, "# Shared\n");
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    near.withhold_above(true);
    let before = crate::lines::said().len();
    let looked = near.look();
    assert!(looked.is_err(), "the look fails whole: {looked:?}");
    let said = passed_by(before);
    assert!(said.is_empty(), "and passes no quest by: {said:?}");
}

// What the other end says of a quest above others is taken up only
// where a quest shared here may name it above, which a ledger that
// can't be read can't say: nothing is taken up on a guess.
#[test]
fn a_quest_the_other_end_names_above_is_taken_up_by_no_guess_of_a_ledger_unread() {
    let (tern, skiff) = (Machine::new("tern"), Machine::new("skiff"));
    shared(&tern, FIRST, "# Shared\n");
    lay_unread(&tern, FIRST, Unread::Text);
    let mut near = tern.exchange(&skiff);
    let above = BTreeSet::from([SECOND.to_owned()]);
    near.theirs = Some(Theirs {
        quests: above.clone(),
        above,
        ..Theirs::default()
    });
    let taken = near.take_up(SECOND, &BTreeMap::new());
    assert!(taken.is_err(), "the taking fails: {taken:?}");
    let shares = tern.places.ledgers().shares(SECOND);
    assert!(!shares, "and the quest is shared here by nothing");
}
