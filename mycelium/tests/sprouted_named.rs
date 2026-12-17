//! `mycelium sprout` as a worker's session asks it, naming more than
//! its words and where its lane begins: each thing named goes to the
//! worker socket for the node to judge, and none stops the command
//! before it asks. And as the person asks it, naming a zone that isn't
//! checked out here and what its machine must be: what it asks its
//! node to begin it in, and the name its start goes under, which the
//! node's own socket takes as a worker's does.

use std::io::{BufRead as _, BufReader};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

mod sprout;

use sprout::{
    Answer, always, checkout_on_tern, node_answering, node_answering_apart, worker_sprouts,
};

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
    let beside = [&["--on", "wren", "--in", "banks/rows"][..], &named].concat();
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

// The lead's rule of 11 December 2026 (ce089263): a refusal ends on
// the call that works from where its asker stands. The worker
// socket's refusals of a sprout's words and of the folder it names
// end on `mycelium --realm REALM sprout -- WORDS`, so that call is
// held by a run: told a worker socket and naming its words alone,
// after the two dashes that let them open with one, it asks that
// socket once, for a lane of those words in no folder named, which is
// its hold's tree, and the lane begins.
#[test]
fn a_sprout_below_naming_its_words_alone_asks_the_worker_socket_once_for_a_lane_in_no_folder() {
    let (home, rows) = checkout_on_tern();
    let worker = home.path().join("worker.sock");
    let lane = serde_json::json!({"machine": "tern", "held": "7e7e7e7e"});
    let began = always(serde_json::json!({"Ok": {"Sprouted": lane}}));
    let asked = node_answering(&worker, vec![began]);

    let (ran, said) = worker_sprouts(home.path(), &rows, Some(&worker), &["--"]);

    assert!(ran, "the lane began: {said}");
    let asks: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect();
    assert_eq!(
        asks,
        [serde_json::json!({"Sprout": {"words": ["make", "tea"], "folder": null}})],
        "one ask, of its words in no folder named, and nothing else named"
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

/// `mycelium sprout` with `args`, as the person asks it from `home`,
/// whose machine declares the `rules` of what work would rather, and
/// has the folder `~/trees` for one to begin work in: whether it went
/// well.
fn sprout_ruled(home: &Path, socket: &Path, rules: &serde_json::Value, args: &[&str]) -> bool {
    sprout_said(home, socket, rules, args).status.success()
}

/// The same ask as [`sprout_ruled`]: how it ended and what it said.
fn sprout_said(
    home: &Path,
    socket: &Path,
    rules: &serde_json::Value,
    args: &[&str],
) -> std::process::Output {
    let config = home.join("config");
    std::fs::create_dir_all(config.join("mycelium")).expect("its configuration");
    std::fs::create_dir_all(home.join("trees")).expect("where a rule begins work");
    let declared = serde_json::json!({
        "reach": [], "outlives": [], "costs_money": false, "taints": [], "prefers_in": rules
    });
    std::fs::write(config.join("mycelium/declared.json"), declared.to_string())
        .expect("what the machine declares");
    sprout_from(home, socket, args)
}

/// `mycelium sprout` with `args`, asked at home in `home` of the node
/// at `socket`, on a machine that declares what `home`'s configuration
/// holds, which is nothing where none was written there.
fn sprout_from(home: &Path, socket: &Path, args: &[&str]) -> std::process::Output {
    let config = home.join("config");
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "--socket"])
        .arg(socket)
        .arg("sprout")
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", &config)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

// A lead's ruling of 11 December 2026: the node of whoever judges a
// machine says which networks are guarded. A sprout judges its
// folders by what its own machine declares, so on a machine that
// declares something it asks its node that once, on a connection of
// its own, before the one its sprout goes on; on one that declares
// nothing it judges nothing and asks nothing. The node here refuses
// the ask as one from before it does, and the sprout goes on. Held
// up to the sprout's answer: the node here listens no more once it
// has given it, so an ask put after that is not heard.
#[test]
fn a_sprout_asks_what_its_node_guards_once_before_its_sprout_and_only_where_its_machine_declares() {
    let started = |home: &Path| {
        let held = serde_json::json!({
            "machine": "tern", "held": "5e55", "folder": home, "attach": ["mycelium"]
        });
        always(serde_json::json!({"Ok": {"Started": held}}))
    };
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let (asked, guarded) = node_answering_apart(&socket, vec![started(home.path())]);

    let ran = sprout_said(
        home.path(),
        &socket,
        &serde_json::json!([]),
        &["make", "tea"],
    );

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started: {said}");
    assert_eq!(
        (
            guarded.lock().expect("the asks apart").clone(),
            asked.lock().expect("the asks kept").len()
        ),
        (vec![0], 1),
        "where its machine declares something: one ask of what its node guards, ahead of its \
         one sprout"
    );

    let (bare, _) = checkout_on_tern();
    let socket = bare.path().join("now.sock");
    let (asked, guarded) = node_answering_apart(&socket, vec![started(bare.path())]);

    let ran = sprout_from(bare.path(), &socket, &["make", "tea"]);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started: {said}");
    assert_eq!(
        (
            guarded.lock().expect("the asks apart").clone(),
            asked.lock().expect("the asks kept").len()
        ),
        (Vec::new(), 1),
        "where it declares nothing: its one sprout, and no ask of what its node guards"
    );
}

// The person asked for a zone by a path that began wrongly and ended
// rightly, and was refused. The command takes such a path for the one
// place that ends as it does and says which it took. It asks the node
// for that place by its own name, since the node judges the sprout
// again and one from before any was taken would refuse the path as it
// was said.
#[test]
fn a_zones_path_that_names_none_is_asked_as_the_one_place_that_ends_as_it_does() {
    let (home, rows) = checkout_on_tern();
    std::fs::create_dir(rows.join(".meta")).expect("the checkout's records");
    std::fs::write(
        rows.join(".meta/manifest.json"),
        r#"{"//banks/tools/wren": {}}"#,
    )
    .expect("its zones");
    let socket = home.path().join("now.sock");
    let held = serde_json::json!({
        "machine": "tern", "held": "5e55", "folder": rows, "attach": ["mycelium"]
    });
    let started = always(serde_json::json!({"Ok": {"Started": held}}));
    let asked = node_answering(&socket, vec![started]);
    let named = ["--need=cloud", "--in=//shoals/tools/wren", "make", "tea"];

    let ran = sprout_said(home.path(), &socket, &serde_json::json!([]), &named);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started: {said}");
    assert!(
        said.contains("no place is named //shoals/tools/wren, so it begins in //banks/tools/wren"),
        "its asker is told which place was taken, and for what: {said}"
    );
    let asks = asked.lock().expect("the asks kept");
    let ask: serde_json::Value =
        serde_json::from_str(asks.first().expect("one ask")).expect("an ask is JSON");
    assert_eq!(
        ask["Sprout"]["folder"], "//banks/tools/wren",
        "and the node is asked for that place by its own name"
    );
}

// A node from before a zone not checked out rode its start hears a
// place's name, begins it at the checkout's top and moves it with no
// zone. Where the sprout is another machine's to judge and this
// machine's own rules move it, the command asks for the zone's own
// folder, as `places` lists it, which such a node moves with its zone
// as it does any folder below a checkout. Where no rule here moves
// it, the place goes by its name, as before.
#[test]
fn a_zone_not_checked_out_that_a_rule_moves_is_asked_as_its_own_folder() {
    let (home, rows) = checkout_on_tern();
    std::fs::create_dir(rows.join(".meta")).expect("the checkout's records");
    std::fs::write(
        rows.join(".meta/manifest.json"),
        r#"{"//banks/tools/wren": {}}"#,
    )
    .expect("its zones");
    let socket = home.path().join("now.sock");
    let started = || {
        let held = serde_json::json!({
            "machine": "tern", "held": "5e55", "folder": rows, "attach": ["mycelium"]
        });
        always(serde_json::json!({"Ok": {"Started": held}}))
    };
    let asked = node_answering(&socket, vec![started(), started()]);
    let named = ["--need=cloud", "--in=//banks/tools/wren", "make", "tea"];

    let moving = serde_json::json!([
        {"folders": ["src"], "prefers": ["cloud"], "begins_in": "trees"}
    ]);
    for rules in [moving, serde_json::json!([])] {
        let ran = sprout_ruled(home.path(), &socket, &rules, &named);
        assert!(ran, "declaring {rules}, it started");
    }

    let folders: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| {
            let ask: serde_json::Value = serde_json::from_str(line).expect("an ask is JSON");
            ask["Sprout"]["folder"].clone()
        })
        .collect();
    assert_eq!(
        folders,
        [
            serde_json::json!(rows.join("banks/tools/wren")),
            serde_json::json!("//banks/tools/wren")
        ],
        "moved by a rule here, it is asked as its folder; unmoved, by its name"
    );
}

