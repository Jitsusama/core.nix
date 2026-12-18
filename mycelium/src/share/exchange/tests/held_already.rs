//! A copy the machine that made a worker sends or names, or one
//! the worker waits its turn to ask that machine for, that the
//! worker holds already, a worker beside it having brought the text
//! first: what the worker says of it, so that machine reads the
//! file as held there and sends no body of it, and what it says to
//! no other end.

use super::beside_record::{
    NOTES, attached, lacked_by_tern, link_home, made_two, notes_held, talk_beside, told_by,
};
use super::*;

/// What `to` answers as it hears each of `says`, none of it passed
/// on: what it asks stays on its way.
pub(super) fn heard_each(says: Vec<Say>, to: &mut Exchange) -> Vec<Say> {
    let mut back = Vec::new();
    for say in says {
        back.extend(to.hear(say).expect("it hears"));
    }
    back
}

/// What `two` answers to all `one` says at a look made now
/// ([`heard_each`]).
pub(super) fn asked_at_a_look(one: &mut Exchange, two: &mut Exchange) -> Vec<Say> {
    one.watch.hear_anything();
    heard_each(one.look().expect("it looks"), two)
}

/// Whether `says` ask for the file kept as `key`.
fn asks_for(says: &[Say], key: &str) -> bool {
    let asks = |say: &Say| matches!(say, Say::Want { file, .. } if file == key);
    says.iter().any(asks)
}

/// How many files `says` say an end holds.
fn said_held(says: &[Say]) -> usize {
    let held = |say: &Say| match say {
        Say::Holds { files, .. } => files.len(),
        _ => 0,
    };
    says.iter().map(held).sum()
}

/// One more text than two rounds of asks take: with a round on its
/// way and a round gone unanswered, one still waits its turn.
const TEXTS: usize = 2 * ASKED_AT_ONCE + 1;

/// The paths of the texts, in the order they are asked for.
fn texts() -> Vec<String> {
    (0..TEXTS)
        .map(|at| format!("attachments/text-{at:02}.md"))
        .collect()
}

/// The word of `machine` that it holds each of `keys` of [`QUEST`]
/// as its ledger holds it now.
pub(super) fn named_by(machine: &Machine, keys: &[String]) -> Say {
    let ledger = machine.places.ledgers().read(QUEST).expect("its ledger");
    let held = |key: &String| (key.clone(), ledger.state_of(key));
    Say::Holds {
        quest: QUEST.to_owned(),
        files: keys.iter().map(held).collect(),
    }
}

// Seen as a machine was emptied: the machine its sessions went to
// was given their hyphae, and took most files of each from the
// worker they left a moment before the maker's own copy of each
// came. That copy changed nothing there, so nothing was said of it,
// and a wait on the maker for a hypha to reach that machine gave up
// with all but a few of its files read as lacking.
#[test]
fn a_body_the_maker_sends_of_a_text_the_worker_beside_brought_first_is_said_held() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    talk(&mut near, &mut far);
    skiff.write(NOTES, "written on skiff\n");
    told_by(&osprey, &skiff);
    let asked = asked_at_a_look(&mut near, &mut far);
    let key = format!("record/{NOTES}");
    assert!(
        asks_for(&asked, &key),
        "the control: tern asks osprey for the text osprey took from skiff"
    );
    talk_beside(&mut beside(&skiff, &tern));
    assert_eq!(
        (tern.read(NOTES).as_deref(), notes_held(&tern)),
        (Some("written on skiff\n"), notes_held(&osprey)),
        "the control: skiff brought the text first, at the version osprey made"
    );

    let sent = heard_each(asked, &mut near);
    let said = heard_each(sent, &mut far);
    assert_eq!(
        (said_held(&said), files_named(&said)),
        (1, BTreeSet::from([(QUEST.to_owned(), key)])),
        "osprey's body changes nothing on tern, which says once that it holds the text"
    );
    let back = heard_each(said, &mut near);
    assert!(back.is_empty(), "and osprey answers that with nothing");
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "so a wait on osprey reads tern as holding the text"
    );
    let laid = attached(&osprey);
    assert_eq!(laid, ["notes.md"], "and osprey lays no copy beside its own");
}

