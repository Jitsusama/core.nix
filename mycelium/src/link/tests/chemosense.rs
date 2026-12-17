//! A chemosense asked over a link: which of this machine's quests
//! say a need's words, asked for a session of a worker's that this
//! machine's own book of starts started. Home judges who asks before
//! its node hears of it, asks its node whether the hold reads as here
//! and only then the ask its own socket takes, answers one at a time,
//! one asked meanwhile waiting its turn, and leaves a quest its turn,
//! and says no word asked in its log, and why it refused one. A
//! worker beside this one whose link proved its name is answered as
//! a worker of its own is, since their maker may be asleep. Any
//! other machine a link proves is answered too, of the quests whose
//! README names this machine's realm and of no other.

// The session that asks, its hold, and what skiff's node says of that
// hold are those a quest is asked for, since one judge reads both.
use super::read_as_here::{BY, HELD, OURS, SESSION, STRICT, YES};
use super::*;

/// What skiff's node says of its own records to the words asked.
fn of_its_records() -> Value {
    json!({
        "rows": [{
            "quest": OURS, "title": "Ours", "document": "README.md",
            "passage": "The night repack of world is stopped since the grant ran out.",
        }],
        "kept_home": 1, "unread": 0, "quests": 2, "saying": [2, 1],
    })
}

/// The answer of a node that says `said` of its own records, under
/// whatever name it calls its machine.
fn nodes_answer(said: &Value) -> String {
    json!({"Ok": {"Chemosense": {"machines": [{"machine": "the-node", "said": said}]}}}).to_string()
}

/// A link's answer of skiff's own records, `said`.
fn skiff_said(said: &Value) -> Reply {
    let answer = json!({"Ok": {"Chemosense": {"machines": [{"machine": "skiff", "said": said}]}}});
    serde_json::from_value(answer).expect("an answer")
}

/// What a node at a socket says to each ask.
struct Says {
    /// To whether a hold reads as here.
    reads: &'static str,
    /// To a chemosense.
    chemosense: String,
    /// What a chemosense waits a permit of before it is answered,
    /// where it waits.
    waits: Option<Arc<tokio::sync::Semaphore>>,
}

/// A node at `socket` that answers as `says`, and a quest's ask with
/// a record of its id alone, telling of each ask as it hears it.
fn node_at(socket: &std::path::Path, says: Says) -> mpsc::UnboundedReceiver<Value> {
    let listener = tokio::net::UnixListener::bind(socket).expect("the node listens");
    let (heard, asks) = mpsc::unbounded_channel();
    let says = Arc::new(says);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let (heard, says) = (heard.clone(), Arc::clone(&says));
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let asked: Value = serde_json::from_str(&line).expect("a request");
                let _ = heard.send(asked.clone());
                let said = if asked.get("ReadsAsHere").is_some() {
                    says.reads.to_owned()
                } else if asked.get("Chemosense").is_some() {
                    if let Some(waits) = &says.waits {
                        waits.acquire().await.expect("it stands").forget();
                    }
                    says.chemosense.clone()
                } else {
                    let record = json!({"id": asked["Hypha"]["quest"]});
                    json!({"Ok": {"Hypha": {"record": record}}}).to_string()
                };
                let _ = writing.write_all(format!("{said}\n").as_bytes()).await;
            });
        }
    });
    asks
}

/// How tern's end stands to skiff's.
#[derive(Clone, Copy)]
enum Tern {
    /// A worker a program of skiff's dialled that releases it, under
    /// the name a make of skiff's booked: the proof by which skiff
    /// takes what tern's node says of where a session runs.
    Booked,
    /// A worker whose name is its hello's word alone.
    OnlySaid,
    /// No worker of skiff's and no machine it made.
    NotMade,
}

/// Tern's ask `ask` for the quests that say `words`, `most` rows at
/// the most, with the words `runs` says of where its asker runs.
fn sought(ask: u64, words: &[&str], most: u64, runs: &Value) -> Frame {
    let mut said = json!({"ask": ask, "asked": {"words": words, "most": most}, "by": BY});
    for (word, value) in runs.as_object().expect("words of where it runs") {
        said[word] = value.clone();
    }
    serde_json::from_value(json!({"Chemosense": said})).expect("a chemosense's frame")
}

