//! The tests of the words that join a start another machine's node
//! answered as started, and a session a list names: this node builds
//! them, from its own realm and the hold's id, and takes none of them
//! from another machine, since whoever joins it runs them here.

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
        folder: dir.to_owned(),
        ..Started::held_on(
            "heron".to_owned(),
            held.to_owned(),
            attach.iter().copied().map(str::to_owned).collect(),
        )
    };
    let heron = reaching_basin("heron", false, true);
    let answers = vec![Ok(Response::Started(Box::new(began)))];
    linked_to_one_answering((&skiff, &store), dir, heron, answers).await;
    let asked = Start {
        work: work(vec![Need::Reach("basin".to_owned())]),
        folder: Some(dir.to_owned()),
        ..start_of_skiff()
    };
    match skiff.asks.ask("heron", asked).await {
        Ok(Ok(Response::Started(started))) => *started,
        other => panic!("heron's start is answered as started: {other:?}"),
    }
}

// The reviewer of risk's row, raised by our council 000156 (8
// December): the words a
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

/// Skiff's node, linked to heron in `dir`, whose link runs words
/// there as they are.
async fn skiff_linked_to_heron(dir: &Path) -> Shared<Memory> {
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    let heron = reaching_basin("heron", false, true);
    linked_to_one_answering((&skiff, &store), dir, heron, Vec::new()).await;
    skiff
}

/// A session on heron whose presence, as heron's link carried it,
/// says a holder there keeps it as `held`.
fn held_on_heron(held: &str) -> Session {
    let mut session = on_quest("s-far", "LANE01", "heron", "idle", "QEST-20261208-LANE01");
    session.held = Some(held.to_owned());
    session
}

// The same row, of a presence: the hold another machine says a
// session of its own is held as was one word of the command that
// joins it from here, ahead of its `--`, whatever it was. It could
// choose no program, and it could read as an option of `attach`, or
// as `self`, the hold of whoever runs the words. A list of sessions
// gives the words to whoever joins one, so one held as no id is
// listed with none, here as elsewhere: a holder's id is always one.
#[tokio::test]
async fn a_session_held_as_no_id_is_listed_with_no_words_to_join_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    for held in ["--host=/tmp/led", "-h", "self", "5e55 -- sh", "../5e55", ""] {
        let joined = skiff.attach(&held_on_heron(held));
        assert_eq!(joined, None, "no words join one held as {held:?}");
        let mut here = held_on_heron(held);
        here.machine = "skiff".to_owned();
        assert_eq!(skiff.attach(&here), None, "nor one here held so");
    }
    let joined = skiff.attach(&held_on_heron("5e55aa01"));
    let built = ["mycelium", "--realm", "work", "attach", "5e55aa01"];
    let built = built.map(str::to_owned).to_vec();
    assert_eq!(joined, Some(built), "one held as an id is joined by it");
}

// What holds through that: a session here is joined by its hold's
// id in this node's own words, with no link and none of a dial's.
#[tokio::test]
async fn a_session_here_held_as_an_id_is_joined_by_it_in_this_nodes_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    let mut here = held_on_heron("5e55aa01");
    here.machine = "skiff".to_owned();
    let built = ["mycelium", "--realm", "work", "attach", "5e55aa01"];
    let built = built.map(str::to_owned).to_vec();
    assert_eq!(skiff.attach(&here), Some(built), "by its id, as it is");
    let there = skiff.attach(&held_on_heron("5e55aa01"));
    assert_eq!(there, None, "and one elsewhere by nothing, with no link");
}

/// Each line skiff's node said on this thread of a hold that is no
/// hold's id.
fn said_of_no_id() -> Vec<String> {
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.contains("no hold's id")).collect()
}

