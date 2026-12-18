//! What acts.rs holds of his clear on a to-do: kept at the act as a
//! word of its own, the folder's in his file and a far one's in a file
//! of the daemon's own, and refused where there is none; never a done;
//! taken back by an act of its own to where the to-do stood; each
//! refusal, with nothing changed; and each record giving the ask that
//! clears it, or the one that takes his clear back.

use super::*;

/// The act that clears a to-do.
const CLEAR: &str = "clear";

/// The act that takes his clear back.
const BACK: &str = "clearBack";

/// What an act that was kept is answered.
fn done() -> (Value, Value) {
    (json!(true), Value::Null)
}

/// The acts over `folder`, told the three to-dos, keeping his word in
/// `settled.json` there and his clears on far to-dos in `cleared.json`,
/// taking those kept there before; and the count of their wakes.
fn clearing(folder: &Path) -> (Arc<Acts>, Arc<AtomicUsize>) {
    let (acts, woken) = told_both(&folder.join("settled.json"));
    acts.clearing(folder.join("cleared.json"));
    (acts, woken)
}

#[test]
fn his_clear_on_the_folders_to_do_is_a_word_of_its_own_in_his_file_and_is_taken_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let asks = said(&both()[1].item);
    let put_off = json!({"Q:home": {"said": asks, "at": 2, "raised": null}});
    let before = json!({"done": {"Q:z": 1}, "notNow": put_off});
    fs::write(&path, before.to_string()).unwrap();
    let (acts, _) = told_both(&path);
    assert_eq!(asked(&acts, CLEAR, "Q:home", None), done(), "his clear");
    let file = kept(&path);
    let clear = &file["cleared"]["Q:home"];
    assert_eq!(
        (
            &file["done"],
            &file["notNow"],
            &clear["said"],
            &clear["raised"]
        ),
        (&before["done"], &put_off, &json!(asks), &Value::Null),
        "kept with what its to-do asked, beside his done and his put-off, which \
         stay as they were: it is no done of his"
    );
    let told = told_with(&acts, &filed(&path));
    let home = &told["to-do:Q:home"];
    assert_eq!(
        (
            &home["state"],
            &home["joel"]["said"],
            &home["joel"]["current"]
        ),
        (&json!("cleared"), &json!("cleared"), &json!(true)),
        "and its to-do is told cleared: neither done nor waiting"
    );
    assert_eq!(asked(&acts, BACK, "Q:home", None), done(), "taken back");
    let file = kept(&path);
    assert_eq!(
        (&file["cleared"], &file["notNow"], &file["done"]),
        (&json!({}), &put_off, &before["done"]),
        "his clear on it is gone from the file, and what else he said stays"
    );
    assert_eq!(
        joels(&both(), &filed(&path), "to-do:Q:home"),
        json!({"said": "not now", "at": 2, "current": true}),
        "so the put-off that stood under it is his word again, and its to-do is \
         back where it stood"
    );
    let left = fs::read_to_string(&path).unwrap();
    assert_eq!(
        (
            asked(&acts, BACK, "Q:home", None),
            fs::read_to_string(&path).unwrap()
        ),
        ((Value::Null, json!("no-clear")), left),
        "asked again, there is none to take back, and the file is left as it was"
    );
}

#[test]
fn his_clear_on_a_to_do_said_elsewhere_is_written_at_the_act_and_stands_through_a_start() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, woken) = clearing(folder.path());
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    assert_eq!(asked(&acts, CLEAR, "Q:far", skiffs), done(), "his clear");
    let file = kept(&folder.path().join("cleared.json"));
    let one = &file["cleared"][0];
    assert_eq!(
        (
            file["cleared"].as_array().map(Vec::len),
            [&one["key"], &one["of"], &one["said"], &one["seen"]]
        ),
        (
            Some(1),
            [
                &json!("Q:far"),
                &json!(SKIFF),
                &json!(said(&both()[0].item)),
                &json!(1)
            ]
        ),
        "written as he gave it: which to-do, whose, what it asked, and the saying \
         of it he saw"
    );
    assert_eq!(
        (
            folder.path().join("settled.json").exists(),
            woken.load(Ordering::SeqCst)
        ),
        (false, 1),
        "in no file read by key alone, and the loop is woken to tell it"
    );
    let none = Settled::default();
    assert_eq!(
        far(&acts, &none, &afar()),
        json!({"said": "cleared", "at": one["at"], "current": true}),
        "and it is told of that session's to-do"
    );
    let (again, _) = clearing(folder.path());
    assert_eq!(
        [
            far(&again, &none, &afar())["said"].clone(),
            far(&again, &none, &afar_as(saying(SKIFF, 2)))["said"].clone(),
            far(&again, &none, &afar_as(saying(OTHER, 1)))
        ],
        [json!("cleared"), json!("cleared"), Value::Null],
        "a daemon started after reads it back; said anew in the same words it \
         stays cleared; and another session's to-do of that key is none he cleared"
    );
    let reworded = in_file(
        r#"{"quest":"Q","items":[
        {"id":"far","title":"Said otherwise","ready":true,"said":2,
         "owner":{"address":"SKIFF1","session":"s-skiff"}}]}"#,
    );
    let word = again.word(&none, &afar_as(saying(SKIFF, 2)));
    let back = joels(&reworded, &word, "to-do:Q:far");
    assert_eq!(
        (&back["said"], &back["current"], &back["changed"]),
        (&json!("cleared"), &json!(false), &json!(["title"])),
        "asking otherwise, it waits on him again, saying what of its ask changed"
    );
}