/// Where the asking session runs, as tern's node says it.
fn runs() -> Value {
    json!({"held": HELD, "session": SESSION})
}

/// Tern's ask `ask` for the record of [`OURS`], for the same session.
fn quest_asked(ask: u64) -> Frame {
    let said = json!({"ask": ask, "quest": OURS, "by": BY, "held": HELD, "session": SESSION});
    serde_json::from_value(json!({"Hypha": said})).expect("a quest's ask")
}

/// Skiff's link with tern: skiff keeps [`OURS`], and its node
/// answers as it was told to.
struct Home {
    asks: mpsc::UnboundedReceiver<Value>,
    lines: FarLines,
    writing: WriteHalf<DuplexStream>,
    _kept: tempfile::TempDir,
}

impl Home {
    /// Over a link with a worker skiff's make booked, whose node says
    /// yes of any hold and [`of_its_records`] to a chemosense.
    async fn linked() -> Self {
        let says = Says {
            reads: YES,
            chemosense: nodes_answer(&of_its_records()),
            waits: None,
        };
        Self::over(Tern::Booked, says, true).await
    }

    /// Over a link with tern as `tern` stands, skiff's node answering
    /// as `node`, tern's hello saying it reads a chemosense's answer
    /// only where `reads`.
    async fn over(tern: Tern, node: Says, reads: bool) -> Self {
        Self::standing(tern, node, reads, true).await
    }

    /// As [`Self::over`], skiff's link holding the places of its
    /// quests only where `places`.
    async fn standing(tern: Tern, node: Says, reads: bool, places: bool) -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let here = places_in(dir.path());
        std::fs::create_dir_all(here.quests.join(OURS)).expect("the quest made");
        std::fs::write(here.quests.join(OURS).join("README.md"), "# Ours\n")
            .expect("its README written");
        let starting = steering(dir.path());
        let asks = node_at(&starting.node, node);
        let (near, far) = tokio::io::duplex(1 << 17);
        let (reading, writing) = tokio::io::split(near);
        tokio::spawn(async move {
            let plain = connection(reading, writing);
            let ends = match tern {
                Tern::NotMade => plain,
                Tern::OnlySaid => Connection {
                    worker: true,
                    ..plain
                },
                Tern::Booked => Connection {
                    worker: true,
                    releases: true,
                    named: Some(Arc::new(OnceLock::from("tern".to_owned()))),
                    booked: Some("tern".to_owned()),
                    ..plain
                },
            };
            let (here, starting) = (places.then_some(here), Some(starting));
            run(Memory::default(), &realm("skiff"), ends, here, starting).await
        });
        let (far_reading, mut writing) = tokio::io::split(far);
        let mut opening = tern_opens_taking(true);
        let mut hello = serde_json::to_value(&opening[0]).expect("tern's hello");
        hello["Hello"]["chemosense"] = json!(reads);
        opening[0] = serde_json::from_value(hello).expect("a hello");
        says(&mut writing, &opening).await;
        Self {
            asks,
            lines: BufReader::new(far_reading).lines(),
            writing,
            _kept: dir,
        }
    }

    /// What skiff answers the ask `ask` that `frame` makes, and each
    /// ask its node heard by then.
    async fn answers(&mut self, ask: u64, frame: Frame) -> (Reply, Vec<Value>) {
        says(&mut self.writing, &[frame]).await;
        let answer = started_for(&mut self.lines, &[ask]).await.remove(&ask);
        let heard = std::iter::from_fn(|| self.asks.try_recv().ok()).collect();
        (answer.expect("the ask answered"), heard)
    }

    /// The next ask skiff's node hears.
    async fn node_hears(&mut self) -> Value {
        tokio::time::timeout(PATIENCE, self.asks.recv())
            .await
            .expect("skiff's node is asked in time")
            .expect("the node stands")
    }
}

/// The lines the log said since it held `before` of them of a
/// chemosense tern asked skiff.
fn said_since(before: usize) -> Vec<String> {
    crate::lines::said()[before..]
        .iter()
        .filter(|line| line.contains("tern asked skiff a chemosense"))
        .cloned()
        .collect()
}

