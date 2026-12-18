//! A line a program of this machine says that is no session. It has
//! no name of its own that another machine takes, so its node says
//! the line under the node's own name, with the program's label
//! beside it; and it says one only for a process of its own account
//! that runs in no hold here, since every machine takes the line as
//! that node's own. And the lines it says for an account the machine
//! declares for programs (`program/account.rs`).

mod account;

use super::no_further::{ASKER, worker};
use super::said_held::holds;
use super::*;
use crate::wire::{Reply, Request, Response};

/// What skiff refuses a program's line for the realm `home` in.
const NO_REALM: &str = "a program's line crosses no realm, and this one is for \"home\": skiff's \
                        node says it under its own name, which no flow carries; say it with no \
                        realm";

/// Skiff's node over `dir`, a worker's, asked by a process of the
/// node's own account that the kernel puts in no hold.
fn asked_by_its_account(dir: &Path, store: &Memory) -> Shared<Memory> {
    let mut skiff = worker(dir, store);
    skiff.client_user = Some(rustix::process::geteuid().as_raw());
    skiff
}

/// What `skiff`'s node answers a client's `Send` of a line to
/// TERN01 that names no sender and says each key of `beside` too.
fn says(skiff: &Shared<Memory>, beside: &Value) -> Reply {
    let mut send = json!({"from": "", "groups": ["peer.tern01"], "text": "the backup ran"});
    for (key, said) in beside.as_object().expect("keys to say beside it") {
        send[key] = said.clone();
    }
    let asked: Request = serde_json::from_value(json!({"Send": send})).expect("a send");
    skiff.answer(asked)
}

/// What `skiff` refuses a line of the program `backup` in, that
/// says each key of `beside` too.
fn refused(skiff: &Shared<Memory>, beside: &Value) -> Option<String> {
    let mut said = json!({"program": "backup"});
    for (key, value) in beside.as_object().expect("keys to say beside it") {
        said[key] = value.clone();
    }
    says(skiff, &said).err()
}

// A worker's line is taken elsewhere only from a session, or from
// its node. A program that is no session has neither name, so its
// node says the line as its own and writes which program said it,
// where a reader finds both. It is said on as any line of the
// node's is, to a session no machine here knows of too.
#[tokio::test]
async fn a_programs_line_is_said_under_its_nodes_own_name_with_its_label() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = asked_by_its_account(dir.path(), &store);
    skiff.machine = "skiff-two".to_owned();

    let answered = says(&skiff, &json!({"program": "nightly-backup"}));

    let Ok(Response::Sent(sent)) = &answered else {
        panic!("the line is sent: {answered:?}");
    };
    assert_eq!(sent.from, "mycelium@skiff_two", "the node's own name");
    let label = Some(&json!("nightly-backup"));
    assert_eq!(sent.rest.get("program"), label, "as its watchers hear it");
    let body = store.message(&sent.id).expect("the line is in the store");
    assert_eq!(body.get("program"), label, "as it is kept: {body}");
    assert!(
        !mesh::stays_here(&body, |_| None),
        "each end says it on: {body}"
    );
    assert!(skiff.takes(sent), "the node takes it as one it said");
}

// A label is read by programs and shown in a line's head, so it is
// short and of few letters, and one that isn't is refused whole: a
// label cut to fit would name another program.
#[tokio::test]
async fn a_label_is_at_most_32_of_few_letters_and_one_that_isnt_is_refused_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = asked_by_its_account(dir.path(), &store);
    let before = store.messages_put();
    let (longest, longer) = ("a".repeat(32), "a".repeat(33));

    for label in ["", "Backup", "back_up", "back up", longer.as_str()] {
        let refused = says(&skiff, &json!({"program": label})).err();
        let why = format!(
            "a program's label is 1 to 32 of a-z, 0-9 and -, which {label:?} isn't; say one \
             that is"
        );
        assert_eq!(refused, Some(why), "the label {label:?}");
    }
    let endless = says(&skiff, &json!({"program": "b".repeat(4000)})).err();
    let shown = format!(
        "a program's label is 1 to 32 of a-z, 0-9 and -, which {:?} isn't; say one that is",
        "b".repeat(33)
    );
    assert_eq!(endless, Some(shown), "no more of it is said than shows it");
    assert_eq!(store.messages_put(), before, "nothing of any is kept");

    let answered = says(&skiff, &json!({"program": longest}));
    let Ok(Response::Sent(sent)) = &answered else {
        panic!("a label of 32 is taken: {answered:?}");
    };
    assert_eq!(sent.rest.get("program"), Some(&json!(longest)), "whole");
}