// The council on the change that took those words away (8 December):
// a session listed with none read, to whoever joins it, as one no
// link reaches, and nothing here said otherwise. The words of a
// session on another machine are built again each time the sessions
// are judged, so the node's log says a line of it once, however
// often they are built, naming the session and its machine, with
// the word that machine said, plain and cut. A hold shaped as what
// a gate's or a lend's run is held as is no id either, but is the
// shape a lane's presence names: no words join it and no line is
// said of it.
#[tokio::test]
async fn a_session_held_as_no_id_is_said_in_the_log_once_however_often_it_is_judged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    let far = held_on_heron("--host=/tmp/led");
    for _ in 0..3 {
        assert_eq!(skiff.attach(&far), None, "no words join it");
    }
    assert_eq!(
        said_of_no_id(),
        [
            "LANE01 (session s-far) on heron is said to be held as \"--host=/tmp/led\", which \
             is no hold's id, so this node says no words that join it"
        ],
        "once, whatever times its words are built"
    );
    let mut here = held_on_heron("self");
    here.machine = "skiff".to_owned();
    assert_eq!(skiff.attach(&here), None, "nor one here");
    let joined = skiff.attach(&held_on_heron("5e55aa01"));
    assert!(joined.is_some(), "one held as an id is joined");
    assert_eq!(skiff.attach(&held_on_heron("-h")), None, "nor by another");
    for run in ["gate-0123456789ab", "lend-0123456789ab"] {
        assert_eq!(skiff.attach(&held_on_heron(run)), None, "nor a run's");
    }
    let long = format!("a\nb{}", "x".repeat(7000));
    assert_eq!(skiff.attach(&held_on_heron(&long)), None, "nor a long one");
    let said = said_of_no_id();
    assert_eq!(
        said.len(),
        4,
        "each machine, and each word, once, and no run's: {said:?}"
    );
    assert!(
        said[1].starts_with("LANE01 (session s-far) on skiff is said to be held as \"self\","),
        "one here is said as its own machine's: {said:?}"
    );
    assert!(
        said[2].starts_with("LANE01 (session s-far) on heron is said to be held as \"-h\","),
        "a session its machine holds as another word is said of that word: {said:?}"
    );
    assert!(
        said[3].contains("held as \"a bxxx") && said[3].contains("x (cut short)\", which is"),
        "a word is said plain and cut: {said:?}"
    );
    assert!(
        said[3].len() < 800,
        "so a word of thousands is a line of hundreds: {said:?}"
    );
}

/// A session on heron whose presence, as heron's link carried it,
/// says the pi host `host` there holds it as `conversation`.
fn hosted_on_heron(host: &str, conversation: &str) -> Session {
    let mut session = on_quest("s-far", "LANE01", "heron", "idle", "QEST-20261208-LANE01");
    session.host = Some(host.to_owned());
    session.conversation = Some(conversation.to_owned());
    session
}

