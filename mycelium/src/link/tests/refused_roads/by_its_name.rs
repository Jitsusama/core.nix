//! A run asked of a machine that dialled its asker over SSH by a
//! word of its own start, over no line of a file: the word proves
//! the far end that says that very name, as a line its file names so
//! does, and a run over that proof alone is taken as a fenced
//! agent's at the least, which its asker is told where that is
//! stricter than it said.

use base64::Engine as _;

use super::proved_runs::{Linked, ONLY, as_handed, kestrel_asks, run_kestrel_says};
use super::*;

/// A run that names no machine, said to be asked `by` where it says
/// who asks.
fn run_by(by: Option<Value>) -> Value {
    let mut run = json!({"work": {}, "command": ["true"]});
    if let (Some(said), Some(by)) = (run.as_object_mut(), by) {
        said.insert("by".to_owned(), by);
    }
    run
}

/// What opens the line skiff's log says of a far end a word of its
/// start proved.
const PROVED_BY: &str = "is reached over SSH by the name this node's start gives";

/// Each line skiff's end wrote to the error output of a run as it
/// went, of `went`, what the end said of that run.
fn told(went: &[Ran]) -> Vec<String> {
    let read = base64::engine::general_purpose::STANDARD;
    went.iter()
        .filter_map(|ran| match ran {
            Ran::Err(bytes) => read.decode(bytes).ok(),
            _ => None,
        })
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect()
}

// A word of a node's start is a name its writer wrote, and proves
// only the far end that says it: one that says another name is held
// to neither, as the far end of a line its file names another
// machine for is where no hand wrote the line.
#[tokio::test]
async fn a_run_over_a_name_dialled_that_its_far_end_didnt_say_goes_to_no_node() {
    let (why, handed, went) = run_kestrel_says(Linked::ByAnothersName, run_by(None)).await;
    assert!(
        handed.is_empty(),
        "skiff dialled osprey and kestrel answered: its node is asked nothing ({why}): \
         {handed:?}"
    );
    assert_eq!(
        why,
        format!("{ONLY}ask from a machine linked so"),
        "and the run fails in the words of a link that proved nothing"
    );
    assert_eq!(told(&went), Vec::<String>::new(), "with nothing said ahead");
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        Vec::<String>::new(),
        "and its log says of no word that it proved kestrel"
    );
}

// The dial held to a file of keys reaches the machine that keeps
// copies, a worker whatever it is named: the word it was dialled by
// proves nothing of it, though it says that word, and the log says
// of no word that it did.
#[tokio::test]
async fn the_dial_held_to_a_file_of_keys_is_proved_by_no_word_its_far_end_says() {
    let up = |frame: &Frame| matches!(frame, Frame::Machine(_));
    let (heard, _) = kestrel_asks(Linked::ByItsNameHeldToKeys, "", up).await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link came up and skiff said its machine: {heard:?}"
    );
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        Vec::<String>::new(),
        "and its log says of no word that it proved kestrel"
    );
}

// Nothing a key or a line of a file proved is taken any stricter for
// the word's proof: the person's own run goes to the node as theirs
// over either, and its asker is told nothing of how it was taken.
#[tokio::test]
async fn the_persons_run_over_a_link_a_key_or_a_line_proved_goes_to_the_node_as_theirs() {
    let lines = [Linked::ByKey, Linked::ByAHandsLine, Linked::ByALineNamed];
    for linked in lines {
        let (why, handed, went) = run_kestrel_says(linked, run_by(Some(json!("Person")))).await;
        assert_eq!(
            as_handed(&handed),
            [(Some("kestrel"), Some(By::Person), false, false)],
            "{linked:?}: its node is handed the run as the person's, as it said"
        );
        assert_eq!(
            handed.first().and_then(|run| run.asked_by),
            None,
            "{linked:?}: and as asked by nobody else"
        );
        assert_eq!(why, HANDED, "{linked:?}: what its node answers goes back");
        assert_eq!(
            told(&went),
            Vec::<String>::new(),
            "{linked:?}: and its asker is told nothing of how it was taken"
        );
    }
}

/// What skiff tells the asker of a run it takes stricter than it
/// was said, over a link only the name it dialled proved.
const TAKEN_FENCED: &str = "mycelium: skiff takes this as a fenced agent's, whoever asked \
                            it: it knows kestrel only by the name it dialled, and takes a \
                            run as the person's only over a link a key or a line of its SSH \
                            file proved the other end of\n";