// The person's sprouts of 11 December 2026 named no place and were
// asked from his home folder: each was refused for want of a folder
// before any node was asked, and his launcher asked a second time with
// the word for none. Such a sprout begins with no repository at the
// first ask. The node is asked by that word, which one from before
// this judges as it always has, only where the command judged the word
// to mean none: beside a folder of that name the word names the
// folder, so there the ask goes with no place named, as it was said.
#[test]
fn a_sprout_naming_no_place_from_no_repository_is_asked_as_the_word_for_none() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let started = || {
        let held = serde_json::json!({
            "machine": "tern", "held": "5e55", "folder": home.path(), "attach": ["mycelium"]
        });
        always(serde_json::json!({"Ok": {"Started": held}}))
    };
    let asked = node_answering(&socket, vec![started(), started()]);
    let rules = serde_json::json!([]);

    let ran = sprout_said(home.path(), &socket, &rules, &["make", "tea"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "naming no place, from a home that is no repository to work in, it started: {said}"
    );
    assert!(
        said.contains("it names no place and was asked from no repository, so it begins with none"),
        "its asker is told it begins with none, and why: {said}"
    );
    std::fs::create_dir(home.path().join("none")).expect("a folder of that name");
    let ran = sprout_said(home.path(), &socket, &rules, &["make", "tea"]);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "beside a folder named none it started too: {said}"
    );

    let folders: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| {
            let ask: serde_json::Value = serde_json::from_str(line).expect("an ask is JSON");
            ask["Sprout"]["folder"].clone()
        })
        .collect();
    assert_eq!(
        folders,
        [serde_json::json!("none"), serde_json::Value::Null],
        "the node is asked by the word for none, and beside a folder so named by no place"
    );
}

