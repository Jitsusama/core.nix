//! `mycelium sprout` as a worker's session asks it, naming more than
//! its words and where its lane begins: each thing named goes to the
//! worker socket for the node to judge, and none stops the command
//! before it asks.

mod sprout;

use sprout::{always, checkout_on_tern, node_answering, worker_sprouts};

// Joel, 7 December 2026: "NO BLOCKS UNLESS THEY PROVIDE VALUE!
// PERIOD!" A room's session asked for a lane on a named model was
// refused here before any node was asked, and so was one naming what
// its machine must be, the cell its work comes from or a join: "name
// its words, --in and --on alone". Each goes to the worker socket
// now, which judges it, and the machine's model is only the default.
#[test]
fn a_sprout_below_says_what_it_names_besides_to_the_worker_socket() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let sprouted = || {
        let lane = serde_json::json!({"machine": "tern", "held": "7e7e7e7e"});
        always(serde_json::json!({"Ok": {"Sprouted": lane}}))
    };
    let refused = always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&worker, vec![sprouted(), sprouted(), sprouted(), refused]);
    let worker = Some(worker.as_path());
    let named = [
        "--model",
        "anthropic/claude-fable-5-2",
        "--need",
        "cloud",
        "--need",
        "system=linux",
        "--from",
        "4UHC5Q",
        "--once",
        "01J-mine",
    ];
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &named);
    assert!(ran, "below its own hold, each is asked: {said}");
    let beside = [&["--on", "wren", "--in", "areas/rows"][..], &named].concat();
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &beside);
    assert!(ran, "and on a room beside: {said}");
    // The worker socket answers no words to join a lane by, so a join
    // named starts the lane and says so, where it stopped the lane.
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &["--join"]);
    assert!(
        ran && said.contains("--join joins nothing"),
        "a join named starts the lane and says it joins none: {said}"
    );
    // Our council 000136: only where the lane began. One refused says
    // the refusal alone, and nothing of a lane that started. Our
    // council 000140: denied by the very words the case above holds,
    // so a rewording turns that one red before this one passes on
    // words that are gone.
    let (ran, said) = worker_sprouts(home.path(), &rows, worker, &["--join"]);
    assert!(
        !ran && said.contains("asked of the worker socket")
            && !said.contains("--join joins nothing"),
        "a join named of a lane refused says no lane started: {said}"
    );
    let asks: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect();
    let [below, on_wren, joined, _refused] = asks.as_slice() else {
        panic!("four asks: {asks:?}");
    };
    for ask in [below, on_wren] {
        let sprout = &ask["Sprout"];
        assert_eq!(
            (
                &sprout["model"],
                &sprout["needs"],
                &sprout["from"],
                &sprout["once"]
            ),
            (
                &serde_json::json!("anthropic/claude-fable-5-2"),
                &serde_json::json!(["cloud", {"system": "linux"}]),
                &serde_json::json!("4UHC5Q"),
                &serde_json::json!("01J-mine")
            ),
            "as named: {ask}"
        );
    }
    assert_eq!(on_wren["Sprout"]["on"], "wren", "{on_wren}");
    let said: Vec<&String> = joined["Sprout"]
        .as_object()
        .expect("a sprout")
        .keys()
        .collect();
    assert_eq!(
        said,
        ["folder", "words"],
        "one naming none of them says none, so a node from before them takes it"
    );
}

// A seat's session asked for a lane with no repository, 11 December
// 2026: its `--in none` went to the worker socket as a folder made
// whole from where it stood, which no node could tell from a folder
// its tree lacked. The word goes as said, where nothing there is so
// named; a folder so named where it stands goes whole, as any does.
#[test]
fn a_sprout_below_asked_for_no_repository_says_the_word_to_the_worker_socket() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let refused = || always(serde_json::json!({"Err": "asked of the worker socket"}));
    let asked = node_answering(&worker, vec![refused(), refused(), refused()]);
    let worker = Some(worker.as_path());
    let folder_asked = |nth: usize| -> serde_json::Value {
        let asks = asked.lock().expect("the asks kept");
        let ask: serde_json::Value = serde_json::from_str(&asks[nth]).expect("an ask is JSON");
        ask["Sprout"]["folder"].clone()
    };
    for (nth, word) in ["none", "None"].into_iter().enumerate() {
        let (ran, said) = worker_sprouts(home.path(), &rows, worker, &["--in", word]);
        assert!(
            !ran && said.contains("asked of the worker socket"),
            "{word}: the worker socket is asked, and judges it: {said}"
        );
        assert_eq!(
            folder_asked(nth),
            serde_json::json!(word),
            "the word as said, and no folder made of it"
        );
    }
    std::fs::create_dir(rows.join("none")).expect("a folder of that name");
    let (_, said) = worker_sprouts(home.path(), &rows, worker, &["--in", "none"]);
    // By its end alone: a temporary folder may lie behind a link.
    let whole = folder_asked(2);
    assert!(
        whole
            .as_str()
            .is_some_and(|folder| folder.starts_with('/') && folder.ends_with("src/rows/none")),
        "a folder so named where it stands goes whole, as any: {whole}, {said}"
    );
}
