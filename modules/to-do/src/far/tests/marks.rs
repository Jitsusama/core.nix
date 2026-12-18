//! What far.rs keeps beside a to-do of his done's send, of a done
//! borne on to a saying he never pressed and of a done turned back
//! (kept/turned.rs): written with the to-do, and read back as the
//! daemon starts.

use super::kept::{KEY, book};
use super::*;

// That his done was borne on to the saying it stands on, and how its
// to-do was known done as he gave it, are kept beside the to-do, so a
// daemon started again still never says it late and still tells an ask
// that reads otherwise from the one he answered.
#[test]
fn that_a_done_was_borne_on_and_how_its_to_do_was_known_done_are_kept_beside_it() {
    let (_folder, path) = book();
    let session = far("SKIFF1", &json!([sign_in()]));
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    let done = Answered {
        id: None,
        key: KEY.to_owned(),
        of: "SKIFF1/s-SKIFF1".to_owned(),
        raised: 4,
        said: "the words he answered".to_owned(),
        at: 1_797_000_000_000,
        owed: true,
        rests: false,
        known: Some("person".to_owned()),
        borne: true,
    };
    said.answered(std::slice::from_ref(&done));
    drop(said);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let written = serde_json::from_str::<Value>(&text).unwrap_or_default();
    let kept = &written["kept"][KEY]["done"];
    assert_eq!(
        (&kept["known"], &kept["borne"]),
        (&json!("person"), &json!(true)),
        "written beside its to-do with the rest of his done: {kept}"
    );
    assert_eq!(
        Said::keeping(path).dones(),
        [done],
        "and read back as the daemon starts"
    );
}

// What a done handed over awaits its session's word under, and that a
// session turned his done back, are kept beside the to-do too, so a
// daemon started again still takes that word and still says the mark.
#[test]
fn the_name_a_done_was_sent_under_and_a_turned_back_mark_are_kept_beside_their_to_do() {
    let (_folder, path) = book();
    let session = far("SKIFF1", &json!([sign_in()]));
    let mut said = Said::keeping(path.clone());
    let _ = said.heard(&whole(&session));
    let done = Answered {
        id: Some("answer-1797000000000-1000001".to_owned()),
        key: KEY.to_owned(),
        of: "SKIFF1/s-SKIFF1".to_owned(),
        raised: 3,
        said: "the words he answered".to_owned(),
        at: 1_797_000_000_000,
        owed: false,
        rests: false,
        known: None,
        borne: false,
    };
    let mark = Turned {
        key: KEY.to_owned(),
        of: "SKIFF1/s-SKIFF1".to_owned(),
        raised: "2026-12-17T03:00:00.000Z".to_owned(),
        asked: json!({"said": "[\"Sign in\"]", "done": "person"}),
        at: 1_797_000_001_000,
        last: 1_797_000_002_000,
        why: "nothing here waits for it".to_owned(),
        times: 2,
    };
    let anothers = Turned {
        of: "YAWL02/s-YAWL02".to_owned(),
        ..mark.clone()
    };
    said.answered(std::slice::from_ref(&done));
    said.turned(&[anothers, mark.clone()]);
    drop(said);
    let written = |path: &PathBuf| {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        serde_json::from_str::<Value>(&text).unwrap_or_default()
    };
    let kept = written(&path)["kept"][KEY].clone();
    assert_eq!(
        (&kept["done"]["id"], &kept["turned"]),
        (
            &json!("answer-1797000000000-1000001"),
            &json!({"of": "SKIFF1/s-SKIFF1", "raised": "2026-12-17T03:00:00.000Z",
                "asked": {"said": "[\"Sign in\"]", "done": "person"},
                "at": 1_797_000_001_000_u64, "last": 1_797_000_002_000_u64,
                "why": "nothing here waits for it", "times": 2})
        ),
        "written beside its to-do, the mark that names the session that said it: {kept}"
    );
    let mut again = Said::keeping(path.clone());
    assert_eq!(
        (again.dones(), again.marks()),
        (vec![done], vec![mark]),
        "and both read back as the daemon starts"
    );
    again.turned(&[]);
    assert_eq!(
        (
            written(&path)["kept"][KEY].get("turned"),
            Said::keeping(path).marks()
        ),
        (None, Vec::new()),
        "the mark is kept no longer once its to-do stands turned back no more"
    );
}
