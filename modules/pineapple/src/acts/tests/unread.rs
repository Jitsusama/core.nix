//! What a press that resumes says in the journal of a stop's record
//! that couldn't be read: no press ends it, and it may stand whatever
//! the press answers, which the answer of a press that resumed another
//! stop doesn't say. A resume or a widen pressed on the unread stop
//! itself is refused, and its answer says so by a code of its own; any
//! other verb pressed on it is refused as gone. A resume or a widen
//! whose row was read and whose own read then leaves the record
//! unread is refused the same way.

use super::*;

/// Why a folder in a record's place can't be read.
const A_FOLDER: &str = "Is a directory (os error 21)";

/// Puts a folder in a record's place among the stops of `dir`, under
/// `name`, which reads as no record and as nothing gone, and answers
/// its path.
fn unreadable(dir: &Path, name: &str) -> String {
    let folder = dir.join("stops").join(name);
    fs::create_dir_all(&folder).expect("a folder in a record's place");
    folder.display().to_string()
}

/// What a press says in the journal of `what` that went unread.
fn warned(what: &str) -> String {
    warned_it("resumes", what)
}

/// As [`warned`], of a press that `does` something else to a stop.
fn warned_it(does: &str, what: &str) -> String {
    format!(
        "<4>a stop that couldn't be read here may stand ({what}); a press {does} none it \
         can't read"
    )
}

/// The refusal of a press on the row `key`, which isn't offered.
fn not_offered(key: &str) -> Result<Value, Refused> {
    Err(Refused::new(
        "gone",
        format!("no row {key:?} is offered now"),
    ))
}

/// The refusal of a press on the row `key`, which isn't offered since
/// its stop's record couldn't be read.
fn not_read(key: &str) -> Result<Value, Refused> {
    Err(Refused::new(
        "unread",
        format!("the record of {key:?} couldn't be read, so its stop may stand"),
    ))
}

/// What a press of `verb` on the row `key` of `dir` answers, whole,
/// and what it said in the journal.
fn pressed(dir: &Path, verb: &str, key: &str) -> (Result<Value, Refused>, Vec<String>) {
    SAID.take();
    let answer = press(dir, &ask(verb, key), 20, &Words::default());
    (answer, SAID.take())
}

/// A resume someone else asked for in the thread `t` of `dir`, for
/// each of `reaches`, which offers Joel an approval.
fn asked(dir: &Path, reaches: &[&str]) {
    decision(
        dir,
        &json!({"key": "slack:C1:3.0", "thread": "t", "verdict": "resume-asked",
            "heard_at": 10, "by_joel": false, "shadow": false, "reaches": reaches}),
    );
}

