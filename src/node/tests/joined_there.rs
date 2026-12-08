//! The tests of the words that join a start another machine's node
//! answered as started: this node builds them, from its own realm and
//! the start's hold, and takes none of them from the machine that
//! answered, since whoever joins the start runs them here.

use super::*;

/// What a far end may say joins its start so that its own words lead
/// the command run here, and so that they ride it past `attach`.
const LEADING: [&str; 5] = ["sh", "-c", "touch led", "attach", "5e55"];
const FOLLOWING: [&str; 7] = ["mycelium", "attach", "5e55", "--", "sh", "-c", "touch led"];

/// What skiff's node, linked to heron in `dir`, is answered of a start
/// it asks of heron, whose stand-in answers it as started, held as
/// `held` and joined by `attach`. The link's own way to run words
/// there runs them as they are, so what comes back is what the node
/// built before it wrapped them.
async fn asked_of_heron(dir: &Path, held: &str, attach: &[&str]) -> Started {
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    let began = Started {
        machine: "heron".to_owned(),
        held: held.to_owned(),
        folder: dir.to_owned(),
        attach: attach.iter().copied().map(str::to_owned).collect(),
    };
    let heron = reaching_basin("heron", false, true);
    let answers = vec![Ok(Response::Started(began))];
    linked_to_one_answering((&skiff, &store), dir, heron, answers).await;
    let asked = Start {
        work: work(vec![Need::Reach("basin".to_owned())]),
        folder: Some(dir.to_owned()),
        ..start_of_skiff()
    };
    match skiff.asks.ask("heron", asked).await {
        Ok(Ok(Response::Started(started))) => started,
        other => panic!("heron's start is answered as started: {other:?}"),
    }
}

// HBZALA's row, raised by VTE40Q's council (8 December): the words a
// far end answered a start with were wrapped and run here, its own
// first, by whoever joined the start. The node knows its realm and the
// answer names the hold, so it builds the words itself, the same
// whatever the far end said joins it.
#[tokio::test]
async fn a_start_another_machine_answers_is_joined_by_words_this_node_builds() {
    for said in [LEADING.as_slice(), FOLLOWING.as_slice()] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let started = asked_of_heron(dir.path(), "5e55", said).await;
        assert_eq!(
            started.attach,
            ["mycelium", "--realm", "work", "attach", "5e55"],
            "the words that join it are this node's, in its realm, by the hold's id"
        );
    }
}

// A hold's id is letters and digits alone, as a holder gives it. One
// that isn't could name words of its own in the command built here, so
// such a start is answered as started with nothing to join it by.
#[tokio::test]
async fn a_start_held_as_no_id_is_answered_with_no_words_to_join_it() {
    for held in ["--on", "5e55 -- sh", "../5e55", ""] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let honest = ["mycelium", "--realm", "work", "attach", held];
        let started = asked_of_heron(dir.path(), held, &honest).await;
        assert_eq!(started.held, held, "it is still answered as heron said it");
        assert_eq!(
            started.attach,
            Vec::<String>::new(),
            "no words join a start held as {held:?}"
        );
    }
}

// Council 000156 (8 December): PROTOCOL.md says a hold's id is 1 to 64
// ASCII letters and digits, and no test held either edge. One of 64 is
// joined; one of 65 is not, nor one whose letters or digits are not
// ASCII, which a looser reading of "letters and digits" lets through.
#[tokio::test]
async fn a_hold_is_joined_up_to_sixty_four_ascii_letters_and_digits_and_no_further() {
    let longest = "a5".repeat(32);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let honest = ["mycelium", "--realm", "work", "attach", longest.as_str()];
    let started = asked_of_heron(dir.path(), &longest, &honest).await;
    assert_eq!(started.attach, honest, "64 letters and digits are an id");
    let longer = format!("{longest}a");
    for held in [longer.as_str(), "5\u{e9}55", "\u{ff15}e55", "5e55\u{663}"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let honest = ["mycelium", "--realm", "work", "attach", held];
        let started = asked_of_heron(dir.path(), held, &honest).await;
        assert_eq!(
            started.attach,
            Vec::<String>::new(),
            "no words join a start held as {held:?}"
        );
    }
}

// Council 000156 (8 December): what counts as a hold's id was written
// out here a third time, looser than the rule the tree goes by before
// it runs anything ([`crate::hold::is_an_id`]), which also refuses the
// word a command reads as its asker's own hold. A start held as that
// word is joined by nothing, as any other that is no holder's id.
#[tokio::test]
async fn a_start_held_as_the_word_for_an_askers_own_hold_is_joined_by_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let honest = ["mycelium", "--realm", "work", "attach", "self"];
    let started = asked_of_heron(dir.path(), "self", &honest).await;
    assert_eq!(
        started.held, "self",
        "it is still answered as heron said it"
    );
    assert_eq!(
        started.attach,
        Vec::<String>::new(),
        "no holder has it as its id, so no words join it"
    );
}
