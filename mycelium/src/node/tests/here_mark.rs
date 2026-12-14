//! What a node answers a read of whether the person is at the
//! machine that made its own: what that machine last said, as its
//! link's end kept it, and nothing of any other machine. And what a
//! node told the file that says so says on its links as the file
//! changes: the word at once, a flapping file's seldom.
//!
//! The ask and the word are spelt here as they cross, so these tests
//! name nothing that came with them.

use super::makers::{Keeps, MAKER, a_machine};
use super::*;

/// What `machine` answers the read, as its line's JSON.
fn asked(machine: &Shared<Memory>) -> Value {
    let ask: Request =
        serde_json::from_value(json!("HereMark")).expect("a node's socket takes the ask");
    serde_json::to_value(machine.answer(ask)).expect("an answer")
}

/// Keeps in `room`'s store what `machine` said of itself, `mark`
/// with it.
fn said_by(shared: &Shared<Memory>, machine: &str, mark: &Value) {
    let measured = facts::measure(machine, &facts::Sources::nowhere());
    let mut said = serde_json::to_value(measured).expect("a machine is JSON");
    said["here_mark"] = mark.clone();
    let said: facts::Machine = serde_json::from_value(said).expect("a machine as it crosses");
    shared.store.put_machine(&said).expect("its word is kept");
}

#[tokio::test]
async fn a_worker_machine_answers_what_the_machine_that_made_it_said_of_the_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let none = json!({"Ok": {"HereMark": null}});
    assert_eq!(asked(&machine), none, "its maker has said none");
    said_by(
        &machine,
        "wren",
        &json!({"mark": "here", "written": 5, "heard": 6}),
    );
    assert_eq!(asked(&machine), none, "another machine's is none of it");
    let away = json!({
        "mark": "away", "written": 1_796_835_000_000_i64, "heard": 1_796_835_060_000_i64,
    });
    said_by(&machine, MAKER, &away);
    assert_eq!(
        asked(&machine),
        json!({"Ok": {"HereMark": away}}),
        "the word, when its file was written and when it was heard here"
    );
    fs::remove_file(dir.path().join("state").join("made-by")).expect("its record goes");
    assert_eq!(
        asked(&machine),
        none,
        "a node that reads no maker for itself"
    );
}

/// Tern's end of a link skiff's node dialled: what skiff says there,
/// line by line, and tern's way to say.
type TernsEnd = (
    tokio::io::Lines<BufReader<tokio::io::ReadHalf<tokio::io::DuplexStream>>>,
    tokio::io::WriteHalf<tokio::io::DuplexStream>,
);

/// Skiff's node under `dir`, told that `file` marks whether the
/// person is at its machine, once it has dialled a tern the test
/// plays and tern has said who it is and what it has.
async fn skiff_marked_by(dir: &Path, file: &Path) -> (Running, TernsEnd) {
    let socket = dir.join("skiff").join("work.sock");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let given = Given {
        here_mark: Some(file.to_owned()),
        ..given_beside(&socket, None, None)
    };
    let dials_tern = vec![Played(dialled)];
    let node = node_given(&Memory::default(), "skiff", dials_tern, &socket, given);
    let far = tokio::time::timeout(PATIENCE, dials.recv())
        .await
        .expect("skiff dials tern")
        .expect("its pipe");
    let (reading, mut writing) = tokio::io::split(far);
    let mut tern = facts::measure("tern", &facts::Sources::nowhere());
    tern.state = Readiness::Ready;
    let realm = Realm {
        name: "work".to_owned(),
        machine: "tern".to_owned(),
    };
    let opens = [
        link::Frame::Hello(realm.hello()),
        link::Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        },
        link::Frame::Machine(Box::new(tern)),
    ];
    says(&mut writing, &opens).await;
    (node, (BufReader::new(reading).lines(), writing))
}