#[test]
fn a_resume_pressed_beside_a_record_unread_says_one_may_stand() {
    let dir = state("unread-resume");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    stop(&dir, "s2", &["pr:example/shop#13"], false);
    let read = pressed(&dir, "resume", "pineapple:s1");
    let folder = unreadable(&dir, "folder.json");
    let beside = pressed(&dir, "resume", "pineapple:s2");
    assert_eq!(
        (read, beside),
        (
            (Ok(json!({"resumed": ["s1"]})), Vec::new()),
            (
                Ok(json!({"resumed": ["s2"]})),
                vec![warned(&format!("{folder}: {A_FOLDER}"))]
            )
        ),
        "a press that resumes with every record read says nothing more, and one \
         beside a record that couldn't be read ends its row's stop as ever, answers \
         as ever with no word more, and says once in the journal, as a warning, that \
         a stop may stand there, by its path and why"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_approval_of_many_reaches_says_a_record_unread_once() {
    let dir = state("unread-approve");
    stop(&dir, "s1", &["quest:QEST-A"], false);
    stop(&dir, "s2", &["quest:QEST-B"], false);
    asked(&dir, &["quest:QEST-A", "quest:QEST-B"]);
    let folder = unreadable(&dir, "folder.json");
    let approved = pressed(&dir, "approve", "pineapple:resume:t");
    assert_eq!(
        approved,
        (
            Ok(json!({"resumed": ["s1", "s2"]})),
            vec![warned(&format!("{folder}: {A_FOLDER}"))]
        ),
        "an approval reads the stops once for each reach it resumes, and says what \
         those reads left unread once, not once a reach"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_approval_whose_later_reach_fails_names_what_the_reaches_before_it_ended() {
    let dir = state("unread-approve-part");
    stop(&dir, "s1", &["quest:QEST-A"], false);
    stop(&dir, "s2", &["quest:QEST-B"], false);
    asked(&dir, &["quest:QEST-A", "quest:QEST-B"]);
    fs::create_dir(dir.join("stops/s2.new")).expect("a folder in the second record's way");
    let (answer, said) = pressed(&dir, "approve", "pineapple:resume:t");
    let why = answer.expect_err("the second reach can't place its record");
    assert!(
        why.code == "failed"
            && why
                .message
                .ends_with("; the reaches before it ended, and left so: s1")
            && !record_of(&dir, "s1")["resumed"].is_null()
            && record_of(&dir, "s2")["resumed"].is_null()
            && !dir.join("acted.jsonl").exists()
            && said.is_empty(),
        "an approval whose second reach fails is answered why and, after it, the stop \
         its first reach ended, which stays ended; the press is kept as no act, so \
         nothing else would name that stop: {why:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn what_went_unread_is_said_once_of_the_first_read_to_leave_something() {
    let dir = state("unread-later");
    let stops = dir.join("stops");
    let read = || resume::Resumed {
        ended: Vec::new(),
        unkept: None,
        unread: resume::read(&stops).1,
    };
    SAID.take();
    let mut told = false;
    ended(&stops, read(), &mut told);
    let clean = (told, SAID.take());
    let folder = unreadable(&dir, "folder.json");
    ended(&stops, read(), &mut told);
    unreadable(&dir, "ahead.json");
    ended(&stops, read(), &mut told);
    assert_eq!(
        (clean, told, SAID.take()),
        (
            (false, Vec::new()),
            true,
            vec![warned(&format!("{folder}: {A_FOLDER}"))]
        ),
        "a read that read every record says nothing and leaves a later one of the \
         same press to say what it left unread; that is then said once, of the first \
         read to leave something, whatever a read after it leaves unread first"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_name_among_the_stops_writes_no_journal_line_of_its_own_at_a_press() {
    let dir = state("unread-named");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    unreadable(&dir, "a\n<0>b.json");
    let (_, said) = pressed(&dir, "resume", "pineapple:s1");
    assert_eq!(
        said,
        [warned(&format!(
            "{}/a <0>b.json: {A_FOLDER}",
            dir.join("stops").display()
        ))],
        "a record unread under a name that breaks its line is said on the press's \
         one line, the break made a blank, so what follows it starts no line of its \
         own at a level of its choosing"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_that_couldnt_be_kept_is_said_ahead_of_what_went_unread() {
    let dir = state("unread-unkept");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    let folder = unreadable(&dir, "folder.json");
    fs::create_dir_all(dir.join("resumes.jsonl")).expect("a folder where the resumes go");
    let (answer, said) = pressed(&dir, "resume", "pineapple:s1");
    let unkept = format!(
        "<3>couldn't keep a resume in {}, so a stop said before it and heard late stands: ",
        dir.join("resumes.jsonl").display()
    );
    assert!(
        answer == Ok(json!({"resumed": ["s1"]}))
            && said.len() == 2
            && said[0].starts_with(&unkept)
            && said[1] == warned(&format!("{folder}: {A_FOLDER}")),
        "a press whose resume couldn't be kept still ends its row's stop, and says \
         so in the journal as an error, ahead of its warning of what went unread: \
         {answer:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// A state named `name` where a resume of everything was asked for in
/// the thread `t`, which offers Joel an approval, and whose stops'
/// folder gives no listing at all, a file standing in its place;
/// beside it, what the journal says of that folder.
fn unlisted(name: &str) -> (PathBuf, String) {
    let dir = state(name);
    asked(&dir, &["everything"]);
    fs::remove_dir(dir.join("stops")).expect("the stops' folder taken away");
    fs::write(dir.join("stops"), "").expect("a file where the stops are kept");
    let folder = format!(
        "{}: Not a directory (os error 20)",
        dir.join("stops").display()
    );
    (dir, folder)
}

#[test]
fn an_approval_beside_stops_that_couldnt_be_listed_at_all_says_a_stop_may_stand() {
    let (dir, folder) = unlisted("unread-folder-approved");
    assert_eq!(
        pressed(&dir, "approve", "pineapple:resume:t"),
        (Ok(json!({"resumed": []})), vec![warned(&folder)]),
        "an approval is offered whatever the stops' folder does, so where that \
         couldn't be listed it resumes none and its journal says a stop may stand \
         there, by the folder's path and why"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_or_a_widen_beside_stops_that_couldnt_be_listed_at_all_says_a_stop_may_stand() {
    let (dir, folder) = unlisted("unread-folder");
    let presses = [
        ("resume", "pineapple:s1", Some("resumes")),
        ("widen", "pineapple:s1", Some("widens")),
        ("resume", "pineapple:nothing", Some("resumes")),
        ("dismiss", "pineapple:s1", None),
        ("approve", "pineapple:s1", None),
        ("stop", "pineapple:s1", None),
        ("resume", "pineapples1", None),
        ("resume", "s1", None),
    ];
    for (verb, key, does) in presses {
        let meant = match does {
            Some(does) => (not_read(key), vec![warned_it(does, &folder)]),
            None => (not_offered(key), Vec::new()),
        };
        assert_eq!(
            pressed(&dir, verb, key),
            meant,
            "a resume or a widen pressed on any key of a stop's shape, one no stop \
             was ever kept by among them, then finds no row and is refused as \
             unread, by a message naming the row alone, with the journal warned of \
             the folder, since any stop's record may be in a folder that gave no \
             listing at all; every other verb, and a key of no stop's shape, is \
             refused as gone and warns of nothing: {verb} on {key}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_or_a_widen_whose_own_listing_gave_none_is_refused_as_unread_of_the_folder() {
    let (dir, folder) = unlisted("unread-folder-own");
    let stops = dir.join("stops");
    SAID.take();
    let resumed = resume_row(&stops, "pineapple:s1", "s1", 20);
    let warned_resume = SAID.take();
    let widened = widen(&stops, "pineapple:s1", "s1", 20).map(|()| Value::Null);
    assert_eq!(
        (resumed, warned_resume, widened, SAID.take()),
        (
            not_read("pineapple:s1"),
            vec![warned(&folder)],
            not_read("pineapple:s1"),
            vec![warned_it("widens", &folder)],
        ),
        "a resume or a widen whose row was read, and whose own listing of the stops \
         then gave none at all, is refused as unread, the journal warned of the \
         folder by its path: its stop's record may be in what didn't list"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_widen_whose_own_read_leaves_its_record_unread_isnt_told_the_stop_no_longer_stands() {
    let dir = state("unread-widen-late");
    let stops = dir.join("stops");
    // Its row was made of a record that read. By the widen's own read
    // a folder is in that record's place, and nothing in another's.
    let folder = unreadable(&dir, "s1.json");
    SAID.take();
    let late = widen(&stops, "pineapple:s1", "s1", 20).map(|()| Value::Null);
    let warned = SAID.take();
    let gone = widen(&stops, "pineapple:s2", "s2", 20);
    assert_eq!(
        (late, warned, gone, SAID.take()),
        (
            not_read("pineapple:s1"),
            vec![warned_it("widens", &format!("{folder}: {A_FOLDER}"))],
            Err(Refused::new("failed", "that stop no longer stands")),
            Vec::new()
        ),
        "a widen whose own read of the stops leaves its stop's record unread is \
         refused as unread, with the journal warned that the stop may stand, and not \
         told the stop no longer stands, which is said only of one whose record the \
         read found gone"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_whose_own_read_leaves_its_record_unread_isnt_answered_as_done() {
    let dir = state("unread-resume-late");
    let stops = dir.join("stops");
    // Its row was made of a record that read. By the resume's own
    // read a folder is in that record's place, and in another's that
    // a listing gives ahead of it.
    let ahead = unreadable(&dir, "ahead.json");
    let own = unreadable(&dir, "s1.json");
    SAID.take();
    let late = resume_row(&stops, "pineapple:s1", "s1", 20);
    let warned_late = SAID.take();
    let gone = resume_row(&stops, "pineapple:s2", "s2", 20);
    assert_eq!(
        (late, warned_late, gone, SAID.take()),
        (
            not_read("pineapple:s1"),
            vec![warned(&format!("{own}: {A_FOLDER}"))],
            Ok(json!({"resumed": []})),
            vec![warned(&format!("{ahead}: {A_FOLDER}"))],
        ),
        "a resume whose own read of the stops leaves its stop's record unread is \
         refused as unread, the journal warned of that record by its own path, and \
         isn't answered as a resume that ended none, which is what one whose record \
         the read found gone is answered, warned of what went unread beside it"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_refused_as_unread_is_kept_all_the_same_and_says_where_it_couldnt_be() {
    let dir = state("unread-resume-kept");
    let stops = dir.join("stops");
    let warning = warned(&format!("{}: {A_FOLDER}", unreadable(&dir, "s1.json")));
    SAID.take();
    let refused = resume_row(&stops, "pineapple:s1", "s1", 20);
    let warned_once = SAID.take();
    let resumes = dir.join("resumes.jsonl");
    let kept = fs::read_to_string(&resumes).unwrap_or_default();
    fs::remove_file(&resumes).expect("the resumes taken away");
    fs::create_dir(&resumes).expect("a folder where the resumes go");
    let unkept = resume_row(&stops, "pineapple:s1", "s1", 21);
    let said = SAID.take();
    assert!(
        refused == not_read("pineapple:s1")
            && warned_once == [warning.clone()]
            && kept.lines().count() == 1
            && kept.contains("\"scope\":\"s1\"")
            && unkept == not_read("pineapple:s1")
            && said.len() == 2
            && said[0] == warning
            && said[1].starts_with("<3>couldn't keep a resume in "),
        "a resume refused since its stop's record went unread is kept among the \
         resumes all the same, so that stop heard late is kept as resumed, and where \
         it couldn't be kept the journal says so after the warning: {refused:?} \
         {warned_once:?} {kept} {unkept:?} {said:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_resume_that_ended_its_stop_isnt_refused_for_what_went_unread_under_its_ids_name() {
    let dir = state("unread-resume-ended");
    let stops = dir.join("stops");
    // The stop is kept under another name than its id gives, and a
    // folder is in the place that name gives.
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    fs::rename(stops.join("s1.json"), stops.join("other.json")).expect("kept under another");
    let own = unreadable(&dir, "s1.json");
    SAID.take();
    let ended = resume_row(&stops, "pineapple:s1", "s1", 20);
    assert_eq!(
        (ended, SAID.take()),
        (
            Ok(json!({"resumed": ["s1"]})),
            vec![warned(&format!("{own}: {A_FOLDER}"))]
        ),
        "a resume that ended its row's stop is answered as done, whatever went unread \
         under the name its id gives, of which the journal is warned as of any \
         record unread beside a stop resumed"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_press_on_a_row_gone_is_unread_and_warns_only_where_its_own_record_went_unread() {
    let dir = state("unread-gone");
    stop(&dir, "s1", &["pr:example/shop#12"], false);
    stop(&dir, "s3", &["pr:example/shop#13"], true);
    let resumed = json!({"id": "s2", "shadow": false, "reaches": ["everything"],
        "heard_at": 1, "resumed": {"at": 5, "by": "joel"}});
    fs::write(dir.join("stops/s2.json"), resumed.to_string()).expect("a stop resumed");
    unreadable(&dir, "ahead.json");
    fs::remove_file(dir.join("stops/s1.json")).expect("the record taken away");
    let own = format!("{}: {A_FOLDER}", unreadable(&dir, "s1.json"));
    // A reader's stop, whose id isn't the name its record is kept under.
    let heard = format!("{}: {A_FOLDER}", unreadable(&dir, "slack-C1-2.0.json"));
    let presses = [
        ("resume", "pineapple:s1", Some(warned(&own))),
        ("widen", "pineapple:s1", Some(warned_it("widens", &own))),
        ("resume", "pineapple:slack:C1:2.0", Some(warned(&heard))),
        ("dismiss", "pineapple:s1", None),
        ("approve", "pineapple:s1", None),
        ("stop", "pineapple:s1", None),
        ("resume", "pineapple:s2", None),
        ("resume", "pineapple:s3", None),
        ("resume", "pineapple:s9", None),
        ("resume", "pineapple:s1x", None),
        ("resume", "pineapple:s", None),
        ("resume", "pineapples1", None),
        ("resume", "s1", None),
    ];
    for (verb, key, warning) in presses {
        let refusal = if warning.is_some() {
            not_read(key)
        } else {
            not_offered(key)
        };
        assert_eq!(
            pressed(&dir, verb, key),
            (refusal, warning.into_iter().collect()),
            "a resume or a widen pressed on a stop whose record has stopped reading, \
             which is why it has no row, is refused as unread, by a message naming \
             the row alone, and warns the journal that the stop may stand, by that \
             record's path, under the name its id is kept by, and not the one unread \
             first; every other verb is refused as gone and warns of nothing, as is \
             a resume on a stop already resumed, one in shadow, one no record is \
             of, one whose id only starts as an unread record's name does or that \
             such a name only starts with, or a key of no stop, each beside those \
             records unread: {verb} on {key}"
        );
    }
    assert!(
        !dir.join("acted.jsonl").exists(),
        "no press refused as gone or as unread is kept as pressed"
    );
    let _ = fs::remove_dir_all(&dir);
}
