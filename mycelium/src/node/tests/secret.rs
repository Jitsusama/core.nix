//! The tests of a secret's value handed to a node: whom an agents' machine
//! takes one from, what it refuses of one, and that nothing it keeps or
//! says holds the value.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::makers::{BESIDE, Keeps, MAKER, a_machine};
use super::starter_said::ends_link_with;
use super::*;

/// A value no other test's words say.
const CANARY: &str = "osprey-canary-4be19d07";

/// [`CANARY`] as it is said raw, in base64 and in hex.
fn canary_said() -> [String; 3] {
    [
        CANARY.to_owned(),
        STANDARD.encode(CANARY),
        CANARY
            .bytes()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .concat(),
    ]
}

/// A secret's value as the end of skiff's link with [`MAKER`] hands
/// it: the want of HARBOR's session, the command the person
/// approved, and `value`.
fn given(value: &[u8]) -> Value {
    json!({"session": "s-harbour", "want": "secret-ask-1", "given": "TOKEN",
           "argv": ["gh", "auth", "status"], "minutes": 5,
           "value": STANDARD.encode(value), "from": MAKER})
}

/// What `machine` answers a secret's value handed it as `given` says
/// at its socket: what it answers as JSON, or why it refused.
async fn handed(machine: &Shared<Memory>, given: Value) -> Result<Value, String> {
    let given =
        serde_json::from_value(json!({ "Secret": given })).map_err(|error| error.to_string());
    match answered(machine, given).await {
        Answer::Ok(answer) => Ok(serde_json::to_value(answer).expect("an answer is JSON")),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// Skiff, an agents' machine keeping of its maker what `keeps` says, asked
/// by the end of its link with `linked`.
fn skiff_linked_with(dir: &Path, keeps: Keeps, linked: &str) -> Shared<Memory> {
    let (mut machine, _) = a_machine(dir, keeps, false);
    ends_link_with(&mut machine, dir, linked);
    machine
}

/// What an agents' machine answers a value it has no place to run the
/// command of.
const NO_PLACE: &str = "skiff has no place to run a secret's command";

/// Each file under `dir` that holds `said`.
fn files_saying(dir: &Path, said: &str) -> Vec<PathBuf> {
    let mut saying = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a folder is read") {
            let path = entry.expect("an entry").path();
            let kind = fs::symlink_metadata(&path).expect("it is read").file_type();
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                let held = fs::read(&path).expect("a file is read");
                if held
                    .windows(said.len())
                    .any(|bytes| bytes == said.as_bytes())
                {
                    saying.push(path);
                }
            }
        }
    }
    saying
}

// The person, 10 December 2026: «cloud machines and non cloud
// machines need to be treated the same». A room's session asks for a
// secret as one on his laptop does, and the value crosses once, from
// the machine that made the room. A session's process reaches this
// socket too, and a room beside is no place he releases one, so a
// room takes a value only from the end of its link with the machine
// its own record says made it.
#[tokio::test]
async fn a_machine_takes_a_secret_s_value_only_from_the_end_of_its_link_with_its_maker() {
    let no_end = "skiff takes a secret's value only from the end of its link with the machine \
                  that made it";
    let not_its_maker = "skiff takes a secret's value only from the machine that made it, which \
                         the machine that sends this one isn't";
    let value = given(CANARY.as_bytes());
    // A client says no machine sends it: a session here, or a hand.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, MAKER);
    let mut unsaid = value.clone();
    let _ = unsaid.as_object_mut().expect("an object").remove("from");
    assert_eq!(
        handed(&machine, unsaid).await,
        Err(no_end.to_owned()),
        "a client that says no machine"
    );
    // An asker that says its maker, and isn't the end of that link.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
    assert_eq!(
        handed(&machine, value.clone()).await,
        Err(format!("{no_end}, and this asker isn't proved that end")),
        "an asker nothing proves the end of that link"
    );
    // The end of its link with a machine beside it.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, BESIDE);
    let mut beside = value.clone();
    beside["from"] = json!(BESIDE);
    assert_eq!(
        handed(&machine, beside).await,
        Err(not_its_maker.to_owned()),
        "a room beside it made nothing here"
    );
    // And a machine that keeps no record of which made it takes none.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::None, MAKER);
    assert_eq!(
        handed(&machine, value.clone()).await,
        Err(not_its_maker.to_owned()),
        "a machine with no record of its maker"
    );
    // From its maker's end it is judged further.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, MAKER);
    assert_eq!(
        handed(&machine, value).await,
        Err(NO_PLACE.to_owned()),
        "its maker's end is taken further, to where the command would run"
    );
}

