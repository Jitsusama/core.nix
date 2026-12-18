//! An act whose machine says the one word it takes (`takes`): handed
//! that word as its program's last, where it is an https address on
//! a host the row names, and refused before anything runs where it
//! is not, where none is said, and where a word is said to an act
//! that takes none.
//!
//! Cloud machines are to have the same access as the person's own. A
//! session on one reads a signed-in page through the person's own
//! machine, which holds the sign-in, so an act there is told which
//! page. One word and no more: its shape is the row's, and the node
//! that declares the row judges it.

use super::*;

/// The act these cases ask.
const ACT: &str = "reads-a-page";

/// Has the node on `socket` declare [`ACT`] as words that say their
/// last, for a word on `pages.example` or `docs.pages.example`, and
/// `says-so` beside it, which takes none.
fn declares_a_page_read(socket: &Path) {
    declares_acts(
        socket,
        &json!({
            ACT: {
                "runs": [stored("printf"), "%s"],
                "takes": {"https": ["pages.example", "docs.pages.example"]},
            },
            "says-so": {"runs": [stored("printf"), "%s", "ran"]},
        }),
    );
}

/// An ask for the act `name` on `machine` with `word`, as a client
/// says it: so a node from before the word refuses the whole ask.
fn act_with(name: &str, machine: &str, word: &str) -> Result<Request, String> {
    serde_json::from_value(json!({"Act": {"name": name, "on": machine, "with": word}}))
        .map_err(|error| error.to_string())
}

/// Asks skiff's node at `socket` for [`ACT`] with `word`, and reads
/// all it says or why it won't run.
async fn page_asked(socket: &Path, word: &str) -> Result<Came, String> {
    asked_through(socket.to_owned(), act_with(ACT, "skiff", word)?).await
}

/// How many runs the node on `socket` kept a record of.
fn kept_runs(socket: &Path) -> usize {
    fs::read_to_string(socket.with_file_name("runs.jsonl")).map_or(0, |kept| kept.lines().count())
}

/// What refuses a word that is no address on a host the row names.
const NO_SUCH_ADDRESS: &str = "skiff's act reads-a-page takes one https address whose host is \
                               one of: pages.example, docs.pages.example. This ask's word is \
                               no such address, so nothing is run: ask it as `mycelium act \
                               reads-a-page --on skiff -- https://HOST/PAGE`";

/// What any node refuses a word in no shape with.
const NO_WORD: &str = "an act's word is one to 2048 bytes of printable ASCII with no space, \
                       quote or backslash, and this ask's is not, so nothing is asked: ask \
                       it as `mycelium act NAME --on MACHINE -- WORD`";

