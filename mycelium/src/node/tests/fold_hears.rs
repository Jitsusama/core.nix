//! The fold of the day's messages as one more comes, and as something
//! no message is part of moves: the fold that is kept hears what came
//! since it, and the day is read again only where it must be.

use std::collections::BTreeSet;

use super::*;

/// The machine's clock, read only once it is past the millisecond it
/// last said: each message is sent after the one before and after
/// every one sent before the clock was begun, where two sent in one
/// millisecond sort by their ids, and none is sent ahead of now.
struct Ticks(std::cell::Cell<i64>);

impl Ticks {
    fn begun() -> Self {
        Self(std::cell::Cell::new(
            jiff::Timestamp::now().as_millisecond(),
        ))
    }

    fn next(&self) -> i64 {
        let said = self.0.get();
        let mut now = std::iter::repeat_with(|| jiff::Timestamp::now().as_millisecond());
        let now = now.find(|now| *now > said).unwrap_or(said);
        self.0.set(now);
        now
    }
}

/// Has `from` say a line to `to` in `store`, sent at `at`, answering
/// the message `re` where one is named, and gives the id it was sent
/// under.
fn says(store: &Memory, at: i64, (from, to): (&str, &str), re: Option<&str>) -> String {
    let draft = Draft {
        from: from.to_owned(),
        groups: vec![Group::new(format!("peer.{}", to.to_lowercase())).expect("a valid group")],
        intent: Some(Intent::Fyi),
        text: "words that stay here".to_owned(),
        re: re.map(str::to_owned),
        realm: None,
        proposes: false,
    };
    let (id, mut body) = mesh::written(&draft, 1);
    let at = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
    body["at"] = json!(format!("{at:.3}"));
    store.send_here(&id, body);
    id
}

/// Skiff woven of KELP01 and TERN01, with REEF01 that asked KELP01
/// once: what REEF01 asked under, the clock that message was sent
/// by, and how many folds this thread had made once its ties were
/// asked for.
fn skiff_of_three(dir: &Path) -> (Shared<Memory>, Memory, String, Ticks, u32) {
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
        ("s-reef", "REEF01", json!({}), true),
    ];
    let (shared, store) = skiff_woven(dir, &present);
    let ticks = Ticks::begun();
    let asked = says(&store, ticks.next(), ("REEF01", "KELP01"), None);
    shared.read_messages();
    let before = FOLDS.get();
    shared.tie_records();
    (shared, store, asked, ticks, before)
}

/// What a fold of every message `shared` holds says now, made apart
/// from the fold it keeps.
fn folded_whole(shared: &Shared<Memory>) -> BTreeMap<String, daemon::Record> {
    let who = shared.who();
    let now = jiff::Timestamp::now().as_millisecond();
    let taken = shared.lock().state.shared_messages();
    tie::records(talk(taken.iter().map(AsRef::as_ref), &who, now))
}

// A node of many cells is sent a message every few seconds, and each
// one had the next ask for the ties, the hubs or a weaving read the
// whole day again: a twentieth of a busy node. A message that comes
// after the last one folded changes only its sender's talk and the
// ties it makes, so the fold that is kept hears it: an old tie heard
// again, a new one, an answer to a message folded before and one to
// a message come with it, read many at once and one alone.
#[tokio::test]
async fn a_message_come_is_heard_by_the_fold_kept_and_the_day_is_not_read_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, asked, ticks, before) = skiff_of_three(dir.path());
    let first = shared.tie_records();

    says(&store, ticks.next(), ("KELP01", "REEF01"), None);
    says(&store, ticks.next(), ("TERN01", "KELP01"), Some(&asked));
    let later = says(&store, ticks.next(), ("KELP01", "TERN01"), None);
    says(&store, ticks.next(), ("REEF01", "KELP01"), Some(&later));
    shared.read_messages();
    let many = shared.tie_records();
    let alone = says(&store, ticks.next(), ("KELP01", "REEF01"), None);
    shared.read_message(&alone);
    let heard = shared.tie_records();

    assert_ne!(many, first, "the messages read at once are in the ties");
    assert_ne!(heard, many, "and so is the one read alone");
    assert!(
        heard.contains_key(&daemon::key(tie::KIND, "REEF01~TERN01")),
        "an answer ties its sender to whoever it answers: {:?}",
        heard.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        FOLDS.get() - before,
        1,
        "the fold kept hears each message come since it, and the day is not read again"
    );
    let kept = shared.ties_named(&shared.who(), jiff::Timestamp::now().as_millisecond());
    let whole = folded_whole(&shared);
    assert_eq!(
        *kept.ties, whole,
        "and it says what a fold of the day whole says"
    );
    let heard = |record: &daemon::Record| hub::heard(&record.value());
    assert_eq!(
        kept.heard,
        whole.values().filter_map(heard).collect(),
        "of how much each cell was heard too"
    );
}

// A receptor's feeding of a cell is no message, and the ties of talk
// are made of messages alone: the feeding is told beside them, and
// each one had the whole day read again.
#[tokio::test]
async fn a_receptors_feeding_has_no_message_read_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, _asked, _ticks, before) = skiff_of_three(dir.path());
    let first = shared.tie_records();

    let now = jiff::Timestamp::now().as_millisecond();
    shared.tie_fed("forge", &BTreeSet::from(["KELP01".to_owned()]), now);
    let fed = shared.tie_records();

    assert_ne!(fed, first, "the feeding is told beside the ties of talk");
    assert_eq!(
        FOLDS.get() - before,
        1,
        "and no message is read again for it"
    );
}

// A message may come late that was sent before one already folded: a
// machine away brings what it kept. It answers to an hour the fold
// has passed, so the day is folded anew and says what it would have
// said had the message come in its turn.
#[tokio::test]
async fn a_message_sent_before_the_last_folded_has_the_day_folded_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _asked, ticks, _before) = skiff_of_three(dir.path());
    let early = ticks.next();
    says(&store, ticks.next(), ("TERN01", "REEF01"), None);
    shared.read_messages();
    shared.tie_records();

    says(&store, early, ("KELP01", "TERN01"), None);
    shared.read_messages();
    let before = FOLDS.get();
    shared.tie_records();

    assert_eq!(
        FOLDS.get() - before,
        1,
        "a message sent before the last one folded has the day folded anew"
    );
    let kept = shared.ties_named(&shared.who(), jiff::Timestamp::now().as_millisecond());
    assert_eq!(
        *kept.ties,
        folded_whole(&shared),
        "and the ties say what a fold of the day whole says"
    );
}

// A minute moves what no message says: one may have left its hour or
// its day. The node's own minute has the day folded anew at the next
// ask, whatever came since.
#[tokio::test]
async fn the_nodes_minute_has_the_day_folded_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, _asked, _ticks, _before) = skiff_of_three(dir.path());
    shared.tie_records();

    let before = FOLDS.get();
    shared.each_minute();
    shared.tie_records();
    shared.tie_records();

    assert_eq!(
        FOLDS.get() - before,
        1,
        "the day is folded once more after the node's minute, and once only"
    );
}
