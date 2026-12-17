//! What a steer asked in the daemon interface is answered where the
//! node refuses it. One the node reads as no steer at all, by what
//! it says alone, is answered `not-a-steer`, in the words that
//! refuse it at the node's own socket: nobody takes such a steer
//! however often it is sent. One the node reads as a steer and
//! can't tell is answered `refused`, as it was: sent again, it may
//! be told. What a steer says is read before who asks it and before
//! where its session runs, so it is answered the same of a session
//! here, of one a link reaches and of nobody.

use super::*;

/// A session on tern, which skiff's link reaches or doesn't.
const AFAR: &str = "AFAR01";

/// What `skiff` answers, in the daemon interface, a steer of `said`
/// asked for `address`: the answer's `error`, which is null where
/// the steer was told.
async fn refusing(skiff: &Shared<Memory>, address: &str, said: &Value) -> Value {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(far);
    let hello = daemon::read(r#"{"id":0,"ask":"hello"}"#).expect("a hello");
    let lines = BufReader::new(reading).lines();
    tokio::spawn(daemon::speak(
        Arc::new(skiff.clone()),
        hello,
        lines,
        writing,
    ));
    let (answers, mut asks) = tokio::io::split(near);
    let ask = json!({"id": 1, "ask": "steer", "address": address, "steer": said});
    asks.write_all(format!("{ask}\n").as_bytes())
        .await
        .expect("the node hears the steer");
    let mut answers = BufReader::new(answers).lines();
    loop {
        let line = tokio::time::timeout(PATIENCE, answers.next_line())
            .await
            .expect("a steer is answered within the case's patience")
            .expect("a readable line")
            .expect("an answer before the hang-up");
        let answer: Value = serde_json::from_str(&line).expect("an answer is a line of JSON");
        if answer["id"] == json!(1) {
            return answer["error"].clone();
        }
    }
}

/// The words `skiff` refuses a steer of `said` for [`ADDRESS`] in
/// at its own socket.
async fn refused_in(skiff: &Shared<Memory>, said: &Value) -> String {
    let answer = answered_telling(skiff, ADDRESS, None, said.clone()).await;
    let why = answer.get("Err").and_then(Value::as_str);
    why.unwrap_or_else(|| panic!("wanted {said} refused at the node's own socket: {answer}"))
        .to_owned()
}

/// Stands a session on tern that goes by [`AFAR`], as `skiff` holds
/// it.
fn standing_afar(skiff: &Shared<Memory>) {
    let afar = listening("s-afar", &[AFAR]);
    (skiff.store)
        .put_presence("s-afar", "tern", &afar)
        .expect("it stands on tern");
    skiff.read_sessions();
}

/// Has the stand-in kernel under `dir` tell that the asker runs in
/// one of pi's hosts, so the node judges it an agent's.
fn asked_by_an_agent(dir: &Path) {
    grouped(
        dir,
        "/user.slice/user-1000.slice/user@1000.service/agents.slice/\
         pi-host-work-background.service",
    );
}

// Whatever `Steer::new` refuses is no steer on any machine, so it is
// answered by the code of its own and in those words: an act no node
// knows, a field out of shape, a field its act may not name, an id
// no talk goes by, an address that is none.
#[tokio::test]
async fn a_steer_the_node_reads_as_none_is_answered_not_a_steer_in_the_words_that_refuse_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let read_as_none = [
        (
            "an act no node knows",
            ADDRESS,
            json!({"act": "juggle", "from": "OSPREY"}),
        ),
        (
            "a park that says no time",
            ADDRESS,
            json!({"act": "park", "at": 7, "from": "OSPREY"}),
        ),
        (
            "words that name a place",
            ADDRESS,
            json!({"text": SAID, "to": "tern", "from": "OSPREY"}),
        ),
        (
            "an id no talk goes by",
            ADDRESS,
            json!({"text": SAID, "id": 7, "from": "OSPREY"}),
        ),
        (
            "an address that is none",
            "no one",
            json!({"text": SAID, "from": "OSPREY"}),
        ),
    ];
    for (what, address, said) in read_as_none {
        let Err(why) = Steer::new(address, &said) else {
            panic!("wanted {what} refused as a steer is read: {said}");
        };
        assert_eq!(
            refusing(&skiff, address, &said).await,
            json!({"code": "not-a-steer", "message": why}),
            "wanted {what} answered as no steer, in the words it is refused by"
        );
    }
    assert_eq!(
        held_in(&dir.join("steer").join(ADDRESS)),
        Vec::<Value>::new(),
        "wanted nothing written of what is no steer"
    );
}

