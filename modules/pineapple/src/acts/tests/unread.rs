//! What a press that resumes says in the journal of a stop's record
//! that couldn't be read: no press ends it, and it may stand whatever
//! the press answers, which the answer alone doesn't say.

use super::*;

/// Puts a folder in a record's place among the stops of `dir`, which
/// reads as no record and as nothing gone, and answers what a press
/// says of it.
fn unread(dir: &Path) -> String {
    let folder = dir.join("stops").join("folder.json");
    fs::create_dir_all(&folder).expect("a folder in a record's place");
    format!(
        "<4>a stop that couldn't be read here may stand ({}: Is a directory (os error 21)); \
         a press resumes none it can't read",
        folder.display()
    )
}

/// What a press of `verb` on the row `key` of `dir` answers that it
/// resumed, and what it said in the journal.
fn resumed_by(dir: &Path, verb: &str, key: &str) -> (Value, Vec<String>) {
    SAID.take();
    let answer = press(dir, &ask(verb, key), 20, &Words::default()).expect("the press is taken");
    (answer["resumed"].clone(), SAID.take())
}

#[test]
fn a_resume_pressed_beside_a_record_unread_says_one_may_stand() {
    let dir = state("unread-resume");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    stop(&dir, "s2", &["pr:example/shop#13"], false);
    let read = resumed_by(&dir, "resume", "pineapple:s1");
    let may_stand = unread(&dir);
    let beside = resumed_by(&dir, "resume", "pineapple:s2");
    assert_eq!(
        (read, beside),
        (
            (json!(["s1"]), Vec::new()),
            (json!(["s2"]), vec![may_stand])
        ),
        "a press that resumes with every record read says nothing more, and one \
         beside a record that couldn't be read ends its row's stop as ever and says \
         once in the journal, as a warning, that a stop may stand there, by its path \
         and why"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_approval_of_many_reaches_says_a_record_unread_once() {
    let dir = state("unread-approve");
    stop(&dir, "s1", &["quest:QEST-A"], false);
    stop(&dir, "s2", &["quest:QEST-B"], false);
    decision(
        &dir,
        &json!({"key": "slack:C1:3.0", "thread": "t", "verdict": "resume-asked",
            "heard_at": 10, "by_joel": false, "shadow": false,
            "reaches": ["quest:QEST-A", "quest:QEST-B"]}),
    );
    let may_stand = unread(&dir);
    let approved = resumed_by(&dir, "approve", "pineapple:resume:t");
    assert_eq!(
        approved,
        (json!(["s1", "s2"]), vec![may_stand]),
        "an approval reads the stops once for each reach it resumes, and says what \
         those reads left unread once, not once a reach"
    );
    let _ = fs::remove_dir_all(&dir);
}