/// What skiff's log says once, as a link opens, of kestrel where a
/// word of its start proved it.
const PROVED: &str = "kestrel is reached over SSH by the name this node's start gives, and \
                      said that name: the word proves it, as far as a name and no key does";

// Of the person's two machines one dialled the other by a word of
// its start, the other's name, and ran nothing the other asked: the
// word pinned no name, so nothing proved its far end, though that
// end said the very name dialled. Such an end is proved as a line's
// far end its file names so is, and a run it asks goes to the node.
#[tokio::test]
async fn a_run_asked_of_the_machine_that_dialled_its_asker_by_name_goes_to_its_node() {
    let (why, handed, went) = run_kestrel_says(Linked::ByItsName, run_by(None)).await;
    assert_eq!(
        as_handed(&handed),
        [(Some("kestrel"), Some(By::Agent(Kind::Strict)), false, false)],
        "its node is handed the run as kestrel's, a strictly fenced agent's where it says \
         nobody asks, marked by nothing"
    );
    assert_eq!(why, HANDED, "and what its node answers goes back");
    assert_eq!(
        told(&went),
        Vec::<String>::new(),
        "with nothing said ahead: it is taken no stricter than it said"
    );
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        [PROVED],
        "and its log says once, as the link opens, what proved kestrel"
    );
}

// The name dialled and no key is less than a key pinned by a hand,
// so a run over that proof alone is a fenced agent's at the least,
// whoever its far end says asks: the person's own is kept as one
// they asked, whether the run says the person asks or says they
// asked an agent that asks it. The person's asker reads so, once,
// ahead of why the run failed; an agent's reads nothing, since the
// node fences an agent's run over any link.
#[tokio::test]
async fn a_run_over_the_name_dialled_alone_is_a_fenced_agents_at_the_least_and_told_so() {
    let fenced = Some(By::Agent(Kind::Fence));
    let mut passed_on = run_by(Some(json!({"Agent": "none"})));
    passed_on["asked_by"] = json!("Person");
    let stricter = [
        (
            run_by(Some(json!("Person"))),
            Some(By::Person),
            vec![TAKEN_FENCED],
        ),
        (run_by(Some(json!({"Agent": "none"}))), None, Vec::new()),
        (passed_on, Some(By::Person), Vec::new()),
    ];
    for (run, asked_by, reads) in stricter {
        let said = run.to_string();
        let (why, handed, went) = run_kestrel_says(Linked::ByItsName, run).await;
        assert_eq!(
            as_handed(&handed),
            [(Some("kestrel"), fenced, false, false)],
            "{said}: its node is handed the run as a fenced agent's, whatever it said"
        );
        assert_eq!(
            handed.first().and_then(|run| run.asked_by),
            asked_by,
            "{said}: kept as the person's asking only where it said the person asked"
        );
        assert_eq!(why, HANDED, "{said}: what its node answers goes back");
        assert_eq!(
            told(&went),
            reads,
            "{said}: and only the person's asker reads how it was taken, once, ahead of \
             why it failed"
        );
    }
    let as_said = [
        (json!({"Agent": "fence"}), Kind::Fence),
        (json!({"Agent": "strict"}), Kind::Strict),
    ];
    for (said, kind) in as_said {
        let run = run_by(Some(said.clone()));
        let (_, handed, went) = run_kestrel_says(Linked::ByItsName, run).await;
        assert_eq!(
            as_handed(&handed),
            [(Some("kestrel"), Some(By::Agent(kind)), false, false)],
            "{said}: one said as strict is handed on as it said, never looser"
        );
        assert_eq!(
            told(&went),
            Vec::<String>::new(),
            "{said}: and its asker is told nothing, since nothing was taken stricter"
        );
    }
}

