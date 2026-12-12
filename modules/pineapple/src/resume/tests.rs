//! Which stops stand, which a scope reaches, and what a resume marks
//! and keeps of itself, each read from a stops' folder of the case's own.

use super::*;
use crate::record;

mod told;

/// A stops folder of its own, in a state folder of its own, as the
/// resumes are kept beside it.
fn folder(name: &str, records: &[Value]) -> PathBuf {
    let state =
        std::env::temp_dir().join(format!("pineapple-resume-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&state);
    let dir = state.join("stops");
    fs::create_dir_all(&dir).expect("a scratch folder is made");
    for (at, record) in records.iter().enumerate() {
        fs::write(dir.join(format!("{at}.json")), record.to_string()).expect("a record is written");
    }
    dir
}

fn stop(id: &str, reaches: &[&str]) -> Value {
    json!({ "id": id, "shadow": true, "reaches": reaches, "resumed": null })
}

/// What `unread` says went unread of the record kept under `stem`.
fn missed(unread: &Unread, stem: &str) -> String {
    match unread.of(stem) {
        Some(Missed::Record(why)) => format!("its record: {why}"),
        Some(Missed::Folder(why)) => format!("its folder: {why}"),
        None => "nothing".to_owned(),
    }
}

#[test]
fn a_resume_that_fails_part_way_names_what_it_ended_before_it_failed() {
    let stops = [
        stop("first", &["everything"]),
        stop("second", &["everything"]),
    ];
    let resumed = |dir: &Path, file: &str| {
        let kept = fs::read_to_string(dir.join(file)).expect("the record reads");
        serde_json::from_str::<Value>(&kept).expect("the record parses")["resumed"]["at"] == 7
    };
    let part = folder("part-way", &stops);
    fs::create_dir(part.join("1.new")).expect("a folder in the second record's way");
    let why = resume(&part, "all", 7, "joel")
        .expect_err("the second can't be placed")
        .to_string();
    assert!(
        why.ends_with("; ended before that and left so: first")
            && resumed(&part, "0.json")
            && !resumed(&part, "1.json"),
        "a resume that ended one stop and couldn't end the next says why and, after \
         it, the stop it ended, which stays ended: {why}"
    );
    let none = folder("part-way-none", &stops);
    fs::create_dir(none.join("0.new")).expect("a folder in the first record's way");
    let why = resume(&none, "all", 7, "joel")
        .expect_err("the first can't be placed")
        .to_string();
    assert!(
        !why.contains("ended before that") && !resumed(&none, "0.json"),
        "and one that failed at its first names none: {why}"
    );
    // A folder put in the second record's place once the resume has
    // listed it, so it is the read of it again that fails.
    let read = folder("part-way-read", &stops);
    let done = std::cell::Cell::new(false);
    let why = resume_only(&read, "all", 7, "joel", |record| {
        if record["id"] == "second" && !done.replace(true) {
            fs::remove_file(read.join("1.json")).expect("the second is taken away");
            fs::create_dir(read.join("1.json")).expect("a folder in its place");
        }
        true
    })
    .expect_err("the second can't be read again")
    .to_string();
    assert!(
        why.ends_with("; ended before that and left so: first") && resumed(&read, "0.json"),
        "and one whose read of a record again failed names what it ended as well: {why}"
    );
}

#[test]
fn a_resume_that_failed_is_told_with_the_stops_it_ended_after_its_cause_cut_short() {
    let ids: Vec<String> = (10..22)
        .map(|at| format!("slack:C0ONE00001:17000000{at}.000100"))
        .collect();
    let cause = io::Error::other(format!("a\n<0>b {}", "x".repeat(600)));
    let whole = after(cause, &ids);
    let names = format!("; ended before that and left so: {}", ids.join(", "));
    let line = told(&Err(whole), "all", false, "there");
    assert!(
        line.starts_with("<3>couldn't resume what Joel named (all): there: a <0>b xxx")
            && line.ends_with(&format!(
                "{} ... {}{names}",
                "x".repeat(10),
                "x".repeat(100)
            ))
            && !line.contains('\n'),
        "a journal line cuts a long cause as any is cut, on one line, and names after \
         it the stops the resume ended before it failed, none cut with the cause: \
         {line}"
    );
    let many: Vec<String> = (0..41).map(|nth| format!("s{nth}")).collect();
    let line = told(
        &Err(after(io::Error::other("why"), &many)),
        "all",
        false,
        "there",
    );
    assert!(
        line.ends_with(&format!(
            ": why; ended before that and left so: {} and 1 more",
            many[..40].join(", ")
        )),
        "past as many as a line names, the rest it ended are counted, as stops are \
         named wherever a line names them: {line}"
    );
}

#[test]
fn a_listing_cut_short_leaves_unread_only_the_records_it_didnt_reach() {
    let resumed = json!({ "id": "over", "resumed": { "at": 1, "by": "joel" } });
    let dir = folder("cut-short", &[stop("stands", &["everything"]), resumed]);
    fs::write(dir.join("torn.json"), "{\"id\": \"torn\", \"resu").expect("one torn");
    fs::write(dir.join("no-text.json"), [0xff, 0xfe, 0x00]).expect("one of no text");
    fs::write(dir.join("list.json"), "[]").expect("JSON that is no record");
    std::os::unix::fs::symlink("nowhere", dir.join("dangling.json")).expect("a link");
    fs::create_dir(dir.join("folder.json")).expect("a folder in a record's place");
    let (standing, unread) = read(&dir);
    let stood: Vec<&str> = standing.iter().map(|stop| stop.id.as_str()).collect();
    let whole = ["0", "1", "torn", "no-text", "list", "dangling", "unreached"]
        .map(|stem| missed(&unread, stem));
    assert!(
        stood == ["stands"]
            && whole.iter().all(|missed| missed == "nothing")
            && missed(&unread, "folder").starts_with("its record: "),
        "a folder listed whole leaves unread only what is there and can't be read, \
         here a folder in a record's place: {stood:?} {whole:?} {unread:?}"
    );
    fs::create_dir(dir.join("zz.json")).expect("another folder in a record's place");
    let first = read(&dir)
        .1
        .first()
        .map(|(stem, _)| stem.map(str::to_owned));
    assert_eq!(
        first,
        Some(Some("folder".to_owned())),
        "of two records unread, the first by name is what went unread first"
    );
    fs::remove_dir(dir.join("zz.json")).expect("it is taken away");
    // A listing that fails part way, as no folder here can be made
    // to: each entry it gave but a stop's that stands, and its error.
    let unreached = stop("unreached", &["everything"]).to_string();
    fs::write(dir.join("unreached.json"), unreached).expect("one not reached");
    let cut = fs::read_dir(&dir)
        .expect("the folder lists")
        .map(|entry| entry.map(|entry| entry.path()))
        .filter(|entry| {
            !entry
                .as_ref()
                .is_ok_and(|file| file.ends_with("unreached.json"))
        })
        .chain([Err(io::Error::other("the listing was cut short"))]);
    let (standing, unread) = listed(cut);
    let stood: Vec<&str> = standing.iter().map(|stop| stop.id.as_str()).collect();
    let reached =
        ["0", "1", "torn", "no-text", "list", "dangling"].map(|stem| missed(&unread, stem));
    assert!(
        stood == ["stands"]
            && reached.iter().all(|missed| missed == "nothing")
            && missed(&unread, "folder").starts_with("its record: ")
            && missed(&unread, "unreached") == "its folder: the listing was cut short",
        "each record the listing reached was read, standing, resumed, torn, no text, \
         no object or a link to nothing, and isn't unread for what the listing missed; one it \
         didn't reach is, for the folder's reason: {reached:?} {unread:?}"
    );
    let first = unread.first().map(|(stem, why)| (stem, why.to_string()));
    assert_eq!(
        first,
        Some((None, "the listing was cut short".to_owned())),
        "and what went unread first is then the folder, ahead of a record in it"
    );
    let _ = fs::remove_dir_all(dir.parent().expect("its state folder"));
}

#[test]
fn json_that_is_no_record_stands_for_no_stop_and_no_resume_says_it_ended_one() {
    let dir = folder("no-object", &[stop("stands", &["everything"])]);
    let others = [
        ("list", "[]"),
        ("number", "1"),
        ("null", "null"),
        ("text", "\"a\""),
    ];
    for (stem, kept) in others {
        fs::write(dir.join(format!("{stem}.json")), kept).expect("JSON that is no record");
    }
    let (standing, unread) = read(&dir);
    let stood: Vec<&str> = standing.iter().map(|stop| stop.id.as_str()).collect();
    let whole = others.map(|(stem, _)| missed(&unread, stem));
    assert!(
        stood == ["stands"] && whole.iter().all(|missed| missed == "nothing"),
        "a file that is JSON and no object was read and is no record, as one torn \
         is: it stands for no stop under its file's name, and nothing of it went \
         unread: {stood:?} {whole:?}"
    );
    let all = resume(&dir, "all", 1, "joel").expect("resumes");
    assert_eq!(
        (all.ended, others.map(|(stem, _)| kept_at(&dir, stem))),
        (
            vec!["stands".to_owned()],
            others.map(|(_, kept)| kept.to_owned())
        ),
        "a resume of everything ends the stop that stands and says nothing of the \
         rest, each left as it is"
    );
    // A record that reads so only once the resume holds the folder,
    // written over between its listing and that read. One listed that
    // gives no time it was heard, as `stop` writes it and a hand
    // might, is told from what is there now by that being no object
    // alone; one that gives it, by the time as well.
    let mut heard = stop("stands", &["everything"]);
    heard["heard_at"] = json!(1);
    let listed = [
        ("no-object-since", stop("stands", &["everything"])),
        ("no-object-since-heard", heard),
    ];
    for (name, record) in listed {
        let dir = folder(name, &[record, stop("after", &["everything"])]);
        let spoilt = std::cell::Cell::new(false);
        let resumed = resume_only(&dir, "all", 1, "joel", |_| {
            if !spoilt.replace(true) {
                fs::write(dir.join("0.json"), "[]").expect("JSON that is no record");
            }
            true
        })
        .expect("resumes");
        assert_eq!(
            (resumed, kept_at(&dir, "0")),
            (vec!["after".to_owned()], "[]".to_owned()),
            "{name}: a stop listed, whose record is JSON and no object by the time \
             the resume holds the folder, isn't said to be ended: nothing of it was \
             marked resumed, what is there is left as it is, and the resume goes on \
             to end the stop after it"
        );
    }
}

/// What is kept in `dir` under the file name `stem`, as it is written.
fn kept_at(dir: &Path, stem: &str) -> String {
    fs::read_to_string(dir.join(format!("{stem}.json"))).expect("it is kept")
}

#[test]
fn a_scope_resumes_what_it_names_and_leaves_the_rest() {
    let dir = folder(
        "names",
        &[
            stop("slack:C1:1.0", &["pr:example/shop#12"]),
            stop("slack:C1:2.0", &["quest:QEST-A"]),
        ],
    );
    let resumed = resume(&dir, "PR:example/shop#12", 7, "joel")
        .expect("resumes")
        .ended;
    assert_eq!(resumed, ["slack:C1:1.0"], "only the stop its reach names");
    let left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    assert_eq!(left, ["slack:C1:2.0"], "the other still stands");
    let record: Value =
        serde_json::from_str(&fs::read_to_string(dir.join("0.json")).expect("kept")).expect("json");
    assert_eq!(
        record["resumed"],
        json!({ "at": 7, "by": "joel" }),
        "marked, not removed"
    );
}

#[test]
fn a_resume_only_ends_the_stops_its_caller_picks() {
    let mut live = stop("live", &["pr:example/shop#12"]);
    live["shadow"] = json!(false);
    let dir = folder("only", &[stop("shadow", &["pr:example/shop#12"]), live]);
    let resumed = resume_only(&dir, "pr:example/shop#12", 1, "joel", |record| {
        record["shadow"] != false
    })
    .expect("resumes");
    assert_eq!(resumed, ["shadow"], "only the shadow stop is ended");
    let left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    assert_eq!(left, ["live"], "the live stop still stands");
}

#[test]
fn a_scoped_resume_leaves_a_stop_widened_past_its_scope_since_it_was_listed() {
    let scope = "pr:example/shop#12";
    let dir = folder("widened-since", &[stop("narrow", &[scope])]);
    let widened = std::cell::Cell::new(false);
    let resumed = resume_only(&dir, scope, 1, "joel", |record| {
        // Joel's press widens it once it is listed, before it is read
        // again with the folder held.
        if !widened.replace(true) {
            let mut wide = record.clone();
            wide["reaches"] = json!(["everything"]);
            fs::write(dir.join("0.json"), wide.to_string()).expect("widened");
        }
        true
    })
    .expect("resumes");
    let left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    assert!(
        resumed.is_empty() && left == ["narrow"],
        "a stop widened to everything since it was listed is one the scope no longer \
         names, so it stands: resumed {resumed:?}, standing {left:?}"
    );
    let all = resume_only(&dir, "all", 2, "joel", |_| true).expect("resumes");
    assert_eq!(all, ["narrow"], "and a resume of everything ends it");
}

#[test]
fn joels_resume_said_before_his_press_leaves_the_stop_he_pressed_standing() {
    // A saying of ten seconds before the resume, which Joel pressed to
    // a stop at `pressed`, in milliseconds since the epoch, live as his
    // press makes it.
    let press = |id: &str, pressed: u64| {
        let mut one = stop(id, &["everything"]);
        one["shadow"] = json!(false);
        one["said_at"] = json!("1700000040.000000");
        one["heard_at"] = json!(pressed);
        one["stopped_by"] = json!("joel");
        one
    };
    let mut unpressed = press("unpressed", 1_700_000_060_000);
    unpressed["stopped_by"] = Value::Null;
    let mut untimed = press("untimed", 0);
    untimed["heard_at"] = Value::Null;
    let records = [
        press("after", 1_700_000_060_000),
        press("before", 1_700_000_045_000),
        unpressed,
        untimed,
    ];
    let dir = folder("as-joel-pressed", &records);
    let resume = 1_700_000_050_000_000;
    let ends = as_joel(&dir, "all", 1, resume, false).expect("resumes");
    let left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    assert_eq!(
        (ends.ended, left),
        (
            vec!["before".to_owned(), "unpressed".to_owned()],
            vec!["after".to_owned(), "untimed".to_owned()]
        ),
        "a stop Joel pressed after his resume was said stands, though the saying it is \
         of came before that resume, as does one whose record doesn't say when he \
         pressed it; one he pressed before it is ended, as is a stop nobody pressed, \
         said before the resume and heard after"
    );
}

#[test]
fn joels_resume_ends_a_stop_only_where_it_was_said_pressed_and_widened_before_it() {
    // Each a live stop said ten seconds before the resume and heard a
    // second on, with what `with` names set over that. The resume is
    // said 1,700,000,050 seconds in, so a time of this machine's is
    // far enough before it at 1,700,000,045,000 ms and no later.
    let made = |(id, with): &(&str, Value)| {
        let mut one = stop(id, &["everything"]);
        one["shadow"] = json!(false);
        one["said_at"] = json!("1700000040.000000");
        one["heard_at"] = json!(1_700_000_041_000_u64);
        for (field, value) in with.as_object().into_iter().flatten() {
            one[field.as_str()] = value.clone();
        }
        one
    };
    let (edge, within) = (1_700_000_045_000_u64, 1_700_000_045_001_u64);
    let cases = [
        ("a-said", json!({})),
        (
            "b-widened-before",
            json!({"widened": {"at": edge, "by": "joel"}}),
        ),
        (
            "c-widened-within",
            json!({"widened": {"at": within, "by": "joel"}}),
        ),
        ("d-widened-untimed", json!({"widened": true})),
        (
            "e-pressed-before",
            json!({"pressed": {"at": edge, "by": "joel"}}),
        ),
        (
            "f-pressed-within",
            json!({"pressed": {"at": within, "by": "joel"}}),
        ),
        ("g-pressed-untimed", json!({"pressed": {"by": "joel"}})),
        ("h-heard-before", json!({"said_at": null, "heard_at": edge})),
        (
            "i-heard-within",
            json!({"said_at": null, "heard_at": within}),
        ),
        (
            "j-stopped-before",
            json!({"stopped_by": "joel", "heard_at": edge}),
        ),
        (
            "k-stopped-within",
            json!({"stopped_by": "joel", "heard_at": within}),
        ),
        ("l-said-at-it", json!({"said_at": "1700000050.000000"})),
        ("m-said-after", json!({"said_at": "1700000050.000001"})),
        ("n-heard-after", json!({"heard_at": 1_700_000_060_000_u64})),
    ];
    let dir = folder("as-joel-each", &cases.iter().map(made).collect::<Vec<_>>());
    let ends = as_joel(&dir, "all", 1, 1_700_000_050_000_000, false).expect("resumes");
    let mut ended = ends.ended;
    let mut left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    // Each in its name's order, whatever order the folder gave them in.
    ended.sort();
    left.sort();
    assert_eq!(
        ended,
        [
            "a-said",
            "b-widened-before",
            "e-pressed-before",
            "h-heard-before",
            "j-stopped-before",
            "l-said-at-it",
            "n-heard-after"
        ],
        "a stop is ended where it was said by the resume on the platform's clock, \
         though it was heard after, and where each time this machine wrote that is \
         weighed, heard for want of a saying's time, pressed or widened, is five \
         seconds or more before the resume"
    );
    assert_eq!(
        left,
        [
            "c-widened-within",
            "d-widened-untimed",
            "f-pressed-within",
            "g-pressed-untimed",
            "i-heard-within",
            "k-stopped-within",
            "m-said-after"
        ],
        "one said after it stands, as does one heard, pressed or widened a \
         millisecond inside those five seconds, or marked with no time that reads"
    );
}

#[test]
fn joels_resume_ends_only_stops_said_before_it_and_known_to_be() {
    let said = |id: &str, at: &str| {
        let mut one = stop(id, &["everything"]);
        one["said_at"] = json!(at);
        one
    };
    let mut heard = stop("heard", &["everything"]);
    heard["heard_at"] = json!(1_700_000_000_000_u64);
    let mut live = said("live", "1700000000.000100");
    live["shadow"] = json!(false);
    let records = [
        said("before", "1700000000.000100"),
        heard,
        said("after", "1700000099.000100"),
        stop("unknown", &["everything"]),
        live,
    ];
    let dir = folder("as-joel", &records);
    let resume = 1_700_000_050_000_000;
    assert_eq!(
        as_joel(&dir, "all", 1, resume, true)
            .expect("resumes")
            .ended,
        ["before", "heard"],
        "said or heard before it, and in shadow"
    );
    assert_eq!(
        as_joel(&dir, "all", 1, resume, false)
            .expect("resumes")
            .ended,
        ["live"],
        "a live stop too, once resumes may end one"
    );
    let left: Vec<String> = standing(&dir).into_iter().map(|stop| stop.id).collect();
    assert_eq!(left, ["after", "unknown"], "later and unknown stops stand");
}

/// A stop of Joel's reaching `reaches`, said at `said` as Slack writes
/// it, and heard at 1,700,000,100,000 ms.
fn joels(id: &str, reaches: &[&str], said: &str) -> Value {
    let mut one = stop(id, reaches);
    one["by_joel"] = json!(true);
    one["said_at"] = json!(said);
    one["heard_at"] = json!(1_700_000_100_000_u64);
    one
}

#[test]
fn a_stop_of_joels_said_before_a_resume_naming_it_and_heard_after_is_kept_resumed() {
    let dir = folder("late", &[]);
    // At 1,700,000,050,000 ms, a resume of one pull request's stops,
    // though none stood.
    let at = 1_700_000_050_000;
    assert!(
        resume(&dir, "pr:example/shop#12", at, "joel")
            .expect("resumes")
            .ended
            .is_empty(),
        "nothing stood to end"
    );
    // A line cut short inside a character after it, as a torn write
    // leaves the log, loses only itself.
    let mut torn = fs::read(resumes(&dir)).expect("the resumes kept");
    torn.extend_from_slice(b"{\"scope\":\"caf\xc3");
    fs::write(resumes(&dir), torn).expect("a torn line is left");
    let pr = ["pr:example/shop#12"];
    let before = joels("before", &pr, "1700000040.000000");
    assert_eq!(
        resumed_since(&dir, &before),
        Some(json!({ "at": at, "by": "joel" })),
        "said before the resume naming it, it's kept as that resume left it"
    );
    let cases = [
        (
            joels("after", &pr, "1700000051.000000"),
            "said after, it stands",
        ),
        (
            joels("close", &pr, "1700000046.000000"),
            "said within the clocks' skew of it, it stands",
        ),
        (
            joels("long-before", &pr, "1699998190.000000"),
            "said more than half an hour before, it stands",
        ),
        (
            joels("elsewhere", &["quest:QEST-A"], "1700000040.000000"),
            "one the resume doesn't name stands",
        ),
    ];
    for (late, why) in &cases {
        assert_eq!(resumed_since(&dir, late), None, "{why}");
    }
    let mut others = before.clone();
    others["by_joel"] = json!(false);
    assert_eq!(
        resumed_since(&dir, &others),
        None,
        "someone else's, which he may never have seen, stands"
    );
    let mut early = before.clone();
    early["heard_at"] = json!(at - 1_000);
    assert_eq!(
        resumed_since(&dir, &early),
        None,
        "one heard before the resume's time, which is dated ahead, stands"
    );
    let mut heard = stop("heard", &pr);
    heard["by_joel"] = json!(true);
    heard["heard_at"] = json!(1_700_000_100_000_u64);
    assert_eq!(
        resumed_since(&dir, &heard),
        None,
        "one heard after the resume but saying only when it was heard stands, as \
         nothing says it was said before"
    );
    resume(&dir, "all", at + 20_000, "launcher").expect("resumes");
    assert_eq!(
        resumed_since(&dir, &cases[0].0),
        Some(json!({ "at": at + 20_000, "by": "launcher" })),
        "a later resume of everything names it too"
    );
    assert_eq!(
        resumed_since(&dir, &before),
        Some(json!({ "at": at, "by": "joel" })),
        "one both name is kept as the first left it"
    );
    assert!(
        resumes(&dir).exists() && !dir.join(RESUMES).exists(),
        "the resumes are kept beside the stops' folder, not in it"
    );
}

#[test]
fn a_resume_of_one_stop_by_its_id_leaves_a_stop_heard_late_standing() {
    let dir = folder("reached", &[stop("one", &["pr:example/shop#12"])]);
    let at = 1_700_000_050_000;
    assert_eq!(
        resume(&dir, "one", at, "joel").expect("resumes").ended,
        ["one"],
        "the stop it names"
    );
    assert_eq!(
        resumed_since(
            &dir,
            &joels("there", &["pr:example/shop#12"], "1700000040.000000")
        ),
        None,
        "one of Joel's said where it reached, before it, stands, as it would have \
         had it been heard before the press"
    );
}

#[test]
fn a_resume_that_cant_be_kept_still_ends_what_it_names() {
    let dir = folder("unkept", &[stop("one", &["everything"])]);
    fs::create_dir_all(resumes(&dir)).expect("a folder where the resumes go");
    let resumed = resume(&dir, "all", 1, "joel").expect("resumes");
    assert_eq!(resumed.ended, ["one"], "it ends what it names");
    assert!(
        resumed
            .unkept
            .as_deref()
            .is_some_and(|why| why.starts_with("couldn't keep a resume in ")),
        "and says it couldn't be kept: {resumed:?}"
    );
    assert!(standing(&dir).is_empty(), "nothing stands after");
}

#[test]
fn a_resume_answers_what_went_unread_of_the_read_its_scope_was_matched_against() {
    let dir = folder("resumed-unread", &[stop("one", &["everything"])]);
    fs::create_dir_all(dir.join("folder.json")).expect("a folder in a record's place");
    let resumed = resume(&dir, "all", 1, "joel").expect("resumes");
    let unread = resumed
        .unread
        .first()
        .map(|(record, why)| (record, why.to_string()));
    assert_eq!(
        (resumed.ended.as_slice(), unread),
        (
            ["one".to_owned()].as_slice(),
            Some((Some("folder"), "Is a directory (os error 21)".to_owned()))
        ),
        "a resume ends what it could read and answers, of the same read, the record \
         it couldn't, among which the stop meant may be"
    );
    let read = folder("resumed-read", &[stop("one", &["everything"])]);
    let resumed = resume(&read, "all", 1, "joel").expect("resumes");
    assert!(
        resumed.unread.first().is_none(),
        "and nothing where every record was read: {resumed:?}"
    );
}

#[test]
fn joels_typed_resume_is_kept_as_said_and_one_in_shadow_not_at_all() {
    let dir = folder("typed", &[]);
    let said = 1_700_000_050_000_000;
    as_joel(&dir, "all", 1, said, true).expect("resumes");
    assert!(
        !resumes(&dir).exists(),
        "a resume in shadow ends no live stop, so none is kept"
    );
    as_joel(&dir, "all", 1_700_000_099_000, said, false).expect("resumes");
    let before = joels("before", &["everything"], "1700000040.000000");
    let after = joels("after", &["everything"], "1700000060.000000");
    assert_eq!(
        resumed_since(&dir, &before),
        Some(json!({ "at": 1_700_000_050_000_u64, "by": "joel" })),
        "kept as when he said it"
    );
    assert_eq!(
        resumed_since(&dir, &after),
        None,
        "a stop said after he said resume, though before it was heard, stands"
    );
}

#[test]
fn all_resumes_every_stop_and_an_unknown_scope_none() {
    let dir = folder(
        "all",
        &[stop("a", &["everything"]), stop("b", &["realm:work"])],
    );
    assert_eq!(
        resume(&dir, "repo:example/x", 1, "joel")
            .expect("resumes")
            .ended,
        Vec::<String>::new(),
        "none named"
    );
    assert_eq!(
        resume(&dir, "all", 1, "joel").expect("resumes").ended,
        ["a", "b"],
        "every one"
    );
    assert!(standing(&dir).is_empty(), "nothing stands after");
}

#[test]
fn a_resumed_stop_clears_its_threads_reply() {
    let dir = folder(
        "cleared",
        &[
            stop("over", &["everything"]),
            stop("still", &["everything"]),
        ],
    );
    resume(&dir, "over", 1, "joel").expect("resumes");
    // A resume of the other, cut off before it took its place.
    let beside = json!({"id": "still", "resumed": {"at": 1, "by": "joel"}});
    fs::write(dir.join("still.new"), beside.to_string()).expect("a record left beside");
    let ledger = concat!(
        "{\"at\":1,\"thread\":\"t1\",\"reply\":\"what-stopped\",\"key\":\"over\"}\n",
        "{\"at\":2,\"thread\":\"t2\",\"reply\":\"what-stopped\",\"key\":\"still\"}\n",
        "{\"at\":3,\"thread\":\"t1\",\"reply\":\"joel-asked\",\"key\":\"over\"}\n",
    );
    let kept = cleared(ledger, &dir);
    let ats: Vec<u64> = record::ledger(&kept).iter().map(|one| one.at).collect();
    assert_eq!(
        ats,
        [2, 3],
        "the resumed stop's reply goes; the ask stays, and so does the reply of one \
         that stands, whatever a resume cut off left beside its record"
    );
}
