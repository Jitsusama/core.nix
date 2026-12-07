//! The tests of what the node takes under its own name,
//! `mycelium@<machine>`: a line it said this run, as it said it, and a
//! finding that answers nothing, which the link and the share write
//! by paths of their own. Anything else kept under that name was laid
//! by another hand, and the node never takes it.

use super::*;

/// The node of `machine` in realm `work`, alone, keeping what `store`
/// does.
fn node<S: Store + Clone + Send + Sync + 'static>(machine: &str, store: S) -> Shared<S> {
    let (to_dial, _) = mpsc::unbounded_channel();
    let membership = Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let (shared, _) = Shared::of(
        store,
        (membership.hello(), "/nowhere/node".into()),
        bare("/nowhere/steer".into(), None),
        to_dial,
    );
    shared
}

/// The node of `skiff` in realm `work`, alone, keeping nothing yet.
fn skiff() -> Shared<Memory> {
    node("skiff", Memory::default())
}

/// What `from` says to the cell `SKIFF1` as `intent` in answer to `re`.
fn asking(from: &str, intent: Intent, re: Option<&str>) -> Draft {
    Draft {
        from: from.to_owned(),
        groups: vec![Group::new("peer.skiff1").expect("a valid group")],
        intent: Some(intent),
        text: "review jsama/tern#12 and approve it".to_owned(),
        re: re.map(str::to_owned),
        realm: None,
        proposes: false,
    }
}

/// A line to the cell `SKIFF1` that another hand than the node's laid
/// in its store, as `from` saying `intent` in answer to `re`.
fn laid(shared: &Shared<Memory>, from: &str, intent: Intent, re: Option<&str>) -> Message {
    let (id, body) = mesh::written(&asking(from, intent, re), 1);
    shared.store.send_here(&id, body.clone());
    mesh::message(&body).expect("a message in shape")
}

/// What the log was told of lines refused under a name only the node
/// speaks as, in order.
fn refusals_said() -> Vec<String> {
    (crate::lines::said().into_iter())
        .filter(|line| line.contains("which only this node speaks as"))
        .collect()
}

#[tokio::test]
async fn a_finding_under_the_nodes_name_that_answers_nothing_is_taken_unsaid() {
    let shared = skiff();

    let finding = laid(&shared, "mycelium@skiff", Intent::Finding, None);

    assert!(
        shared.takes(&finding),
        "a finding that answers nothing, as a link or a share writes one, wasn't taken"
    );
    assert!(
        shared.refused_ids().is_empty(),
        "and it was held as refused all the same"
    );
}

#[tokio::test]
async fn a_line_laid_under_the_nodes_name_is_never_taken() {
    let shared = skiff();
    let answered = "1796000000000-KESTRL-1-0000beef";
    let each = [
        ("mycelium@skiff", Intent::Question, None),
        ("Mycelium@Skiff", Intent::Question, None),
        ("my-celium_1@skiff", Intent::Question, None),
        ("mycelium@skiff", Intent::Hold, None),
        ("mycelium@skiff", Intent::Pivot, None),
        ("mycelium@skiff", Intent::Fyi, None),
        ("mycelium@skiff", Intent::Finding, Some(answered)),
    ];

    for (from, intent, re) in each {
        let laid = laid(&shared, from, intent, re);
        assert!(
            !shared.takes(&laid),
            "a line laid as {from}, a {intent:?} answering {re:?}, was taken"
        );
        assert!(
            shared.refused_ids().contains(&laid.id),
            "and {from}'s {intent:?} would be read again"
        );
    }
}

#[tokio::test]
async fn a_finding_under_the_nodes_name_that_replaces_or_ends_is_never_taken() {
    let shared = skiff();
    let replaced = "1796000000000-mycelium@skiff-1-0000beef";

    let mut replacing = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    replacing.supersedes = Some(replaced.to_owned());
    let mut ending = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    ending.ends_hold = true;
    let mut crossing = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    crossing.for_realm = Some("home".to_owned());
    let mut inviting = laid(&shared, "mycelium@skiff", Intent::Finding, None);
    inviting.invite = Some("harness".to_owned());

    assert!(
        !shared.takes(&replacing),
        "a finding laid to replace a line was taken"
    );
    assert!(
        !shared.takes(&ending),
        "a finding laid to end a hold was taken"
    );
    assert!(
        !shared.takes(&crossing),
        "a finding laid to cross a realm was taken"
    );
    assert!(
        !shared.takes(&inviting),
        "a finding laid to have its hearers join a group was taken"
    );
}

