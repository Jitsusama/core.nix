//! What `mycelium sprout` says last of the session it started: the
//! address it is present as, as the node that answered proved it, and
//! the words that open it in the portal, which name the realm and
//! the socket the sprout was asked by; and what it says where the
//! node said none, before it asks, and as JSON.
//!
//! The person, 10 December 2026: "i don't like how the mycelium
//! sprout command does not give me any output that helps me feed
//! things into the portal if i want to open up a buffer on it". Its
//! last line was the words that join the session's hold, and the
//! address the portal opens a cell by was said nowhere: the node had
//! it, off the watch that proves a sprout's session present, and
//! dropped it.

use std::io::{BufRead as _, BufReader};
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::Duration;

mod sprout;

use sprout::{Answer, always, checkout_on_tern, node_answering, worker_sprout, worker_sprouts};

/// What a node answers a sprout whose session was present as
/// `address`, in `folder`; or, told none, as a node from before a
/// sprout's answer said one.
fn present_as(folder: &Path, address: Option<&str>) -> serde_json::Value {
    let mut started = serde_json::json!({
        "machine": "tern",
        "held": "5e55",
        "folder": folder,
        "attach": ["mycelium", "--realm", "work", "attach", "5e55"],
    });
    if let Some(address) = address {
        started["address"] = address.into();
    }
    serde_json::json!({"Ok": {"Started": started}})
}

/// The words that name `socket` as the node's own to a sprout, as the
/// person names one.
fn at(socket: &Path) -> [&str; 2] {
    ["--socket", socket.to_str().expect("a socket said in words")]
}

/// What a sprout from `rows` said, asked of a node at `socket` that
/// answers `answer`.
fn said_of(home: &Path, rows: &Path, socket: &Path, answer: serde_json::Value) -> Vec<String> {
    let _asked = node_answering(socket, vec![always(answer)]);
    let (ran, said) = worker_sprouts(home, rows, None, &at(socket));
    assert!(ran, "it started: {said}");
    said.lines().map(str::to_owned).collect()
}

/// What `mycelium sprout -o json` prints once it has started, asked
/// of a node at `socket` that answers `answer`: its one line of
/// JSON, read.
fn printed_as_json(
    home: &Path,
    rows: &Path,
    socket: &Path,
    answer: &serde_json::Value,
) -> serde_json::Value {
    let _asked = node_answering(socket, vec![always(answer.clone())]);
    let [named, at] = at(socket);
    let ran = worker_sprout(home, rows, None, &[named, at, "-o", "json"])
        .output()
        .expect("mycelium runs");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success(), "it started: {said}");
    let printed = String::from_utf8_lossy(&ran.stdout);
    serde_json::from_str(printed.trim_end()).expect("one line of JSON")
}

/// The line before the last of what a sprout `said`. One that said
/// fewer than two lines fails here in words that show what it said,
/// where taking the line by its place would name a subtraction alone.
fn before_last<S: AsRef<str> + std::fmt::Debug>(said: &[S]) -> &str {
    said.len().checked_sub(2).map_or_else(
        || panic!("it said fewer than two lines, so none stands before the last: {said:?}"),
        |at| said[at].as_ref(),
    )
}

#[test]
fn a_sprout_says_last_the_address_it_is_present_as_and_what_opens_it() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("now.sock");

    let said = said_of(
        home.path(),
        &rows,
        &socket,
        present_as(&rows, Some("TEA001")),
    );

    // The socket the sprout named is said with the realm: the portal
    // asked of another node finds no such cell.
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            format!(
                "mycelium sprout: it is present as TEA001; open it with: portal --realm work \
                 --socket {} TEA001 (inside a portal on that socket: :e TEA001)",
                socket.display()
            )
            .as_str()
        ),
        "{said:?}"
    );
    let before = before_last(&said);
    assert!(
        before.starts_with("mycelium sprout: started on tern in "),
        "where it started is said the line before: {said:?}"
    );
}

