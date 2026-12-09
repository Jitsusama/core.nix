//! A stop Joel pressed is weighed by his press where a resume of his is
//! weighed once it stands (`as_joel` in src/resume.rs): what a press
//! writes is what that weighing reads.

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
            .expect("the resume is weighed");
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