#[test]
fn with_no_file_to_write_it_in_his_clear_on_a_far_to_do_is_refused_in_words() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, woken) = told_both(&path);
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    assert_eq!(
        (
            asked(&acts, CLEAR, "Q:far", skiffs),
            why(&acts, CLEAR, "Q:far", skiffs)
        ),
        (
            (Value::Null, json!("refused")),
            "the to-do daemon was given no file to keep his clear on Q:far in, and one \
             held in memory alone would be lost when it starts again, so nothing was \
             cleared and it still waits on him: put it off instead, which needs no file"
                .to_owned()
        ),
        "refused, saying why and what he can do with it instead"
    );
    assert_eq!(
        (
            far(&acts, &Settled::default(), &afar()),
            woken.load(Ordering::SeqCst),
            path.exists()
        ),
        (Value::Null, 0, false),
        "and nothing is kept, woken or written"
    );
}

#[test]
fn his_clear_on_a_far_to_do_is_taken_back_by_its_own_row_alone_to_where_it_stood() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, woken) = clearing(folder.path());
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let none = Settled::default();
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("no-clear")),
        "none to take back before he gives one"
    );
    assert_eq!(asked(&acts, "notNow", "Q:far", skiffs), done(), "put off");
    assert_eq!(asked(&acts, CLEAR, "Q:far", skiffs), done(), "then cleared");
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
        (json!("cleared"), 2),
        "and each refusal leaves his clear standing and wakes nothing"
    );
    assert_eq!(asked(&acts, BACK, "Q:far", skiffs), done(), "taken back");
    assert_eq!(
        (
            far(&acts, &none, &afar())["said"].clone(),
            woken.load(Ordering::SeqCst),
            kept(&folder.path().join("cleared.json"))["cleared"].clone()
        ),
        (json!("not now"), 3, json!([])),
        "the put-off that stood under it is his word again, the loop is woken to \
         tell it, and the file holds his clear no longer"
    );
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("no-clear")),
        "asked again, there is none to take back"
    );
}

#[test]
fn his_clear_on_a_far_to_do_not_told_now_is_kept_and_taken_back_once_it_is_told() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = clearing(folder.path());
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    asked(&acts, CLEAR, "Q:far", skiffs);
    acts.tell(&mut [], &Afar::new());
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        (Value::Null, json!("not-told")),
        "while its to-do is not told, the refusal says so and not that there is \
         no such to-do"
    );
    tell(&acts, &afar());
    assert_eq!(
        far(&acts, &Settled::default(), &afar())["said"],
        "cleared",
        "his clear was kept through it"
    );
    assert_eq!(
        asked(&acts, BACK, "Q:far", skiffs),
        done(),
        "and is taken back once the to-do is told again"
    );
}

#[test]
fn each_record_gives_the_ask_that_clears_it_and_a_cleared_one_the_ask_that_takes_that_back() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, _) = clearing(folder.path());
    let ask = |act: &str, item: &str| json!({"ask": "act", "act": act, "item": item});
    let afar_ask = |act: &str| {
        let mut ask = ask(act, "Q:far");
        (ask["of"], ask["said"]) = (json!(SKIFF), json!(shown()));
        ask
    };
    let asks = |told: &BTreeMap<String, Value>, field: &str| {
        ["to-do:Q:far", "to-do:Q:home"].map(|key| told[key][field].clone())
    };
    let told = told_with(&acts, &Settled::default());
    assert_eq!(
        (asks(&told, "clear"), asks(&told, "back")),
        (
            [
                json!({"ask": afar_ask(CLEAR)}),
                json!({"ask": ask(CLEAR, "Q:home")})
            ],
            [Value::Null, Value::Null]
        ),
        "one that waits gives the ask that clears it, a far one's naming who says \
         it and what its row shows and the folder's naming nobody"
    );
    let given = asks(&told, "clear").map(|clear| answered(&acts, &clear["ask"]));
    assert_eq!(given, [done(), done()], "each ask, sent as it was given");
    let told = told_with(&acts, &filed(&path));
    assert_eq!(
        (asks(&told, "clear"), asks(&told, "back")),
        (
            [Value::Null, Value::Null],
            [
                json!({"ask": afar_ask(BACK)}),
                json!({"ask": ask(BACK, "Q:home")})
            ]
        ),
        "cleared, each gives the ask that takes his clear back, and none to clear it"
    );
    let given = asks(&told, "back").map(|back| answered(&acts, &back["ask"]));
    assert_eq!(given, [done(), done()], "each ask, sent as it was given");
    assert_eq!(asked(&acts, "done", "Q:home", None), done(), "his done");
    let told = told_with(&acts, &filed(&path));
    assert_eq!(
        (asks(&told, "clear"), asks(&told, "back")),
        (
            [json!({"ask": afar_ask(CLEAR)}), Value::Null],
            [Value::Null, Value::Null]
        ),
        "taken back, one gives the ask that clears it again, and one that is done \
         gives neither"
    );
}

