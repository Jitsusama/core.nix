//! What acts/home.rs holds: his done on a to-do of the folder's is
//! owed the session that says it, for the saying it says, and again
//! after a start; only while that session has the to-do's hypha
//! loaded, the file keeping it meanwhile; it stands through that to-do said again while no
//! session took it, the file moved to the raising said now; one a
//! session took, or whose to-do asks otherwise, waits on him again;
//! where nobody can be told the row is back saying so; owed a minute
//! its record says owed and its row stays done; turned back it leaves
//! the file; it rests for a session that ended and goes to the one
//! that has its hypha, or to the one that says the to-do as its own,
//! the file moved with it; one the file holds no longer, or past the
//! sender's book, or whose to-do left, is sent no more; a done goes
//! only to a to-do of its own kind where a key changes hands; and a
//! file that holds another done, or can't be read, moves nothing.

use super::*;
use crate::acts::turned::Receipt;
use crate::owed::MOST;
use crate::sends::tests::Stood;

/// When the folder's to-do first waits, and when it is raised anew.
pub(super) const NINE: &str = "2026-12-18T09:00:00.000Z";
pub(super) const TEN: &str = "2026-12-18T10:00:00.000Z";

/// The key its record is told under.
pub(super) const KEY: &str = "to-do:Q:near";

/// The to-do `id` of Q as the session HOME01 says it in this machine's
/// folder for the `said`th time, waiting since `raised`, with `more`
/// said besides.
pub(super) fn item(id: &str, said: u64, raised: &str, more: &Value) -> Value {
    let mut item = json!({"id": id, "title": "The folder's", "ready": true, "done": "person",
        "said": said, "raisedAt": raised,
        "owner": {"address": "HOME01", "session": "s-home"}});
    for (name, value) in more.as_object().into_iter().flatten() {
        item[name] = value.clone();
    }
    item
}

/// The folder holding `items` alone.
pub(super) fn folder(items: &[Value]) -> Vec<ToDo> {
    in_file(&json!({"quest": "Q", "items": items}).to_string())
}

/// The folder holding the one to-do `near`, said as [`item`] says it.
pub(super) fn near(said: u64, raised: &str, more: &Value) -> Vec<ToDo> {
    folder(&[item("near", said, raised, more)])
}

/// The acts keeping his word at `path`, `stood` sending his dones
/// where there is one: with none, the daemon follows no node.
pub(super) fn keeping(path: &Path, stood: Option<&Stood>) -> Arc<Acts> {
    let acts = Acts::new(Some(path.to_owned()), None, unwoken());
    if let Some(stood) = stood {
        acts.sending(Arc::clone(&stood.sends));
    }
    acts
}

/// A telling's round as main.rs makes it over `todos`, those in `afar`
/// said by sessions elsewhere, `holds` saying which session has each
/// hypha loaded: his word is as the file's watch last read it, his
/// dones are carried, the file is read again only where that wrote
/// it, and the to-dos are told; the records told, by key.
pub(super) fn round_among(
    acts: &Acts,
    path: &Path,
    todos: &[ToDo],
    afar: &Afar,
    holds: &Holds,
) -> BTreeMap<String, Value> {
    let read = || {
        let file = fs::read_to_string(path).ok();
        file.and_then(|text| settled(&text)).unwrap_or_default()
    };
    let mut file = read();
    if acts.carry(afar, todos, holds).1 {
        file = read();
    }
    told_of(acts, todos, &file, afar)
}

/// The same over the folder's `todos` alone.
pub(super) fn round_held(
    acts: &Acts,
    path: &Path,
    todos: &[ToDo],
    holds: &Holds,
) -> BTreeMap<String, Value> {
    round_among(acts, path, todos, &Afar::new(), holds)
}

