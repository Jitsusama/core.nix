//! Whom a node tells how a carry it carried on ended: the address its
//! orchestration was claimed by, and the one the session that asked
//! goes by as it is told, where the node may speak there.

use super::*;

/// A steward's presence, as its harness writes it, going by `address`.
fn steward_as(store: &Memory, address: &str) {
    let presence = json!({
        "session": "s-steward", "addresses": [address],
        "groups": ["#orchestration/wcjqsg"], "busy": false, "state": "listening",
        "at": jiff::Timestamp::now().to_string(), "quest": "QEST-20261007-WCJQSG",
        "orchestratedBy": "WCJQSG", "fence": "strict",
        "owner": {"pid": P7001, "startTicks": started_at(P7001)},
    });
    store.start_here("s-steward", presence, true);
}

/// Orders HARBOR's carry to tern as the steward's process, with `more`
/// said beside it, and answers once this node carries it on.
async fn orders(socket: &Path, more: Value) {
    asks_below(socket, P7001);
    let mut ordered = json!({"act": "ordered-carry", "to": "tern",
                             "why": "skiff is short of memory"});
    for (field, said) in more.as_object().into_iter().flatten() {
        ordered[field] = said.clone();
    }
    let carried = ask(
        socket.to_path_buf(),
        Request::Steer {
            address: "harbor".to_owned(),
            steer: ordered,
            proven: false,
        },
    )
    .await;
    assert_eq!(
        carried,
        Ok(Response::Steered {
            machine: "skiff".to_owned(),
            by: Some("WCJQSG".to_owned()),
            carries_on: true,
            carries_with: false,
        }),
        "ordered as the claim's address, and carried on by this node"
    );
}