// A cell on a worker machine lacks context its maker's records
// hold, and with no ask to cross a link finds the quest that holds it
// only by a file's copy. The words cross, the maker's node reads its
// own records, and rows come back. A worker whose maker sleeps asks
// the workers beside it, each of the one realm and proved to the
// other by its key: a session on one is answered by the other what
// its maker would answer it.
#[tokio::test]
async fn a_session_this_machines_book_started_is_answered_which_of_its_quests_say_the_words() {
    for mut home in [Home::linked().await, beside(YES).await] {
        let before = crate::lines::said().len();

        let asked = sought(1, &["night", "repack"], 5, &runs());
        let (answer, heard) = home.answers(1, asked).await;

        assert_eq!(
            answer,
            skiff_said(&of_its_records()),
            "the node's own answer, under the name the link knows skiff by"
        );
        assert_eq!(
            heard,
            [
                json!({"ReadsAsHere": {"machine": "tern", "held": HELD, "session": SESSION}}),
                json!({"Chemosense": {"words": ["night", "repack"], "most": 5}}),
            ],
            "the node is asked of the hold once, and then the ask its own socket takes"
        );
        let line = format!(
            "mycelium: tern asked skiff a chemosense of 2 words, for {BY:?}, which its node \
             answered, naming {OURS}"
        );
        assert_eq!(
            said_since(before),
            [line],
            "the log says who asked, how many words and which quests were named, and never a \
             word"
        );
    }
}

// Who asks is judged by what the link knows and what the ask says,
// never by what skiff holds: each is refused with the node unasked.
#[tokio::test]
async fn who_asks_a_chemosense_is_judged_before_this_machines_node_hears_of_it() {
    let node = || Says {
        reads: YES,
        chemosense: nodes_answer(&of_its_records()),
        waits: None,
    };
    let words = ["night", "repack"];
    let unheld = "skiff answers a chemosense for a session of tern's that its ask names, and \
                  this ask names none";
    let untaken = "skiff takes no word of tern's of the hold a session runs in over this link, \
                   so it answers it no chemosense";
    let not_made = "skiff answers tern a chemosense only over a link it proves, for a session \
                    the ask names: ask from a session its node holds";
    let longest = not_made.len() + 2 * 63 - "skiff".len() - "tern".len();
    assert!(
        longest < 240,
        "a refusal under 240 whatever the names: {longest}"
    );
    let many = "a chemosense asks 1 to 5 rows as `most`, and this one asks 6: ask again with \
                `most` from 1 to 5";
    for (tern, asked, refusal) in [
        (Tern::Booked, sought(1, &words, 5, &json!({})), unheld),
        (Tern::OnlySaid, sought(1, &words, 5, &runs()), untaken),
        (Tern::NotMade, sought(1, &words, 5, &runs()), not_made),
        (Tern::Booked, sought(1, &words, 6, &runs()), many),
    ] {
        let mut home = Home::over(tern, node(), true).await;
        let before = crate::lines::said().len();

        let answered = home.answers(1, asked).await;

        assert_eq!(answered, (Err(refusal.to_owned()), Vec::new()));
        // A refusal logged with no why can't be told from a fault
        // by whoever reads the log of the machine that refused.
        let logged = said_since(before).join("\n");
        assert!(
            logged.ends_with(&format!(", and was refused: {refusal}"))
                || logged.contains("whose session doesn't read as here ("),
            "the log says why it was refused: {logged}"
        );
    }
    let mut skiff = beside(YES).await;
    assert_eq!(
        skiff.answers(1, sought(1, &words, 5, &json!({}))).await,
        (Err(unheld.to_owned()), Vec::new()),
        "a worker beside it whose ask names no hold and no session proves none either"
    );
    let mut skiff = keyed(LASTING, YES).await;
    assert_eq!(
        skiff.answers(1, sought(1, &words, 5, &json!({}))).await,
        (Err(unheld.to_owned()), Vec::new()),
        "a machine its link proved alone whose ask names neither proves no session either"
    );
}

