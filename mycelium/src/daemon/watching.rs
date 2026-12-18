//! A watch a client asked for: the records whole, then only what changed,
//! no faster than a reader can take them.

use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio::time::Instant;

use super::building::Building;
use super::built::Given;
use super::cut::Cut;
use super::records::{Build, Change, Record, shared};
use super::sent::Sent;
use super::{BETWEEN_SENDS, Holds};

/// A watch a client asked for, running, with what it watches, so asking
/// again under its id for the same records changes only `when` it sends.
pub(super) struct Watching {
    /// The kind it watches.
    pub(super) kind: String,
    /// The keys it watches, or all of the kind.
    pub(super) keys: Option<Vec<String>>,
    /// The fields whose changes say only what moved inside them.
    pub(super) deep: Vec<String>,
    /// How many records it holds, and which fields of each it sends.
    pub(super) cut: Cut,
    /// The fields whose moving it sends for, told to it as they change.
    pub(super) when: watch::Sender<Option<Vec<String>>>,
    /// What sends it.
    pub(super) task: tokio::task::JoinHandle<()>,
}

/// Sends `kind`'s records, or those of `keys`, whole, then what changes
/// each time `told` says they may have, no sooner than [`BETWEEN_SENDS`]
/// after the last, and nothing while nothing changes. While `when` names
/// fields, a record's change moving none of them is held back, and sent
/// with that record's next that does, or at once when `when` is changed
/// to let it through ([`Sent`]). A field `deep` names says only what
/// moved inside it since it was last sent, held back or not. Asked a
/// limit or some fields, it holds and sends what `cut` says ([`Cut`]).
///
/// Records built for another watch are shared while their kind rests,
/// [`BETWEEN_SENDS`] or longer where its builds are costly, though
/// `told` has counted past them, so a stream of changes builds a kind
/// once each rest however many watch it. Given such, the watch asks
/// again once the rest is over, when a newer build may be made, so the
/// last change of a stream still reaches it, within twice
/// [`BETWEEN_SENDS`] or a window past its kind's rest where that is
/// longer ([`asks_again`]).
///
/// A watch woken, by a change or by its kind's rest being over, asks
/// at the moment the daemon's watches woken before it wait for, of
/// whatever kind, where that is still to come and no sooner than
/// [`BETWEEN_SENDS`] after the moment it last asked at and sent
/// ([`asks_at`]): the kinds they watch are then
/// built one after another there, as of that moment, and none of them
/// asks later than [`BETWEEN_SENDS`] after it was woken. Its window to
/// ask runs from the moment it asked at and not from the end of its
/// send, which comes as long after as the kinds built before its own
/// took: while every kind moves again before its watch has sent, a
/// window counted from each send's end put each kind back at a moment of
/// its own. What it is then given is sent no sooner than
/// [`BETWEEN_SENDS`] after its last send ended, as it always was, so a
/// watch whose kind was built late at one moment and at once at the
/// next holds that send back as long as the first was late, and no
/// watch is sent more than ten times in any ten such windows.
pub(super) async fn keep_watching<H: Holds>(
    holds: Arc<H>,
    id: Value,
    (kind, keys, deep, cut): (String, Option<Vec<String>>, Vec<String>, Cut),
    mut told: watch::Receiver<u64>,
    mut when: watch::Receiver<Option<Vec<String>>>,
    answering: mpsc::Sender<String>,
) {
    // Read before the build is awaited, as what `told` lends can't be held
    // across it.
    let at = *told.borrow_and_update();
    let Some(first) = held(&holds, &kind, at, None).await else {
        return;
    };
    let until = first.until;
    let all = first.build.records();
    let within = cut.held(holds.as_ref(), &kind, all, keys.as_deref());
    let watched = all.iter().filter(|(key, _)| match &within {
        Some(within) => within.contains(*key),
        None => keys.as_ref().is_none_or(|keys| keys.contains(*key)),
    });
    let watched = watched.map(|(key, record)| (key.clone(), Arc::clone(record)));
    let mut sent = Sent::of(watched.collect());
    drop(first);
    let whole_sent = sent.records().values().map(AsRef::as_ref);
    let in_order = super::in_order(holds.as_ref(), &kind, whole_sent);
    let wholes = cut.wholes(&in_order);
    let in_order = wholes.as_ref().map_or(in_order, |cut| cut.iter().collect());
    let Some(first) = whole(&id, in_order) else {
        return;
    };
    if answering.send(first).await.is_err() {
        return;
    }
    // When its last send ended, and the moment it asked at for it:
    // for both, when its first answer went.
    let mut sent_at = Instant::now();
    let mut paced_from = sent_at;
    let (mut again, mut rested) = asks_again(holds.as_ref(), until, paced_from);
    loop {
        let owed = tokio::time::sleep_until(again.unwrap_or_else(Instant::now));
        // The moment it waited until, where it waited to one.
        let moment = tokio::select! {
            // While it owes a newer build, it asks for one then, reading
            // whatever `told` has counted to by that moment.
            heard = woken(&mut told, rested), if again.is_none() => {
                if heard.is_err() {
                    return;
                }
                let due = asks_at(holds.as_ref(), paced_from);
                tokio::time::sleep_until(due).await;
                Some(due)
            }
            () = owed, if again.is_some() => again,
            asked = when.changed() => {
                if asked.is_err() {
                    return;
                }
                None
            }
        };
        let at = *told.borrow_and_update();
        let Some(now) = held(&holds, &kind, at, moment).await else {
            return;
        };
        let asked = moment.unwrap_or_else(Instant::now);
        (again, rested) = asks_again(holds.as_ref(), now.until, asked);
        let all = now.build.records();
        let within = cut.held(holds.as_ref(), &kind, all, keys.as_deref());
        let Some(answered) = sent.answer_within(
            (when.borrow().as_deref(), keys.as_deref()),
            &deep,
            &now.build,
            within.as_ref(),
        ) else {
            continue;
        };
        let (changed, gone) = (
            cut.said(answered.changed, answered.was, all, &deep),
            answered.gone,
        );
        if changed.is_empty() && gone.is_empty() {
            continue;
        }
        let Ok(said) = serde_json::to_string(&Since {
            id: &id,
            changed: &changed,
            gone: &gone,
        }) else {
            return;
        };
        // Its kind is built with the others', and what it is sent of it
        // goes no sooner than a window after its last send ended.
        if moment.is_some() {
            tokio::time::sleep_until(sent_at + BETWEEN_SENDS).await;
        }
        if answering.send(said).await.is_err() {
            return;
        }
        sent_at = Instant::now();
        paced_from = moment.unwrap_or(sent_at);
    }
}