/// The to-do `near` as the session SKIFF1 says it on another machine
/// for the `said`th time, asking what [`item`] asks, and who says it.
pub(super) fn elsewhere(said: u64, more: &Value) -> (Vec<ToDo>, Afar) {
    let mut far = item("near", said, NINE, more);
    far["owner"]["address"] = json!("SKIFF1");
    far["owner"]["session"] = json!("s-skiff");
    let afar = Afar::from([("Q:near".to_owned(), sayer(&far))]);
    (folder(&[far]), afar)
}

/// The session going by `address` having Q loaded, as the node says.
pub(super) fn held_by(address: &str) -> Holds {
    Holds::from([("Q".to_owned(), address.to_owned())])
}

/// The record of `near` as a round tells it where `holds` says which
/// session has each hypha loaded.
pub(super) fn round_as(acts: &Acts, path: &Path, todos: &[ToDo], holds: &Holds) -> Value {
    let mut told = round_held(acts, path, todos, holds);
    told.remove(KEY).unwrap_or_default()
}

/// The same with the session HOME01, which says the folder's, having
/// Q loaded.
pub(super) fn round(acts: &Acts, path: &Path, todos: &[ToDo]) -> Value {
    round_as(acts, path, todos, &held_by("HOME01"))
}

/// His done given on `near` as `todos` say it, `holds` saying which
/// session has each hypha loaded: its record as told after, once the
/// sender took a turn.
pub(super) fn done_held(
    acts: &Arc<Acts>,
    stood: Option<&Stood>,
    (path, holds): (&Path, &Holds),
    todos: &[ToDo],
) -> Value {
    round_as(acts, path, todos, holds);
    assert_eq!(
        asked(acts, "done", "Q:near", None),
        (json!(true), Value::Null),
        "his done on the folder's"
    );
    let told = round_as(acts, path, todos, holds);
    if let Some(stood) = stood {
        stood.turned_after(0);
    }
    told
}

/// The same with the session HOME01 having Q loaded.
pub(super) fn done_on(
    acts: &Arc<Acts>,
    stood: Option<&Stood>,
    path: &Path,
    todos: &[ToDo],
) -> Value {
    done_held(acts, stood, (path, &held_by("HOME01")), todos)
}

/// Each done the hand was given: the address it went to, and the
/// saying it was for.
pub(super) fn sent(stood: &Stood) -> Vec<(String, u64)> {
    let given = stood.given.lock().expect("the given");
    (given.iter())
        .map(|done| (done.address.clone(), done.raised))
        .collect()
}

/// A send to the session HOME01 for the saying counted `raised`.
pub(super) fn home(raised: u64) -> (String, u64) {
    ("HOME01".to_owned(), raised)
}

/// What a record says of his word and of itself: its state, whether
/// his done is said anew, and whether nobody could be told it.
pub(super) fn stands(record: &Value) -> (&Value, Option<&Value>, Option<&Value>) {
    let his = &record["joel"];
    (&record["state"], his.get("anew"), his.get("untold"))
}

#[test]
fn his_done_on_the_folders_is_owed_its_session_for_the_saying_it_says_and_after_a_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    let told = done_on(&acts, Some(&stood), &path, &first);
    round(&acts, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        (&told["state"], sent(&stood)),
        (&json!("done"), vec![home(3)]),
        "his done on the folder's is sent to the session that says it, for the saying \
         it says, once however often the to-do is told"
    );
    let reworded = near(3, NINE, &json!({"why": "Said for another reason."}));
    let told = round(&acts, &path, &reworded);
    assert_eq!(
        (
            &told["state"],
            stood.sends.owed().len(),
            stood.turned_after(0)
        ),
        (&json!("done"), 1, vec![]),
        "worded otherwise under the same count and asking the same, the to-do is done \
         by the file still, so its done stays owed and nothing is told"
    );
    assert_eq!(
        acts.answered(),
        [],
        "and is kept in the file of his word alone, never beside a far to-do"
    );
    let stood = Stood::refusing("the session is out of reach");
    let started = keeping(&path, Some(&stood));
    let told = round(&started, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        (&told["state"], sent(&stood)),
        (&json!("done"), vec![home(3)]),
        "a done the file held before the daemon started is owed its session as the \
         to-do is first told, so one no session was ever told reaches it"
    );
}