// The person, 11 December 2026, asked that a sprout work in a
// repository he names that is checked out nowhere here. A
// repository named as a tree spells it, `<host>:<owner>/<repo>`, was
// made a folder's whole path before anything judged it, so his own
// sprout naming one was refused as no folder here, with a checkout of
// it or with none. It goes to the node as it was said, as a place's
// name does; and only where no checkout here fetches from it does the
// command say that it is asked to begin with none. A node from before
// such a sprout began with none refuses it as no place, and the
// command then says what to ask in its stead, asking nothing twice.
#[test]
fn a_repository_named_as_a_tree_spells_it_is_asked_of_the_node_as_it_was_said() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let started = || {
        let held = serde_json::json!({
            "machine": "tern", "held": "5e55", "folder": rows, "attach": ["mycelium"]
        });
        always(serde_json::json!({"Ok": {"Started": held}}))
    };
    let older = serde_json::json!({"Refused": {
        "code": "no_such_place",
        "why": "no checkout here fetches from example.com/harbour/skiff: `mycelium places` \
                lists them"
    }});
    let asked = node_answering(&socket, vec![started(), always(older), started()]);
    let rules = serde_json::json!([]);
    let named = "example.com:Harbour/skiff";
    let none = "no checkout here fetches from example.com/harbour/skiff, so it is asked to begin \
                with none";
    let args = ["--in", named, "make", "tea"];

    let ran = sprout_said(home.path(), &socket, &rules, &args);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "naming a repository checked out nowhere here, it started: {said}"
    );
    assert!(
        said.contains(none),
        "its asker is told it is asked to begin with none, and why: {said}"
    );

    let ran = sprout_said(home.path(), &socket, &rules, &args);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success(),
        "refused by a node from before it began with none, it ends badly: {said}"
    );
    assert!(
        said.contains("ask it `--in none`, and name example.com/harbour/skiff in the words"),
        "so refused, its asker is told what to ask in its stead: {said}"
    );

    let housed = home.path().join("src/example.com/Harbour/skiff/.git");
    std::fs::create_dir_all(housed).expect("its checkout, under its host and owner");
    let ran = sprout_said(home.path(), &socket, &rules, &args);
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "naming a repository checked out here, it started: {said}"
    );
    assert!(
        !said.contains(none),
        "with a checkout of it here, nothing says it begins with none: {said}"
    );

    let folders: Vec<serde_json::Value> = asked
        .lock()
        .expect("the asks kept")
        .iter()
        .map(|line| {
            let ask: serde_json::Value = serde_json::from_str(line).expect("an ask is JSON");
            ask["Sprout"]["folder"].clone()
        })
        .collect();
    assert_eq!(
        folders,
        [named, named, named].map(|said| serde_json::json!(said)),
        "the node is asked for it once each time, as it was said, never as a folder's path"
    );
}