// A file named again is asked no more where this end holds that
// text by then, and its turn to be asked is let go: no body of it
// comes, so nothing answers one, and no look finds a file the
// maker's word left as it was.
#[test]
fn a_text_the_maker_names_again_is_said_held_where_its_ask_waited_or_went_unanswered() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    let names = texts();
    let keys: Vec<String> = names.iter().map(|name| format!("record/{name}")).collect();
    for name in &names {
        osprey.write(name, "written on osprey\n");
    }
    talk(&mut near, &mut far);
    told_by(&osprey, &skiff);
    for name in &names {
        skiff.write(name, "written again on skiff\n");
    }
    told_by(&osprey, &skiff);
    asked_at_a_look(&mut near, &mut far);
    far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
    let on_its_way: Vec<String> = far.wanted.keys().map(|(_, key)| key.clone()).collect();
    let lapsed: Vec<String> = far.unanswered.iter().map(|(_, key)| key.clone()).collect();
    let queued = far.to_want.get(QUEST).map_or(0, BTreeSet::len);
    assert_eq!(
        (lapsed.len(), on_its_way.len(), queued),
        (ASKED_AT_ONCE, ASKED_AT_ONCE, 1),
        "the control: a round of tern's asks went unanswered, a round is on its way, one waits"
    );
    let first: Vec<String> = lapsed.into_iter().take(1).collect();
    heard_each(vec![named_by(&osprey, &first)], &mut far);
    far.watch.hear_anything();
    let looked = far.look().expect("tern looks");
    assert_eq!(
        said_held(&looked),
        0,
        "the control: named again while tern still lacks it, a text is said by no look"
    );
    talk_beside(&mut beside(&skiff, &tern));
    let brought = |name: &&String| tern.read(name).as_deref() == Some("written again on skiff\n");
    assert_eq!(
        (names.iter().filter(brought).count(), named_by(&tern, &keys)),
        (TEXTS, named_by(&osprey, &keys)),
        "the control: skiff brought every text first, at the version osprey made"
    );

    let asked = heard_each(vec![named_by(&osprey, &keys)], &mut far);
    assert_eq!(
        files_named(&asked),
        BTreeSet::new(),
        "the control: named again, the texts tern holds by now are asked no more"
    );
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        on_its_way,
        "tern's next look says each text whose ask waited or went unanswered, and \
         leaves to their bodies those whose asks are on their way"
    );
}

// The other order: the text is on tern before osprey names it, so
// tern asks nothing, and its next look says what it held back until
// osprey's word.
#[test]
fn a_text_the_worker_beside_brought_before_the_maker_named_it_is_said_at_the_next_look() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    talk(&mut near, &mut far);
    skiff.write(NOTES, "written on skiff\n");
    told_by(&osprey, &skiff);
    talk_beside(&mut beside(&skiff, &tern));
    assert_eq!(
        (tern.read(NOTES).as_deref(), notes_held(&tern)),
        (Some("written on skiff\n"), notes_held(&osprey)),
        "the control: skiff brought the text first, at the version osprey made"
    );

    let asked = asked_at_a_look(&mut near, &mut far);
    assert_eq!(
        files_named(&asked),
        BTreeSet::new(),
        "tern asks nothing of a text it holds as osprey names it, and says none then"
    );
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "tern's next look says the text it held back until osprey named it"
    );
}

// A body answers the ask it came for with nothing where this end
// holds another text by then, one it wrote since on the text sent.
#[test]
fn a_body_the_maker_sends_of_a_text_this_end_wrote_over_since_is_answered_with_nothing() {
    let (osprey, skiff, tern) = made_two(true);
    let (mut near, mut far) = link_home(&osprey, &tern);
    talk(&mut near, &mut far);
    skiff.write(NOTES, "written on skiff\n");
    told_by(&osprey, &skiff);
    let asked = asked_at_a_look(&mut near, &mut far);
    let key = format!("record/{NOTES}");
    assert!(
        asks_for(&asked, &key),
        "the control: tern asks osprey for the text osprey took from skiff"
    );
    talk_beside(&mut beside(&skiff, &tern));
    assert!(
        tern.read(NOTES).is_some(),
        "the control: skiff brought the text first"
    );
    tern.write(NOTES, "written over on tern\n");

    let sent = heard_each(asked, &mut near);
    let said = heard_each(sent, &mut far);
    assert_eq!(
        (said_held(&said), tern.read(NOTES).as_deref()),
        (0, Some("written over on tern\n")),
        "tern keeps the text it wrote since, and says none held as the body comes"
    );
}