// What runs is what the person saw, as the machine he sat at sends
// it: a node keeps and runs nothing of it past a bound, and nothing
// is ever cut to fit. Each refusal is fixed words that say nothing
// of the value.
#[tokio::test]
async fn a_machine_refuses_a_secret_s_value_sent_past_a_bound_in_fixed_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, MAKER);
    let named = "it names no session or want, or one past 128 bytes";
    let variable = "the variable it names is none a command's environment takes";
    let command = "it names no command, or one past 8192 bytes";
    let minutes = "its minutes are none from 1 to 60";
    let sized = "its value is empty or past 64 KiB";
    let mut with_nul = CANARY.as_bytes().to_vec();
    with_nul.push(0);
    for (field, value, amiss) in [
        ("session", json!(""), named),
        ("session", json!("s".repeat(129)), named),
        ("want", json!(""), named),
        ("want", json!("w".repeat(129)), named),
        ("given", json!(""), variable),
        ("given", json!("1TOKEN"), variable),
        ("given", json!("TO-KEN"), variable),
        ("given", json!("TO KEN"), variable),
        ("given", json!("T".repeat(129)), variable),
        ("argv", json!([]), command),
        ("argv", json!(["", "status"]), command),
        ("argv", json!(["x".repeat(8192)]), command),
        ("argv", json!(["x".repeat(4096), "y".repeat(4095)]), command),
        ("minutes", json!(0), minutes),
        ("minutes", json!(61), minutes),
        ("value", json!(""), sized),
        (
            "value",
            json!(STANDARD.encode(vec![b'v'; 64 * 1024 + 1])),
            sized,
        ),
        (
            "value",
            json!(STANDARD.encode(&with_nul)),
            "its value holds a byte no variable can",
        ),
    ] {
        let mut sent = given(CANARY.as_bytes());
        sent[field] = value.clone();
        let refused = handed(&machine, sent).await;
        assert_eq!(
            refused,
            Err(format!("skiff takes no secret's value sent so: {amiss}")),
            "{field} said as {:.40}",
            value.to_string()
        );
    }
    // At each bound it is taken further.
    for (field, value) in [
        ("session", json!("s".repeat(128))),
        ("want", json!("w".repeat(128))),
        ("given", json!(format!("_{}", "t9".repeat(63)) + "T")),
        ("argv", json!(["x".repeat(8191)])),
        ("argv", json!(["x".repeat(4096), "y".repeat(4094)])),
        ("minutes", json!(1)),
        ("minutes", json!(60)),
        ("value", json!(STANDARD.encode(vec![b'v'; 64 * 1024]))),
        ("value", json!(STANDARD.encode("v"))),
    ] {
        let mut sent = given(CANARY.as_bytes());
        sent[field] = value.clone();
        assert_eq!(
            handed(&machine, sent).await,
            Err(NO_PLACE.to_owned()),
            "{field} said as {:.40} is within its bound",
            value.to_string()
        );
    }
}

// A lead's terms of 10 December 2026: nothing of a value is kept or
// said on its way. This node has no place to run a secret's command,
// so it refuses one so, and what it keeps and what its log says hold
// the value in no form: raw, base64 or hex. The log says who sent
// it and for which want.
#[tokio::test]
async fn a_machine_with_no_place_to_run_a_secret_s_command_keeps_and_says_nothing_of_its_value() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, MAKER);
    let before = crate::lines::said().len();
    let mut sent = given(CANARY.as_bytes());
    sent["session"] = json!("s-kite");
    assert_eq!(handed(&machine, sent).await, Err(NO_PLACE.to_owned()));
    let said: Vec<String> = crate::lines::said().into_iter().skip(before).collect();
    let told = "tern sent a secret's value for the session \"s-kite\" and its want \
                \"secret-ask-1\", and nothing is run: this node has no place to run a \
                secret's command";
    assert_eq!(
        said.iter()
            .filter(|line| line.contains("s-kite"))
            .collect::<Vec<_>>(),
        [told],
        "its log says who sent it and for which want"
    );
    for form in canary_said() {
        assert!(
            !said.iter().any(|line| line.contains(&form)),
            "no line it said holds the value: {said:?}"
        );
        assert_eq!(
            files_saying(dir.path(), &form),
            Vec::<PathBuf>::new(),
            "and no file it keeps does"
        );
    }
}

// A lead's term of 10 December 2026: a line that opens as a secret's
// value and doesn't read is refused in fixed words and never quoted.
// A parser's own words quote what it can't read, as minutes said in
// letters are here, and the node answered a client with them.
#[tokio::test]
async fn a_line_that_names_a_secret_s_value_and_does_not_read_is_refused_in_fixed_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_linked_with(dir.path(), Keeps::AsAWorker, MAKER);
    let [raw, coded, _] = canary_said();
    let line = format!(
        "{{\"Secret\":{{\"session\":\"s-harbour\",\"want\":\"secret-ask-1\",\
         \"given\":\"TOKEN\",\"argv\":[\"gh\"],\"minutes\":\"{raw}\",\"value\":\"{coded}\",\
         \"from\":\"tern\"}}}}\n"
    );
    let (ours, theirs) = UnixStream::pair().expect("a pair of sockets");
    let (reading, mut writing) = ours.into_split();
    let asking = async move {
        writing.write_all(line.as_bytes()).await.expect("asked");
        let mut said = BufReader::new(reading).lines();
        let answer = said.next_line().await.expect("an answer read");
        drop(writing);
        answer
    };
    let (answer, ()) = tokio::join!(asking, serve(theirs, machine));
    assert_eq!(
        answer.as_deref(),
        Some(
            "{\"Err\":\"not a request: a line that named a secret's value didn't read as \
             one, and is quoted nowhere\"}"
        ),
        "in fixed words that quote none of it"
    );
}
