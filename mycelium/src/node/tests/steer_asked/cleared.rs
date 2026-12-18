//! What a cleared answer bears and grants as a node tells it. The
//! person's surface clears an ask held in an open panel by an answer
//! that says `"cleared": true` in place of a choice and of words: the
//! node writes it into its session's inbox as it was said, bearing
//! who asked as any answer the person's surface asks does, and
//! nothing else. And it releases nothing of a secret ask: the
//! command a node runs for that ask goes on unanswered through a
//! cleared answer to its want, which crosses to the asking session's
//! machine bearing no line, and the command's own line is the only
//! answer that says a secret's command ran.

use super::*;

/// The one steer in the inbox `address` has under `inboxes`.
fn the_one_in(inboxes: &Path, address: &str) -> Value {
    let mut held = held_in(&inboxes.join(address));
    let (Some(steer), None) = (held.pop(), held.pop()) else {
        panic!("wanted one steer in {address}'s inbox under {inboxes:?}");
    };
    steer
}

#[tokio::test]
async fn a_cleared_answer_the_persons_surface_asks_is_written_as_said_bearing_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir, By::Person);
    let clearing = json!({"act": "answer", "want": "question@2026-12-02T19:00:00.000Z",
                          "raised": 3, "cleared": true, "from": "person",
                          "at": "2026-12-02T19:30:00.000Z", "id": "talk-1"});
    let answer = answered_telling(&skiff, ADDRESS, Some("launcher"), clearing.clone()).await;
    assert_eq!(
        answer,
        json!({"Ok": {"Steered": {"machine": "skiff", "surface": "launcher"}}}),
        "wanted the cleared answer told, its surface proved"
    );
    let mut written = the_one_in(&dir.join("steer"), ADDRESS);
    let asked = written
        .as_object_mut()
        .and_then(|line| line.remove("asked"));
    let asked = asked.unwrap_or_else(|| panic!("wanted its line to bear who asked: {written}"));
    assert_eq!(
        (&asked["by"], &asked["surface"]),
        (&json!("person"), &json!("launcher")),
        "wanted the person's launcher laid on it, as on any answer it asks: {asked}"
    );
    assert_eq!(
        written, clearing,
        "wanted the rest as it was said, its talk's id too: no choice, no words, nothing typed"
    );
}

/// Waits, within the case's patience, until `file` stands.
async fn stands(file: &Path) {
    // Nothing tells the test when a command it didn't start has
    // written a file, so it looks again every few milliseconds.
    let waited = tokio::time::timeout(PATIENCE, async {
        while !file.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    waited
        .await
        .unwrap_or_else(|_| panic!("wanted {file:?} to stand within the case's patience"));
}

/// Kestrel and skiff under `dir`, linked, kestrel holding the
/// session SAK9FZ that wants the secret ask `want`, and skiff
/// running for each secret ask a command that says it began, as
/// the file `began`, then waits to be let through by the file
/// `gate`, as one that shows the person an ask waits for their
/// word. It waits a minute at most, so none outlives a case that
/// failed. Answers both sockets, skiff's first, and what keeps
/// each node up.
fn linked_asking(dir: &Path, want: &str) -> ([PathBuf; 2], impl Sized) {
    let far_socket = dir.join("kestrel").join("work.sock");
    let near_socket = dir.join("skiff").join("work.sock");
    for machine in ["kestrel", "skiff"] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir.join(machine))
            .expect("the node's folder");
    }
    let command = format!(
        "cat > /dev/null; : > {}; n=0; until [ -e {} ] || [ $n -ge 60 ]; do \
         sleep 1; n=$((n + 1)); done; echo '{{\"state\":\"ran\"}}'",
        dir.join("began").display(),
        dir.join("gate").display()
    );
    fs::write(near_socket.with_file_name("secret-asks"), command).expect("a command");
    let far_store = Memory::default();
    let held = hold_a_session(dir, &far_store);
    let wanting = json!({
        "session": "0e50", "addresses": ["SAK9FZ"], "at": "2026-10-29T06:00:00Z",
        "owner": {"pid": P4242},
        "wanting": [{"id": want, "kind": "secret-ask", "since": "2026-10-29T06:00:00Z",
                     "asked": "{}"}],
    });
    far_store.start_here("0e50", wanting, true);
    std::os::unix::fs::symlink(&held, held_of(&far_socket)).expect("the holds are linked");
    let far = alone(&far_store, "kestrel", &far_socket);
    let dial = Piped {
        machine: "kestrel",
        store: far_store.clone(),
        socket: far_socket.clone(),
        held,
        proven: false,
        asks_back: false,
        shares: None,
    };
    let near_store = Memory::default();
    let near = node(&near_store, "skiff", vec![dial], None, &near_socket);
    ([near_socket, far_socket], (far, near))
}

#[tokio::test]
async fn a_cleared_answer_to_a_secret_ask_releases_nothing_its_command_did_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let want = "secret-ask@2026-10-29T06:00:00Z";
    let ([near_socket, far_socket], _nodes) = linked_asking(dir.path(), want);
    listed(near_socket.clone(), "0e50").await;
    stands(&dir.path().join("began")).await;

    let clearing = json!({"act": "answer", "want": want, "raised": 1, "cleared": true,
                          "from": "OAR001"});
    let asked = Request::Steer(Tell::to("SAK9FZ", clearing.clone()));
    assert_eq!(
        ask(near_socket, asked).await,
        Ok(Response::Steered {
            machine: "kestrel".to_owned(),
            by: None,
            carries_on: false,
            carries_with: false,
            surface: None,
        }),
        "wanted the cleared answer told where its session runs"
    );
    let inboxes = inboxes(&far_socket);
    assert_eq!(
        the_one_in(&inboxes, "SAK9FZ"),
        clearing,
        "wanted it alone in the inbox, as said: no line of a command's"
    );
    let answered = "the secret ask from SAK9FZ on kestrel was answered";
    assert_eq!(
        crate::lines::said_holding(answered),
        Vec::<String>::new(),
        "wanted the ask's command unanswered through the clearing"
    );

    // Let through, the command answers, and only that says it ran.
    fs::write(dir.path().join("gate"), "").expect("the command is let through");
    node_says(answered).await;
    let ran = json!({"act": "answer", "want": want, "other": r#"{"state":"ran"}"#,
                     "from": "machine"});
    let left = held_in(&inboxes.join("SAK9FZ"));
    assert!(
        left.len() == 2 && left.contains(&clearing) && left.contains(&ran),
        "wanted the command's own line beside the clearing, and nothing else: {left:?}"
    );
}