// The word is for the machine that made this one alone: a worker
// beside keeps nothing by it that a wait reads.
#[test]
fn a_body_the_worker_beside_sends_of_a_text_the_maker_brought_first_is_answered_with_nothing() {
    let (osprey, skiff, tern) = made_two(true);
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    skiff.write(NOTES, "written on skiff\n");
    told_by(&osprey, &skiff);
    let asked = asked_at_a_look(&mut ends.0, &mut ends.1);
    let key = format!("record/{NOTES}");
    assert!(
        asks_for(&asked, &key),
        "the control: tern asks skiff for the text skiff wrote"
    );
    told_by(&osprey, &tern);
    assert_eq!(
        (tern.read(NOTES).as_deref(), notes_held(&tern)),
        (Some("written on skiff\n"), notes_held(&osprey)),
        "the control: osprey brought the text first"
    );

    let sent = heard_each(asked, &mut ends.0);
    let whole = |say: &Say| matches!(say, Say::File { file, body: Some(_), .. } if *file == key);
    assert!(
        sent.iter().any(whole),
        "the control: skiff sends the text tern asked it for"
    );
    let said = heard_each(sent, &mut ends.1);
    assert_eq!(
        files_named(&said),
        BTreeSet::new(),
        "tern says nothing to skiff of a text it holds already"
    );
}

// Nor is a text a worker beside names again kept for a look: what
// this end says to that worker goes by what that worker read.
#[test]
fn a_text_the_worker_beside_names_again_once_its_ask_went_unanswered_is_kept_for_no_look() {
    let (osprey, skiff, tern) = made_two(true);
    let mut ends = beside(&skiff, &tern);
    talk_beside(&mut ends);
    skiff.write(NOTES, "written on skiff\n");
    told_by(&osprey, &skiff);
    let asked = asked_at_a_look(&mut ends.0, &mut ends.1);
    let key = format!("record/{NOTES}");
    assert!(
        asks_for(&asked, &key),
        "the control: tern asks skiff for the text skiff wrote"
    );
    ends.1.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
    let file = (QUEST.to_owned(), key.clone());
    assert!(
        ends.1.unanswered.contains(&file),
        "the control: tern's ask of skiff went unanswered"
    );
    told_by(&osprey, &tern);
    assert_eq!(
        (tern.read(NOTES).as_deref(), notes_held(&tern)),
        (Some("written on skiff\n"), notes_held(&osprey)),
        "the control: osprey brought the text first"
    );

    heard_each(vec![named_by(&skiff, &[key])], &mut ends.1);
    ends.1.watch.hear_anything();
    let looked = ends.1.look().expect("tern looks");
    assert!(
        !files_named(&looked).contains(&file),
        "tern's look says nothing to skiff of the text skiff named again"
    );
}

// A link that begins says all each end holds. Neither end waits on
// an ask then and no body is sent of a file held alike, so nothing
// is said a second time.
#[test]
fn a_link_that_begins_with_every_file_held_alike_names_each_once_from_each_end() {
    let (osprey, _skiff, tern) = made_two(true);
    for name in texts() {
        osprey.write(&name, "written on osprey\n");
    }
    told_by(&osprey, &tern);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "the control: tern holds every text and the README"
    );

    let (mut near, mut far) = link_home(&osprey, &tern);
    let (by_osprey, by_tern) = talk_heard(&mut near, &mut far);
    assert_eq!(
        (said_held(&by_osprey), said_held(&by_tern)),
        (TEXTS + 1, TEXTS + 1),
        "each end names each file once, and answers nothing the other names"
    );
    let named = |say: &Say| matches!(say, Say::Shares { .. } | Say::Holds { .. });
    assert!(
        by_osprey.iter().chain(&by_tern).all(named),
        "and nothing is asked or sent"
    );
}

/// The keys of the files `says` send, whole or a piece.
pub(super) fn sent_in(says: &[Say]) -> Vec<String> {
    let sent = |say: &Say| match say {
        Say::File { file, body, .. } => body.as_ref().map(|_| file.clone()),
        Say::Piece { file, .. } => Some(file.clone()),
        _ => None,
    };
    says.iter().filter_map(sent).collect()
}