/// `mycelium` with `args`, as the person asks it at home in `home`
/// naming no socket, so of the node at the place the realm `work`
/// has its socket.
fn the_person_says(home: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env("MYCELIUM_REALM", "work")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("AGENTS_RUNTIME_DIR")
        .output()
        .expect("mycelium runs")
}

// A sprout into a place nothing here is named by is refused by the
// command itself, before its node is asked, in words that end on the
// name to pick or on there being none near, and that name no call:
// its asker may be a person at a window, who is handed nothing to
// run. Where nothing is near the name, and where one place ends as
// it does in its last step alone.
#[test]
fn a_sprout_into_a_place_nothing_names_is_refused_by_the_command_in_names_and_no_call() {
    let (home, _rows) = checkout_on_tern();
    let runtime = home.path().join("r/mycelium");
    std::fs::create_dir_all(&runtime).expect("where the realm's socket goes");
    let unasked = serde_json::json!({"Err": "the node was asked"});
    let asked = node_answering(&runtime.join("work.sock"), vec![always(unasked)]);
    for (named, refusal) in [
        (
            "gone",
            "no checkout or zone here is named gone, and none here is named near it",
        ),
        (
            "//banks/rows",
            "no checkout or zone here is named //banks/rows: the nearest is ~/src/rows",
        ),
    ] {
        let ran = the_person_says(home.path(), &["sprout", "--in", named, "make", "tea"]);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            !ran.status.success(),
            "{named} names no place here, so it is refused: {said}"
        );
        assert!(
            said.trim_end().ends_with(refusal),
            "{named} is refused in these words whole: {said}"
        );
        assert!(
            !said.contains('`'),
            "{named}'s asker is told no call to run, so nothing stands in backticks: {said}"
        );
        assert_eq!(
            asked.lock().expect("the asks kept").len(),
            0,
            "the command refused {named} itself, asking its node nothing"
        );
    }
}

/// What a node answers a sprout it started in `folder`.
fn began(folder: &Path) -> serde_json::Value {
    let held = serde_json::json!({
        "machine": "tern", "held": "0a0a", "folder": folder, "attach": ["mycelium"]
    });
    serde_json::json!({"Ok": {"Started": held}})
}

// Pinned, and so before the name went with a sprout here: one that
// names none says no such key at the node's own socket, so a node
// from before the key reads the ask.
#[test]
fn a_sprout_at_a_nodes_own_socket_naming_no_name_says_none() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![always(began(home.path()))]);

    let ran = sprout_from(home.path(), &socket, &["make", "tea"]);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started: {said}");
    let asked = asked.lock().expect("the asks kept");
    assert_eq!(asked.len(), 1, "one ask: {asked:?}");
    let ask: serde_json::Value = serde_json::from_str(&asked[0]).expect("an ask is JSON");
    assert_eq!(
        ask["Sprout"].get("once"),
        None,
        "it names none, so the key is left out: {ask}"
    );
}

/// The words that name a sprout `01J-mine`, then its own.
const NAMED: [&str; 4] = ["--once", "01J-mine", "make", "tea"];

/// What the command says of a sprout asked once more under no name.
const UNDER_NONE: &str = "mycelium sprout: the node here is from before its own socket took a \
                          sprout's name, so it is asked once more under none: asking again \
                          begins a second";

/// The asks `asked` keeps, each read as JSON.
fn read(asked: &Mutex<Vec<String>>) -> Vec<serde_json::Value> {
    let asked = asked.lock().expect("the asks kept");
    asked
        .iter()
        .map(|line| serde_json::from_str(line).expect("an ask is JSON"))
        .collect()
}

/// What a node from before its own socket took a sprout's name
/// answers the line it was asked: a sprout that says one it refuses
/// in serde's own words for a key it doesn't know, wrapped as the
/// node wraps any line it can't read, and one that says none it
/// starts in `folder`.
fn as_a_node_before_names(folder: &Path) -> Answer {
    #[derive(Debug, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Unnamed {}
    let started = began(folder);
    Box::new(move |ask: &str| {
        let ask: serde_json::Value = serde_json::from_str(ask.trim_end()).expect("an ask is JSON");
        let named = ask["Sprout"]
            .get("once")
            .map(|name| serde_json::json!({"once": name}));
        match named.map(serde_json::from_value::<Unnamed>) {
            Some(Err(error)) => serde_json::json!({"Err": format!("not a request: {error}")}),
            _ => started,
        }
    })
}