/// The last line is read in one terminal and typed in another, whose
/// shell may hold another realm, and the portal looks for an address
/// on one realm's node alone. So the line says the realm the sprout
/// itself asked its node in, and no socket where it named none.
#[test]
fn a_sprout_asked_by_its_realm_alone_says_that_realm_with_what_opens_it() {
    let (home, rows) = checkout_on_tern();
    let sockets = home.path().join("r/mycelium");
    std::fs::create_dir_all(&sockets).expect("the folder a realm's socket stands in");
    let answer = present_as(&rows, Some("TEA001"));
    let _asked = node_answering(&sockets.join("work.sock"), vec![always(answer)]);

    let (ran, said) = worker_sprouts(home.path(), &rows, None, &[]);

    assert!(ran, "it started: {said}");
    assert_eq!(
        said.lines().last(),
        Some(
            "mycelium sprout: it is present as TEA001; open it with: portal --realm work \
             TEA001 (inside a portal of that realm: :e TEA001)"
        ),
        "{said}"
    );
}

/// A portal told a socket keeps nothing of the realm's buffers, so
/// a sprout that named the realm's own socket outright is told the
/// realm alone, which reaches the same node.
#[test]
fn a_sprout_naming_its_realms_own_socket_says_the_realm_alone() {
    let (home, rows) = checkout_on_tern();
    let sockets = home.path().join("r/mycelium");
    std::fs::create_dir_all(&sockets).expect("the folder a realm's socket stands in");

    let said = said_of(
        home.path(),
        &rows,
        &sockets.join("work.sock"),
        present_as(&rows, Some("TEA001")),
    );

    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "mycelium sprout: it is present as TEA001; open it with: portal --realm work \
             TEA001 (inside a portal of that realm: :e TEA001)"
        ),
        "{said:?}"
    );
}

/// A socket's path is the person's own word, and one that holds a
/// space typed as it is would be other words: the line types no path
/// it can't type whole, and says what the portal is to be given.
#[test]
fn a_sprout_asked_by_a_socket_no_line_types_whole_is_given_no_command() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("a b.sock");

    let said = said_of(
        home.path(),
        &rows,
        &socket,
        present_as(&rows, Some("TEA001")),
    );

    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "mycelium sprout: it is present as TEA001; open it with portal, given --realm \
             work, the --socket this was asked of and TEA001 (inside a portal on that \
             socket: :e TEA001)"
        ),
        "{said:?}"
    );
}

/// A node from before a sprout's answer said an address says none,
/// and so does one that lists more than one session in the start's
/// hold: the last line says so of both, since the answer tells them
/// apart by nothing, and that the words above join it.
#[test]
fn a_sprout_answered_no_address_says_last_that_none_is_said() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("before.sock");

    let said = said_of(home.path(), &rows, &socket, present_as(&rows, None));

    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "mycelium sprout: no address is said for it: the node that answered is from \
             before a sprout's answer says one, or lists more than one session in its hold; \
             join it with the words above"
        ),
        "{said:?}"
    );
}

/// A session's presence is its own word, so an address may hold what
/// a shell would run. The last line tells the person what to type:
/// one that isn't letters and digits alone is shown as it is, and no
/// words to type are made of it.
#[test]
fn an_address_that_is_no_address_as_typed_is_given_no_words_to_type() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("odd.sock");

    let said = said_of(
        home.path(),
        &rows,
        &socket,
        present_as(&rows, Some("TEA; rm -r ~")),
    );

    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "mycelium sprout: it is present as \"TEA; rm -r ~\", which is no cell's address \
             as one is typed, so no words here open it; join it with the words above"
        ),
        "{said:?}"
    );
}

/// A presence may say megabytes as its address, and the last line is
/// read by a person: one that is no address is shown by its first
/// characters, twice the longest a cell's address is, and the line
/// says how many bytes more there were.
#[test]
fn an_address_that_is_none_is_shown_by_its_first_characters_alone() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("long.sock");
    let long = "x;".repeat(200);

    let said = said_of(home.path(), &rows, &socket, present_as(&rows, Some(&long)));

    let shown = "x;".repeat(32);
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            format!(
                "mycelium sprout: it is present as \"{shown}\" and 336 more bytes, which is \
                 no cell's address as one is typed, so no words here open it; join it with \
                 the words above"
            )
            .as_str()
        ),
        "{said:?}"
    );
}