// An act runs what the machine that runs it declares, in no fence,
// whoever asks, so nothing of how a run is taken is true of one. An
// act the person asks over the name dialled alone goes to the node
// as it was said, and its asker is told nothing. One that names a
// command beside is taken as a run is, for the node to refuse.
#[tokio::test]
async fn an_act_over_the_name_dialled_alone_goes_to_the_node_as_it_was_said() {
    let act = json!({"work": {}, "command": [], "by": "Person", "act": {"name": "rests"}});
    let (why, handed, went) = run_kestrel_says(Linked::ByItsName, act).await;
    assert_eq!(
        as_handed(&handed),
        [(Some("kestrel"), Some(By::Person), false, false)],
        "its node is handed the act as the person's, as it said"
    );
    let named = handed.first().and_then(|run| run.act.as_deref());
    assert_eq!(
        named.map(|act| act.name.as_str()),
        Some("rests"),
        "and as the act it named"
    );
    assert_eq!(why, HANDED, "what its node answers goes back");
    assert_eq!(
        told(&went),
        Vec::<String>::new(),
        "and its asker is told nothing: no fence holds an act"
    );
    let both = json!({"work": {}, "command": ["true"], "by": "Person", "act": {"name": "rests"}});
    let (_, handed, went) = run_kestrel_says(Linked::ByItsName, both).await;
    assert_eq!(
        as_handed(&handed),
        [(Some("kestrel"), Some(By::Agent(Kind::Fence)), false, false)],
        "an act that names a command beside is handed on as a fenced agent's, as a run is"
    );
    assert_eq!(
        told(&went),
        [TAKEN_FENCED],
        "and its asker reads how it was taken"
    );
}

// How a take went is said to whichever machine a link proved, so the
// machine that dialled its asker by name asks its node as it does
// for the far end of a line.
#[tokio::test]
async fn how_a_take_went_is_asked_of_the_node_for_an_end_the_name_dialled_proved() {
    let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 1, .. });
    let asked = "{\"Stood\":{\"ask\":1}}\n";
    let (heard, handed) = kestrel_asks(Linked::ByItsName, asked, answered).await;
    let handed: Vec<Value> = (handed.iter())
        .map(|asked| serde_json::to_value(asked).expect("a request is JSON"))
        .collect();
    assert_eq!(
        handed,
        [json!({"Stood": {"machine": "skiff"}})],
        "skiff's node is asked how skiff's take went: {heard:?}"
    );
}

// A word of a node's start proves the far end that says it and
// holds that end to no name ahead of its hello: what an end says of
// how its take went is read under its name, which goes by a key a
// hand pinned or a place that is the name. So an end the name
// dialled alone proved is asked nothing of it, in the words of a
// dial that pins no name, though its log says the word proved it.
#[tokio::test]
async fn how_a_take_went_is_asked_of_no_end_that_only_the_name_dialled_proved() {
    fn by_its_name(connection: Connection) -> Connection {
        Connection {
            reached: Some("tern".to_owned()),
            ..connection
        }
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    let (mut lines, mut far, asks) = skiff_a_made_asking_tern(&kept, by_its_name).await;
    let asking = tokio::spawn(async move { asks.stood("tern").await });
    let heard = tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("its node is answered")
        .expect("the ask ends");
    assert_eq!(
        serde_json::to_value(heard).expect("a reply is JSON"),
        unheld("tern", "skiff's node dials it by a way that pins no name"),
        "its asker is told what the link lacks"
    );
    assert_eq!(
        crate::lines::said_holding(PROVED_BY),
        [PROVED.replace("kestrel", "tern")],
        "the word proved tern, as skiff's log says once"
    );
    assert!(
        !asked_how_before_it_answered(&mut lines, &mut far).await,
        "and nothing is asked of an end the name dialled alone proved"
    );
}

// A secret's value is taken to run the one command the person
// approved with it, which is a run taken as more than a fenced
// agent's. So the name dialled alone, which proves its far end for
// all else, hands no secret's value to the node, and says why in
// words of its own; a line its file names so hands it on as before.
#[tokio::test]
async fn a_secrets_value_goes_to_no_node_over_the_name_dialled_alone() {
    let answered = |frame: &Frame| matches!(frame, Frame::Started { ask: 1, .. });
    let asked = secret_line(1, &json!(5));
    let (mut heard, handed) = kestrel_asks(Linked::ByItsName, &asked, answered).await;
    let Some(Frame::Started { reply, .. }) = heard.pop() else {
        panic!("heard_until ends on the answer");
    };
    assert_eq!(
        reply.err().as_deref(),
        Some(
            "skiff takes a secret's value only over a link a key or a line of its SSH file \
             proved the other end of, and the name it dialled is all that proved this one"
        ),
        "the name dialled alone is refused, and told what would do"
    );
    assert!(
        handed.is_empty(),
        "and skiff's node is handed nothing: {handed:?}"
    );
    let (_, handed) = kestrel_asks(Linked::ByALineNamed, &asked, answered).await;
    assert!(
        matches!(handed.as_slice(), [crate::wire::Request::Secret(_)]),
        "a line its file names kestrel hands the value to the node: {handed:?}"
    );
}