// A conversation a pi host runs is in no hold, so its node says the
// session it proved and no hold: the realm bounds what such a
// session finds as it does a held one's, at a worker's maker, at a
// worker beside it and at a machine its link proves alone.
#[tokio::test]
async fn a_session_said_with_no_hold_is_answered_a_chemosense_by_the_book_of_its_session() {
    for mut home in [
        Home::linked().await,
        beside(YES).await,
        keyed(LASTING, YES).await,
    ] {
        let asked = sought(1, &["night", "repack"], 5, &json!({"session": SESSION}));
        let (answer, heard) = home.answers(1, asked).await;

        assert_eq!(
            answer,
            skiff_said(&of_its_records()),
            "the node's own answer, for a session tern's node proved in no hold"
        );
        assert_eq!(
            heard.first(),
            Some(&json!({"ReadsAsHere": {"machine": "tern", "session": SESSION}})),
            "the node is asked of the session alone, on a line that bears no hold"
        );
    }
}

/// Skiff as a lasting machine, which tern, linked by its own key, is
/// no worker beside: an end skiff's link proves alone.
const LASTING: Stood = Stood {
    declares: Some(false),
    ..A_MADE
};

// A session at home or on a laptop lacks context a worker alone
// keeps, and a worker's session what a lasting machine keeps. Only
// machines of one realm link, and the realm bounds a read: an end a
// link proves alone is answered for a hold its ask names. Skiff gave
// it nothing, so no word shows a quest to be the realm's but the
// quest's own, and skiff's node is asked of those alone.
#[tokio::test]
async fn a_machine_its_link_proves_alone_is_answered_of_the_quests_that_name_this_realm() {
    let mut skiff = keyed(LASTING, YES).await;
    let before = crate::lines::said().len();

    let asked = sought(1, &["night", "repack"], 5, &runs());
    let (answer, heard) = skiff.answers(1, asked).await;

    assert_eq!(
        answer,
        skiff_said(&of_its_records()),
        "the node's own answer, under the name the link knows skiff by"
    );
    assert_eq!(
        heard,
        [
            json!({"ReadsAsHere": {"machine": "tern", "held": HELD, "session": SESSION}}),
            json!({"Chemosense": {"words": ["night", "repack"], "most": 5, "of_realm": true}}),
        ],
        "the node is asked of the hold, and then of the quests that name its realm alone"
    );
    let line = format!(
        "mycelium: tern asked skiff a chemosense of 2 words, for {BY:?}, which its node \
         answered, naming {OURS}"
    );
    assert_eq!(
        said_since(before),
        [line],
        "the log says it as any answered"
    );
}

// Which quests an end is answered of is skiff's to say by how that
// end stands, and no word of the ask's: a worker of skiff's whose
// frame says the key is asked for as any worker, and a machine
// proved alone whose frame says it false is held to the realm's.
#[tokio::test]
async fn what_a_frame_says_of_the_realm_changes_nothing_of_which_quests_its_end_is_answered() {
    let said = |of_realm: bool| {
        let asked = json!({"words": ["night"], "most": 5, "of_realm": of_realm});
        let frame = json!({"ask": 1, "asked": asked, "by": BY, "held": HELD, "session": SESSION});
        serde_json::from_value::<Frame>(json!({"Chemosense": frame}))
    };
    let (narrowed, widened) = (said(true), said(false));
    assert!(
        narrowed.is_ok() && widened.is_ok(),
        "a frame that says the key is one this end reads: {narrowed:?}, {widened:?}"
    );
    let plain = json!({"Chemosense": {"words": ["night"], "most": 5}});
    let bounded = json!({"Chemosense": {"words": ["night"], "most": 5, "of_realm": true}});

    let mut worker = Home::linked().await;
    let (_, of_a_worker) = worker.answers(1, narrowed.expect("a frame")).await;
    let mut proved = keyed(LASTING, YES).await;
    let (_, of_one_proved) = proved.answers(1, widened.expect("a frame")).await;

    assert_eq!(
        (of_a_worker.last(), of_one_proved.last()),
        (Some(&plain), Some(&bounded)),
        "a worker is asked for of every quest, an end proved alone of the realm's"
    );
}