#[tokio::test]
async fn an_act_that_takes_a_word_is_handed_it_as_its_last_and_the_record_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_page_read(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let longest = format!("https://pages.example/{}", "a".repeat(2048 - 22));
    for word in [
        "https://pages.example/a/b?c=1&d=%20e#f;g=$h(i)*j,k!l~m+n:o@p",
        "https://docs.pages.example",
        "https://pages.example/",
        "https://pages.example?find=it",
        "https://pages.example#there",
        longest.as_str(),
    ] {
        let came = page_asked(&socket, word)
            .await
            .unwrap_or_else(|why| panic!("an address on a host the row names runs: {why}"));
        assert_eq!(
            (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
            (word, Some(Ran::Exited(0))),
            "the program is handed the word whole, as its one last word"
        );
    }
    let kept = first_kept(&socket);
    assert_eq!(
        (&kept["act"], &kept["command"]),
        (
            &json!(ACT),
            &json!([
                stored("printf"),
                "%s",
                "https://pages.example/a/b?c=1&d=%20e#f;g=$h(i)*j,k!l~m+n:o@p"
            ])
        ),
        "the record keeps the act by its name and the words it ran, its word the last: {kept}"
    );
}

// The row's list is the grant: a word that names any other host, by
// any spelling an address allows, runs nothing. The word is never
// said back, since a refusal is read by a model.
#[tokio::test]
async fn a_word_that_is_no_address_on_a_host_its_row_names_is_refused_and_nothing_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_page_read(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    for word in [
        "http://pages.example/",
        "https://other.example/",
        "https://pages.example.other.example/",
        "https://other.example/?https://pages.example/",
        "https://pages.example:443/",
        "https://pages.example:8443/",
        "https://someone@pages.example/",
        "https://pages.example@other.example/",
        "https://PAGES.example/",
        "https://pages.example./",
        "HTTPS://pages.example/",
        "https:/pages.example/",
        "https:pages.example",
        "//pages.example/",
        "pages.example/a",
        "https://",
        "file:///etc/passwd",
        "--help",
    ] {
        assert_eq!(
            page_asked(&socket, word).await.map(|came| came.ended),
            Err(NO_SUCH_ADDRESS.to_owned()),
            "{word:?} is no https address on a host the row names"
        );
    }
    let long = format!("https://pages.example/{}", "a".repeat(2049 - 22));
    for word in [
        "",
        "https://pages.example/a b",
        "https://pages.example/a\tb",
        "https://pages.example/a\nb",
        "https://pages.example/\"a\"",
        "https://pages.example/'a'",
        "https://pages.example/`a`",
        "https://pages.example/a\\b",
        "https://pages.example/\u{e9}",
        "https://pages.example/a\u{7f}",
        long.as_str(),
    ] {
        assert_eq!(
            page_asked(&socket, word).await.map(|came| came.ended),
            Err(NO_WORD.to_owned()),
            "{word:?} is in no shape a word has, and is refused as that"
        );
    }
    assert_eq!(kept_runs(&socket), 0, "and nothing was run or kept as run");
}

#[tokio::test]
async fn a_word_is_refused_an_act_that_takes_none_and_an_act_that_takes_one_runs_with_no_less() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_page_read(&socket);
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let handed = act_with("says-so", "skiff", "https://pages.example/").expect("an ask");
    assert_eq!(
        (asked_through(socket.clone(), handed).await).map(|came| came.ended),
        Err(
            "skiff's act says-so takes no word, and this ask hands it one, so nothing is \
             run: ask it by its name alone, as `mycelium act says-so --on skiff`"
                .to_owned()
        ),
        "a word is never dropped: an act that takes none refuses the ask that hands one"
    );
    assert_eq!(
        (asked_through(socket.clone(), act_of(ACT, "skiff")).await).map(|came| came.ended),
        Err(
            "skiff's act reads-a-page takes one word, an https address, and this ask \
             hands it none, so nothing is run: ask it as `mycelium act reads-a-page --on \
             skiff -- https://HOST/PAGE`"
                .to_owned()
        ),
        "and one that takes a word is never run without it"
    );
    assert_eq!(kept_runs(&socket), 0, "neither ran");
}

// A refusal names the hosts a word may be on, so its asker picks
// one, and a long declaration fills no refusal: the first eight are
// said, and how many more there are.
#[tokio::test]
async fn a_refused_word_is_told_the_first_eight_hosts_its_row_names_and_how_many_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let hosts: Vec<String> = (1..=10).map(|one| format!("p{one}.example")).collect();
    declares_acts(
        &socket,
        &json!({ACT: {"runs": [stored("printf"), "%s"], "takes": {"https": hosts}}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    assert_eq!(
        (page_asked(&socket, "https://pages.example/").await).map(|came| came.ended),
        Err(
            "skiff's act reads-a-page takes one https address whose host is one of: \
             p1.example, p2.example, p3.example, p4.example, p5.example, p6.example, \
             p7.example, p8.example and 2 more. This ask's word is no such address, so \
             nothing is run: ask it as `mycelium act reads-a-page --on skiff -- \
             https://HOST/PAGE`"
                .to_owned()
        ),
        "ten hosts are said as the first eight and two more"
    );
    let came = page_asked(&socket, "https://p10.example/").await;
    assert_eq!(
        came.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "and a host past the eighth is one its word may be on all the same"
    );
}

/// Stands this process as a command of the one session `s-one`,
/// whose presence in `store` says it runs in `fence`.
pub(super) fn asks_as_a_session_in(store: &Memory, socket: &Path, fence: &str) {
    store.start_here(
        "s-one",
        json!({"session": "s-one", "addresses": [], "groups": [],
               "busy": false, "state": "listening", "fence": fence,
               "at": jiff::Timestamp::now().to_string(),
               "owner": {"pid": P7101, "startTicks": started_at(P7101),
                         "host": "work"}}),
        true,
    );
    asks_below(socket, P7101);
    holds_log(socket, P7101, "s-one");
}

// A strictly fenced session reads what is not the person's, and an
// act that takes a word reads the person's own for whoever asks:
// what one reads the other could be told to send. Only the harness
// kept the two apart, so a command in such a fence that reached the
// node asked the act itself. The node that judges the asker refuses
// it a word, and so every act that takes one.
#[tokio::test]
async fn an_asker_judged_strictly_fenced_hands_an_act_no_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_page_read(&socket);
    let store = Memory::default();
    asks_as_a_session_in(&store, &socket, "strict");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    assert_eq!(
        (page_asked(&socket, "https://pages.example/").await).map(|came| came.ended),
        Err(
            "this node judges its asker strictly fenced, and such an asker hands an act no \
             word, since the act may read for it what is the person's, so nothing is \
             asked: ask it from a session fenced looser than strict"
                .to_owned()
        ),
        "a strictly fenced asker is refused the word before any machine is asked"
    );
    assert_eq!(kept_runs(&socket), 0, "and nothing ran");
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        came.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "an act that takes no word runs for it as before: the declaration is the grant"
    );
}