#[test]
fn a_done_no_session_took_stands_through_the_folders_to_do_raised_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let told = round(&acts, &path, &near(4, TEN, &json!({})));
    let lines = stood.turned_after(0);
    assert_eq!(
        (stands(&told), sent(&stood)),
        ((&json!("done"), None, None), vec![home(3), home(4)]),
        "no session took his done as the to-do was raised again asking the same, so \
         its row stays done and the done is sent for the saying said now"
    );
    assert_eq!(
        (
            &kept(&path)["doneOn"]["Q:near"]["raised"],
            lines.first().map(String::as_str)
        ),
        (
            &json!(TEN),
            Some(
                "<6>the done given on \"Q:near\" stands though the session HOME01 says that \
                 to-do again: no word that the session took the done had come, so the \
                 done is sent to it again for the saying it says now, and the to-do stays \
                 done for the person"
            )
        ),
        "the file holds it for the raising said now, and the journal is told: {lines:?}"
    );
}

#[test]
fn a_done_handed_over_stands_only_through_a_saying_raised_when_he_answered() {
    for (raised, stood_through) in [(NINE, true), (TEN, false)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("unused");
        *stood.hands.lock().expect("the answer") = Ok(());
        let acts = keeping(&path, Some(&stood));
        done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
        let told = round(&acts, &path, &near(4, raised, &json!({})));
        let lines = stood.turned_after(0);
        let (state, anew, sends) = if stood_through {
            ("done", None, vec![home(3), home(4)])
        } else {
            ("now", Some(json!(true)), vec![home(3)])
        };
        assert_eq!(
            (stands(&told), sent(&stood)),
            ((&json!(state), anew.as_ref(), None), sends),
            "raised at {raised}. A done handed over, with no word from its session yet, \
             stands through the to-do said again only while it waits since when he \
             answered: raised anew, its session may have taken it, and the row waits"
        );
        assert_eq!(
            lines.iter().any(|line| line.contains("stands though")),
            stood_through,
            "raised at {raised}. The journal is told of the one that stands: {lines:?}"
        );
    }
}

#[test]
fn a_done_its_session_took_or_whose_to_do_asks_otherwise_waits_on_him_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("unused");
    *stood.hands.lock().expect("the answer") = Ok(());
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    done_on(&acts, Some(&stood), &path, &first);
    let handed = round(&acts, &path, &first);
    stood.turned_after(0);
    let id = stood.named.lock().expect("the ids").last().cloned();
    acts.receipt("HOME01", &id.unwrap_or_default(), &Receipt::Taken);
    let taken = round(&acts, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        (
            sent(&stood),
            handed["awaiting"]["since"].is_string(),
            taken.get("awaiting")
        ),
        (vec![home(3)], true, None),
        "handed over, and then taken, a done is sent once however often its to-do is \
         told as it was, its record saying it awaits its session's word until that \
         word came"
    );
    let told = round(&acts, &path, &near(4, TEN, &json!({})));
    stood.turned_after(0);
    assert_eq!(
        (stands(&told), sent(&stood)),
        ((&json!("now"), Some(&json!(true)), None), vec![home(3)]),
        "its session took his done, so raised anew the to-do waits on him again, and \
         nothing says nobody was told"
    );
    let path = dir.path().join("asks.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let asks = near(4, NINE, &json!({"title": "Asks something else"}));
    let told = round(&acts, &path, &asks);
    let lines = stood.turned_after(600);
    assert_eq!(
        (&told["state"], &told["joel"]["current"], sent(&stood)),
        (&json!("now"), &json!(false), vec![home(3)]),
        "a to-do that asks otherwise was never what he pressed done on: it waits, and \
         his done is sent to its session no more"
    );
    assert_eq!(
        lines,
        [
            "<6>the done given on \"Q:near\" is sent to the session HOME01 no more, and no \
             word had come that the session took it: that session says the to-do in this \
             machine's folder no longer, or says it raised anew or asking otherwise. The \
             file of the person's word is as it was, and a done that stands there for \
             what the to-do says is sent anew"
        ],
        "and the journal is told so, once"
    );
}