/// An address as it is typed is letters and digits alone, 32 at
/// most. One letter past that, or one byte that is neither, and the
/// last line gives no words to type.
#[test]
fn an_address_a_letter_too_long_or_holding_another_byte_is_given_no_words_to_type() {
    let (home, rows) = checkout_on_tern();
    for (address, name) in [
        ("A".repeat(33), "past.sock"),
        ("TEA-01".to_owned(), "dash.sock"),
    ] {
        let socket = home.path().join(name);

        let said = said_of(
            home.path(),
            &rows,
            &socket,
            present_as(&rows, Some(&address)),
        );

        assert_eq!(
            said.last().map(String::as_str),
            Some(
                format!(
                    "mycelium sprout: it is present as \"{address}\", which is no cell's \
                     address as one is typed, so no words here open it; join it with the \
                     words above"
                )
                .as_str()
            ),
            "{said:?}"
        );
    }
}

/// The node answers a sprout only once a session of it is present,
/// which may be minutes where a room cuts a tree first, so the
/// command says what it waits on before it asks: a node that holds
/// its answer until that line is read still hears it read.
#[test]
fn a_sprout_says_what_it_waits_on_before_the_node_answers() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("slow.sock");
    let (read, heard) = mpsc::channel::<()>();
    let (told, in_time) = mpsc::channel();
    let started = present_as(&rows, Some("TEA001"));
    let waits: Answer = Box::new(move |_| {
        let _ = told.send(heard.recv_timeout(Duration::from_secs(10)).is_ok());
        started
    });
    let _asked = node_answering(&socket, vec![waits]);
    let mut sprouting = worker_sprout(home.path(), &rows, None, &at(&socket))
        .stderr(Stdio::piped())
        .spawn()
        .expect("mycelium runs");
    let said = BufReader::new(sprouting.stderr.take().expect("what it says is a pipe"));

    let mut lines = Vec::new();
    for line in said.lines() {
        let line = line.expect("a line it said");
        if line == "mycelium sprout: asking the node, which answers once a session of it is present"
        {
            let _ = read.send(());
        }
        lines.push(line);
    }

    assert!(sprouting.wait().expect("it ends").success(), "{lines:?}");
    assert_eq!(
        in_time.recv_timeout(Duration::from_secs(10)),
        Ok(true),
        "it said what it waits on before the node answered: {lines:?}"
    );
}

/// As JSON the answer is printed as the node said it, so the address
/// is the `Started`'s `address`, and no key where the node said none.
#[test]
fn a_sprout_asked_for_json_prints_the_address_as_the_node_said_it() {
    let (home, rows) = checkout_on_tern();
    for (address, name) in [(Some("TEA001"), "now.sock"), (None, "before.sock")] {
        let socket = home.path().join(name);
        let _asked = node_answering(&socket, vec![always(present_as(&rows, address))]);
        let [named, at] = at(&socket);
        let ran = worker_sprout(home.path(), &rows, None, &[named, at, "-o", "json"])
            .output()
            .expect("mycelium runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(ran.status.success(), "it started: {said}");
        // Beside the answer it says what it waits on, as it does in
        // words, and nothing of what opens the session: the answer
        // holds the address for whatever reads it.
        assert!(
            said.contains("mycelium sprout: asking the node, which answers once"),
            "what it waits on is said as JSON is asked for too: {said}"
        );
        assert!(
            !said.contains("it is present as") && !said.contains("no address is said"),
            "the last line of words isn't said beside the JSON: {said}"
        );

        let printed = String::from_utf8_lossy(&ran.stdout);
        let answer: serde_json::Value =
            serde_json::from_str(printed.trim_end()).expect("one line of JSON");
        assert_eq!(
            answer,
            present_as(&rows, address),
            "the answer as the node said it: {printed}"
        );
    }
}

/// A node built after this command may say more of a start than it
/// knows, as one of now says an address to a command from before:
/// the answer is read by what the command does know.
#[test]
fn a_sprout_reads_an_answer_that_says_a_key_it_doesnt_know() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("later.sock");
    let mut answer = present_as(&rows, None);
    answer["Ok"]["Started"]["said_later"] = serde_json::json!({"by": "a node built after"});

    let said = said_of(home.path(), &rows, &socket, answer);

    assert!(
        said.iter().any(|line| {
            line.starts_with("mycelium sprout: started on tern in ")
                && line.ends_with("; join it with: mycelium --realm work attach 5e55")
        }),
        "it started, and says the words that join it: {said:?}"
    );
}

