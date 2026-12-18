//! What acts.rs holds of a not-now taken back: the folder's dropped
//! from his file and a far one's from the daemon's own keeping, each
//! only by his act on that to-do; what stood under it standing again;
//! each refusal, with nothing changed; and the record of a to-do his
//! put-off stands on giving the ask that takes it back, whole.

use super::*;

/// The act that takes his not-now back.
const BACK: &str = "notNowBack";

/// What `path` holds, read as it is written.
fn kept(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// His word in the file at `path`, as the to-dos are told it.
fn filed(path: &Path) -> Settled {
    settled(&fs::read_to_string(path).unwrap()).expect("Joel's word reads")
}

/// The three to-dos' records as `acts` tells them, with his word in
/// `file`, by key.
fn told_with(acts: &Acts, file: &Settled) -> BTreeMap<String, Value> {
    let afar = afar();
    let mut told = records(
        &both(),
        &BTreeMap::new(),
        &[],
        &acts.word(file, &afar),
        None,
    );
    acts.tell(&mut told, &afar);
    let keyed = |record: Value| {
        (
            record["key"].as_str().unwrap_or_default().to_owned(),
            record,
        )
    };
    told.into_iter().map(keyed).collect()
}

#[test]
fn his_not_now_on_the_folders_to_do_leaves_his_file_and_all_else_in_it_stays() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    fs::write(
        &path,
        r#"{"done":{"Q:z":1},"notNow":{"Q:y":{"said":"[]","at":2,"raised":null}},"cleared":true}"#,
    )
    .unwrap();
    let (acts, _) = told_both(&path);
    let done = (json!(true), Value::Null);
    assert_eq!(asked(&acts, "notNow", "Q:home", None), done, "his put-off");
    assert_eq!(
        joels(&both(), &filed(&path), "to-do:Q:home")["said"],
        "not now",
        "stands on it"
    );
    assert_eq!(asked(&acts, BACK, "Q:home", None), done, "taken back");
    assert_eq!(
        kept(&path),
        json!({"done": {"Q:z": 1},
            "notNow": {"Q:y": {"said": "[]", "at": 2, "raised": null}},
            "cleared": true}),
        "his put-off on it is gone from the file, and what else he said stays"
    );
    assert!(
        !folder.path().join("settled.json.writing").exists(),
        "written beside, then renamed into place"
    );
    assert_eq!(
        joels(&both(), &filed(&path), "to-do:Q:home"),
        Value::Null,
        "so it waits as one he never answered"
    );
    let before = fs::read_to_string(&path).unwrap();
    assert_eq!(
        asked(&acts, BACK, "Q:home", None),
        (Value::Null, json!("no-not-now")),
        "asked again, there is none to take back"
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        before,
        "and the file is left as it was"
    );
}

#[test]
fn a_done_that_stood_under_his_not_now_stands_again_as_it_did() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let asks_now = said(&both()[1].item);
    let word = json!({
        "done": {"Q:home": 5},
        "doneOn": {"Q:home": {"at": 5, "said": "[\"Asked otherwise\"]", "raised": null}},
        "notNow": {"Q:home": {"said": asks_now, "at": 7, "raised": null}}});
    fs::write(&path, word.to_string()).unwrap();
    let (acts, _) = told_both(&path);
    assert_eq!(
        joels(&both(), &filed(&path), "to-do:Q:home"),
        json!({"said": "not now", "at": 7, "current": true}),
        "put off after it came back for what it asks now"
    );
    assert_eq!(
        asked(&acts, BACK, "Q:home", None),
        (json!(true), Value::Null),
        "that put-off taken back"
    );
    let stands = joels(&both(), &filed(&path), "to-do:Q:home");
    assert_eq!(
        (&stands["said"], &stands["at"], &stands["current"]),
        (&json!("done"), &json!(5), &json!(false)),
        "the done under it is his word again, and the to-do waits as it did before \
         he put it off, for what it asks otherwise: {stands}"
    );
    assert_eq!(
        kept(&path)["done"],
        json!({"Q:home": 5}),
        "and that done is kept as it was"
    );
}