/// The moment a watch woken now asks `holds` at, which last asked at
/// `asked` and sent what it was given: the one its watches woken before
/// this one wait for, of whatever kind, where it shares its builds and
/// that is still to come ([`super::Built::due`]), else [`BETWEEN_SENDS`]
/// from now; and no sooner than [`BETWEEN_SENDS`] after `asked`. Neither
/// is later than [`BETWEEN_SENDS`] from now, where each watch asked
/// while it waited that long from its own waking.
fn asks_at(holds: &impl Holds, asked: Instant) -> Instant {
    let alone = || Instant::now() + BETWEEN_SENDS;
    let due = holds.built().map_or_else(alone, super::Built::due);
    due.max(asked + BETWEEN_SENDS)
}

/// When a watch that asked at `asked` asks again of its own accord,
/// or else when it is woken to though `told` counts nothing new: one
/// of the two where what it was given may lack a change it was told
/// of, its kind resting `until` then, and neither else, as `told`
/// wakes it for the next. Where the rest is over a window after it
/// asked, it asks when a watch woken now would ([`asks_at`]), no
/// sooner than that, with the watches woken meanwhile. Where the
/// rest ends later it is woken once the rest is over, as a change
/// would wake it, so it asks at the moment the watches woken then
/// wait for: a kind asked at the end of its own rest would never
/// again be built with the others, and a daemon makes for each kind
/// alone what it makes once for the kinds built at one moment. A
/// kind that rests a window goes that way too where a first answer
/// or a `when` asked again built it after this watch's moment: it
/// asks a window later at the most, of a build that lacks nothing.
/// Only an ask that waited shares the moment: a first answer or a
/// `when` asked again, falling between a rest's end and that
/// moment, builds the kind alone, once.
fn asks_again(
    holds: &impl Holds,
    until: Option<Instant>,
    asked: Instant,
) -> (Option<Instant>, Option<Instant>) {
    match until {
        Some(until) if until > asked + BETWEEN_SENDS => (None, Some(until)),
        Some(_) => (Some(asks_at(holds, asked)), None),
        None => (None, None),
    }
}