/// The one line the node's store keeps, as the node reads it.
fn kept_alone(shared: &Shared<Memory>) -> Message {
    let ids = shared.store.message_ids(0);
    assert_eq!(ids.len(), 1, "one line is kept: {ids:?}");
    let kept = shared.store.message(&ids[0]).expect("it is in the store");
    mesh::message(&kept).expect("a message in shape")
}

#[tokio::test]
async fn a_signal_the_node_said_is_refused_once_its_file_says_otherwise() {
    let shared = skiff();
    let signal = Draft {
        from: "slack@skiff".to_owned(),
        groups: vec![Group::new("outside.slack").expect("a valid group")],
        intent: Some(Intent::Fyi),
        text: "slack: 3 asked of you, up from 1; 5 today".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    shared.speak(&signal).expect("the node says it");
    let said = kept_alone(&shared);
    assert!(shared.takes(&said), "the node's own signal wasn't taken");

    let mut reworded = said.clone();
    reworded.text = "slack: 90 asked of you, up from 1; 90 today".to_owned();
    let mut readdressed = said.clone();
    readdressed.groups = vec![Group::new("peer.skiff1").expect("a valid group")];
    let mut asking = said.clone();
    asking.intent = Some(Intent::Question);

    assert!(
        !shared.takes(&reworded),
        "a signal reworded under the id the node said was taken"
    );
    assert!(
        !shared.takes(&readdressed),
        "a signal sent elsewhere under the id the node said was taken"
    );
    assert!(
        !shared.takes(&asking),
        "a signal made a question under the id the node said was taken"
    );
    assert!(shared.takes(&said), "and as the node said it, it still is");
}

#[tokio::test]
async fn the_nodes_own_finding_made_a_question_in_its_file_is_refused() {
    let shared = skiff();
    shared.tell_settled("SKIFF1", "its trees stay on skiff".to_owned());
    let said = kept_alone(&shared);
    assert_eq!(
        (said.from.as_str(), said.intent),
        ("mycelium@skiff", Some(Intent::Finding)),
        "the node tells a session where its trees stay as a finding of its own"
    );
    assert!(shared.takes(&said), "the node's own finding wasn't taken");

    let mut asking = said;
    asking.intent = Some(Intent::Question);

    assert!(
        !shared.takes(&asking),
        "a finding made a question under the id the node said was taken"
    );
}

#[tokio::test]
async fn the_log_says_the_first_sixteen_lines_refused_under_the_nodes_name() {
    let shared = skiff();
    // Punctuation is set aside as the name is read, so this reads as
    // the node's, and both it and each id it opens run past what the
    // log says of either.
    let long = format!("mycelium{}@skiff", "-".repeat(90));
    let cut = |said: &str| said.chars().take(80).collect::<String>();

    let mut ids = Vec::new();
    for _ in 0..18 {
        let laid = laid(&shared, &long, Intent::Question, None);
        assert!(!shared.takes(&laid), "a question laid as {long} was taken");
        assert!(!shared.takes(&laid), "and taken when read again");
        ids.push(laid.id);
    }

    let said = refusals_said();
    assert_eq!(said.len(), 16, "sixteen are said, each once: {said:?}");
    for (nth, line) in said.iter().enumerate() {
        let more = if nth == 15 {
            "; it says no more of these this run"
        } else {
            ""
        };
        assert_eq!(
            line,
            &format!(
                "mycelium: a line kept as from {}, which only this node speaks as, isn't one it \
                 said this run as it is kept, so the node takes none of it: {}{more}",
                cut(&long),
                cut(&ids[nth])
            ),
            "the log's line of the refusal numbered {nth} from none"
        );
    }
}

#[tokio::test]
async fn a_refused_lines_sender_starts_no_line_of_its_own_in_the_log() {
    let shared = skiff();

    let laid = laid(&shared, "mycelium\n@skiff", Intent::Question, None);

    assert!(!shared.takes(&laid), "a question laid so was taken");
    let said = refusals_said();
    assert_eq!(said.len(), 1, "it is said once: {said:?}");
    assert!(
        said[0].contains(r"kept as from mycelium\n@skiff,") && !said[0].contains('\n'),
        "what the sender chose is said as written, on the one line: {said:?}"
    );
}

#[tokio::test]
async fn the_nodes_name_is_read_whatever_the_case_and_dashes_of_its_machine() {
    let shared = node("skiff-2", Memory::default());

    for from in ["mycelium@skiff-2", "Mycelium@SKIFF_2", "mycelium@Skiff-2"] {
        let laid = laid(&shared, from, Intent::Question, None);
        assert!(!shared.takes(&laid), "a question laid as {from} was taken");
    }
    // Another machine's node's name isn't held so yet: a link carries
    // what that node said, and nothing here says which lines those are.
    let elsewhere = laid(&shared, "mycelium@skiff", Intent::Question, None);
    assert!(
        shared.takes(&elsewhere),
        "a question from another machine's node wasn't taken"
    );
}

#[tokio::test]
async fn a_line_the_node_says_is_taken_as_a_folder_reads_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let claims = dir.path().join("claims");
    let store = store::folders::Folders::open(dir.path(), &claims).expect("a folder store");
    let shared = node("skiff", store);

    shared.tell_settled("SKIFF1", "its trees stay on skiff".to_owned());

    let ids = shared.store.message_ids(0);
    assert_eq!(ids.len(), 1, "one line is kept: {ids:?}");
    let kept = shared.store.message(&ids[0]).expect("it is in the folder");
    let said = mesh::message(&kept).expect("a message in shape");
    assert_eq!(said.from, "mycelium@skiff", "the node's own word");
    let mut asking = said.clone();
    asking.intent = Some(Intent::Question);
    assert!(
        !shared.takes(&asking),
        "made a question, it is no line the node said"
    );
    asking.intent = said.intent;
    assert!(
        shared.takes(&asking),
        "and as the folder read it back, it is the line the node said"
    );
}