#[test]
fn where_nobody_can_be_told_a_raising_brings_the_row_back_saying_so() {
    let owned =
        |address: &str, session: &str| json!({"owner": {"address": address, "session": session}});
    for (follows, more, holder) in [
        (false, json!({}), "HOME01"),
        (true, owned("", "s-home"), "HOME01"),
        (true, owned("not an address", "s-home"), "HOME01"),
        (true, owned("HOME01/x", "s-home"), "HOME01"),
        (true, owned("HOME01", ""), "HOME01"),
        (true, json!({}), "ELSE01"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("the session is out of reach");
        let acts = keeping(&path, follows.then_some(&stood));
        let holds = held_by(holder);
        let first = near(3, NINE, &more);
        let first = done_held(&acts, Some(&stood), (&path, &holds), &first);
        let told = round_as(&acts, &path, &near(4, TEN, &more), &holds);
        stood.turned_after(600);
        assert_eq!(
            (stands(&first), stands(&told), sent(&stood)),
            (
                (&json!("done"), None, None),
                (&json!("now"), Some(&json!(true)), Some(&json!(true))),
                vec![]
            ),
            "following a node: {follows}, owned by {more}, Q loaded by {holder}. Its \
             session could not be told his done, so a done that stood would hide a session saying again what it \
             can't know he did: the row is back as before, and says nobody was told"
        );
    }
}

#[test]
fn owed_a_minute_unsent_its_record_says_owed_and_its_row_stays_done() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    let told = done_on(&acts, Some(&stood), &path, &first);
    stood.turned_after(61);
    let late = round(&acts, &path, &first);
    assert_eq!(
        (
            told.get("owed"),
            &late["state"],
            late["owed"]["since"].is_string()
        ),
        (None, &json!("done"), true),
        "a done a minute unsent is marked owed on its record, since when he gave it, \
         and its row stays done: {late}"
    );
}

#[test]
fn a_done_its_session_turns_back_leaves_the_file_and_its_row_stands_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("unused");
    *stood.hands.lock().expect("the answer") = Ok(());
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    done_on(&acts, Some(&stood), &path, &first);
    let id = stood.named.lock().expect("the ids").last().cloned();
    let why = "nothing here waits for it any more, so nothing took it";
    let turned = Receipt::TurnedBack(why.to_owned());
    acts.receipt("HOME01", &id.unwrap_or_default(), &turned);
    let told = round(&acts, &path, &first);
    assert_eq!(
        (
            kept(&path)["done"].get("Q:near"),
            kept(&path)["doneOn"].get("Q:near"),
            &told["state"],
            &told["turnedBack"]["why"]
        ),
        (None, None, &json!("now"), &json!(why)),
        "turned back by its session, his done is his word no longer: it leaves the \
         file, and the row stands again saying why"
    );
    let again = done_on(&acts, Some(&stood), &path, &first);
    assert_eq!(
        (&again["state"], sent(&stood)),
        (&json!("done"), vec![home(3), home(3)]),
        "and a done there sends it anew"
    );
}