#[tokio::test]
async fn a_hold_this_machines_book_doesnt_read_as_here_is_answered_no_chemosense() {
    let node = Says {
        reads: STRICT,
        chemosense: nodes_answer(&of_its_records()),
        waits: None,
    };
    let booked = Home::over(Tern::Booked, node, true).await;
    let proved = keyed(LASTING, STRICT).await;
    for mut home in [booked, beside(STRICT).await, proved] {
        let before = crate::lines::said().len();

        let asked = sought(1, &["night", "repack"], 5, &runs());
        let (answer, heard) = home.answers(1, asked).await;

        let refusal = "skiff answers a chemosense for a session of tern's as it would for the \
                       same session here, by the fence skiff's own book of starts wrote for \
                       its hold, and no hold of tern's in that book reads so: that hold was \
                       started strict";
        assert_eq!(answer, Err(refusal.to_owned()));
        assert_eq!(
            heard,
            [json!({"ReadsAsHere": {"machine": "tern", "held": HELD, "session": SESSION}})],
            "the node is asked of the hold, and no chemosense"
        );
        let line = format!(
            "mycelium: tern asked skiff a chemosense of 2 words, for {BY:?}, whose session \
             doesn't read as here (that hold was started strict), and was refused"
        );
        assert_eq!(said_since(before), [line]);
    }
}

/// Skiff's link with tern, a worker beside it that linked by a key
/// of its own and reads a chemosense's answer: skiff's node says
/// `reads` of any hold and [`of_its_records`] to a chemosense.
async fn beside(reads: &'static str) -> Home {
    keyed(A_MADE, reads).await
}

/// Skiff as `stood`, linked by tern as [`beside`] says.
async fn keyed(stood: Stood, reads: &'static str) -> Home {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("skiff");
    let here = quests_given_to_tern(&kept, &[OURS]);
    let mut opening = tern_opening(Some(declares(true)));
    let mut hello = serde_json::to_value(&opening[0]).expect("tern's hello");
    hello["Hello"]["chemosense"] = json!(true);
    opening[0] = serde_json::from_value(hello).expect("a hello");
    let (_, lines, writing, _) = skiff_linked_by_tern(&kept, here, stood, &opening).await;
    // Skiff's node answers as it is told to here, and tells of each
    // ask: it listens where the node that link was made with did.
    std::fs::remove_file(kept.join("node.sock")).expect("the first node's socket gone");
    let says = Says {
        reads,
        chemosense: nodes_answer(&of_its_records()),
        waits: None,
    };
    Home {
        asks: node_at(&kept.join("node.sock"), says),
        lines,
        writing,
        _kept: dir,
    }
}

// A chemosense reads none of this machine's marks, ledgers or
// READMEs: its node alone says what its records hold, so a link
// that holds no places of its quests answers one all the same.
#[tokio::test]
async fn a_link_that_holds_no_places_of_its_quests_answers_a_chemosense_through_its_node() {
    let node = Says {
        reads: YES,
        chemosense: nodes_answer(&of_its_records()),
        waits: None,
    };
    let mut home = Home::standing(Tern::Booked, node, true, false).await;

    let (answer, _) = home.answers(1, sought(1, &["night"], 5, &runs())).await;

    assert_eq!(answer, skiff_said(&of_its_records()));
}