// The node's own socket reads a sprout's name, and the command
// refused to send it one: an asker there whose answer was lost could
// ask again only under none, which begins a second session.
#[test]
fn a_sprout_at_a_nodes_own_socket_goes_under_the_name_its_asker_gives() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("now.sock");
    let asked = node_answering(&socket, vec![always(began(home.path()))]);

    let ran = sprout_from(home.path(), &socket, &NAMED);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started under its name: {said}");
    let asks = read(&asked);
    assert_eq!(asks.len(), 1, "one ask: {asks:?}");
    assert_eq!(
        asks[0]["Sprout"]["once"], "01J-mine",
        "the name goes with it: {}",
        asks[0]
    );
    assert!(
        !said.contains("asked once more"),
        "a node that reads the name is asked once: {said}"
    );
}

// A node from before the name at its own socket refuses a sprout that
// says one, naming the key, and began nothing: it is asked once more
// under none, since a refusal there starts nothing for a cause its
// asker can't mend, and the command says another ask begins a second.
#[test]
fn a_sprout_an_older_node_refuses_at_its_own_socket_for_its_name_is_asked_once_more_under_none() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("old.sock");
    let older = || as_a_node_before_names(home.path());
    let asked = node_answering(&socket, vec![older(), older()]);

    let ran = sprout_from(home.path(), &socket, &NAMED);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "its second ask started: {said}");
    let told: Vec<&str> = said.lines().filter(|line| *line == UNDER_NONE).collect();
    assert_eq!(told.len(), 1, "said once, in these words: {said}");
    let mut asks = read(&asked);
    assert_eq!(asks.len(), 2, "asked, and once more: {asks:?}");
    let dropped = asks[0]["Sprout"]
        .as_object_mut()
        .and_then(|sprout| sprout.remove("once"));
    assert_eq!(
        dropped,
        Some(serde_json::json!("01J-mine")),
        "the first says its name"
    );
    assert_eq!(asks[0], asks[1], "the second leaves the name alone out");
}

// Only that one refusal is asked again. Any other is the sprout's
// answer, and under it the first ask may have begun something, so the
// name is never dropped there.
#[test]
fn a_named_sprout_refused_at_a_nodes_own_socket_for_anything_else_is_not_asked_again() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("refusing.sock");
    let stopped = "the person stopped agents here";
    let refused = || always(serde_json::json!({"Err": stopped}));
    let asked = node_answering(&socket, vec![refused(), refused()]);

    let ran = sprout_from(home.path(), &socket, &NAMED);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!ran.status.success(), "it was refused: {said}");
    assert!(said.contains(stopped), "saying why: {said}");
    assert!(
        !said.contains("asked once more"),
        "and nothing of another ask: {said}"
    );
    let asks = read(&asked);
    assert_eq!(asks.len(), 1, "one ask: {asks:?}");
    assert_eq!(
        asks[0]["Sprout"]["once"], "01J-mine",
        "under its name: {}",
        asks[0]
    );
}

// Nor is a node that hangs up with no answer: it may have begun the
// start, and an ask under none would begin a second.
#[test]
fn a_named_sprout_a_node_answers_nothing_is_not_asked_again() {
    let (home, _) = checkout_on_tern();
    let socket = home.path().join("silent.sock");
    let listener = UnixListener::bind(&socket).expect("the node's socket");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&asked);
    std::thread::spawn(move || {
        for client in listener.incoming() {
            let Ok(client) = client else {
                return;
            };
            let mut ask = String::new();
            let _ = BufReader::new(&client).read_line(&mut ask);
            // Kept before the connection closes, which is the hang-up
            // the command reads.
            kept.lock().expect("the asks kept").push(ask);
        }
    });

    let ran = sprout_from(home.path(), &socket, &NAMED);

    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !ran.status.success(),
        "no answer came, and it says so: {said}"
    );
    let asks = read(&asked);
    assert_eq!(
        asks.len(),
        1,
        "asked once, since it may have begun: {asks:?}"
    );
    assert_eq!(
        asks[0]["Sprout"]["once"], "01J-mine",
        "under its name: {}",
        asks[0]
    );
}