/// HARBOR's session refuses its carry, as the harness writes it: whole,
/// beside its name, and renamed into place.
pub(super) fn refuses(places: &Path) {
    let host = rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned();
    let handover = through::handover(&places.join("scratch"), "QEST-20261115-HARBOR", &host);
    fs::create_dir_all(&handover).expect("its handover");
    let refusal = json!({"session": "s-harbour", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    let written = handover.join("s-harbour.refused.json.new");
    fs::write(&written, refusal.to_string()).expect("its refusal");
    fs::rename(&written, handover.join("s-harbour.refused.json")).expect("put in place");
}

/// The groups `store`'s findings of the refused carry went to, in
/// order, once `most` are there or, where fewer come, a moment after
/// the first: each address is told in the one pass. Where none comes
/// in time it fails saying what the handover under `places` holds and
/// every finding sent, since this once ran out of time under load
/// with nothing left to say why (7 December 2026).
pub(super) async fn told_at(store: &Memory, places: &Path, most: usize) -> Vec<String> {
    let told = || -> Vec<_> {
        store
            .message_ids(0)
            .iter()
            .filter_map(|id| store.message(id))
            .filter_map(|body| mesh::message(&body))
            .filter(|told| told.text.contains("HARBOR refused its carry"))
            .collect()
    };
    let in_time = tokio::time::timeout(PATIENCE, async {
        while told().is_empty() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    if in_time.await.is_err() {
        let sent: Vec<_> = (store.message_ids(0).iter())
            .filter_map(|id| store.message(id))
            .collect();
        panic!(
            "it is told in time: at {} the handover holds {:?}, and what was sent is {sent:?}",
            jiff::Timestamp::now(),
            handed_over(places)
        );
    }
    let settled = tokio::time::timeout(Duration::from_millis(500), async {
        while told().len() < most {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    let _ = settled.await;
    let mut groups: Vec<String> = told()
        .iter()
        .flat_map(|one| one.groups.iter().map(ToString::to_string))
        .collect();
    groups.sort();
    groups
}

/// Each file in the handovers under `places`, with when it changed and
/// what it holds.
fn handed_over(places: &Path) -> Vec<(PathBuf, Option<jiff::Timestamp>, String)> {
    let quest = places.join("scratch/QEST-20261115-HARBOR/handover");
    let files = |folder: &Path| -> Vec<PathBuf> {
        (fs::read_dir(folder).into_iter().flatten().flatten())
            .map(|entry| entry.path())
            .collect()
    };
    (files(&quest).iter().flat_map(|host| files(host)))
        .map(|file| {
            let changed = fs::metadata(&file)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|at| jiff::Timestamp::try_from(at).ok());
            let holds = fs::read_to_string(&file).unwrap_or_default();
            (file, changed, holds)
        })
        .collect()
}

/// What holds a node up for a test's length.
type Held = (
    tokio::sync::oneshot::Sender<()>,
    tokio::task::JoinHandle<io::Result<()>>,
    Speaking,
);

/// Skiff's node sharing HARBOR's quest from `dir`, the steward having
/// claimed its orchestration as WCJQSG; what it answers on, where its
/// quests lie, and what holds it up.
pub(super) async fn claimed(dir: &Path, store: &Memory) -> (PathBuf, PathBuf, Held) {
    let socket = dir.join("skiff").join("work.sock");
    let places = dir.join("places");
    let sharing = Places {
        quests: places.join("quests"),
        scratch: places.join("scratch"),
        home: places.join("home"),
        state: places.join("state"),
    };
    let held = harbour_sharing(
        store,
        &socket,
        (&orchestrations(), &[]),
        ("strict", STRICT),
        Some(sharing),
    )
    .await;
    steward_claims(&socket).await;
    (socket, places, held)
}

// Our round on #1444 (2026-12-07, F10): nothing held that an orderer
// still going by the address it claimed by is told once, nor that what
// its order says of who asks picks nobody.
#[tokio::test]
async fn an_orderer_going_by_the_address_it_claimed_by_is_told_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = claimed(dir.path(), &store).await;
    orders(&socket, json!({"by": "OSPREY", "from": "OSPREY"})).await;
    refuses(&places);
    assert_eq!(
        told_at(&store, &places, 2).await,
        ["peer.wcjqsg"],
        "once, at the address it claimed by, whatever its order said of who asks"
    );
}

// The same round (F11, F16, F20): the address was read as the carry was
// ordered, and it ends up to five hours on.
#[tokio::test]
async fn an_orderer_renamed_while_its_carry_is_carried_on_is_told_where_it_listens_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = claimed(dir.path(), &store).await;
    orders(&socket, json!({})).await;
    // Its session goes by another address since it ordered.
    steward_as(&store, "STWRD9");
    listed_as(socket.clone(), "s-steward", |one| one.address == "STWRD9").await;
    refuses(&places);
    assert_eq!(
        told_at(&store, &places, 2).await,
        ["peer.stwrd9", "peer.wcjqsg"],
        "the address it claimed by, and the one it goes by as the carry ends"
    );
}

// The same round (F1, F12, F14, F21): the second address is the first
// its own presence lists, which the session writes, and the node told
// it whoever else went by it.
#[tokio::test]
async fn an_orderer_listing_an_address_another_goes_by_is_told_at_its_claims_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (socket, places, _held) = claimed(dir.path(), &store).await;
    let gull = json!({"session": "s-gull", "addresses": ["GULL01"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-gull", gull, true);
    listed_as(socket.clone(), "s-gull", |one| one.address == "GULL01").await;
    steward_as(&store, "GULL01");
    listed_as(socket.clone(), "s-steward", |one| one.address == "GULL01").await;
    orders(&socket, json!({})).await;
    refuses(&places);
    assert_eq!(
        told_at(&store, &places, 2).await,
        ["peer.wcjqsg"],
        "the node speaks at no address its orderer only says is its own"
    );
}

/// One session a node knows beside the steward: its id, its machine,
/// how it stands (`idle`, `ended`, `parked` or `unreachable`) and the
/// addresses its presence lists.
type Beside<'a> = (&'a str, &'a str, &'a str, &'a [&'a str]);

/// Skiff's node, reaching no machine, as it judges where an orderer is
/// told: the steward standing here, its presence listing `steward`,
/// and each of `others` known beside it, by its presence in the store
/// where it is skiff's and by the sessions the node last judged.
fn knowing(dir: &Path, steward: &[&str], others: &[Beside<'_>]) -> Shared<Memory> {
    let shared = skiff_alone_keeping(dir);
    let at = jiff::Timestamp::now().to_string();
    let mut known = Vec::new();
    let own: Beside<'_> = ("s-steward", "skiff", "idle", steward);
    for &(id, machine, stands, addresses) in std::iter::once(&own).chain(others) {
        let state = if stands == "parked" {
            "parked"
        } else {
            "listening"
        };
        let presence = json!({"session": id, "addresses": addresses, "groups": [],
                              "busy": false, "state": state, "at": at});
        if machine == "skiff" {
            shared
                .store
                .start_here(id, presence.clone(), stands == "idle");
        } else {
            shared.store.start_elsewhere(id, machine, presence.clone());
        }
        let judged = if stands == "parked" { "ended" } else { stands };
        let session = json!({"id": id, "address": addresses.first(), "machine": machine,
                             "groups": [], "state": judged, "at": at,
                             "presence": presence});
        known.push(serde_json::from_value(session).expect("a session"));
    }
    shared.lock().state.set_sessions(known);
    shared
}

// Our round on #1518 (2026-12-07, F1, F9, F13, F21): only this
// machine's presences were read for every address they list, so a
// session elsewhere listing the address after its own was spoken at.
#[tokio::test]
async fn an_address_a_session_elsewhere_lists_further_down_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tern: Beside<'_> = ("s-tern", "tern", "idle", &["TERN01", "STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[tern]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "tern's session listens there too, so the node doesn't speak there"
    );
}

// The same round (F4): only the first address its presence lists was
// held against the claim's, so an orderer listing another before it
// was told twice, once at each.
#[tokio::test]
async fn an_orderer_still_listing_the_address_it_claimed_by_is_told_there_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["STWRD9", "WCJQSG"], &[]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "it still listens where it claimed, so it is told there once"
    );
}

// The same round (F3, F16, F22): a session that ended, its record
// still kept, withheld the address it went by from whoever goes by it
// now, as each session of a quest goes by its quest's.
#[tokio::test]
async fn an_ended_session_that_went_by_an_orderers_address_keeps_nobody_from_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let here: Beside<'_> = ("s-old", "skiff", "ended", &["STWRD9"]);
    let far: Beside<'_> = ("s-far", "tern", "ended", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[here, far]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        Some("STWRD9".to_owned()),
        "an ended session reads no inbox, so the address is its orderer's"
    );
}

