//! What acts/home.rs holds: his done on a to-do of the folder's is
//! owed the session that says it, for the saying it says, and again
//! after a start; it stands through that to-do said again while no
//! session took it, the file moved to the raising said now; one a
//! session took, or whose to-do asks otherwise, waits on him again;
//! where nobody can be told the row is back saying so; owed a minute
//! its record says owed and its row stays done; turned back it leaves
//! the file; it rests for a session that ended and goes to the one
//! that has its hypha; and one the file holds no longer, or past the
//! sender's room, or whose to-do left, is sent no more.

use super::*;
use crate::acts::turned::Receipt;
use crate::sends::tests::Stood;

/// When the folder's to-do first waits, and when it is raised anew.
const NINE: &str = "2026-12-18T09:00:00.000Z";
const TEN: &str = "2026-12-18T10:00:00.000Z";

/// The key its record is told under.
const KEY: &str = "to-do:Q:near";

/// The to-do `id` of Q as the session HOME01 says it in this machine's
/// folder for the `said`th time, waiting since `raised`, with `more`
/// said besides.
fn item(id: &str, said: u64, raised: &str, more: &Value) -> Value {
    let mut item = json!({"id": id, "title": "The folder's", "ready": true, "done": "person",
        "said": said, "raisedAt": raised,
        "owner": {"address": "HOME01", "session": "s-home"}});
    for (name, value) in more.as_object().into_iter().flatten() {
        item[name] = value.clone();
    }
    item
}

/// The folder holding `items` alone.
fn folder(items: &[Value]) -> Vec<ToDo> {
    in_file(&json!({"quest": "Q", "items": items}).to_string())
}

/// The folder holding the one to-do `near`, said as [`item`] says it.
fn near(said: u64, raised: &str, more: &Value) -> Vec<ToDo> {
    folder(&[item("near", said, raised, more)])
}

/// The acts keeping his word at `path`, `stood` sending his dones
/// where there is one: with none, the daemon follows no node.
fn keeping(path: &Path, stood: Option<&Stood>) -> Arc<Acts> {
    let acts = Acts::new(Some(path.to_owned()), None, unwoken());
    if let Some(stood) = stood {
        acts.sending(Arc::clone(&stood.sends));
    }
    acts
}

/// A telling's round as main.rs makes it over the folder's `todos`,
/// `holds` saying which session has each hypha loaded: his dones are
/// borne on, the file is read, and the to-dos are told; the records
/// told, by key.
fn round_held(acts: &Acts, path: &Path, todos: &[ToDo], holds: &Holds) -> BTreeMap<String, Value> {
    let afar = Afar::new();
    let all = with_folders(&afar, todos);
    acts.inherit(&all);
    let _ = acts.bear(&all);
    acts.pass_on(&all, holds);
    let file = fs::read_to_string(path).ok();
    let file = file.and_then(|text| settled(&text)).unwrap_or_default();
    told_of(acts, todos, &file, &afar)
}

/// The same with no hypha loaded anywhere: the record of `near`.
fn round(acts: &Acts, path: &Path, todos: &[ToDo]) -> Value {
    let mut told = round_held(acts, path, todos, &Holds::new());
    told.remove(KEY).unwrap_or_default()
}

/// His done given on `near` as `todos` say it: its record as told
/// after, once the sender took a turn.
fn done_on(acts: &Arc<Acts>, stood: Option<&Stood>, path: &Path, todos: &[ToDo]) -> Value {
    round(acts, path, todos);
    assert_eq!(
        asked(acts, "done", "Q:near", None),
        (json!(true), Value::Null),
        "his done on the folder's"
    );
    let told = round(acts, path, todos);
    if let Some(stood) = stood {
        stood.turned_after(0);
    }
    told
}

/// Each done the hand was given: the address it went to, and the
/// saying it was for.
fn sent(stood: &Stood) -> Vec<(String, u64)> {
    let given = stood.given.lock().expect("the given");
    (given.iter())
        .map(|done| (done.address.clone(), done.raised))
        .collect()
}

/// A send to the session HOME01 for the saying counted `raised`.
fn home(raised: u64) -> (String, u64) {
    ("HOME01".to_owned(), raised)
}

/// What a record says of his word and of itself: its state, whether
/// his done is said anew, and whether nobody could be told it.
fn stands(record: &Value) -> (&Value, Option<&Value>, Option<&Value>) {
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
    done_on(&acts, Some(&stood), &path, &near(3, NINE, &json!({})));
    let id = stood.named.lock().expect("the ids").last().cloned();
    acts.receipt("HOME01", &id.unwrap_or_default(), &Receipt::Taken);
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
    let nameless = json!({"owner": {"address": "", "session": "s-home"}});
    for (follows, more) in [(false, json!({})), (true, nameless)] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settled.json");
        let stood = Stood::refusing("the session is out of reach");
        let acts = keeping(&path, follows.then_some(&stood));
        let first = done_on(&acts, Some(&stood), &path, &near(3, NINE, &more));
        let told = round(&acts, &path, &near(4, TEN, &more));
        stood.turned_after(600);
        assert_eq!(
            (stands(&first), stands(&told), sent(&stood)),
            (
                (&json!("done"), None, None),
                (&json!("now"), Some(&json!(true)), Some(&json!(true))),
                vec![]
            ),
            "following a node: {follows}. Its session could not be told his done, so a \
             done that stood would hide a session saying again what it can't know he \
             did: the row is back as before, and says nobody was told"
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
    let told = done_on(&acts, Some(&stood), &path, &ended);
    stood.turned_after(600);
    let late = round(&acts, &path, &ended);
    assert_eq!(
        (
            &told["state"],
            late.get("owed"),
            &late["state"],
            sent(&stood)
        ),
        (&json!("done"), None, &json!("done"), vec![]),
        "its session has ended and no session has its hypha loaded, so the done rests, \
         sent nowhere, its row done and never marked owed"
    );
    let holds = Holds::from([("Q".to_owned(), "NEXT01".to_owned())]);
    let held = round_held(&acts, &path, &ended, &holds);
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

#[test]
fn no_more_are_owed_than_the_senders_book_holds_and_none_is_let_go_for_room() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settled.json");
    let stood = Stood::refusing("the session is out of reach");
    let acts = keeping(&path, Some(&stood));
    let ids: Vec<String> = (0..crate::owed::MOST + 2)
        .map(|at| format!("n{at:02}"))
        .collect();
    let items: Vec<Value> = (ids.iter())
        .map(|id| item(id, 3, NINE, &json!({})))
        .collect();
    let todos = folder(&items);
    round_held(&acts, &path, &todos, &Holds::new());
    for id in &ids {
        assert_eq!(
            asked(&acts, "done", &format!("Q:{id}"), None),
            (json!(true), Value::Null),
            "his done on {id}"
        );
    }
    let told = round_held(&acts, &path, &todos, &Holds::new());
    let lines = stood.turned_after(0);
    let done = told.values().filter(|record| record["state"] == "done");
    assert_eq!(
        (done.count(), stood.sends.owed().len(), lines.len()),
        (ids.len(), crate::owed::MOST, crate::owed::MOST),
        "each stays done, as many are owed as the book holds, and none is let go to \
         make room, which the journal would be told: {lines:?}"
    );
}