// Only the person's bare words are said typed, and only as `true`.
// A steer that says it of anything else, or another way, is no
// steer whoever asks it, so it is answered by the same code, in the
// words the node's own socket refuses it by.
#[tokio::test]
async fn typed_said_of_what_isnt_the_persons_bare_words_is_answered_not_a_steer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let said_typed = [
        (
            "an act said typed",
            json!({"act": "pause", "from": "person", "typed": true}),
        ),
        (
            "another writer's words said typed",
            json!({"text": SAID, "from": "OSPREY", "typed": true}),
        ),
        (
            "typed said in a word",
            json!({"text": SAID, "from": "person", "typed": "yes"}),
        ),
    ];
    for (what, said) in said_typed {
        let why = refused_in(&skiff, &said).await;
        assert_eq!(
            refusing(&skiff, ADDRESS, &said).await,
            json!({"code": "not-a-steer", "message": why}),
            "wanted {what} answered as no steer, in the words it is refused by"
        );
    }
    assert_eq!(
        held_in(&dir.join("steer").join(ADDRESS)),
        Vec::<Value>::new(),
        "wanted nothing written of what is no steer"
    );
}

// The node reads what a steer says before it looks for the session,
// so what is no steer is answered so of a session a link reaches,
// which is handed nothing, and of an address nobody goes by.
#[tokio::test]
async fn what_is_no_steer_is_answered_so_wherever_its_session_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    standing_afar(&skiff);
    let handed = skiff.asks.steering_as("tern");
    let said = json!({"act": "juggle", "from": "OSPREY"});
    for (address, whose) in [(AFAR, "a session on tern"), ("NOBODY", "nobody")] {
        let answer = refusing(&skiff, address, &said).await;
        assert_eq!(
            answer["code"],
            json!("not-a-steer"),
            "wanted what is no steer answered so where it is asked for {whose}: {answer}"
        );
    }
    assert!(
        handed.lock().expect("the steers handed on").is_empty(),
        "wanted nothing handed to tern's link of what is no steer"
    );
}

// An agent may not speak as the person, and a steer that does is
// refused for who asks. One that is no steer besides is answered
// for what it says first, since no asker could have it told.
#[tokio::test]
async fn what_is_no_steer_is_answered_so_before_who_asks_it_is_weighed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    asked_by_an_agent(&dir);
    let said = json!({"act": "juggle", "from": "person"});
    let Err(why) = Steer::new(ADDRESS, &said) else {
        panic!("wanted an act no node knows refused as a steer is read");
    };
    assert_eq!(
        refusing(&skiff, ADDRESS, &said).await,
        json!({"code": "not-a-steer", "message": why}),
        "wanted an agent's steer as the person that is no steer answered for what it says"
    );
}

// What the node reads as a steer and can't hand over is answered as
// it was, `refused` and in the same words: asked again it may be
// told, once a session goes by the address or a link reaches its
// machine.
#[tokio::test]
async fn a_steer_the_node_reads_as_one_and_cant_hand_over_is_still_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    standing_afar(&skiff);
    let pause = json!({"act": "pause", "from": "OSPREY"});
    assert_eq!(
        refusing(&skiff, "NOBODY", &pause).await,
        json!({"code": "refused", "message": "no session goes by NOBODY now"}),
        "wanted a steer for nobody refused as one that may be told yet"
    );
    assert_eq!(
        refusing(&skiff, AFAR, &pause).await,
        json!({"code": "refused", "message": "no link reaches tern now"}),
        "wanted a steer for a session no link reaches refused as one that may be told yet"
    );
}

// Who may say a steer is not what the steer says: one refused its
// asker is a steer all the same, which another asker has told, so
// it is answered `refused`, in the words the node's own socket
// refuses it by. So is the person's line said typed by an asker the
// node didn't see was their own login, and an agent's as the person.
#[tokio::test]
async fn a_steer_refused_its_asker_is_still_refused() {
    /// A process the kernel's stand-in holds no folder of.
    const UNREAD: i32 = 7_654;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let mut skiff = skiff_listening(&dir, By::Person);
    let pause = json!({"act": "pause", "from": "person"});
    asked_by_an_agent(&dir);
    let why = refused_in(&skiff, &pause).await;
    assert!(
        why.contains("an agent can't speak as the person"),
        "wanted an agent's pause as the person refused for who asks: {why}"
    );
    assert_eq!(
        refusing(&skiff, ADDRESS, &pause).await,
        json!({"code": "refused", "message": why}),
        "wanted a steer refused its asker answered as one another asker may have told"
    );
    skiff.client = Some(UNREAD);
    let why = refused_in(&skiff, &typed_words()).await;
    assert_eq!(
        refusing(&skiff, ADDRESS, &typed_words()).await,
        json!({"code": "refused", "message": why}),
        "wanted a typed line refused its asker answered as one the person's login may say"
    );
    assert_eq!(
        held_in(&dir.join("steer").join(ADDRESS)),
        Vec::<Value>::new(),
        "wanted nothing written of a steer refused its asker"
    );
}