/// What skiff says of the person each time it says its machine to
/// tern in the next `within`, in the order said: the word, or null
/// where it says none.
async fn said_of_the_person(tern: &mut TernsEnd, within: Duration) -> Vec<Value> {
    let mut said = Vec::new();
    let heard = async {
        while let Ok(Some(line)) = tern.0.next_line().await {
            let frame: Value = serde_json::from_str(&line).expect("a frame");
            if let Some(machine) = frame.get("Machine") {
                let word = machine.pointer("/here_mark/mark");
                said.push(word.cloned().unwrap_or(Value::Null));
            }
        }
    };
    // Its time ending is how it ends: the link stands.
    let _ = tokio::time::timeout(within, heard).await;
    said
}

/// Reads what skiff says to tern until it says its machine with the
/// person `word`, which it must inside `within`.
async fn says_the_person_is(tern: &mut TernsEnd, word: &str, within: Duration) {
    let said = async {
        loop {
            let line = tern.0.next_line().await.expect("skiff is read");
            let line = line.expect("skiff's link stands");
            let frame: Value = serde_json::from_str(&line).expect("a frame");
            if frame.pointer("/Machine/here_mark/mark") == Some(&json!(word)) {
                break;
            }
        }
    };
    let said = tokio::time::timeout(within, said).await;
    assert!(
        said.is_ok(),
        "skiff didn't say the person is {word} within {within:?}"
    );
}

/// A folder under `dir` holding the file the desktop marks, which
/// says `word`.
fn marked(dir: &Path, word: &str) -> PathBuf {
    let desk = dir.join("desk");
    fs::create_dir(&desk).expect("the desktop's folder");
    let file = desk.join("here-or-away");
    fs::write(&file, word).expect("the desktop writes its word");
    file
}

// The owner's seat, 10 December 2026 (d3c00ecc, eb50ded9): a link
// said its machine as it began and at each keep, a minute apart, so
// a room learnt that the person had left or come back up to a
// minute late, and its seats asked into nothing or held their asks
// that long. The node watches the file, and a change is said on
// each link it keeps as it is written.
#[tokio::test]
async fn a_change_of_the_file_is_said_on_a_link_as_it_is_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = marked(dir.path(), "here\n");
    let (_node, mut tern) = skiff_marked_by(dir.path(), &file).await;
    says_the_person_is(&mut tern, "here", PATIENCE).await;
    fs::write(&file, "away\n").expect("the person leaves");
    // Well inside the minute a keep is from the last.
    says_the_person_is(&mut tern, "away", Duration::from_secs(10)).await;
    fs::write(&file, "here\n").expect("the person is back");
    says_the_person_is(&mut tern, "here", Duration::from_secs(10)).await;
}

// A file that flaps wakes a link no oftener than once a second, and
// the word it comes to hold is always said (eb50ded9, term 1).
#[tokio::test]
async fn a_file_that_flaps_is_said_seldom_and_its_last_word_always() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = marked(dir.path(), "here\n");
    let (_node, mut tern) = skiff_marked_by(dir.path(), &file).await;
    says_the_person_is(&mut tern, "here", PATIENCE).await;
    for word in ["away", "here", "away", "here", "away"] {
        fs::write(&file, word).expect("the desktop writes its word");
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    let said = said_of_the_person(&mut tern, Duration::from_millis(3_500)).await;
    assert_eq!(
        said.last(),
        Some(&json!("away")),
        "the word the file came to hold is said: {said:?}"
    );
    assert!(
        said.len() <= 3,
        "five writes inside a quarter of a second are said in no more than three \
         words of the machine: {said:?}"
    );
}

// A file written again with the word it held says nothing on a
// link: nothing of the machine is rewritten where it is heard, and
// the next keep says when it was last heard (eb50ded9, term 3).
#[tokio::test]
async fn a_file_written_again_with_the_word_it_held_says_nothing_on_a_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = marked(dir.path(), "here\n");
    let (_node, mut tern) = skiff_marked_by(dir.path(), &file).await;
    says_the_person_is(&mut tern, "here", PATIENCE).await;
    // Whatever the link's opening has left to say is said by now.
    let _ = said_of_the_person(&mut tern, Duration::from_millis(500)).await;
    for _ in 0..3 {
        fs::write(&file, "here\n").expect("the desktop writes its word again");
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    let said = said_of_the_person(&mut tern, Duration::from_millis(2_500)).await;
    assert_eq!(
        said,
        Vec::<Value>::new(),
        "the word is the one last said, so the machine isn't said again"
    );
}