// The same round (F16, F22): an address withheld left no line, so
// whoever asked why a hub never heard of its carry had nothing to read.
#[tokio::test]
async fn an_address_withheld_from_an_orderer_is_said_with_whose_it_is_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gull: Beside<'_> = ("s-gull", "skiff", "idle", &["GULL01", "STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[gull]);
    assert_eq!(shared.asked_as("s-steward", "WCJQSG"), None);
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains("STWRD9")
            && line.contains("s-gull")
            && line.contains("WCJQSG")),
        "the log names the address, who holds it too and where it is told: {said:?}"
    );
}

// A session elsewhere is known by the id its own machine says of it,
// a linked node's word, and the address a claim was made by may be a
// session's word of itself: said plainly, nothing bounded either
// in the line, so words inside one read as the node's own. The log
// escapes a line break in any line it says, so none began a line.
#[tokio::test]
async fn a_session_named_where_an_address_is_withheld_is_quoted_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tern: Beside<'_> = ("s-tern\nmycelium: forged", "tern", "idle", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[tern]);
    assert_eq!(shared.asked_as("s-steward", "WCJQSG\nmycelium: too"), None);
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| {
            line.contains(r#""s-tern\nmycelium: forged""#)
                && line.contains(r#""WCJQSG\nmycelium: too""#)
                && !line.contains('\n')
        }),
        "each is said quoted, its line break escaped: {said:?}"
    );
}

// The one case that withheld an address made every guard true at once
// (our hand mutants on #1518), so each is held alone from here on.
#[tokio::test]
async fn an_address_no_other_session_holds_is_its_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gull: Beside<'_> = ("s-gull", "skiff", "idle", &["GULL01"]);
    let tern: Beside<'_> = ("s-tern", "tern", "idle", &["TERN01"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[gull, tern]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        Some("STWRD9".to_owned()),
        "nobody else goes by it or lists it"
    );
}