/// How many of `says` ask for a file.
pub(super) fn asks_in(says: &[Say]) -> usize {
    let asks = |say: &&Say| matches!(say, Say::Want { .. });
    says.iter().filter(asks).count()
}

/// The one of `keys`, files of [`QUEST`] that are none of its
/// handover's, that a link to `other` asks first once that end has
/// named them all: the one at the least place in the link's own
/// order. A case that needs one file among the first asked is so
/// sure of which, whatever the files are named.
pub(super) fn asked_first(other: &str, keys: impl IntoIterator<Item = String>) -> String {
    asked_in_turn(other, keys)
        .into_iter()
        .next()
        .expect("a key")
}

/// `keys`, files of [`QUEST`] that are none of its handover's, in
/// the order a link to `other` asks them once that end has named
/// them all: its own, least place first.
pub(super) fn asked_in_turn(other: &str, keys: impl IntoIterator<Item = String>) -> Vec<String> {
    let place = |key: &String| crate::share::exchange::asked_apart::place_of(other, QUEST, key);
    let mut keys: Vec<String> = keys.into_iter().collect();
    keys.sort_by_key(place);
    keys
}

/// The one of `keys` a link to `other` says first as it asks for
/// the first `round` of them together: the first by name of those
/// at the least places. A case that answers asks in the order said
/// is so sure which is said ahead of the rest.
pub(super) fn said_first(
    other: &str,
    keys: impl IntoIterator<Item = String>,
    round: usize,
) -> String {
    let first = asked_in_turn(other, keys).into_iter().take(round);
    first.min().expect("a key")
}

/// The ends of osprey's link to tern, and what tern asks osprey for
/// as osprey names the texts skiff wrote, none of which tern holds:
/// a round of them, the rest waiting their turn.
fn named_to_tern(
    (osprey, skiff, tern): (&Machine, &Machine, &Machine),
) -> ((Exchange, Exchange), Vec<Say>) {
    let (mut near, mut far) = link_home(osprey, tern);
    talk(&mut near, &mut far);
    for name in texts() {
        skiff.write(&name, "written on skiff\n");
    }
    told_by(osprey, skiff);
    let asked = asked_at_a_look(&mut near, &mut far);
    let queued = far.to_want.get(QUEST).map_or(0, BTreeSet::len);
    assert_eq!(
        (asks_in(&asked), queued),
        (ASKED_AT_ONCE, TEXTS - ASKED_AT_ONCE),
        "the control: tern asks osprey for a round of the texts, and the rest wait their turn"
    );
    ((near, far), asked)
}

/// The keys `names`, each the path of a file of a record, are
/// kept under.
pub(super) fn keys_of(names: Vec<String>) -> Vec<String> {
    let key = |name: String| format!("record/{name}");
    names.into_iter().map(key).collect()
}

// Seen as a hypha was given to a machine that held none of it,
// with a worker beside that machine holding it whole: the worker
// brought each file in a moment, and the maker's link, the slow
// one, still sent a body of every file as its turn came, each
// changing nothing. A wait on the maker for the hypha to reach
// that machine ran as long as that link took to send them all.
#[test]
fn a_text_the_worker_beside_brings_before_its_turn_to_be_asked_is_said_held_and_not_asked() {
    let (osprey, skiff, tern) = made_two(true);
    let ((mut near, mut far), asked) = named_to_tern((&osprey, &skiff, &tern));
    talk_beside(&mut beside(&skiff, &tern));
    let keys = keys_of(texts());
    assert_eq!(
        named_by(&tern, &keys),
        named_by(&osprey, &keys),
        "the control: skiff brought every text first, at the version osprey made"
    );

    let sent = heard_each(asked, &mut near);
    assert_eq!(
        sent_in(&sent).len(),
        ASKED_AT_ONCE,
        "the control: osprey sends the round of texts asked of it before skiff brought them"
    );
    let said = heard_each(sent, &mut far);
    assert_eq!(
        (asks_in(&said), said_held(&said)),
        (0, TEXTS),
        "tern asks for no text whose turn comes, and says it holds each"
    );
    let back = heard_each(said, &mut near);
    assert_eq!(
        sent_in(&back),
        [""; 0],
        "so osprey sends no body of a text that waited its turn"
    );
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "and a wait on osprey reads tern as holding every text"
    );
}