// A session's line is said under its own name, which its presence
// vouches for on every machine: said as the node's, nobody could
// answer it.
#[tokio::test]
async fn a_process_in_a_hold_has_no_line_said_as_a_programs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = asked_by_its_account(dir.path(), &store);
    holds(dir.path(), "h-1", ASKER.unsigned_abs(), &["pi"]);
    let before = store.messages_put();

    let held = refused(&skiff, &json!({}));

    let why = "skiff says no program's line for a process in a hold here: a session says \
               under its own name; say it with --from and that name";
    assert_eq!(held.as_deref(), Some(why));
    assert_eq!(store.messages_put(), before, "nothing of it is kept");
}

// Every machine takes such a line as this node's own word, so only
// the node's own account has one said: a fenced session's account,
// or any other on the machine, would speak as the machine.
#[tokio::test]
async fn a_process_of_another_account_or_of_none_has_no_line_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = asked_by_its_account(dir.path(), &store);
    let before = store.messages_put();
    let anothers = "skiff says no program's line for another account than its node's: every \
                    machine would take the line as skiff's own; say it as the node's account";

    let own = skiff.client_user.expect("the node's own account");
    for account in [Some(own.wrapping_add(1)), None] {
        skiff.client_user = account;
        let other = refused(&skiff, &json!({}));
        assert_eq!(other.as_deref(), Some(anothers), "account {account:?}");
    }

    skiff.client = None;
    let unnamed = refused(&skiff, &json!({}));
    let nobodys = "skiff says no program's line where the kernel names no process asking, \
                   since it can't tell whose it is; say it at the node's own socket, on skiff";
    assert_eq!(unnamed.as_deref(), Some(nobodys));
    assert_eq!(store.messages_put(), before, "nothing of any is kept");
}

// The node's name is the sender, so a line that names another says
// two, and one for another realm would cross as the node's word,
// which no flow carries.
#[tokio::test]
async fn a_programs_line_names_no_sender_and_no_other_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = asked_by_its_account(dir.path(), &store);
    let before = store.messages_put();

    let named = refused(&skiff, &json!({"from": "WREN01"}));
    let sender = "a program's line names no sender, and this one names \"WREN01\": skiff's \
                  node says it under its own name; say it with --program alone";
    assert_eq!(named.as_deref(), Some(sender));
    let across = refused(&skiff, &json!({"realm": "home"}));
    assert_eq!(across.as_deref(), Some(NO_REALM));
    assert_eq!(store.messages_put(), before, "nothing of either is kept");

    let within = refused(&skiff, &json!({"realm": "work"}));
    assert_eq!(within, None, "its own realm is no other");
}

// A node sends a line for another realm across by a flow before it
// says it here, and a flow would carry a program's line as a line
// nobody said. So one asked at the node's socket is no crossing: it
// is refused there in the same words, and no flow is asked.
#[tokio::test]
async fn a_programs_line_for_another_realm_is_refused_at_the_socket_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let send = json!({
        "from": "", "groups": ["peer.tern01"], "text": "the backup ran",
        "realm": "home", "program": "backup",
    });
    let asked: Request = serde_json::from_value(json!({"Send": send})).expect("a send");

    let answered = ask(socket, asked).await;

    assert_eq!(answered.err().as_deref(), Some(NO_REALM));
    assert!(store.message_ids(0).is_empty(), "nothing of it is kept");
}