// The reviewer of risk's row on the change that held a hold to an
// id's shape (8 December): the host and the conversation another
// machine says a session of its own is in were two more words of the
// command that joins it from here, ahead of its `--`, whatever they
// were. So a session elsewhere is given words only where its host is
// one of this realm's and its conversation is one plain word that
// begins as no option does; and the log says once which session
// names what, as it does of a hold, in lines counted apart from the
// holds', the word cut where it is long. One on this machine is
// given its words as it was (our round 000016, F10, F11, F12, F14).
// Round 000017 (F5, F6): the host named at length is on heron, which
// a link reaches, so that no words join it is the rule's doing; and
// a conversation named at length, a new line in it, is said plain
// and cut as a host is. Round 000018 (F6, F13): that conversation is
// heron's as well, asked of a second node that had said no line.
#[tokio::test]
async fn a_session_elsewhere_in_what_is_no_host_or_conversation_is_given_no_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    let joined = skiff.attach(&hosted_on_heron("work-attended", "c0ffee-01_a.b"));
    let built = "mycelium --realm work attach --host work-attended --session c0ffee-01_a.b";
    let built: Vec<String> = built.split(' ').map(str::to_owned).collect();
    assert_eq!(
        joined,
        Some(built),
        "one in a host of the realm's is joined"
    );
    let (longest, past) = ("c".repeat(128), "c".repeat(129));
    let joined = skiff.attach(&hosted_on_heron("work-attended", &longest));
    assert!(joined.is_some(), "as is a conversation of 128 letters");
    // One line of a hold is said of heron first: were these counted
    // with the holds' lines, the seventh below would go unsaid and
    // the line that no more of heron's are said would come one sooner.
    assert_eq!(skiff.attach(&held_on_heron("-h")), None);
    let long = hosted_on_heron(&format!("work-{}", "x".repeat(700)), "c0ffee");
    assert_eq!(
        skiff.attach(&long),
        None,
        "none join one in a host named at length"
    );
    let odd = [
        ("--through-here", "c0ffee"),
        ("play-attended", "c0ffee"),
        ("work-attended", "--help"),
        ("work-attended", "c0ffee -- sh"),
        ("work-attended", "../c0ffee"),
        ("work-attended", ""),
        ("work-attended", past.as_str()),
        ("work-attended", "_c0ffee"),
        ("work-attended", "caf\u{e9}"),
    ];
    for (host, conversation) in odd {
        for _ in 0..2 {
            let joined = skiff.attach(&hosted_on_heron(host, conversation));
            assert_eq!(joined, None, "no words join {conversation:?} in {host:?}");
        }
    }
    // A node that has said no line of heron yet, linked to it as the
    // first is, so the line is said and the rule is why none join it.
    let other = tempfile::tempdir().expect("a temporary folder");
    let fresh = skiff_linked_to_heron(other.path()).await;
    let long = hosted_on_heron("work-attended", &format!("c\n{}", "x".repeat(7000)));
    assert_eq!(
        fresh.attach(&long),
        None,
        "none join a conversation named at length"
    );
    let mut here = hosted_on_heron("play-attended", "--help");
    here.machine = "skiff".to_owned();
    let built = "mycelium --realm work attach --host play-attended --session --help";
    let built: Vec<String> = built.split(' ').map(str::to_owned).collect();
    assert_eq!(
        skiff.attach(&here),
        Some(built),
        "one on this machine is given its words as it was"
    );
    let said = crate::lines::said().into_iter();
    let said: Vec<String> = said.filter(|line| line.contains("pi host")).collect();
    assert_eq!(
        said.len(),
        10,
        "eight of heron's, that no more of its are, and the fresh node's one: {said:?}"
    );
    // Heron's first is the host named at length, its next seven the
    // first seven above, and its ninth, for the eighth above, the
    // line that no more of its are said; the last above has none.
    // The tenth is the one line of the node that had said none.
    assert_eq!(
        said[8],
        "more lines than the 8 said of one machine in one hour of such lines name a session \
         on heron in what is no pi host or conversation of one, so no more of its are said \
         until that hour, begun at the first such line of any machine, ends",
        "heron's ninth is said as that no more of its are"
    );
    assert!(
        said[0].ends_with(
            "x (cut short)\" is no host of realm work, which are work-attended and \
             work-background, so this node says no words that join it"
        ),
        "a host named at length is cut, and what is said of it is whole: {}",
        said[0]
    );
    let begun =
        "LANE01 (session s-far) on heron is said to be in its pi host work-attended as \"c x";
    let ended = "x (cut short)\", which is no conversation's id, so this node says no words that \
                 join it";
    assert!(
        said[9].starts_with(begun) && said[9].ends_with(ended) && said[9].len() < 800,
        "a conversation named at length is said plain and cut: {}",
        said[9]
    );
    assert_eq!(
        said[1],
        "LANE01 (session s-far) on heron is said to be in a pi host that isn't joined, \
         \"--through-here\" is no host of realm work, which are work-attended and \
         work-background, so this node says no words that join it"
    );
    assert_eq!(
        said[3],
        "LANE01 (session s-far) on heron is said to be in its pi host work-attended as \
         \"--help\", which is no conversation's id, so this node says no words that join it"
    );
}

/// A session on `machine`, the `one`th, held as what is no id.
fn odd_on(machine: &str, one: usize) -> Session {
    let mut far = held_on_heron("-h");
    far.machine = machine.to_owned();
    far.id = format!("s-far-{one}");
    far
}