#[test]
fn a_done_for_a_session_that_ended_rests_and_goes_to_the_one_that_has_its_hypha() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let gone = json!({"owner": {"address": "HOME01", "session": "s-home", "state": "ended"}});
    let ended = near(3, NINE, &gone);
    let nobody = Holds::new();
    let told = done_held(&acts, Some(&stood), (&path, &nobody), &ended);
    stood.turned_after(600);
    let late = round_as(&acts, &path, &ended, &nobody);
    assert_eq!(
        (
            &told["state"],
            late.get("owed"),
            late["resting"]["since"].is_string(),
            &late["state"],
            sent(&stood)
        ),
        (&json!("done"), None, true, &json!("done"), vec![]),
        "its session has ended and no session has its hypha loaded, so the done rests, \
         sent nowhere, its row done, its record saying it rests and never owed: {late}"
    );
    let held = round_held(&acts, &path, &ended, &held_by("NEXT01"));
    stood.turned_after(0);
    assert_eq!(
        (&held[KEY]["state"], sent(&stood)),
        (&json!("done"), vec![("NEXT01".to_owned(), 3)]),
        "and is sent to the session that next has that hypha loaded"
    );
}

#[test]
fn a_done_the_file_holds_no_longer_or_whose_to_do_left_is_sent_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let first = near(3, NINE, &json!({}));
    done_on(&acts, Some(&stood), &path, &first);
    let whole = fs::read_to_string(&path).unwrap();
    fs::write(&path, "{}").unwrap();
    let told = round(&acts, &path, &first);
    let lines = stood.turned_after(600);
    assert_eq!(
        (&told["state"], sent(&stood), lines),
        (&json!("now"), vec![home(3)], vec![]),
        "his done gone from the file is his word no longer, so it reaches no session \
         after, and nothing is told of what his own word ended"
    );
    fs::write(&path, whole).unwrap();
    round(&acts, &path, &first);
    stood.turned_after(0);
    round(&acts, &path, &[]);
    let lines = stood.turned_after(600);
    assert_eq!(
        (sent(&stood), lines.len()),
        (vec![home(3), home(3)], 1),
        "one that stands in the file again is owed anew; its to-do gone from the \
         folder, it is sent no more and the journal is told once: {lines:?}"
    );
    let back = round(&acts, &path, &first);
    stood.turned_after(0);
    assert_eq!(
        (&back["state"], sent(&stood).len()),
        (&json!("done"), 3),
        "and said again as it was, the to-do is done by the file and the done is sent"
    );
}

/// Two more to-dos of the folder's than the sender's book holds, each
/// said as [`item`] says it with `more`.
pub(super) fn many(more: &Value) -> Vec<ToDo> {
    let ids = (0..MOST + 2).map(|at| format!("n{at:02}"));
    let items: Vec<Value> = ids.map(|id| item(&id, 3, NINE, more)).collect();
    folder(&items)
}

/// [`many`] to-dos, his done given on each, `holds` saying which
/// session has each hypha loaded.
fn crowd(acts: &Arc<Acts>, path: &Path, more: &Value, holds: &Holds) -> Vec<ToDo> {
    let todos = many(more);
    round_held(acts, path, &todos, holds);
    for todo in &todos {
        assert_eq!(
            asked(acts, "done", &todo.key, None),
            (json!(true), Value::Null),
            "his done on {}",
            todo.key
        );
    }
    todos
}

/// How many of the records `told` are done.
pub(super) fn done_among(told: &BTreeMap<String, Value>) -> usize {
    let done = told.values().filter(|record| record["state"] == "done");
    done.count()
}

#[test]
fn no_more_are_owed_than_the_book_holds_and_half_of_it_for_sessions_that_ended() {
    let gone = json!({"owner": {"address": "HOME01", "session": "s-home", "state": "ended"}});
    for (more, most, holds) in [
        (json!({}), MOST, held_by("HOME01")),
        (gone, MOST / 2, Holds::new()),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("the session is out of reach");
        let acts = keeping(&path, Some(&stood));
        let todos = crowd(&acts, &path, &more, &holds);
        let told = round_held(&acts, &path, &todos, &holds);
        let lines = stood.turned_after(0);
        let journal = acts.journal.lock().unwrap_or_else(PoisonError::into_inner);
        let rest = journal
            .get("full")
            .map(|line| line.contains("rest for sessions"));
        assert_eq!(
            (done_among(&told), stood.sends.owed().len(), rest),
            (todos.len(), most, Some(most != MOST)),
            "owned by {more}. Each stays done by the file; as many are owed as the book \
             holds, and half of it where their sessions ended, so those leave room for \
             a done owed a session that runs; and the journal is told of the first not \
             owed yet, with which of the two kept it: {lines:?}"
        );
        assert!(
            !lines.iter().any(|line| line.contains("sent no more")),
            "none is let go, which the journal would be told: {lines:?}"
        );
    }
}