/// Where the last line has no words that open the session, it sends
/// the person to the words above: so the line before it still says
/// the words that join the hold, of an answer that says no address
/// and of one whose address is none as one is typed.
#[test]
fn a_sprout_given_no_words_that_open_it_says_the_words_that_join_it() {
    let (home, rows) = checkout_on_tern();
    for (address, name) in [(None, "before.sock"), (Some("TEA; rm -r ~"), "odd.sock")] {
        let socket = home.path().join(name);

        let said = said_of(home.path(), &rows, &socket, present_as(&rows, address));

        assert!(
            said.last()
                .is_some_and(|last| last.ends_with("join it with the words above")),
            "the last line sends the person to the words above: {said:?}"
        );
        let before = before_last(&said);
        assert!(
            before.starts_with("mycelium sprout: started on tern in ")
                && before.ends_with("; join it with: mycelium --realm work attach 5e55"),
            "the words above are the words that join it: {said:?}"
        );
    }
}

/// The words that join a hold on a room run to hundreds of letters
/// nobody types, and stood above the one line the person acts on.
/// The person, 10 December 2026: "i don't like how the mycelium
/// sprout command does not give me any output that helps me feed
/// things into the portal". So where the last line says what opens
/// the session, the line before says where it started and no more,
/// and no line says the words that join it: `-o json` prints them
/// and `--join` runs them.
#[test]
fn a_sprout_that_says_what_opens_it_says_no_words_that_join_it() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("named.sock");

    let said = said_of(
        home.path(),
        &rows,
        &socket,
        present_as(&rows, Some("TEA001")),
    );

    assert!(
        said.last()
            .is_some_and(|last| last.contains("open it with: portal --realm work")),
        "the last line says what opens it: {said:?}"
    );
    assert_eq!(
        before_last(&said),
        format!("mycelium sprout: started on tern in {}", rows.display()),
        "the line before says where it started and no more: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("join it with")),
        "no line says words that join it: {said:?}"
    );
}

/// What a sprout asked `--in none` said, of a node at `socket` that
/// began it in `folder`, present as TEA001.
fn said_of_none(home: &Path, rows: &Path, socket: &Path, folder: &Path) -> Vec<String> {
    let _asked = node_answering(socket, vec![always(present_as(folder, Some("TEA001")))]);
    let [flag, named] = at(socket);
    let (ran, said) = worker_sprouts(home, rows, None, &[flag, named, "--in", "none"]);
    assert!(ran, "it started: {said}");
    said.lines().map(str::to_owned).collect()
}

/// The person, 10 December 2026: "it is possible that I will something
/// need to sprout something with no repo associated with it". A sprout
/// asked `--in none` was refused before any node was asked. It is
/// answered as any other: its last line ends with the words that open
/// it in a portal, the line before says the folder of its own it began
/// in, and no line says that folder isn't the one asked, though the
/// node that began it names it by an id of its own making.
#[test]
fn a_sprout_asked_for_no_repository_says_last_what_opens_it() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("none.sock");
    let own = home
        .path()
        .join(".local/state/mycelium-sprouts/sprout-1796972400000-0badcafe");

    let said = said_of_none(home.path(), &rows, &socket, &own);

    assert_eq!(
        said.last().map(String::as_str),
        Some(
            format!(
                "mycelium sprout: it is present as TEA001; open it with: portal --realm work \
                 --socket {} TEA001 (inside a portal on that socket: :e TEA001)",
                socket.display()
            )
            .as_str()
        ),
        "{said:?}"
    );
    assert_eq!(
        before_last(&said),
        format!("mycelium sprout: started on tern in {}", own.display()),
        "the line before says the folder of its own: {said:?}"
    );
    assert!(
        !said
            .iter()
            .any(|line| line.contains("not the folder asked")),
        "no line says it began elsewhere than asked: {said:?}"
    );
}

/// A room's launcher begins each session with no tree in its sessions'
/// account's home, and its node can't make a folder there. So a sprout
/// with no repository that lands on one begins in that home, and its
/// asker is told so in words that are true of it: the folder asked
/// wasn't one that machine lacked, and no guard ends the session.
#[test]
fn a_sprout_with_no_repository_begun_in_a_machines_home_is_told_so_plainly() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("room.sock");

    let said = said_of_none(home.path(), &rows, &socket, Path::new("/home/worker"));

    assert!(
        said.last()
            .is_some_and(|last| last.contains("open it with: portal --realm work")),
        "the last line says what opens it: {said:?}"
    );
    assert!(
        said.iter().any(|line| line
            == "mycelium sprout: tern makes no folder for work with no repository, so it \
                began in /home/worker, as its sessions with no tree do"),
        "it says where it began and why: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("its guard ends it")),
        "and nothing of a guard: {said:?}"
    );
}

