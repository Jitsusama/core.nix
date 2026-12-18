//! A message got by its key on the daemon interface. A session asks
//! its node for the messages it just read, a few at a time, to learn
//! which the node vouches for, and asks nothing else of the `message`
//! kind. So a `get` of them is answered of the messages asked for
//! alone, as the node holds each: it makes no record of any other,
//! keeps none once it has answered, and answers one the kind no
//! longer lists, a group's latest 100 being all a `list` holds. One
//! the node holds nothing of is no record, which is no refusal.

use super::*;

/// More messages than the `message` kind lists of one group, so the
/// oldest of these is held and not listed.
const SENT: usize = MESSAGES_EACH + 2;

/// Skiff's node once it has read a store in which KELP01 sent TERN01
/// [`SENT`] messages, each a millisecond after the one before and
/// the last two minutes ago, and each saying its number: with their
/// ids, in the order they were sent.
fn skiff_sent_many(dir: &Path) -> (Shared<Memory>, Vec<String>) {
    let store = Memory::default();
    let span = i64::try_from(SENT).expect("a small count");
    let began = jiff::Timestamp::now().as_millisecond() - 120_000 - span;
    let laid = |nth: usize| {
        let at = began + i64::try_from(nth).expect("a small count");
        let sent = jiff::Timestamp::from_millisecond(at).expect("a time of this age");
        let id = format!("{at}-KELP01-1-{nth:08x}");
        let body = json!({"v": 1, "id": id, "at": sent.to_string(), "from": "KELP01",
            "to": ["@TERN01"], "intent": "fyi", "text": format!("the words of {nth}"), "pid": 1});
        store.miss(&id, body);
        id
    };
    let ids: Vec<String> = (0..SENT).map(laid).collect();
    let processes = Processes::Folder("/nowhere/proc".into());
    let shared = holding_skiff(dir, store, None, processes);
    shared.read_messages();
    (shared, ids)
}

/// The records `shared` answers a `get` of `keys` with on its daemon
/// interface, in the order it answers them, spoken to as a client of
/// its socket is once it has said hello.
pub(super) async fn got(shared: &Shared<Memory>, keys: &[String]) -> Vec<Value> {
    let (ours, its) = tokio::io::duplex(1 << 20);
    let (reading, writing) = tokio::io::split(its);
    let Ok(hello) = daemon::read(r#"{"id":0,"ask":"hello"}"#) else {
        panic!("a hello reads as an ask");
    };
    let lines = BufReader::new(reading).lines();
    let node = daemon::speak(Arc::new(shared.clone()), hello, lines, writing);
    let asked = async {
        let (heard, mut says) = tokio::io::split(ours);
        let ask = json!({"id": 1, "ask": "get", "keys": keys});
        let said = says.write_all(format!("{ask}\n").as_bytes()).await;
        said.expect("the get is asked");
        let mut lines = BufReader::new(heard).lines();
        loop {
            let line = lines.next_line().await.expect("a line that reads");
            let line = line.expect("the node answers before it hangs up");
            let answer: Value = serde_json::from_str(&line).expect("an answer is JSON");
            if answer["id"] == json!(1) {
                let records = answer["records"].as_array().cloned();
                break records.expect("a get answers with records");
            }
        }
    };
    let answered = async {
        tokio::select! {
            got = asked => got,
            () = node => panic!("the node hung up with the get unanswered"),
        }
    };
    let answered = tokio::time::timeout(PATIENCE, answered).await;
    answered.expect("the get is answered in time")
}

/// What each of `records` says, in their order.
fn words_of(records: &[Value]) -> Vec<&str> {
    let said = records.iter().map(|record| record["text"].as_str());
    said.map(|said| said.unwrap_or("no words")).collect()
}

#[tokio::test]
async fn messages_held_are_got_by_their_keys_each_as_the_kind_lists_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, ids) = skiff_sent_many(dir.path());
    let listed = daemon::Holds::records(&shared, "message").expect("the messages");
    let keys = [SENT - 1, SENT - 3].map(|nth| daemon::key("message", &ids[nth]));
    let said = |key: &String| listed.get(key).map(daemon::Record::value);
    let as_listed = keys.each_ref().map(said);
    let got = got(&shared, &keys).await;
    assert_eq!(
        got.iter().map(Some).collect::<Vec<_>>(),
        as_listed.iter().map(Option::as_ref).collect::<Vec<_>>(),
        "each in the order asked, saying all the kind's own record of it says"
    );
    assert_eq!(
        words_of(&got),
        [SENT - 1, SENT - 3].map(|nth| format!("the words of {nth}")),
        "its words among that"
    );
}

#[tokio::test]
async fn a_message_the_node_holds_nothing_of_is_no_record_of_a_get() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, ids) = skiff_sent_many(dir.path());
    let never = daemon::key("message", "1-KELP01-1-00000000");
    let newest = daemon::key("message", &ids[SENT - 1]);
    let got = got(&shared, &[never, newest.clone()]).await;
    let keys: Vec<&str> = got.iter().filter_map(|one| one["key"].as_str()).collect();
    assert_eq!(
        keys,
        [newest],
        "the one held is answered and the other left out, which is no refusal: {got:?}"
    );
}

#[tokio::test]
async fn a_message_the_kind_no_longer_lists_is_got_by_its_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, ids) = skiff_sent_many(dir.path());
    let oldest = daemon::key("message", &ids[0]);
    let listed = daemon::Holds::records(&shared, "message").expect("the messages");
    assert!(
        listed.len() == MESSAGES_EACH && !listed.contains_key(&oldest),
        "the kind lists its group's latest, the oldest held not among them"
    );
    let got = got(&shared, std::slice::from_ref(&oldest)).await;
    assert_eq!(
        words_of(&got),
        ["the words of 0"],
        "yet the node holds it, so a get of its key answers it: {got:?}"
    );
}

#[tokio::test]
async fn a_get_of_one_message_makes_no_record_of_another_and_keeps_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, ids) = skiff_sent_many(dir.path());
    let newest = daemon::key("message", &ids[SENT - 1]);
    let got = got(&shared, std::slice::from_ref(&newest)).await;
    assert_eq!(
        words_of(&got),
        [format!("the words of {}", SENT - 1)],
        "the one asked for is answered: {got:?}"
    );
    // A record is counted on the thread that makes it, and a get's
    // are made on another, so these are the list's own alone.
    let before = MESSAGES_MADE.get();
    let listed = daemon::Holds::records(&shared, "message").expect("the messages");
    let made = usize::try_from(MESSAGES_MADE.get() - before).expect("a small count");
    assert_eq!(
        (listed.len(), made),
        (MESSAGES_EACH, MESSAGES_EACH),
        "the get built no record of the kind's and kept none, the one it answered among \
         them, so the first list after it makes each"
    );
}