#[tokio::test]
async fn an_asker_judged_fenced_looser_hands_an_act_its_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_a_page_read(&socket);
    let store = Memory::default();
    asks_as_a_session_in(&store, &socket, "fence");
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let came = page_asked(&socket, "https://pages.example/").await;
    assert_eq!(
        came.map(|came| came.ended),
        Ok(Some(Ran::Exited(0))),
        "a session in the agent fence asks an act with its word"
    );
}

// A worker's session asks through the machine that made it, and a
// link's end asks for the machine it reaches: the word crosses with
// the act's name, and nothing else the run said does.
#[tokio::test]
async fn an_acts_word_crosses_a_link_with_its_name_and_is_judged_where_it_is_declared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let kestrel = shared.asks.running_as("kestrel", vec![Ran::Exited(0)]);
    let word = "https://pages.example/a";
    let mut said = serde_json::to_value(act_as_a_run(ACT, "kestrel")).expect("JSON");
    said["act"]["with"] = json!(word);
    let said: Run = serde_json::from_value(said).expect("a run saying its act's word reads");
    let (on, mut says) = shared.run(said).await.expect("skiff asks it of kestrel");
    assert_eq!(on, "kestrel", "it runs on the machine it names");
    assert_eq!(next_said(&mut says).await, Some(Ran::Exited(0)));
    let crossed = {
        let asked = kestrel.lock().expect("what kestrel was asked");
        let [(crossed, _)] = asked.as_slice() else {
            panic!("kestrel is asked one run: {}", asked.len());
        };
        serde_json::to_value(crossed).expect("JSON")
    };
    assert_eq!(
        crossed["act"],
        json!({"name": ACT, "with": word}),
        "what crosses is the act's name and its word: skiff declares no such act and \
         judges no word of another machine's"
    );
    drop(says);
    declares_acts(
        &dir.path().join("node.sock"),
        &json!({ACT: {"runs": [stored("printf"), "%s"], "takes": {"https": ["pages.example"]}}}),
    );
    let mut carried = serde_json::to_value(act_as_a_run(ACT, "skiff")).expect("JSON");
    carried["from"] = json!("kestrel");
    carried["act"] = json!({"name": ACT, "asker": "K3STR1", "with": word});
    let carried: Run = serde_json::from_value(carried).expect("a run saying its act reads");
    let (on, mut says) = shared
        .run(carried)
        .await
        .expect("skiff runs what it declares");
    assert_eq!(on, "skiff", "a link's end pins it here");
    let Some(Ran::Out(piece)) = next_said(&mut says).await else {
        panic!("its program says its last word");
    };
    assert_eq!(
        run::bytes(&piece).expect("base64"),
        word.as_bytes(),
        "and here its program is handed the word another machine's session asked with"
    );
}
