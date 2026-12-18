//! A share of a quest made on an agents' machine that a session there asks
//! of its own node's worker socket: the node shares a quest whose record is
//! a folder of its own quests, with its handover alone, gives it to
//! no machine, lifts no stop of a person's and changes nothing of
//! one shared already.

use super::carries_itself::{asks, skiff_given_a_session_alone};
use super::*;
mod how;

/// A quest a session made on skiff.
const MADE: &str = "QEST-20261210-MADE01";

/// Where skiff's node keeps what it shares, under `dir`.
fn places(dir: &Path) -> PathBuf {
    dir.join("places")
}

/// The record of quest `id` as a session's making leaves one on skiff: a
/// folder of the machine's quests that nobody shared.
fn made_here(dir: &Path, id: &str) {
    let record = places(dir).join("quests").join(id);
    fs::create_dir_all(&record).expect("its folder");
    fs::write(record.join("README.md"), "# Made on a room\n").expect("its README");
}

/// The share of quest `id` a session asks of its node.
fn share_of(id: &str) -> Value {
    json!({"ShareOwn": {"quest": id}})
}

/// Where skiff's node keeps the ledger of quest `id` once it shares it.
fn ledger_of(dir: &Path, id: &str) -> PathBuf {
    let shared = places(dir).join("state").join("shared");
    shared.join(format!("{id}.json"))
}

/// What a session is told of a share of `id`, whose record is no folder
/// here.
fn no_folder(id: &str) -> String {
    format!(
        "{id} is no folder of this room's hyphae, so its node shares nothing of it. A seat's \
         share takes the id of a hypha whose record is a folder here, never a link or a file; \
         where {id} is right and nothing is kept under it here, no ask of a seat's shares it, \
         nor is it the person's to do by hand: tell your orchestrator, as a finding, that {id} \
         has no record on this room"
    )
}

/// What the node said of the share it made, or why it made none.
fn said_of(answer: &Value) -> Result<&str, &str> {
    match answer["Ok"]["Shared"]["said"].as_str() {
        Some(said) => Ok(said),
        None => Err(answer["Err"].as_str().expect("an answer says Ok or Err")),
    }
}

// A quest a session makes on a room is a folder nobody shared: the
// machine that made the room never hears of it, so it can be given
// to no other room and its seat can't be carried. On 10 December
// 2026 a seat's carry was refused so, and seven quests on four rooms
// waited on a hand. A seat's own `mycelium share` asks its node.
#[tokio::test]
async fn a_machines_session_asks_its_own_node_to_share_a_quest_made_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = skiff_given_a_session_alone(dir.path(), &store).await;
    made_here(dir.path(), MADE);
    let handover = places(dir.path())
        .join("scratch")
        .join(MADE)
        .join("handover");
    fs::create_dir_all(&handover).expect("its handover");
    fs::write(handover.join("note.md"), "a note\n").expect("a note in it");
    // A folder of its scratch beside the handover, which no ask names.
    let notes = handover.with_file_name("notes");
    fs::create_dir_all(&notes).expect("a folder beside its handover");
    fs::write(notes.join("kept.md"), "kept here\n").expect("a file in it");

    // One whose record is no folder of the machine's quests is refused.
    let none = "QEST-20261210-NONE01";
    let refused = asks(&here, share_of(none)).await;
    assert_eq!(
        said_of(&refused),
        Err(no_folder(none).as_str()),
        "a quest that isn't here is shared by no ask, which says who to tell"
    );
    assert!(
        !ledger_of(dir.path(), none).exists(),
        "and no ledger is made"
    );

    let before = crate::lines::said().len();
    let shared = asks(&here, share_of(MADE)).await;
    assert_eq!(
        said_of(&shared),
        Ok(
            "QEST-20261210-MADE01 is shared here, with its scratch's handover; kestrel, the \
            machine that made this room, takes it up at its next look where it holds no \
            hypha of that id and fewer than 1024 hyphae this room began stand there"
        ),
        "the one made here is shared, and nothing says the machine that made it holds it"
    );
    assert_eq!(shared["Ok"]["Shared"]["quest"], json!(MADE), "{shared}");
    assert!(ledger_of(dir.path(), MADE).exists(), "its ledger stands");
    let given = places(dir.path()).join("state").join("given");
    assert!(!given.exists(), "and it is given to no machine");
    let logged: Vec<String> = crate::lines::said()[before..]
        .iter()
        .filter(|line| line.contains("asked this node to share"))
        .cloned()
        .collect();
    assert_eq!(logged.len(), 1, "the log says the share once: {logged:?}");

    // Asked again, nothing changes: no byte of its ledger, no line.
    let ledger = fs::read(ledger_of(dir.path(), MADE)).expect("its ledger read");
    let before = crate::lines::said().len();
    let again = asks(&here, share_of(MADE)).await;
    assert_eq!(
        said_of(&again),
        Ok(
            "QEST-20261210-MADE01 is shared here already, so nothing changes; kestrel, the \
            machine that made this room, has said nothing of it yet"
        ),
        "one shared already is left as it is"
    );
    assert_eq!(
        fs::read(ledger_of(dir.path(), MADE)).expect("its ledger read again"),
        ledger,
        "no byte of its ledger changes"
    );
    let logged = crate::lines::said()[before..]
        .iter()
        .any(|line| line.contains("asked this node to share"));
    assert!(!logged, "and the log says nothing more");
    here.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// What a session words is an id and nothing else, and its ask does no more