// Which sessions are held as no id, and how many, is the word of the
// machines that say them: so few of one machine's are said in an hour,
// then once that no more of its are, and another machine's are still
// said; and what was said is said again once the hour has turned,
// counted from the first said and no sooner, whatever was said or
// asked within it. Of a machine at its eight, judged again, no line
// is said that more are held so.
#[tokio::test]
async fn only_so_many_sessions_of_one_machine_held_as_no_id_are_said_in_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    tokio::time::pause();
    for pass in 0..2 {
        for one in 0..8 {
            let joined = skiff.attach(&odd_on("heron", one));
            assert_eq!(joined, None, "pass {pass}: no words join {one}");
        }
    }
    let said = said_of_no_id();
    assert!(
        said.len() == 8 && said.iter().all(|line| line.starts_with("LANE01 (")),
        "eight judged twice are eight lines, none that more are held so: {said:?}"
    );
    tokio::time::advance(Duration::from_secs(1800)).await;
    for pass in 0..2 {
        for one in 8..12 {
            let joined = skiff.attach(&odd_on("heron", one));
            assert_eq!(joined, None, "pass {pass}: no words join {one}");
        }
    }
    let said = said_of_no_id();
    let each = said.iter().filter(|line| line.starts_with("LANE01 ("));
    assert_eq!(each.count(), 8, "eight of heron's are each said: {said:?}");
    assert_eq!(
        said.last().map(String::as_str),
        Some(
            "more lines than the 8 said of one machine in one hour of such lines name a \
             session on heron held as what is no hold's id, so no more of its are said \
             until that hour, begun at the first such line of any machine, ends"
        ),
        "and then that no more of its are"
    );
    assert_eq!(said.len(), 9, "once: {said:?}");
    assert_eq!(skiff.attach(&odd_on("osprey", 0)), None, "nor osprey's");
    let said = said_of_no_id();
    assert!(
        said.len() == 10 && said[9].starts_with("LANE01 (session s-far-0) on osprey is said"),
        "another machine's is still said: {said:?}"
    );
    tokio::time::advance(Duration::from_secs(1799)).await;
    assert_eq!(skiff.attach(&odd_on("heron", 0)), None, "a second short");
    let said = said_of_no_id();
    assert_eq!(
        said.len(),
        10,
        "nothing is said again within the hour: {said:?}"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(skiff.attach(&odd_on("heron", 0)), None, "an hour on");
    let said = said_of_no_id();
    assert!(
        said.len() == 11 && said[10].starts_with("LANE01 (session s-far-0) on heron is said"),
        "the hour is the first said's, whatever was asked within it: {said:?}"
    );
    assert_eq!(skiff.attach(&odd_on("osprey", 0)), None, "nor osprey's");
    let said = said_of_no_id();
    assert!(
        said.len() == 12 && said[11].starts_with("LANE01 (session s-far-0) on osprey is said"),
        "and one said half an hour into it is said again with the rest: {said:?}"
    );
}

// However many machines are named as holding them: no more than a
// bound of such lines are said in an hour, the last of them that no
// more are, so the log says where it stopped; and a line said
// already, asked again one short of the bound, is no line more.
#[tokio::test]
async fn only_so_many_lines_of_holds_that_are_no_id_are_said_in_an_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_linked_to_heron(dir.path()).await;
    let odd = |machine: usize, one| odd_on(&format!("rook-{machine}"), one);
    for machine in 0..6 {
        for one in 0..9 {
            assert_eq!(skiff.attach(&odd(machine, one)), None, "no words join it");
        }
    }
    for one in 0..8 {
        assert_eq!(skiff.attach(&odd(6, one)), None, "no words join it");
    }
    for _ in 0..3 {
        assert_eq!(skiff.attach(&odd(7, 0)), None, "no words join it");
    }
    let said = said_of_no_id();
    assert!(
        said.len() == 63 && said[62].starts_with("LANE01 (session s-far-0) on rook-7 is said"),
        "one short of the bound, a line said already is no line more: {said:?}"
    );
    assert!(
        said[53].ends_with(
            "on rook-5 held as what is no hold's id, so no more of its are said until that \
             hour, begun at the first such line of any machine, ends"
        ),
        "six machines' shares are said whole: {said:?}"
    );
    for (machine, one) in [(7, 1), (8, 0), (6, 8)] {
        assert_eq!(skiff.attach(&odd(machine, one)), None, "no words join it");
    }
    let said = said_of_no_id();
    assert_eq!(said.len(), 64, "sixty-four lines and no more: {said:?}");
    assert_eq!(
        said[63],
        "this node says no more than 64 lines of sessions held as what is no hold's id in \
         the hour from the first of them, this line the last, so more go unsaid until \
         that hour ends",
        "and the last line says that no more are"
    );
}