/// What a node answers a sprout whose session a launcher its machine
/// declares began as another account, present as `address`: `folder`
/// as that node says it, and the tree cut for it, by its name and
/// its zone, where one was.
fn launched_in(
    folder: &Path,
    tree: Option<(&str, &str)>,
    address: Option<&str>,
) -> serde_json::Value {
    let mut answer = present_as(folder, address);
    answer["Ok"]["Started"]["launched"] = true.into();
    if let Some((name, zone)) = tree {
        answer["Ok"]["Started"]["tree"] = serde_json::json!({"name": name, "zone": zone});
    }
    answer
}

/// A worker machine's launcher cuts a tree for a sprout and begins
/// its session there as another account, where the node can't read,
/// so the node answered the checkout the tree was cut from as the
/// folder it began in. The sprout said that folder as where it
/// started, which it wasn't, and that it wasn't the folder asked,
/// with a guard that would end it, which none does. Where the node
/// says the tree, the sprout says the tree, by its name and its
/// zone, and judges no folder, whether or not that node says the
/// launcher too.
#[test]
fn a_sprout_begun_in_a_tree_cut_for_it_says_the_tree_and_judges_no_folder() {
    let (home, rows) = checkout_on_tern();
    let cut_from = Path::new("/home/worker/checkout");
    let tree = Some(("sprout-0badcafe", "areas/tools"));
    let joined = "; join it with: mycelium --realm work attach 5e55";
    for (address, launched, name, after) in [
        (Some("TEA001"), true, "tree.sock", ""),
        (Some("TEA001"), false, "unsaid.sock", ""),
        (None, true, "before.sock", joined),
    ] {
        let socket = home.path().join(name);

        let mut answer = launched_in(cut_from, tree, address);
        answer["Ok"]["Started"]["launched"] = launched.into();
        let said = said_of(home.path(), &rows, &socket, answer);

        assert_eq!(
            before_last(&said),
            format!(
                "mycelium sprout: started on tern in a tree sprout-0badcafe cut for \
                 areas/tools{after}"
            ),
            "the line before the last names the tree and its zone, and no folder: {said:?}"
        );
        assert!(
            !said
                .iter()
                .any(|line| line.contains("not the folder asked")),
            "no line says it began elsewhere than asked: {said:?}"
        );
        assert!(
            !said.iter().any(|line| line.contains("its guard ends it")),
            "and nothing of a guard: {said:?}"
        );
    }
}

/// A start placed on another machine is answered by that machine's
/// node before its cut runs, and the node asked here passes the
/// answer on: the tree it says is the one asked for, which the cut
/// may not have made. The sprout said it as cut. It says it as asked
/// for, of a machine other than the one it was asked on, and still
/// judges no folder.
#[test]
fn a_sprout_begun_on_another_machine_says_its_tree_as_asked_for_and_not_as_cut() {
    let (home, rows) = checkout_on_tern();
    let cut_from = Path::new("/home/worker/checkout");
    let tree = Some(("sprout-0badcafe", "areas/tools"));
    let joined = "; join it with: mycelium --realm work attach 5e55";
    for (address, name, after) in [
        (Some("TEA001"), "afar.sock", ""),
        (None, "afar-before.sock", joined),
    ] {
        let socket = home.path().join(name);
        let mut answer = launched_in(cut_from, tree, address);
        answer["Ok"]["Started"]["machine"] = "skiff".into();

        let said = said_of(home.path(), &rows, &socket, answer);

        assert_eq!(
            before_last(&said),
            format!(
                "mycelium sprout: started on skiff, which was asked to cut it a tree \
                 sprout-0badcafe for areas/tools{after}"
            ),
            "the line before the last says the tree as asked of skiff, not as cut: {said:?}"
        );
        assert!(
            !said
                .iter()
                .any(|line| line.contains("not the folder asked")),
            "no line says it began elsewhere than asked: {said:?}"
        );
    }
}