// One session asking in a loop would otherwise hold both of the turns
// quests are answered in, and every quest tern asked meanwhile would
// be told to ask again. A second chemosense asked meanwhile, as two
// recalls a session makes at once are, waits for its turn: refused
// at once, its session would read this machine as silent.
#[tokio::test]
async fn one_chemosense_is_answered_at_a_time_and_a_quest_asked_meanwhile_has_its_turn() {
    let waits = Arc::new(tokio::sync::Semaphore::new(0));
    let node = Says {
        reads: YES,
        chemosense: nodes_answer(&of_its_records()),
        waits: Some(Arc::clone(&waits)),
    };
    let mut home = Home::over(Tern::Booked, node, true).await;
    let words = ["night", "repack"];
    says_to(&mut home, sought(1, &words, 5, &runs())).await;
    home.node_hears().await;
    assert_eq!(
        home.node_hears().await,
        json!({"Chemosense": {"words": words, "most": 5}}),
        "the first is with the node"
    );

    says_to(&mut home, sought(2, &words, 5, &runs())).await;
    says_to(&mut home, quest_asked(3)).await;
    let meanwhile = started_for(&mut home.lines, &[3]).await;

    assert!(
        matches!(meanwhile.get(&3), Some(Ok(Response::Hypha(_)))),
        "a quest asked meanwhile is answered: {meanwhile:?}"
    );
    assert_eq!(
        meanwhile.get(&2),
        None,
        "a second is answered nothing while the first is with the node: it waits"
    );
    let heard: Vec<Value> = std::iter::from_fn(|| home.asks.try_recv().ok()).collect();
    assert!(
        heard.iter().all(|asked| asked.get("Chemosense").is_none()),
        "and the node hears nothing of it yet: {heard:?}"
    );
    waits.add_permits(2);
    let both = started_for(&mut home.lines, &[1, 2]).await;
    assert_eq!(both.get(&1), Some(&skiff_said(&of_its_records())));
    assert_eq!(
        both.get(&2),
        Some(&skiff_said(&of_its_records())),
        "the second has its turn once the first's line is written"
    );
}

/// Says `frame` to skiff as tern, waiting on no answer.
async fn says_to(home: &mut Home, frame: Frame) {
    says(&mut home.writing, &[frame]).await;
}

// An end from before the ask can't read its answer, and a frame it
// can't read ends its link, with every ask and lend it carries.
#[tokio::test]
async fn an_end_that_never_said_it_reads_a_chemosenses_answer_is_answered_none() {
    let node = Says {
        reads: YES,
        chemosense: nodes_answer(&of_its_records()),
        waits: None,
    };
    let mut home = Home::over(Tern::Booked, node, false).await;

    says_to(&mut home, sought(1, &["night"], 5, &runs())).await;
    says(&mut home.writing, &[quest_asked(2)]).await;
    let answers = started_for(&mut home.lines, &[2]).await;

    assert_eq!(
        answers.keys().collect::<Vec<_>>(),
        [&2],
        "the quest asked after it is answered, and the chemosense never"
    );
    let heard: Vec<Value> = std::iter::from_fn(|| home.asks.try_recv().ok()).collect();
    assert!(
        heard.iter().all(|asked| asked.get("Chemosense").is_none()),
        "and the node hears no chemosense: {heard:?}"
    );
}

// The other end reads the answer as one line, so one past what a
// link writes is refused whole and never cut.
#[tokio::test]
async fn a_nodes_answer_past_what_a_link_writes_is_refused_whole() {
    let mut long = of_its_records();
    long["rows"][0]["passage"] = json!("night ".repeat(8 * 1024));
    let node = Says {
        reads: YES,
        chemosense: nodes_answer(&long),
        waits: None,
    };
    let mut home = Home::over(Tern::Booked, node, true).await;

    let (answer, _) = home.answers(1, sought(1, &["night"], 5, &runs())).await;

    let refusal = "skiff's answer to the chemosense is past what a link answers in one line";
    assert_eq!(answer, Err(refusal.to_owned()));
}

// The other end chooses how often it asks, and each ask costs the
// node a reading of its records.
#[tokio::test]
async fn a_link_hands_its_node_thirty_chemosenses_a_minute_and_refuses_one_more() {
    let mut home = Home::linked().await;
    for ask in 1..=30 {
        let (answer, _) = home.answers(ask, sought(ask, &["night"], 5, &runs())).await;
        assert!(answer.is_ok(), "ask {ask} is answered: {answer:?}");
    }

    let (one_more, heard) = home.answers(31, sought(31, &["night"], 5, &runs())).await;

    let refusal = one_more.expect_err("one more is refused");
    let opens = "skiff answers tern 30 chemosenses a minute, and this is one more; ask again in ";
    assert!(
        refusal.starts_with(opens) && refusal.ends_with(" s"),
        "refused: {refusal}"
    );
    assert_eq!(
        heard,
        Vec::<Value>::new(),
        "and the node hears nothing of it"
    );
}