/// Skiff's node over `dir`, the sessions `store` holds judged once.
fn judging_skiff(dir: &Path, store: &Memory) -> Shared<Memory> {
    let processes = Processes::Folder("/nowhere/proc".into());
    let skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.read_sessions();
    skiff
}

/// The session `id` as `skiff` lists it.
fn listed(skiff: &Shared<Memory>, id: &str) -> Session {
    let sessions = skiff.lock().state.sessions();
    let found = sessions.into_iter().find(|session| session.id == id);
    found.expect("a session listed by that id")
}

// What a judgement of the sessions does that no test held, pinned
// ahead of one that keeps what it made of each presence. A session
// on another machine is joined through the link that reaches it,
// which comes with nothing of its presence moving: the judgement
// after it came lists it with the words that join it.
#[tokio::test]
async fn a_session_elsewhere_is_joined_once_its_link_comes_as_its_presence_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": "2026-12-08T17:00:00Z",
                     "heldAs": "5e55aa01"});
    store.start_elsewhere("0e51", "heron", far);
    let skiff = judging_skiff(dir.path(), &store);
    assert_eq!(listed(&skiff, "0e51").attach, None, "no link reaches it");

    let _link = skiff.asks.taking_a_run("heron");
    skiff.read_sessions();
    let joined = listed(&skiff, "0e51").attach;
    assert!(joined.is_some(), "its link came, so words join it");
}

// And of two presences that say one session, each judgement gives
// the list both, so the later is the one listed, whichever of them
// moved.
#[tokio::test]
async fn of_two_presences_that_say_one_session_the_later_is_listed_whichever_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let says = |title: &str| {
        json!({"session": "s-9", "addresses": ["OAR009"], "groups": [], "busy": false,
               "state": "listening", "title": title, "at": "2026-12-08T17:00:00Z",
               "owner": {"pid": 7009}})
    };
    store.start_here("k-1", says("Rowing"), true);
    store.start_here("k-2", says("Bailing"), true);
    let skiff = judging_skiff(dir.path(), &store);
    let title = listed(&skiff, "s-9").title;
    assert_eq!(title.as_deref(), Some("Bailing"), "the later is listed");

    store.start_here("k-1", says("Sculling"), true);
    for _ in 0..2 {
        skiff.read_sessions();
        let title = listed(&skiff, "s-9").title;
        assert_eq!(
            title.as_deref(),
            Some("Bailing"),
            "though the earlier moved"
        );
    }
}

// And of two living presences that say one session, one this
// machine's and one another's, the one listed is this machine's,
// whichever the store lists later: a lead's word of 9 December 2026
// holds a claimant by rule, never by the order it came in.
#[tokio::test]
async fn of_two_living_presences_that_say_one_session_the_one_here_is_listed_whichever_is_later() {
    let says = |title: &str| {
        json!({"session": "s-9", "addresses": ["OAR009"], "groups": [], "busy": false,
               "state": "listening", "title": title, "at": "2026-12-08T17:00:00Z",
               "owner": {"pid": 7009}})
    };
    for (here, there) in [("k-1", "k-2"), ("k-2", "k-1")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        store.start_here(here, says("Rowing"), true);
        store.start_elsewhere(there, "kestrel", says("Bailing"));
        let skiff = judging_skiff(dir.path(), &store);
        let held = listed(&skiff, "s-9");
        assert_eq!(
            (held.machine.as_str(), held.title.as_deref()),
            ("skiff", Some("Rowing")),
            "this machine's own, kept as {here}, over kestrel's as {there}"
        );
    }
}