// than a share of the quest's own record: no path, no link out of the
// machine's quests, no stop of a person's lifted, and none on a machine
// nothing made, which has its own socket to ask.
#[tokio::test]
async fn a_sessions_share_is_refused_where_it_would_do_more_than_share_a_quest_made_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    made_here(dir.path(), MADE);
    let quests = places(dir.path()).join("quests");

    // The control: the quest made here is shared.
    let shared = asks(&node, share_of(MADE)).await;
    assert!(
        said_of(&shared).is_ok(),
        "the one made here is shared: {shared}"
    );

    let worded = asks(&node, share_of("../`state`")).await;
    assert_eq!(
        said_of(&worded),
        Err("\"../\\u{60}state\\u{60}\" is no hypha's id, so nothing is shared"),
        "a path is no quest, and is said back with no backtick"
    );
    let fields = asks(&node, json!({"ShareOwn": {"quest": MADE, "to": "tern"}})).await;
    let why = said_of(&fields).expect_err("a field beside the quest refuses the ask");
    assert!(why.contains("unknown field"), "{why}");

    // A link a session plants among the quests leads its node nowhere.
    let linked = "QEST-20261210-LINK01";
    std::os::unix::fs::symlink(quests.join(MADE), quests.join(linked)).expect("a link laid");
    let refused = asks(&node, share_of(linked)).await;
    assert_eq!(
        said_of(&refused),
        Err(no_folder(linked).as_str()),
        "a link to a quest's folder is no folder"
    );
    assert!(
        !ledger_of(dir.path(), linked).exists(),
        "and no ledger is made"
    );

    // A person's stop of the quest's sharing stands against a session.
    let ledgers = node.shares.as_ref().expect("skiff shares").ledgers();
    ledgers.stop(MADE).expect("its sharing stopped by a person");
    let stopped = asks(&node, share_of(MADE)).await;
    assert_eq!(
        said_of(&stopped),
        Err(
            "a person stopped the sharing of QEST-20261210-MADE01 here, and a seat's ask \
             lifts no stop"
        ),
        "a stop is the person's to lift"
    );
    assert!(ledgers.unshared(MADE), "and the stop stands");

    // A ledger that can't be read is a fault the log says with the
    // quest, and the session hears nothing of this node's files.
    let torn = "QEST-20261210-MADE03";
    made_here(dir.path(), torn);
    fs::write(ledger_of(dir.path(), torn), "no ledger").expect("a ledger torn");
    let before = crate::lines::said().len();
    let fault = asks(&node, share_of(torn)).await;
    assert_eq!(
        said_of(&fault),
        Err(
            "this node couldn't share that hypha now, as its log says why, so nothing is \
             known shared"
        ),
        "a fault of the node's own files is answered in one sentence"
    );
    let logged = crate::lines::said()[before..]
        .iter()
        .any(|line| line.contains("a share of QEST-20261210-MADE03 that a seat in"));
    assert!(logged, "and the log says it with the quest");

    // A record of its maker that can't be read is a fault the log
    // says, never a word that nothing made this machine.
    let made_by = places(dir.path()).join("state").join("made-by");
    let other = "QEST-20261210-MADE02";
    made_here(dir.path(), other);
    fs::remove_file(&made_by).expect("the record of its maker taken away");
    fs::create_dir(&made_by).expect("and a folder laid in its place");
    let before = crate::lines::said().len();
    let unread = asks(&node, share_of(other)).await;
    assert_eq!(
        said_of(&unread),
        Err(
            "this node couldn't share that hypha now, as its log says why, so nothing is \
             known shared"
        ),
        "a maker that can't be read is no word that none made it"
    );
    let logged = crate::lines::said()[before..]
        .iter()
        .any(|line| line.contains("which machine made this one can't be read"));
    assert!(logged, "and the log says why");
    assert!(
        !ledger_of(dir.path(), other).exists(),
        "and nothing is shared"
    );
    fs::remove_dir(&made_by).expect("skiff keeps no maker");
    let unmade = asks(&node, share_of(other)).await;
    let told = "skiff keeps no machine as having made it, so its node takes it for no room, \
        and no ask through its worker socket shares a hypha here: its node's own account \
        shares one by name. That isn't the person's to do by hand: tell your orchestrator, as \
        a finding, that skiff keeps no machine as having made it, so its node takes no seat's \
        share of a hypha";
    assert_eq!(said_of(&unmade), Err(told), "nothing made the machine");
    assert!(
        !ledger_of(dir.path(), other).exists(),
        "and nothing is shared"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// The machine that made an agents' machine takes up a new quest only among
// the first 1,024 a link names, so a machine that shares so many shares no
// more at a session's ask: what a session's asks grow in its node's state
// ends there.
#[tokio::test]
async fn a_machine_that_shares_as_many_quests_as_a_link_names_shares_no_more_for_a_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    made_here(dir.path(), MADE);
    let shared = places(dir.path()).join("state").join("shared");
    fs::create_dir_all(&shared).expect("the ledgers' folder");
    for one in 0..1023 {
        let name = format!("QEST-20261210-A{one:05}.json");
        fs::write(shared.join(name), "{}").expect("a ledger laid");
    }
    let last = asks(&node, share_of(MADE)).await;
    assert!(
        said_of(&last).is_ok(),
        "one fewer are shared, so it is: {last}"
    );

    let other = "QEST-20261210-MADE02";
    made_here(dir.path(), other);
    let refused = asks(&node, share_of(other)).await;
    assert_eq!(
        said_of(&refused),
        Err(
            "this room shares 1024 hyphae already, the most a link names of them to the \
             machine that made it, so QEST-20261210-MADE02 isn't shared"
        ),
        "as many as a link names are shared, so no more are"
    );
    assert!(
        !ledger_of(dir.path(), other).exists(),
        "and no ledger is made"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A quest above one the node's own account shared is shared for its
// README alone. A session's ask leaves it so, and says what makes it whole.
#[tokio::test]
async fn a_quest_shared_only_as_one_above_another_is_left_so_by_a_sessions_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let top = "QEST-20261210-TOP001";
    let child = "QEST-20261210-CHLD01";
    made_here(dir.path(), top);
    let under = places(dir.path()).join("quests").join(child);
    fs::create_dir_all(&under).expect("the folder of the one under it");
    let readme = format!("---\nparent: {top}\n---\n# Under it\n");
    fs::write(under.join("README.md"), readme).expect("its README");

    let shares = node.shares.as_ref().expect("skiff shares");
    let said = shares
        .offer(child, &[])
        .expect("the one under it is shared");
    assert!(
        said.contains("and the READMEs of QEST-20261210-TOP001"),
        "with the README of the one above it: {said}"
    );
    let ledger = fs::read(ledger_of(dir.path(), top)).expect("the ledger of the one above");
    let above = asks(&node, share_of(top)).await;
    assert_eq!(
        said_of(&above),
        Ok(
            "QEST-20261210-TOP001 is shared here already as a hypha above another, its \
             README alone; a seat's ask makes it no more, and only a share of it by name \
             asked as the node's own account makes it whole, which isn't the person's to do \
             by hand: where it is wanted whole, tell your orchestrator, as a finding, that \
             QEST-20261210-TOP001 is shared on this room only as a hypha above another; \
             kestrel, the machine that made this room, has said nothing of it yet"
        ),
        "one shared for its README alone is left so"
    );
    assert_eq!(
        fs::read(ledger_of(dir.path(), top)).expect("its ledger read again"),
        ledger,
        "no byte of its ledger changes"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A session's ask shares one quest and judges all of it before anything is
// kept. The README is the session's to write, so the quest it names above
// is shared by no ask of the one under it, where a link or a person's stop
// of that one would be judged by nothing. A README that is no plain file
// and a record that waits to move aside for another machine's copy refuse
// the ask the same.
#[tokio::test]
async fn a_sessions_share_shares_one_quest_and_keeps_nothing_where_it_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let top = "QEST-20261210-TOP001";
    let child = "QEST-20261210-CHLD01";
    made_here(dir.path(), top);
    let under = places(dir.path()).join("quests").join(child);
    fs::create_dir_all(&under).expect("the folder of the one under it");
    let readme = format!("---\nparent: {top}\n---\n# Under it\n");
    fs::write(under.join("README.md"), readme).expect("its README");

    let early = asks(&node, share_of(child)).await;
    assert_eq!(
        said_of(&early),
        Err(
            "QEST-20261210-TOP001, a hypha above QEST-20261210-CHLD01 here, isn't shared \
             here, and a seat's ask shares one hypha: ask for QEST-20261210-TOP001 first"
        ),
        "the one above it is shared by no ask of the one under it"
    );
    assert!(
        !ledger_of(dir.path(), child).exists(),
        "no ledger of the one asked"
    );
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and none of the one above it"
    );

    // The control: the one above first, then the one under it.
    let first = asks(&node, share_of(top)).await;
    assert!(said_of(&first).is_ok(), "the one above is shared: {first}");
    let then = asks(&node, share_of(child)).await;
    let said = said_of(&then).expect("then the one under it is shared");
    assert!(
        said.contains("and the READMEs of QEST-20261210-TOP001"),
        "under the one above it: {said}"
    );

    // A README that is no plain file is read by nothing at a session's ask:
    // a pipe there would hold every session's turn for good.
    let piped = "QEST-20261210-PIPE01";
    let record = places(dir.path()).join("quests").join(piped);
    fs::create_dir_all(&record).expect("its folder");
    std::os::unix::fs::symlink(under.join("README.md"), record.join("README.md"))
        .expect("a README laid as a link");
    let unread = asks(&node, share_of(piped)).await;
    assert_eq!(
        said_of(&unread),
        Err(
            "QEST-20261210-PIPE01 isn't shared, since the README of QEST-20261210-PIPE01 \
             can't be read: it is no plain file"
        ),
        "a README that is no plain file refuses the ask"
    );
    assert!(
        !ledger_of(dir.path(), piped).exists(),
        "and no ledger is kept"
    );

    // A record that waits to move aside is no quest shared already.
    let ledgers = node.shares.as_ref().expect("skiff shares").ledgers();
    let mut held = ledgers.hold(child).expect("its ledger held");
    held.ledger.aside = true;
    held.ledger.waits_for = Some("kestrel".to_owned());
    held.keep().expect("kept as waiting for kestrel's copy");
    drop(held);
    let kept = fs::read(ledger_of(dir.path(), child)).expect("its ledger read");
    let waiting = asks(&node, share_of(child)).await;
    assert_eq!(
        said_of(&waiting),
        Err(
            "QEST-20261210-CHLD01 is shared from kestrel, so the copy here moves aside as \
             kestrel's comes, and nothing shares or carries it from here until then: ask the \
             same again once the first file of kestrel's copy of its record is written here. \
             Where none comes while kestrel is linked, tell your orchestrator, as a finding, \
             that QEST-20261210-CHLD01 here waits for kestrel's copy"
        ),
        "one whose record waits to move aside is refused"
    );
    assert_eq!(
        fs::read(ledger_of(dir.path(), child)).expect("its ledger read again"),
        kept,
        "and no byte of its ledger changes"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A handover is the session's to lay as it likes, so a session's ask judges
// it before any ledger is kept, and by nothing that leads the node out of
// the quest's scratch or into a read with no end.
#[tokio::test]
async fn a_handover_a_session_lays_is_judged_before_any_ledger_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let top = "QEST-20261210-TOP001";
    made_here(dir.path(), top);

    // A handover laid as a link leads the node to no folder of another's.
    let handover = places(dir.path())
        .join("scratch")
        .join(top)
        .join("handover");
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder elsewhere");
    fs::create_dir_all(handover.parent().expect("its scratch")).expect("its scratch made");
    std::os::unix::fs::symlink(&elsewhere, &handover).expect("a handover laid as a link");
    let linked = asks(&node, share_of(top)).await;
    assert_eq!(
        said_of(&linked),
        Err(
            "QEST-20261210-TOP001 isn't shared, since its handover is a link, which a \
             seat's ask doesn't follow: make it a folder, or take it away, and ask again"
        ),
        "a handover that is a link is not followed"
    );
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and no ledger is kept"
    );
    fs::remove_file(&handover).expect("the link taken away");

    // What is read whole of a clone there is read only as plain files.
    let config = handover.join(".git").join("config");
    fs::create_dir_all(&config).expect("a config that is no plain file");
    let gitted = asks(&node, share_of(top)).await;
    assert_eq!(
        said_of(&gitted),
        Err(
            "QEST-20261210-TOP001 isn't shared, since its handover can't be: its `.git` is \
             no folder of plain files"
        ),
        "a clone's config that is no plain file is not read"
    );
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and no ledger is kept"
    );
    fs::remove_dir(&config).expect("the config taken away");

    // A handover that can't cross: a clone no machine can make again.
    fs::create_dir_all(handover.join(".git")).expect("a handover that is a clone of nothing");
    let heavy = asks(&node, share_of(top)).await;
    assert_eq!(
        said_of(&heavy),
        Err(
            "QEST-20261210-TOP001 isn't shared, since its handover can't be: handover of \
             QEST-20261210-TOP001's scratch can't be shared: it is a git clone with no \
             origin another machine can clone from"
        ),
        "a handover that can't be shared refuses the ask"
    );
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "before any ledger is kept"
    );
    fs::remove_dir(handover.join(".git")).expect("the handover made plain");

    // The control: with a plain handover the quest is shared.
    fs::write(handover.join("note.md"), "a note\n").expect("a note in it");
    let shared = asks(&node, share_of(top)).await;
    let said = said_of(&shared).expect("with a plain handover it is shared");
    assert!(said.contains("with its scratch's handover"), "{said}");
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A quest's scratch folder is the session's to lay as its handover is, so
// one laid as a link leads the node to no handover elsewhere.
#[tokio::test]
async fn a_scratch_folder_a_session_lays_as_a_link_leads_to_no_handover() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let top = "QEST-20261210-TOP001";
    made_here(dir.path(), top);

    // A link with nothing behind it yet is refused as one that leads
    // to a handover is: what lies there may be laid after.
    let refused = Err(
        "QEST-20261210-TOP001 isn't shared, since its scratch folder is a link, which a \
         seat's ask doesn't follow: make it a folder and ask again",
    );
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder elsewhere");
    let scratch = places(dir.path()).join("scratch");
    fs::create_dir_all(&scratch).expect("the room's scratch");
    std::os::unix::fs::symlink(&elsewhere, scratch.join(top)).expect("its scratch laid as a link");
    let bare = asks(&node, share_of(top)).await;
    assert_eq!(said_of(&bare), refused, "a link that leads to no handover");
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and no ledger is kept"
    );

    // Elsewhere holds a plain handover, as another quest's scratch may.
    fs::create_dir_all(elsewhere.join("handover")).expect("a handover elsewhere");
    fs::write(elsewhere.join("handover").join("note.md"), "a note\n").expect("a note in it");
    let linked = asks(&node, share_of(top)).await;
    assert_eq!(said_of(&linked), refused, "a link that leads to a handover");
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and no ledger is kept"
    );

    // A scratch that can't be looked at is not taken for no link.
    let shut = fs::Permissions::from_mode(0o000);
    fs::set_permissions(&scratch, shut).expect("the room's scratch shut");
    let unseen = asks(&node, share_of(top)).await;
    let open = fs::Permissions::from_mode(0o755);
    fs::set_permissions(&scratch, open).expect("the room's scratch opened again");
    let why = said_of(&unseen).expect_err("a scratch folder that can't be looked at refuses");
    let opening = "QEST-20261210-TOP001 isn't shared, since its scratch folder can't be \
                   looked at: ";
    assert!(why.starts_with(opening), "{why}");
    assert!(
        !ledger_of(dir.path(), top).exists(),
        "and no ledger is kept"
    );

    // The control: the same handover in a scratch folder of its own.
    fs::remove_file(scratch.join(top)).expect("the link taken away");
    fs::create_dir_all(scratch.join(top)).expect("a scratch folder of its own");
    fs::rename(
        elsewhere.join("handover"),
        scratch.join(top).join("handover"),
    )
    .expect("the handover moved in");
    let shared = asks(&node, share_of(top)).await;
    let said = said_of(&shared).expect("in a scratch folder of its own it is shared");
    assert!(said.contains("with its scratch's handover"), "{said}");
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A README is a session's to write at whatever length, and it is read with
// every session's turn held: so no further than a bound.
#[tokio::test]
async fn a_readme_a_session_lays_is_read_no_further_than_its_bound() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let long = "QEST-20261210-LONG01";
    made_here(dir.path(), long);
    let readme = places(dir.path())
        .join("quests")
        .join(long)
        .join("README.md");
    let kept = fs::read(&readme).expect("its README as made");
    fs::write(&readme, "x".repeat((1 << 20) + 1)).expect("a README one byte past the bound");
    let past = asks(&node, share_of(long)).await;
    assert_eq!(
        said_of(&past),
        Err(
            "QEST-20261210-LONG01 isn't shared, since the README of QEST-20261210-LONG01 \
             can't be read: it holds more than 1048576 bytes"
        ),
        "a README past the bound refuses the ask"
    );
    assert!(
        !ledger_of(dir.path(), long).exists(),
        "and no ledger is kept"
    );

    // The control: the README as it was made is read, and the quest shared.
    fs::write(&readme, kept).expect("the README as it was made");
    let shared = asks(&node, share_of(long)).await;
    assert!(
        said_of(&shared).is_ok(),
        "within the bound it is shared: {shared}"
    );
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A link among the quests is followed for no quest above the one
// asked either, so the answer says nothing of what stands behind it.
#[tokio::test]
async fn a_quest_above_laid_as_a_link_among_the_quests_is_read_by_no_sessions_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let above = "QEST-20261210-LINK01";
    let child = "QEST-20261210-CHLD01";
    let quests = places(dir.path()).join("quests");
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).expect("a folder elsewhere");
    fs::write(elsewhere.join("README.md"), "# Elsewhere\n").expect("a README there");
    fs::create_dir_all(&quests).expect("the room's quests");
    std::os::unix::fs::symlink(&elsewhere, quests.join(above)).expect("a link among the quests");
    let under = quests.join(child);
    fs::create_dir_all(&under).expect("the folder of the one under it");
    let readme = format!("---\nparent: {above}\n---\n# Under it\n");
    fs::write(under.join("README.md"), readme).expect("its README");

    let linked = asks(&node, share_of(child)).await;
    assert_eq!(
        said_of(&linked),
        Err(
            "QEST-20261210-CHLD01 isn't shared, since the README of QEST-20261210-LINK01 \
             can't be read: its record can't be opened: it is no folder"
        ),
        "a quest above that is a link is opened by nothing"
    );
    assert!(
        !ledger_of(dir.path(), child).exists(),
        "and no ledger is kept"
    );

    // The control: a quest above that is a folder of the machine's quests.
    fs::remove_file(quests.join(above)).expect("the link taken away");
    made_here(dir.path(), above);
    let first = asks(&node, share_of(above)).await;
    assert!(said_of(&first).is_ok(), "the one above is shared: {first}");
    let then = asks(&node, share_of(child)).await;
    assert!(said_of(&then).is_ok(), "then the one under it: {then}");
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A pipe's open waits for a writer a session need never give, and the turn
// every session's ask waits in is held as a README is read: one laid as a
// pipe is read by nothing. Were it opened to be read, the ask would wait:
// the reader is let go once the wait is up, so the case ends either way.
#[tokio::test]
async fn a_readme_a_session_lays_as_a_pipe_is_read_by_nothing_and_holds_no_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let piped = "QEST-20261210-PIPE01";
    made_here(dir.path(), piped);
    let readme = places(dir.path())
        .join("quests")
        .join(piped)
        .join("README.md");
    fs::remove_file(&readme).expect("its README taken away");
    let made = std::process::Command::new("mkfifo")
        .arg(&readme)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "a pipe laid as the README");

    let wait = Duration::from_secs(10);
    let asked = tokio::time::timeout(wait, asks(&node, share_of(piped))).await;
    // A reader still waiting on the pipe is let go: both its ends
    // opened at once wait on nobody, and closed they end its read.
    // The pipe's name is taken away before they close, so a reader
    // come to its open later than this finds no file, where a pipe
    // nobody holds would keep it, and the runtime's end, for good.
    let flags = rustix::fs::OFlags::RDWR | rustix::fs::OFlags::NONBLOCK;
    let held = rustix::fs::open(&readme, flags, rustix::fs::Mode::empty());
    fs::remove_file(&readme).expect("the pipe taken away");
    drop(held.expect("both of the pipe's ends open"));
    let asked = asked.expect("the ask is answered with no writer on the pipe");
    assert_eq!(
        said_of(&asked),
        Err(
            "QEST-20261210-PIPE01 isn't shared, since the README of QEST-20261210-PIPE01 \
             can't be read: it is no plain file"
        ),
        "a README that is a pipe refuses the ask"
    );
    assert!(
        !ledger_of(dir.path(), piped).exists(),
        "and no ledger is kept"
    );

    // The control: a plain README in its place, and the quest is shared.
    fs::write(&readme, "# Made on a room\n").expect("a plain README");
    let shared = asks(&node, share_of(piped)).await;
    assert!(said_of(&shared).is_ok(), "a plain README is read: {shared}");
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// The README's bound from its other side, and the honest record
// with no README: one of exactly a mebibyte is read and its quest
// shared, and one that isn't there names no quest above and refuses
// nothing.
#[tokio::test]
async fn a_readme_of_exactly_the_bound_is_read_and_one_not_there_refuses_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let here = skiff_given_a_session_alone(dir.path(), &store).await;
    let quests = places(dir.path()).join("quests");

    let full = "QEST-20261210-FULL01";
    made_here(dir.path(), full);
    let readme = quests.join(full).join("README.md");
    fs::write(&readme, "x".repeat(1 << 20)).expect("a README of exactly the bound");
    let shared = asks(&here, share_of(full)).await;
    assert!(said_of(&shared).is_ok(), "a mebibyte is read: {shared}");
    assert!(
        ledger_of(dir.path(), full).exists(),
        "and its ledger is kept"
    );

    let none = "QEST-20261210-NONE01";
    fs::create_dir_all(quests.join(none)).expect("a record with no README");
    let shared = asks(&here, share_of(none)).await;
    assert!(
        said_of(&shared).is_ok(),
        "no README refuses nothing: {shared}"
    );
    here.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}