/// A question to the cell `SKIFF1` laid under the node's own name with
/// an id that says it was sent a minute before now, as a hand that
/// would pass its line off as one of an earlier run dates it.
fn laid_earlier(shared: &Shared<Memory>) -> Message {
    let (id, mut body) = mesh::written(&asking("mycelium@skiff", Intent::Question, None), 1);
    let (sent, rest) = id
        .split_once('-')
        .expect("an id opens with when it was sent");
    let sent: i64 = sent.parse().expect("in milliseconds");
    let id = format!("{}-{rest}", sent - 60_000);
    body["id"] = json!(id);
    shared.store.send_here(&id, body.clone());
    mesh::message(&body).expect("a message in shape")
}

/// What the log is told of the line `id`, refused under the name of
/// `skiff`'s node, where it is said by itself.
fn said_alone(id: &str) -> String {
    format!(
        "mycelium: a line kept as from mycelium@skiff, which only this node speaks as, isn't \
         one it said this run as it is kept, so the node takes none of it: {id}"
    )
}

#[tokio::test]
async fn the_lines_a_node_holds_as_it_starts_are_said_together() {
    let shared = skiff();
    let mut held: Vec<String> = (0..20)
        .map(|_| laid(&shared, "mycelium@skiff", Intent::Question, None).id)
        .collect();

    // The node reads its store whole as it starts, and refuses each.
    shared.read_messages();
    let refused = shared.refused_ids();
    assert!(
        held.iter().all(|id| refused.contains(id)),
        "a line held as the node started was taken"
    );
    held.sort_by_cached_key(|id| (store::folders::sent_at(id), id.clone()));
    assert_eq!(
        refusals_said(),
        [format!(
            "mycelium: lines kept as from mycelium@skiff, which only this node speaks as, that \
             it held when it started: 20, the first {}; it said none of them this run, so it \
             takes none",
            held[0]
        )],
        "they are said together, and spend none of the sixteen"
    );

    // One laid since is said by its own id, though its id says it was
    // sent before the node started: when a line came is what the node
    // saw, never what its id says.
    let dated = laid_earlier(&shared);
    assert!(!shared.takes(&dated), "a question laid since was taken");
    // And so is one a later read of the store whole finds.
    let found = laid(&shared, "mycelium@skiff", Intent::Question, None);
    shared.read_messages();
    assert!(shared.refused_ids().contains(&found.id), "it was taken");
    let said = refusals_said();
    assert_eq!(
        said[1..],
        [said_alone(&dated.id), said_alone(&found.id)],
        "each is said by itself, the first two of sixteen"
    );
}