/// Waits until `told` counts a change, or, for a watch that owes a
/// newer build of a kind that rests until `rested`, until then.
async fn woken(
    told: &mut watch::Receiver<u64>,
    rested: Option<Instant>,
) -> Result<(), watch::error::RecvError> {
    match rested {
        Some(until) => {
            tokio::time::sleep_until(until).await;
            Ok(())
        }
        None => told.changed().await,
    }
}

/// `kind`'s records as `holds` holds them once its `told` has counted to
/// `told`, shared with its other watches where it shares them, and empty
/// for a kind it doesn't hold. They are built off the node's one async
/// thread, as a network's or a cell's records take every session, team
/// and machine to make (27 November: 21% of that thread), and every link,
/// watch and ask waits behind it. None, where the build couldn't run, as
/// when the runtime is stopping, which ends the watch. They are asked
/// as of `moment`, the one the watch waited until, where it waited to
/// one.
async fn held<H: Holds>(
    holds: &Arc<H>,
    kind: &str,
    told: u64,
    moment: Option<Instant>,
) -> Option<Given> {
    let holds = Arc::clone(holds);
    let kind = kind.to_owned();
    let building = tokio::task::spawn_blocking(move || {
        match holds.built() {
            Some(built) => built.records_at(holds.as_ref(), &kind, told, moment),
            None => unshared(holds.as_ref(), &kind, moment),
        }
        .unwrap_or_default()
    });
    building.await.ok()
}

/// `kind`'s records built for the one watch that asks, as a daemon
/// that shares no builds has them made, as the worker's socket does.
/// Each ask is a build, and is counted so with the time it took,
/// apart from the builds a daemon shares ([`Building`]); an ask for a
/// kind `holds` doesn't hold counts nothing. They are asked as of
/// `moment`, where the watch waited to one.
fn unshared<H: Holds>(holds: &H, kind: &str, moment: Option<Instant>) -> Option<Given> {
    let began = Instant::now();
    let fresh = holds.records_at(kind, moment)?;
    let build = Arc::new(Build::after(shared(None, fresh), None));
    Building::unshared_of_process().made(kind, began.elapsed());
    let until = None;
    Some(Given { build, until })
}

/// A watch's first answer, `records` whole, its fields in the order a
/// `Value` gives its keys.
#[derive(Serialize)]
struct Whole<'a> {
    id: &'a Value,
    records: Vec<&'a Record>,
}

/// A watch's answer after its first: each record changed, as the very
/// bytes every watch sent the same change sends, and the keys gone. Its
/// fields are in the order a `Value` gives its keys.
#[derive(Serialize)]
struct Since<'a> {
    changed: &'a [Arc<Change>],
    gone: &'a [String],
    id: &'a Value,
}