// A README that is no text refuses the ask in the words every other
// reader of a README says of one: the read's own, with no place in
// the file named.
#[tokio::test]
async fn a_readme_that_is_no_text_refuses_the_ask_in_the_reads_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let node = skiff_given_a_session_alone(dir.path(), &store).await;
    let bytes = "QEST-20261210-BYTE01";
    made_here(dir.path(), bytes);
    let readme = places(dir.path())
        .join("quests")
        .join(bytes)
        .join("README.md");
    fs::write(&readme, [b'#', b' ', 0xff, b'\n']).expect("a README that is no text");
    let refused = asks(&node, share_of(bytes)).await;
    assert_eq!(
        said_of(&refused),
        Err(
            "QEST-20261210-BYTE01 isn't shared, since the README of QEST-20261210-BYTE01 \
             can't be read: stream did not contain valid UTF-8"
        ),
        "a README that is no text refuses the ask"
    );
    assert!(
        !ledger_of(dir.path(), bytes).exists(),
        "and no ledger is kept"
    );

    // The control: the same README as text, and the quest is shared.
    fs::write(&readme, "# Text\n").expect("a README that is text");
    let shared = asks(&node, share_of(bytes)).await;
    assert!(said_of(&shared).is_ok(), "text is read: {shared}");
    node.stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
}