#[tokio::test]
async fn an_orderer_listing_only_the_address_it_claimed_by_is_told_there_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["wcjqsg"], &[]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "the one address, in whatever case, is told once"
    );
}

#[tokio::test]
async fn an_address_a_session_here_lists_further_down_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gull: Beside<'_> = ("s-gull", "skiff", "idle", &["GULL01", "stwrd9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[gull]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "gull's session lists it second, in another case"
    );
}

#[tokio::test]
async fn an_address_a_session_elsewhere_goes_by_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tern: Beside<'_> = ("s-tern", "tern", "idle", &["stwrd9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[tern]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "tern's session goes by it, in another case"
    );
}

#[tokio::test]
async fn an_address_a_parked_session_here_holds_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wren: Beside<'_> = ("s-wren", "skiff", "parked", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[wren]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "a parked session reads its inbox as it wakes"
    );
}

#[tokio::test]
async fn an_address_a_session_out_of_reach_goes_by_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let heron: Beside<'_> = ("s-heron", "tern", "unreachable", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[heron]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "it may run still where this node can't see"
    );
}

#[tokio::test]
async fn an_orderers_address_is_read_from_the_presence_kept_under_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["STWRD9"], &[]);
    // Kept under another id, and sorting before the steward's own.
    let says = json!({"session": "s-steward", "addresses": ["GULL01"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    shared.store.start_here("a-first", says, true);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        Some("STWRD9".to_owned()),
        "what only says its id names no address of its own"
    );
    assert_eq!(
        shared.asked_as("a-first", "WCJQSG"),
        Some("GULL01".to_owned()),
        "and is read for the id it is kept under"
    );
}

/// The presence a pi host here writes of the session `id` as it wakes
/// it, before that session's own pi has named itself, listing
/// `addresses`: owned by nobody, so it doesn't live, and hosted.
fn woken_listing(id: &str, addresses: &[&str]) -> Value {
    json!({"session": id, "addresses": addresses, "groups": [], "busy": false,
           "state": "listening", "at": jiff::Timestamp::now().to_string(),
           "hosted": {"host": "lent", "conversation": id}})
}

// The read of #1547 before it landed (2026-12-07): a session a pi
// host here has just woken lives by no owner until its pi names
// itself, so it is judged ended meanwhile, and for that half minute
// the node spoke at an address it is about to read.
#[tokio::test]
async fn an_address_a_session_woken_here_holds_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wren: Beside<'_> = ("s-wren", "skiff", "ended", &["WREN01", "STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[wren]);
    let woken = woken_listing("s-wren", &["WREN01", "STWRD9"]);
    shared.store.start_here("s-wren", woken, false);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "its pi reads what waits there as soon as it names itself"
    );
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("STWRD9") && line.contains(r#""s-wren""#)),
        "and the log says whose it is too: {said:?}"
    );
}

// What a woken session's standing rests on: one a host woke that has
// since said it ended reads nothing, so it keeps nobody from the
// address.
#[tokio::test]
async fn a_session_woken_here_that_ended_since_keeps_nobody_from_an_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wren: Beside<'_> = ("s-wren", "skiff", "ended", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[wren]);
    let mut woken = woken_listing("s-wren", &["STWRD9"]);
    woken["ended"] = json!(jiff::Timestamp::now().to_string());
    shared.store.start_here("s-wren", woken, false);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        Some("STWRD9".to_owned()),
        "it says it ended, so it reads no inbox"
    );
}