#[test]
fn a_far_done_given_while_the_book_is_full_takes_the_place_of_a_folders() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let holds = held_by("HOME01");
    let mut todos = crowd(&acts, &path, &json!({}), &holds);
    let (far, afar) = elsewhere(3, &json!({}));
    todos.extend(far);
    round_among(&acts, &path, &todos, &afar, &holds);
    stood.turned_after(0);
    let skiff = &afar["Q:near"];
    assert_eq!(
        asked(&acts, "done", "Q:near", Some((&skiff.of, &skiff.shown()))),
        (json!(true), Value::Null),
        "his done on the far to-do, the book full of the folder's"
    );
    let lines = stood.turned_after(0);
    let told = round_among(&acts, &path, &todos, &afar, &holds);
    let owed = stood.sends.owed();
    let let_go = |line: &&String| line.contains("is sent no more for now");
    assert_eq!(
        (
            owed.len(),
            owed.iter().any(|(done, _)| done.key == "Q:near"),
            done_among(&told),
            lines.iter().filter(let_go).count(),
            lines.iter().any(|line| line.contains("was let go")),
        ),
        (MOST, true, todos.len(), 1, false),
        "the far done is owed in the place of the folder's owed longest, which the \
         file keeps: every row stays done, and the journal is told what holds for \
         the folder's, never that its row is back: {lines:?}"
    );
}