/// Where a launcher began the session and cut it no tree, the folder
/// the node answers is the one that launcher was asked to begin it
/// in, and where it began the node can't read. So the sprout says it
/// as that, and neither as where it started nor as a folder other
/// than the one asked, of a sprout with a repository and of one
/// with none.
#[test]
fn a_sprout_a_launcher_began_says_the_folder_the_launcher_was_asked_for() {
    let (home, rows) = checkout_on_tern();
    for (none, name) in [(false, "launched.sock"), (true, "unhoused.sock")] {
        let socket = home.path().join(name);
        let answer = launched_in(Path::new("/home/worker"), None, Some("TEA001"));
        let _asked = node_answering(&socket, vec![always(answer)]);
        let [flag, named] = at(&socket);
        let words: &[&str] = if none {
            &[flag, named, "--in", "none"]
        } else {
            &[flag, named]
        };

        let (ran, said) = worker_sprouts(home.path(), &rows, None, words);

        assert!(ran, "it started: {said}");
        let said: Vec<&str> = said.lines().collect();
        assert_eq!(
            before_last(&said),
            "mycelium sprout: started on tern; its launcher was asked to begin it in \
             /home/worker",
            "the line before the last says what the launcher was asked: {said:?}"
        );
        assert!(
            !said
                .iter()
                .any(|line| line.contains("not the folder asked")),
            "no line says it began elsewhere than asked: {said:?}"
        );
        assert!(
            !said.iter().any(|line| line.contains("makes no folder")),
            "nor that its machine makes no folder for it: {said:?}"
        );
    }
}

/// As JSON the answer is printed as the node said it, so what reads
/// it learns that a launcher began the session, and the tree cut for
/// it, as it learns the address.
#[test]
fn a_sprout_asked_for_json_prints_the_launcher_and_the_tree_as_the_node_said_them() {
    let (home, rows) = checkout_on_tern();
    let cut_from = Path::new("/home/worker/checkout");
    for (tree, name) in [
        (Some(("sprout-0badcafe", "areas/tools")), "tree.sock"),
        (None, "launched.sock"),
    ] {
        let socket = home.path().join(name);
        let answer = launched_in(cut_from, tree, Some("TEA001"));

        let read = printed_as_json(home.path(), &rows, &socket, &answer);

        assert_eq!(read, answer, "wanted the answer as the node said it");
    }
}

/// What a sprout says after where it started, of a start its node
/// answered as having no starter: why, who ends it, and the words
/// the person ends it by, which name its hold.
const NO_STARTER: &str = "; no session is proved to have asked for it, so it has no starter: its \
                          own session, its orchestrator or the person ends it, the person with \
                          `mycelium holds 5e55 end`";

/// A program no session's claim proves may ask a sprout, and the
/// node's book then names no starter of what began: a cell that asks
/// its end after is refused, with nothing said when it started. The
/// node says so in its answer, and the command says it where the
/// start is said, ahead of any words that join it, so whoever asked
/// knows then who ends it. Of an answer that says it has a starter,
/// as of one that says nothing, the line stands as it did.
#[test]
fn a_sprout_answered_as_having_no_starter_says_who_ends_it_where_it_says_it_started() {
    let (home, rows) = checkout_on_tern();
    let joins = "; join it with: mycelium --realm work attach 5e55";
    for (address, no_starter, name, ends) in [
        (
            Some("TEA001"),
            true,
            "unstarted.sock",
            NO_STARTER.to_owned(),
        ),
        (
            None,
            true,
            "unstarted-before.sock",
            format!("{NO_STARTER}{joins}"),
        ),
        (Some("TEA001"), false, "started.sock", String::new()),
    ] {
        let socket = home.path().join(name);
        let mut answer = present_as(&rows, address);
        answer["Ok"]["Started"]["no_starter"] = no_starter.into();

        let said = said_of(home.path(), &rows, &socket, answer);

        assert_eq!(
            before_last(&said),
            format!(
                "mycelium sprout: started on tern in {}{ends}",
                rows.display()
            ),
            "where it started, then that it has no starter only where the node said so: {said:?}"
        );
    }
}

/// As JSON the answer is printed as the node said it, so what reads
/// it learns the start has no starter by the node's own key.
#[test]
fn a_sprout_asked_for_json_prints_that_it_has_no_starter_as_the_node_said_it() {
    let (home, rows) = checkout_on_tern();
    let socket = home.path().join("unstarted.sock");
    let mut answer = present_as(&rows, Some("TEA001"));
    answer["Ok"]["Started"]["no_starter"] = true.into();

    let read = printed_as_json(home.path(), &rows, &socket, &answer);

    assert_eq!(
        read, answer,
        "wanted the answer as the node said it, its word of no starter with it"
    );
}