#[test]
fn each_refusal_of_a_clear_taken_back_says_why_and_what_mends_it() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = clearing(folder.path());
    let shown = shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let nothing = [
        why(&acts, BACK, "Q:gone", None),
        why(&acts, BACK, "Q:far", Some((SKIFF, ""))),
        why(&acts, BACK, "Q:far", Some((OTHER, &shown))),
        why(&acts, BACK, "Q:far", skiffs),
    ];
    asked(&acts, CLEAR, "Q:far", skiffs);
    acts.tell(&mut [], &Afar::new());
    assert_eq!(
        [nothing.as_slice(), &[why(&acts, BACK, "Q:far", skiffs)]].concat(),
        [
            "no to-do Q:gone is told here now, so no clear was taken back: where its \
             row still stands once the list is read again, press it there",
            "the act on Q:far named who says the to-do, or what its row said, in no words, \
             or named one of the two and not the other, so no clear was taken back: no \
             press mends it, and what sent it must send both as the to-do's record gives \
             them, and neither where it gives none",
            "Q:far is no longer the to-do that was shown, so no clear was taken back: \
             its row as it reads now shows what can be done with it",
            "no clear of his stands on Q:far, so there was none to take back: its row \
             as it reads now shows what can be done with it",
            "Q:far is not told here now, as while its machine is out of reach, so his \
             clear on it was not taken back and is still kept: press it again once its \
             row stands again",
        ],
        "no such to-do, an act unread, a to-do changed, no clear of his, and one \
         kept whose to-do is not told"
    );
}

#[test]
fn his_clear_on_a_far_to_do_is_let_go_for_room_only_once_its_to_do_is_told_no_longer() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = clearing(folder.path());
    let keys: Vec<String> = (0..=257).map(|count| format!("Q:k{count}")).collect();
    let says = saying(SKIFF, 1);
    let item = &both()[0].item;
    let tell = |keys: &[&String]| {
        let record = |key: &&String| json!({"key": format!("to-do:{key}"), "item": item});
        let mut told: Vec<Value> = keys.iter().map(record).collect();
        let afar: Afar = keys
            .iter()
            .map(|key| ((*key).clone(), says.clone()))
            .collect();
        acts.tell(&mut told, &afar);
        afar
    };
    let cleared = || -> Vec<Value> {
        let file = kept(&folder.path().join("cleared.json"));
        let kept = file["cleared"].as_array().expect("his clears are listed");
        kept.iter().map(|one| one["key"].clone()).collect()
    };
    let shown = says.shown();
    let skiffs = Some((SKIFF, shown.as_str()));
    let first: Vec<&String> = keys[..257].iter().collect();
    let all = tell(&first);
    let refused = first
        .iter()
        .filter(|key| asked(&acts, CLEAR, key, skiffs) != done())
        .count();
    assert_eq!(
        (refused, cleared().len(), cleared().first()),
        (0, 257, Some(&json!("Q:k0"))),
        "each is kept as he gives it, and past 256 none is let go while every \
         to-do he cleared is still told: no row comes back to make room"
    );
    let untold = ["Q:k0", "Q:k2", "Q:k4"];
    let told_still = |key: &&String| !untold.contains(&key.as_str());
    let fewer: Vec<&String> = keys.iter().filter(told_still).collect();
    tell(&fewer);
    assert_eq!(asked(&acts, CLEAR, &keys[257], skiffs), done(), "one more");
    let now = cleared();
    let stands = |key: &str| now.contains(&json!(key));
    assert_eq!(
        (now.len(), untold.map(stands), stands("Q:k1")),
        (256, [false, false, true], true),
        "only clears whose to-do is told no longer are let go, the longest kept \
         first, and no more of them than brings his clears to 256"
    );
    let ends = in_file(
        r#"{"quest":"Q","items":[
        {"id":"k0","title":"Said elsewhere","ready":true,"said":1},
        {"id":"k4","title":"Said elsewhere","ready":true,"said":1}]}"#,
    );
    let word = acts.word(&Settled::default(), &all);
    assert_eq!(
        ["to-do:Q:k0", "to-do:Q:k4"].map(|key| joels(&ends, &word, key)["said"].clone()),
        [Value::Null, json!("cleared")],
        "one let go waits on him again if it is said again, and one kept is \
         cleared still"
    );
}