#[test]
fn where_a_key_changes_hands_a_done_reaches_no_session_of_the_other_kind() {
    for (state, again) in [("running", 4), ("ended", 3)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("harbour is out of reach");
        let acts = keeping(&path, Some(&stood));
        let (far, afar) = elsewhere(3, &json!({"owner": {"state": state}}));
        round_among(&acts, &path, &far, &afar, &Holds::new());
        let skiff = &afar["Q:near"];
        assert_eq!(
            asked(&acts, "done", "Q:near", Some((&skiff.of, &skiff.shown()))),
            (json!(true), Value::Null),
            "his done on the far to-do, its session {state}"
        );
        stood.turned_after(0);
        let told = round(&acts, &path, &near(again, TEN, &json!({})));
        let lines = stood.turned_after(0);
        let homeward = sent(&stood).iter().filter(|(to, _)| to == "HOME01").count();
        assert_eq!(
            (&told["state"], homeward, path.exists()),
            (&json!("now"), 0, false),
            "its session {state}. His done on a far to-do, unsent as the folder takes \
             its key asking the same, was never given on the folder's: that row waits, \
             its session is sent nothing and no file is written"
        );
        assert!(
            lines.iter().any(|line| line.contains("ended before"))
                && !lines.iter().any(|line| line.contains("stands though")),
            "its session {state}. The far done ends unsent, and the journal is told \
             so and not that it stands: {lines:?}"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let before = kept(&path);
    let (far, afar) = elsewhere(4, &json!({}));
    let told = round_among(&acts, &path, &far, &afar, &Holds::new());
    let lines = stood.turned_after(0);
    assert_eq!(
        (kept(&path), sent(&stood), &told[KEY]["state"]),
        (before, vec![home(3)], &json!("now")),
        "his done on the folder's, unsent as a session elsewhere takes its key asking \
         the same, is neither moved in the file to that session's raising nor sent \
         to it, and that session's row waits"
    );
    assert_eq!(
        lines
            .iter()
            .map(|line| line.contains("HOME01 no more"))
            .collect::<Vec<_>>(),
        [true],
        "and the journal is told it is sent to the folder's session no more: {lines:?}"
    );
}

#[test]
fn a_done_resting_goes_to_the_session_that_says_the_folders_to_do_as_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let gone = json!({"owner": {"address": "HOME01", "session": "s-home", "state": "ended"}});
    let ended = near(3, NINE, &gone);
    done_held(&acts, Some(&stood), (&path, &Holds::new()), &ended);
    let next = json!({"owner": {"address": "NEXT01", "session": "s-next"}});
    let told = round_as(&acts, &path, &near(3, TEN, &next), &held_by("NEXT01"));
    stood.turned_after(0);
    assert_eq!(
        (
            stands(&told),
            &kept(&path)["doneOn"]["Q:near"]["raised"],
            sent(&stood)
        ),
        (
            (&json!("done"), None, None),
            &json!(TEN),
            vec![("NEXT01".to_owned(), 3)]
        ),
        "a session that says the to-do as its own, under the count he answered, is \
         owed the done that rested for the one that ended; the file holds it for \
         that session's raising, so the row stays done"
    );
}

/// Rewrites the file at `path` so it holds his done on `near` as he
/// gave it no longer: another, given at another moment, or, where
/// `unread`, nothing that reads; gives what it holds then.
fn otherwise(path: &Path, unread: bool) -> Value {
    let mut later = kept(path);
    (later["done"]["Q:near"], later["doneOn"]["Q:near"]["at"]) = (json!(1), json!(1));
    let later = if unread { json!([]) } else { later };
    fs::write(path, later.to_string()).unwrap();
    later
}

/// Whether `acts` told the journal of a refusal of the `kind`.
fn refused_as(acts: &Acts, kind: &str) -> bool {
    let journal = acts.journal.lock().unwrap_or_else(PoisonError::into_inner);
    journal
        .get(kind)
        .is_some_and(|line| line.contains("isn't an object"))
}

#[test]
fn a_file_that_holds_another_done_or_cannot_be_read_moves_and_drops_none() {
    for unread in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("unused");
        *stood.hands.lock().expect("the answer") = Ok(());
        let acts = keeping(&path, Some(&stood));
        let first = near(3, NINE, &json!({}));
        done_on(&acts, Some(&stood), &path, &first);
        let later = otherwise(&path, unread);
        let id = stood.named.lock().expect("the ids").last().cloned();
        let why = "nothing here waits for it any more, so nothing took it";
        acts.receipt(
            "HOME01",
            &id.unwrap_or_default(),
            &Receipt::TurnedBack(why.into()),
        );
        let told = round(&acts, &path, &first);
        assert_eq!(
            (
                kept(&path),
                told.get("turnedBack"),
                refused_as(&acts, "unhomed")
            ),
            (later, None, unread),
            "unread: {unread}. A done its session turns back is dropped only as he gave \
             it: a file that holds another by now, or can't be read, is left as it \
             is, no row is marked turned back that the file may hold done, and the \
             journal is told of a file that refused, with why"
        );
        let path = dir.path().join("raised.json");
        let stood = Stood::refusing("the session is out of reach");
        let acts = keeping(&path, Some(&stood));
        done_on(&acts, Some(&stood), &path, &first);
        let later = otherwise(&path, unread);
        round(&acts, &path, &near(4, TEN, &json!({})));
        let lines = stood.turned_after(0);
        assert_eq!(
            (
                kept(&path),
                lines.iter().any(|line| line.contains("stands though")),
                refused_as(&acts, "rehomed")
            ),
            (later, false, unread),
            "unread: {unread}. And none is moved to a raising said again that the file \
             doesn't hold as he gave it: nothing stands by it, and the journal is told \
             of a file that refused, with why: {lines:?}"
        );
    }
}
