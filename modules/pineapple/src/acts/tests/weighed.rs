//! A stop Joel pressed is weighed by his press where a resume of his is
//! weighed once it stands (`as_joel` in src/resume.rs): what a press
//! writes is what that weighing reads, as is what a widening writes.

use super::*;

/// Has the joke's saying waved through live, said forty seconds in on
/// its platform's clock, and Joel press it to a stop sixty seconds in.
fn pressed(name: &str) -> PathBuf {
    let dir = state(name);
    let said = json!({"key": "slack:C1:2.0", "thread": "slack:C1:1.0",
        "verdict": "waved:joke", "said_at": "40.000000", "heard_at": 41_000,
        "by_joel": false, "shadow": false,
        "text": "pineapple override jk", "author": "U0OTHER001",
        "link": "https://example.slack.com/archives/C1/p2",
        "reaches": [], "would_reach": ["pr:example/shop#12"], "would_fall_back": false});
    decision(&dir, &said);
    press(&dir, &ask("stop", JOKE), 60_000, &Words::default()).expect("stops");
    dir
}

#[test]
fn a_stop_joel_pressed_is_weighed_by_his_press_against_a_resume_of_his() {
    for (name, resume, stands) in [
        ("weighed-before-press", 50_000_000, true),
        ("weighed-after-press", 70_000_000, false),
    ] {
        let dir = pressed(name);
        let ended = resume::as_joel(&dir.join("stops"), "all", 80_000, resume, false)
            .expect("the resume is weighed")
            .ended;
        let made = record_of(&dir, "slack-C1-2.0");
        assert_eq!(
            (
                &made["said_at"],
                &made["heard_at"],
                ended.is_empty(),
                made["resumed"].is_null()
            ),
            (&json!("40.000000"), &json!(60_000), stands, stands),
            "a press keeps when its saying was said beside when it was pressed, and a \
             resume of Joel's said after that saying leaves the stop standing where it \
             was said before the press and ends it where it was said after: {name} \
             {ended:?} {made}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

/// Whether a resume of Joel's said at `said`, in microseconds, leaves
/// the stop `id` of `dir` standing.
fn outlasts(dir: &Path, id: &str, said: u128) -> bool {
    let ends = resume::as_joel(&dir.join("stops"), "all", 80_000, said, false)
        .expect("the resume is weighed");
    ends.ended.is_empty() && record_of(dir, id)["resumed"].is_null()
}

#[test]
fn each_later_press_moves_the_stops_mark_holding_the_folder_and_outlasts_a_resume_between() {
    let dir = pressed("weighed-pressed-thrice");
    let again = |now: u64| {
        fs::remove_file(dir.join("acted.jsonl")).expect("the press before is forgotten");
        placed::held(|| press(&dir, &ask("stop", JOKE), now, &Words::default()))
    };
    let (second, held) = again(90_000);
    let marked = record_of(&dir, "slack-C1-2.0");
    assert!(
        second.is_ok()
            && held == [true, true]
            && (&marked["heard_at"], &marked["pressed"])
                == (&json!(60_000), &json!({"at": 90_000, "by": BY})),
        "a press on a saying whose stop Joel's press made stands marks that stop as \
         pressed then, holding the folder at the mark's sync and at its folder's: \
         {second:?} {held:?} {marked}"
    );
    let (third, held) = again(120_000);
    let marked = record_of(&dir, "slack-C1-2.0");
    assert!(
        third.is_ok()
            && held == [true, true]
            && marked["pressed"] == json!({"at": 120_000, "by": BY})
            && outlasts(&dir, "slack-C1-2.0", 100_000_000)
            && !outlasts(&dir, "slack-C1-2.0", 130_000_000),
        "a press after that moves the mark to its own time, held the same way, so a \
         resume said between the two leaves the stop and one said after both ends \
         it: {third:?} {held:?} {marked}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// Keeps in `dir` a live stop said forty seconds in, which a resume of
/// Joel's said fifty seconds in would end as it stands, answering its
/// record.
fn kept(dir: &Path) -> Value {
    let said = json!({"id": "s1", "shadow": false, "reaches": ["pr:example/shop#12"],
        "said_at": "40.000000", "heard_at": 41_000, "fell_back": false, "by_joel": false,
        "resumed": null});
    fs::write(dir.join("stops/s1.json"), said.to_string()).expect("a stop is written");
    said
}

#[test]
fn a_press_whose_mark_cant_be_written_answers_all_the_same_and_says_the_stop_is_unmarked() {
    let dir = state("weighed-unmarked");
    let said = kept(&dir);
    let stops = dir.join("stops");
    // A folder where the marked record would be written first.
    fs::create_dir(stops.join("s1.new")).expect("a folder in a record's way");
    let (stands, told) = stood(&stops, "s1", &json!({"id": "s1", "heard_at": 60_000}));
    fs::remove_dir(stops.join("s1.new")).expect("the folder is taken out of the way");
    assert!(
        stands.is_ok()
            && told.len() == 1
            && told[0].starts_with("<4>couldn't mark the stop of s1 as pressed where it stands")
            && record_of(&dir, "s1") == said
            && !outlasts(&dir, "s1", 50_000_000),
        "a mark that can't be written fails no press and is said, the stop standing \
         as it did, for a resume said before the press to end: {stands:?} {told:?}"
    );
}

#[test]
fn a_live_stop_joel_pressed_or_widened_where_it_stood_outlasts_his_resume_said_before() {
    let dir = state("weighed-untouched");
    kept(&dir);
    assert!(
        !outlasts(&dir, "s1", 50_000_000),
        "a stop said before the resume, neither pressed nor widened, is ended by it"
    );
    let dir = state("weighed-pressed-where-it-stood");
    kept(&dir);
    stand(
        &dir.join("stops"),
        "s1",
        &json!({"id": "s1", "heard_at": 60_000}),
    )
    .expect("pressed");
    let made = record_of(&dir, "s1");
    assert!(
        made["pressed"] == json!({"at": 60_000, "by": BY})
            && outlasts(&dir, "s1", 50_000_000)
            && !outlasts(&dir, "s1", 70_000_000),
        "a press that found the stop standing marks when it was, so a resume said \
         before the press leaves the stop and one said after ends it: {made}"
    );
    let dir = state("weighed-widened");
    kept(&dir);
    widen(&dir.join("stops"), "pineapple:s1", "s1", 60_000).expect("widened");
    assert!(
        outlasts(&dir, "s1", 50_000_000) && !outlasts(&dir, "s1", 70_000_000),
        "a widening keeps when it was, so a resume said before it leaves the stop \
         and one said after ends it: {}",
        record_of(&dir, "s1")
    );
}