/// The first answer to watch `id`, written from the very bytes of the
/// `records`, in order, that it shares with every other watch, copying
/// none of them. Records always serialize, being serialized already; were
/// one ever not to, the watch ends rather than send a broken line.
fn whole<'a>(id: &'a Value, records: Vec<&'a Record>) -> Option<String> {
    serde_json::to_string(&Whole { id, records }).ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
    use std::time::Duration;

    use serde_json::{Map, json};

    use super::super::building::Building;
    use super::super::records::Shared;
    use super::super::sent::parted;
    use super::super::{Built, record};
    use super::*;

    /// Each of `records` as the change a watch sends of it new.
    fn changes(records: Vec<Value>) -> Vec<Arc<Change>> {
        records
            .into_iter()
            .map(|record| {
                let key = record["key"].as_str().expect("a key").to_owned();
                Arc::new(Change::whole(&key, &Record::from(record)))
            })
            .collect()
    }

    /// An answer's changes read back, to compare them as values.
    fn read((changed, gone): (Vec<Arc<Change>>, Vec<String>)) -> (Vec<Value>, Vec<String>) {
        (changed.iter().map(|change| change.value()).collect(), gone)
    }

    /// A run of builds of a kind's records: steps moving, a digest moving,
    /// one going, one coming, a field dropped, and one moving back to what
    /// it was two builds before.
    fn run() -> Vec<BTreeMap<String, Record>> {
        let build = |all: &[Value]| -> BTreeMap<String, Record> {
            all.iter()
                .map(|one| {
                    let key = one["key"].as_str().expect("a key").to_owned();
                    (key, Record::from(one.clone()))
                })
                .collect()
        };
        vec![
            build(&[
                json!({"key": "session:a", "step": "x", "told": "1"}),
                json!({"key": "session:b", "step": "x", "told": "1"}),
            ]),
            build(&[
                json!({"key": "session:a", "step": "y", "told": "1"}),
                json!({"key": "session:b", "step": "x", "told": "1"}),
            ]),
            build(&[
                json!({"key": "session:a", "step": "y", "told": "2"}),
                json!({"key": "session:b", "step": "x", "told": "1"}),
                json!({"key": "session:c", "step": "x"}),
            ]),
            build(&[
                json!({"key": "session:a", "step": "x", "told": "2"}),
                json!({"key": "session:c", "step": "x"}),
            ]),
            build(&[
                json!({"key": "session:a", "step": "x"}),
                json!({"key": "session:c", "step": "x"}),
            ]),
            build(&[
                json!({"key": "session:a", "step": "x"}),
                json!({"key": "session:c", "step": "x"}),
            ]),
        ]
    }

    /// What a watch asked `when` sends over `builds`, as the bytes a
    /// client reads, its first answer whole and then each change.
    fn heard(when: Option<&[String]>, builds: &[Build]) -> Vec<String> {
        let (first, rest) = builds.split_first().expect("a first build");
        let mut sent = Sent::of(first.records().clone());
        let records = sent.records().values().map(AsRef::as_ref).collect();
        let mut answers = vec![whole(&json!(1), records).expect("records serialize")];
        for now in rest {
            if let Some((changed, gone)) = sent.answer((when, None), &[], now) {
                let changed = Since {
                    id: &json!(1),
                    changed: &changed,
                    gone: &gone,
                };
                answers.push(serde_json::to_string(&changed).expect("changes serialize"));
            }
        }
        answers
    }

    #[test]
    fn a_watch_of_shared_records_sends_byte_for_byte_what_one_of_its_own_would() {
        let mut last: Option<Arc<Shared>> = None;
        let kept: Vec<Build> = run()
            .into_iter()
            .map(|fresh| {
                let now = shared(last.as_deref(), fresh);
                let before = last.replace(Arc::new(now.clone()));
                Build::after(now, before)
            })
            .collect();
        let own: Vec<Build> = run()
            .into_iter()
            .map(|fresh| Build::after(shared(None, fresh), None))
            .collect();
        assert!(
            Arc::ptr_eq(
                &kept[1].records()["session:b"],
                &kept[0].records()["session:b"]
            ),
            "the run shares what didn't change"
        );
        let records: Vec<Value> = kept[0]
            .records()
            .values()
            .map(|record| record.value())
            .collect();
        assert_eq!(
            whole(
                &json!(1),
                kept[0].records().values().map(AsRef::as_ref).collect()
            ),
            Some(json!({"id": 1, "records": records}).to_string()),
            "the first answer reads as one built whole would"
        );
        let told = ["told".to_owned()];
        for when in [None, Some(&told[..])] {
            let answers = heard(when, &kept);
            assert_eq!(
                answers,
                heard(when, &own),
                "asked when {when:?}, sharing changes not a byte of what is sent"
            );
            assert!(
                answers.len() > 2,
                "the run sends changes, asked when {when:?}"
            );
        }
        assert_eq!(
            heard(None, &kept).len(),
            5,
            "every build that changed something sends, and the last, unchanged, doesn't"
        );
    }

    #[test]
    fn what_a_watch_held_back_comes_deep_once_let_through() {
        let at = |at: u32, step: &str| -> Shared {
            Shared::from([(
                "session:skiff".to_owned(),
                Arc::new(Record::from(json!({
                    "key": "session:skiff", "told": "1", "step": step,
                    "presence": {"at": at, "step": step, "worksOn": ["kestrel"]},
                }))),
            )])
        };
        let told = ["told".to_owned()];
        let deep = ["presence".to_owned()];
        let first = Arc::new(at(1, "read"));
        let second = Arc::new(at(2, "edit"));
        let mut sent = Sent::of(Shared::clone(&first));
        let held = Build::after(Shared::clone(&second), Some(first));
        assert_eq!(
            sent.answer((Some(&told), None), &deep, &held).map(read),
            None,
            "shut, a tick and a step are held back"
        );
        let through = Build::after(at(3, "edit"), Some(second));
        assert_eq!(
            sent.answer((None, None), &deep, &through).map(read),
            Some((
                vec![json!({
                    "key": "session:skiff", "step": "edit",
                    "presence": {"at": 3, "step": "edit"},
                })],
                Vec::new(),
            )),
            "let through, it says all that moved since it was sent, and inside its presence \
             only that"
        );
    }

    #[test]
    fn a_watch_asked_when_a_field_moves_sends_only_the_records_moving_it() {
        let sent: Shared = Shared::from([
            (
                "session:a".to_owned(),
                Arc::new(Record::from(json!({"key": "session:a"}))),
            ),
            (
                "session:c".to_owned(),
                Arc::new(Record::from(json!({"key": "session:c"}))),
            ),
        ]);
        let told = ["told".to_owned()];
        let stepped = || vec![json!({"key": "session:a", "step": "y"})];
        let said = |when: Option<&[String]>, changed: Vec<Value>| {
            read((parted(when, &sent, changes(changed)).0, Vec::new())).0
        };
        assert_eq!(
            said(None, stepped()),
            stepped(),
            "asked when nothing in particular, every change is sent"
        );
        assert_eq!(
            said(Some(&told[..]), stepped()),
            Vec::<Value>::new(),
            "a step alone moves nothing a shut launcher reads"
        );
        assert_eq!(
            said(
                Some(&told[..]),
                vec![
                    json!({"key": "session:a", "step": "y", "told": "2"}),
                    json!({"key": "session:b", "step": "y"}),
                    json!({"key": "session:c", "step": "z"}),
                ]
            ),
            vec![
                json!({"key": "session:a", "step": "y", "told": "2"}),
                json!({"key": "session:b", "step": "y"}),
            ],
            "one moving its digest is sent, and one come, but not another's step"
        );
    }

    /// A daemon whose one session moves each time it is told to, sharing
    /// its builds as a node does, and counting them.
    struct Moving {
        builds: AtomicU32,
        moved: AtomicU64,
        told: watch::Sender<u64>,
        built: Built,
    }

    impl Moving {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                builds: AtomicU32::new(0),
                moved: AtomicU64::new(0),
                told: watch::Sender::new(0),
                built: Built::default(),
            })
        }

        /// Moves its session, then counts the change, as a daemon changes
        /// what it holds before it counts; answering how far it has moved.
        fn moves(&self) -> u64 {
            let moved = self.moved.fetch_add(1, Ordering::SeqCst) + 1;
            self.told.send_replace(moved);
            moved
        }

        fn builds(&self) -> u32 {
            self.builds.load(Ordering::SeqCst)
        }
    }

    impl Holds for Moving {
        fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
            BTreeMap::from([("session".to_owned(), vec!["moved"])])
        }

        fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
            (kind == "session").then(|| {
                self.builds.fetch_add(1, Ordering::SeqCst);
                let moved = self.moved.load(Ordering::SeqCst);
                let session = record("session", "skiff", 1, json!({"moved": moved}));
                BTreeMap::from([("session:skiff".to_owned(), Record::from(session))])
            })
        }

        fn told(&self, kind: &str) -> Option<watch::Receiver<u64>> {
            (kind == "session").then(|| self.told.subscribe())
        }

        fn health(&self) -> Map<String, Value> {
            Map::new()
        }

        fn built(&self) -> Option<&Built> {
            Some(&self.built)
        }
    }

    /// A watch running of `holds`'s session: how far it was last sent the
    /// session moved, and what keeps its `when` open, as its connection
    /// would, since the watch ends once that closes.
    type Running = (
        watch::Receiver<Option<u64>>,
        watch::Sender<Option<Vec<String>>>,
    );

    /// Starts watch `id` of `holds`'s session, its answers read as they
    /// come, as a client keeping up reads them.
    fn watch_moving(holds: &Arc<Moving>, id: u64) -> Running {
        let (answering, mut answers) = mpsc::channel(4);
        let (when, asked) = watch::channel(None);
        let (seeing, seen) = watch::channel(None);
        tokio::spawn(keep_watching(
            Arc::clone(holds),
            json!(id),
            ("session".to_owned(), None, Vec::new(), Cut::default()),
            holds.told.subscribe(),
            asked,
            answering,
        ));
        tokio::spawn(async move {
            while let Some(answer) = answers.recv().await {
                if let Some(moved) = moved(&answer) {
                    seeing.send_replace(Some(moved));
                }
            }
        });
        (seen, when)
    }

    /// How far an answer says the session moved, from its records whole
    /// or from its change.
    fn moved(answer: &str) -> Option<u64> {
        let answer: Value = serde_json::from_str(answer).ok()?;
        let records = answer.get("records").or_else(|| answer.get("changed"))?;
        records.get(0)?.get("moved")?.as_u64()
    }

    /// How often the stream moves the session: never on a multiple of
    /// [`BETWEEN_SENDS`], so no change falls due at the very moment a
    /// watch asks.
    const TICK: Duration = Duration::from_millis(70);

    /// Starts `watches` watches of `holds`'s session, each at a change of
    /// its own, so they wake at different moments, as a node's watches
    /// begun at different times do.
    async fn watches_apart(holds: &Arc<Moving>, watches: u64) -> Vec<Running> {
        let mut running = Vec::new();
        for id in 0..watches {
            running.push(watch_moving(holds, id));
            holds.moves();
            tokio::time::sleep(TICK).await;
        }
        running
    }

    #[tokio::test(start_paused = true)]
    async fn many_watches_under_a_stream_of_changes_build_once_each_window() {
        let holds = Moving::new();
        let _running = watches_apart(&holds, 8).await;
        let (began, before) = (Instant::now(), holds.builds());
        for _ in 0..40 {
            holds.moves();
            tokio::time::sleep(TICK).await;
        }
        let builds = u128::from(holds.builds() - before);
        let windows = began.elapsed().as_millis() / BETWEEN_SENDS.as_millis();
        assert!(
            builds <= windows + 1,
            "eight watches built the session {builds} times in {windows} windows of \
             BETWEEN_SENDS; at most one build each, and one at the start"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_last_change_of_a_stream_reaches_every_watch() {
        let holds = Moving::new();
        let mut running = watches_apart(&holds, 8).await;
        for _ in 0..20 {
            holds.moves();
            tokio::time::sleep(TICK).await;
        }
        let last = holds.moves();
        let by = Instant::now() + 2 * BETWEEN_SENDS + TICK;
        for (id, (seen, _when)) in running.iter_mut().enumerate() {
            let sent = tokio::time::timeout_at(by, seen.wait_for(|moved| *moved == Some(last)));
            assert!(
                matches!(sent.await, Ok(Ok(_))),
                "watch {id} is sent the stream's last change within twice BETWEEN_SENDS"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_lone_change_reaches_a_watch_within_between_sends() {
        let holds = Moving::new();
        let (mut seen, _when) = watch_moving(&holds, 1);
        let first = seen.wait_for(Option::is_some).await.map(|moved| *moved);
        assert_eq!(
            first.ok(),
            Some(Some(0)),
            "the watch is sent the session whole"
        );
        tokio::time::sleep(BETWEEN_SENDS * 4).await;
        let moved = holds.moves();
        let by = Instant::now() + BETWEEN_SENDS + Duration::from_millis(10);
        let sent = tokio::time::timeout_at(by, seen.wait_for(|now| *now == Some(moved)));
        assert!(
            matches!(sent.await, Ok(Ok(_))),
            "a lone change is sent within BETWEEN_SENDS and a little"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_burst_of_watches_begun_at_different_changes_builds_the_kind_once() {
        const BURST: u64 = 8;
        let holds = Moving::new();
        let mut running = Vec::new();
        for id in 0..BURST {
            running.push(watch_moving(&holds, id));
            holds.moves();
            tokio::time::sleep(BETWEEN_SENDS / 10).await;
        }
        for (seen, _when) in &mut running {
            seen.wait_for(Option::is_some)
                .await
                .expect("its first answer");
        }
        assert_eq!(
            holds.builds(),
            1,
            "{BURST} watches begun at {BURST} changes within BETWEEN_SENDS share one build"
        );
        let last = holds.moved.load(Ordering::SeqCst);
        let by = Instant::now() + 2 * BETWEEN_SENDS;
        for (id, (seen, _when)) in running.iter_mut().enumerate() {
            let sent = tokio::time::timeout_at(by, seen.wait_for(|moved| *moved == Some(last)));
            assert!(
                matches!(sent.await, Ok(Ok(_))),
                "watch {id} is sent the burst's last change"
            );
        }
        assert_eq!(
            holds.builds(),
            2,
            "and catching every watch up to it builds the kind once more, not once each"
        );
    }

    /// A daemon holding one record of the kind it is named for, sharing
    /// no builds among its watches, a millisecond in making one.
    struct Unshared(&'static str);

    impl Holds for Unshared {
        fn kinds(&self) -> BTreeMap<String, Vec<&'static str>> {
            BTreeMap::from([(self.0.to_owned(), Vec::new())])
        }

        fn records(&self, kind: &str) -> Option<BTreeMap<String, Record>> {
            (kind == self.0).then(|| {
                // The time its making takes, which a build is to count.
                std::thread::sleep(Duration::from_millis(1));
                let one = Record::from(record(kind, "a", 1, json!({})));
                BTreeMap::from([(format!("{kind}:a"), one)])
            })
        }

        fn told(&self, _: &str) -> Option<watch::Receiver<u64>> {
            None
        }

        fn health(&self) -> Map<String, Value> {
            Map::new()
        }
    }

    // A node's process holds a daemon that shares its builds and one
    // that doesn't, the worker's socket, over the same kinds. Mixed,
    // the shared count would no longer say how well its sharing holds.
    // The process keeps one count of each: this kind is no other test's.
    #[tokio::test]
    async fn a_daemon_that_shares_no_builds_counts_each_ask_s_build_apart_with_its_time() {
        let holds = Arc::new(Unshared("counted-unshared"));
        for _ in 0..2 {
            let built = held(&holds, "counted-unshared", 0, None).await;
            assert!(built.is_some(), "the kind it holds is built");
        }
        let unheld = held(&holds, "counted-unshared-and-not-held", 0, None).await;
        assert!(unheld.is_some(), "a kind it doesn't hold is answered empty");
        let unshared = Building::unshared_of_process().taken();
        let taken = unshared.get("counted-unshared").copied();
        assert_eq!(
            taken.map(|took| (took.asks, took.made)),
            Some((2, 2)),
            "each watch's ask builds the records for itself"
        );
        assert!(
            taken.is_some_and(|took| took.nanoseconds >= 2_000_000),
            "each build took the daemon's millisecond at the least, and {taken:?} is counted"
        );
        assert_eq!(
            unshared.get("counted-unshared-and-not-held"),
            None,
            "an ask for a kind it doesn't hold counts nothing"
        );
        assert_eq!(
            Building::of_process().taken().get("counted-unshared"),
            None,
            "and nothing of it is counted with the builds that are shared"
        );
    }
}