// A file held by its turn takes none: the turn goes on to the next
// file this end still lacks, however many held ones wait before it.
#[test]
fn the_turn_of_a_text_held_by_then_goes_to_the_next_text_this_end_still_lacks() {
    let (osprey, skiff, tern) = made_two(true);
    let last = "attachments/text-99.md";
    let ((mut near, mut far), asked) = named_to_tern((&osprey, &skiff, &tern));
    osprey.write(last, "written on osprey\n");
    let named = asked_at_a_look(&mut near, &mut far);
    assert_eq!(
        asks_in(&named),
        0,
        "the control: osprey's own text, named with a round of asks on its way, waits \
         its turn"
    );
    talk_beside(&mut beside(&skiff, &tern));
    let keys = keys_of(texts());
    assert_eq!(
        (named_by(&tern, &keys), tern.read(last)),
        (named_by(&osprey, &keys), None),
        "the control: skiff brought each text it wrote, and none of osprey's own"
    );

    let mut sent = heard_each(asked, &mut near).into_iter();
    let first: Vec<Say> = sent.by_ref().take(1).collect();
    assert_eq!(
        sent_in(&first).len(),
        1,
        "the control: osprey answers tern's first ask with that text"
    );
    let mut said = heard_each(first, &mut far);
    let key = format!("record/{last}");
    assert!(
        asks_for(&said, &key),
        "the turn the first body frees goes past each text tern holds by then, to \
         the one it still lacks"
    );
    said.extend(heard_each(sent.collect(), &mut far));
    let back = heard_each(said, &mut near);
    assert_eq!(
        sent_in(&back),
        [key],
        "and osprey sends that text alone of those that waited their turn"
    );
    let taken = heard_each(back, &mut far);
    heard_each(taken, &mut near);
    talk(&mut near, &mut far);
    assert_eq!(
        lacked_by_tern(&osprey),
        Vec::<String>::new(),
        "so a wait on osprey reads tern as holding every text"
    );
}

// Only the text the maker named is held as its copy: one this end
// holds by its turn under another hash is asked for, as the maker's
// is the text it would else never get.
#[test]
fn a_text_held_by_its_turn_under_another_hash_than_the_maker_named_is_still_asked() {
    let (osprey, skiff, tern) = made_two(true);
    let ((mut near, mut far), asked) = named_to_tern((&osprey, &skiff, &tern));
    let waits = far.to_want.get(QUEST).and_then(BTreeSet::first).cloned();
    let key = waits.expect("a text that waits its turn");
    let last = key.strip_prefix("record/").expect("a text of the record");
    skiff.write(last, "written again on skiff\n");
    talk_beside(&mut beside(&skiff, &tern));
    assert_eq!(
        tern.read(last).as_deref(),
        Some("written again on skiff\n"),
        "the control: skiff brought the text it wrote again, which osprey never named"
    );

    let said = heard_each(heard_each(asked, &mut near), &mut far);
    let at_once = asks_for(&said, &key);
    let back = heard_each(said, &mut near);
    let later = asks_for(&heard_each(back, &mut far), &key);
    assert!(
        at_once || later,
        "tern asks osprey for the text it holds under another hash than osprey named"
    );
}

/// How many of `says` are a word of holding that names no file.
fn empty_words_in(says: &[Say]) -> usize {
    let empty = |say: &&Say| matches!(say, Say::Holds { files, .. } if files.is_empty());
    says.iter().filter(empty).count()
}

// A turn that passes over no file says nothing of holding: the
// asks alone go with what the bodies that freed it are answered.
#[test]
fn a_turn_that_passes_over_no_text_says_no_word_of_holding_that_names_no_file() {
    let (osprey, skiff, tern) = made_two(true);
    let ((mut near, mut far), asked) = named_to_tern((&osprey, &skiff, &tern));
    let sent = heard_each(asked, &mut near);
    let said = heard_each(sent, &mut far);
    assert_eq!(
        (asks_in(&said), empty_words_in(&said)),
        (ASKED_AT_ONCE, 0),
        "tern asks for a text more as each body comes, and says no word that names no file"
    );
}