// Our round on #1569 (2026-12-07, F5, F14, F21): a woken session
// stood for as long as its boot, so a wake no host finished, as one
// whose host was ended before its pi started, kept its addresses
// from every orderer here until the machine started again.
#[tokio::test]
async fn a_wake_no_host_finished_keeps_nobody_from_an_address_for_long() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wren: Beside<'_> = ("s-wren", "skiff", "ended", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[wren]);
    let woken_at = |at: String| {
        let mut woken = woken_listing("s-wren", &["STWRD9"]);
        woken["at"] = json!(at);
        shared.store.start_here("s-wren", woken, false);
        shared.asked_as("s-steward", "WCJQSG")
    };
    let ago =
        |minutes| (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes)).to_string();
    assert_eq!(woken_at(ago(1)), None, "a minute on, its pi may yet start");
    assert_eq!(
        woken_at(ago(3)),
        Some("STWRD9".to_owned()),
        "three minutes on, none will"
    );
    assert_eq!(
        woken_at(ago(-3)),
        Some("STWRD9".to_owned()),
        "nor is one that says it woke three minutes from now held to"
    );
    assert_eq!(
        woken_at("when it woke".to_owned()),
        Some("STWRD9".to_owned()),
        "and one saying no time that reads is taken as old"
    );
}

// Our round on #1547 (2026-12-07, F2, F6, F7, F14, F20): every case
// seated a session here in the store and in what the node judged
// alike, and parked one here alone, so neither read was held apart.
#[tokio::test]
async fn an_address_a_session_parked_elsewhere_holds_is_no_orderers_to_be_told_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wren: Beside<'_> = ("s-wren", "tern", "parked", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[wren]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "parked on tern, it reads its inbox as it wakes there"
    );
}

#[tokio::test]
async fn an_address_a_presence_here_lists_is_withheld_before_the_node_judged_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["STWRD9"], &[]);
    let gull = json!({"session": "s-gull", "addresses": ["GULL01", "STWRD9"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    shared.store.start_here("s-gull", gull, true);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "its presence stands here, though no session is judged of it yet"
    );
}

// Our hand mutants on #1547: nothing held that a session elsewhere
// saying the orderer's own id is another session than the orderer.
#[tokio::test]
async fn a_session_elsewhere_saying_the_orderers_id_withholds_its_address_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["STWRD9"], &[]);
    let at = jiff::Timestamp::now().to_string();
    let presence = json!({"session": "s-steward", "addresses": ["STWRD9"], "groups": [],
                          "busy": false, "state": "listening", "at": at});
    let far = json!({"id": "s-steward", "address": "STWRD9", "machine": "tern",
                     "groups": [], "state": "idle", "at": at, "presence": presence});
    let far = serde_json::from_value(far).expect("a session");
    shared.lock().state.set_sessions(vec![far]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "the one the node judged runs on tern, and goes by it there"
    );
}

// The same mutants, and the round (F4, F9, F15, F21): the cut of the
// other session's id was held by no case.
#[tokio::test]
async fn a_session_named_where_an_address_is_withheld_is_cut_to_what_an_id_may_be() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let long = format!("{}b", "a".repeat(SESSION_SAID));
    let tern: Beside<'_> = (&long, "tern", "idle", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[tern]);
    assert_eq!(shared.asked_as("s-steward", "WCJQSG"), None);
    let cut = format!("session {:?}'s too", "a".repeat(SESSION_SAID));
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains(&cut)),
        "its id is said as its first {SESSION_SAID} characters: {said:?}"
    );
}

// The round (F3, F8, F13, F19): what the quotes add is the bound of
// each word, so a quote or a backslash inside one is escaped too.
#[tokio::test]
async fn a_quote_in_a_session_named_where_an_address_is_withheld_is_escaped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let tern: Beside<'_> = (r#"s-te"rn\x"#, "tern", "idle", &["STWRD9"]);
    let shared = knowing(dir.path(), &["STWRD9"], &[tern]);
    assert_eq!(shared.asked_as("s-steward", r#"WC"JQ\SG"#), None);
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| {
            line.contains(r#"session "s-te\"rn\\x"'s too"#)
                && line.contains(r#"carry as "WC\"JQ\\SG" is told"#)
        }),
        "neither word ends before its own last quote: {said:?}"
    );
}

// The round (F10): the address claimed by was held in another case
// only where it was the one address listed.
#[tokio::test]
async fn an_orderer_listing_the_address_it_claimed_by_in_another_case_is_told_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = knowing(dir.path(), &["STWRD9", "wcjqsg"], &[]);
    assert_eq!(
        shared.asked_as("s-steward", "WCJQSG"),
        None,
        "listed second and in lower case, it is the address claimed by all the same"
    );
}