#[test]
fn his_not_now_on_a_to_do_said_elsewhere_is_taken_back_by_its_own_row_alone() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, woken) = told_both(&path);
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let none = Settled::default();
    let done = (json!(true), Value::Null);
    let put_off = json!("not now");
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("no-not-now")),
        "none to take back before he gives one"
    );
    assert_eq!(asked(&acts, "notNow", "Q:far", skiffs), done, "his put-off");
    let stale = saying(SKIFF, 2).shown();
    assert_eq!(
        [
            asked(&acts, BACK, "Q:far", Some((OTHER, shown.as_str()))),
            asked(&acts, BACK, "Q:far", Some((SKIFF, stale.as_str()))),
            asked(&acts, BACK, "Q:far", Some(("", shown.as_str()))),
            asked(&acts, BACK, "Q:far", Some((SKIFF, ""))),
            asked(&acts, BACK, "Q:gone", skiffs),
        ]
        .map(|(_, code)| code),
        ["changed", "changed", "bad-ask", "bad-ask", "unknown-item"].map(Value::from),
        "refused for another session's to-do of that key, for a row that shows \
         another saying, for naming its sayer or its row in no words, and for a \
         to-do not told"
    );
    assert_eq!(
        (
            far(&acts, &none, &afar())["said"].clone(),
            woken.load(Ordering::SeqCst)
        ),
        (put_off.clone(), 1),
        "and each refusal leaves his put-off standing and wakes nothing"
    );
    assert_eq!(asked(&acts, BACK, "Q:far", skiffs), done, "taken back");
    assert_eq!(
        (
            far(&acts, &none, &afar()),
            woken.load(Ordering::SeqCst),
            path.exists()
        ),
        (Value::Null, 2, false),
        "so it waits as one he never answered, the loop is woken to tell it, and \
         no file is written"
    );
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("no-not-now")),
        "asked again, there is none to take back"
    );
    assert_eq!(
        asked(&acts, "done", "Q:far", skiffs),
        done,
        "his done on it"
    );
    assert_eq!(
        (
            asked(&acts, BACK, "Q:far", skiffs),
            far(&acts, &none, &afar())["said"].clone()
        ),
        ((Value::Null, json!("no-not-now")), json!("done")),
        "a done is no not-now: it is refused and stays his word"
    );
}

#[test]
fn his_not_now_on_a_far_to_do_not_told_now_is_kept_and_taken_back_once_it_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    asked(&acts, "notNow", "Q:far", skiffs);
    acts.tell(&mut [], &Afar::new());
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("not-told")),
        "while its to-do is not told, as while its machine is out of reach, the \
         refusal says so and not that there is no such to-do"
    );
    tell(&acts, &afar());
    assert_eq!(
        far(&acts, &Settled::default(), &afar())["said"],
        "not now",
        "his put-off was kept through it"
    );
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (json!(true), Value::Null),
        "and is taken back once the to-do is told again"
    );
}

#[test]
fn the_record_of_a_to_do_his_put_off_stands_on_gives_the_ask_that_takes_it_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, _) = told_both(&path);
    let shown = shown();
    asked(&acts, "notNow", "Q:far", Some((SKIFF, shown.as_str())));
    asked(&acts, "notNow", "Q:home", None);
    let told = told_with(&acts, &filed(&path));
    let ask = |item: &str| json!({"ask": "act", "act": BACK, "item": item});
    let mut afar = ask("Q:far");
    (afar["of"], afar["said"]) = (json!(SKIFF), json!(shown));
    assert_eq!(
        [
            &told["to-do:Q:far"]["back"],
            &told["to-do:Q:home"]["back"],
            &told["to-do:Q:lost"]["back"]
        ],
        [
            &json!({"ask": afar}),
            &json!({"ask": ask("Q:home")}),
            &Value::Null
        ],
        "a far one's names who says it and what its row shows, the folder's names \
         nobody, and one he has not put off gives none"
    );
    let given = [
        answered(&acts, &told["to-do:Q:far"]["back"]["ask"]),
        answered(&acts, &told["to-do:Q:home"]["back"]["ask"]),
    ];
    assert_eq!(
        given,
        [(); 2].map(|()| (json!(true), Value::Null)),
        "and each ask, sent as it was given, takes that put-off back"
    );
    let told = told_with(&acts, &filed(&path));
    assert_eq!(
        [&told["to-do:Q:far"]["back"], &told["to-do:Q:home"]["back"]],
        [&Value::Null; 2],
        "after which neither record gives it"
    );
}

#[test]
fn each_refusal_of_a_taking_back_says_why_and_what_mends_it() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    let shown = shown();
    let ask = |item: &str, named: Option<(&str, &str)>| {
        let mut ask = json!({"ask": "act", "act": BACK, "item": item});
        if let Some((of, said)) = named {
            (ask["of"], ask["said"]) = (json!(of), json!(said));
        }
        let answer = acts.own()(&ask).unwrap_or_default();
        answer["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let nothing = [
        ask("Q:gone", None),
        ask("Q:far", Some((SKIFF, ""))),
        ask("Q:far", Some((OTHER, &shown))),
        ask("Q:far", Some((SKIFF, &shown))),
    ];
    asked(&acts, "notNow", "Q:far", Some((SKIFF, shown.as_str())));
    acts.tell(&mut [], &Afar::new());
    assert_eq!(
        [nothing.as_slice(), &[ask("Q:far", Some((SKIFF, &shown)))]].concat(),
        [
            "no to-do Q:gone is told here now, so no not-now was taken back: where its \
             row still stands once the list is read again, press it there",
            "the act on Q:far named who says the to-do, or what its row said, in no words, \
             or named one of the two and not the other, so no not-now was taken back: no \
             press mends it, and what sent it must send both as the to-do's record gives \
             them, and neither where it gives none",
            "Q:far is no longer the to-do that was shown, so no not-now was taken back: \
             its row as it reads now shows what can be done with it",
            "no not-now of his stands on Q:far, so there was none to take back: its row \
             as it reads now shows what can be done with it",
            "Q:far is not told here now, as while its machine is out of reach, so his \
             not-now on it was not taken back and is still kept: press it again once its \
             row stands again",
        ],
        "no such to-do, an act unread, a to-do changed, no not-now of his, and one \
         kept whose to-do is not told"
    );
}
