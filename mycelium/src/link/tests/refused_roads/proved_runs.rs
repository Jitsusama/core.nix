//! A run one of the person's machines asks another: which links
//! prove who asks, so that the end hands the run to its node, and
//! what its refusal over any other says would prove one.
//!
//! Of two machines only one dials, so an end that took a run only
//! over a link a key let in left the machine that dialled running
//! nothing for the other, which ran for it.

use super::*;

/// How kestrel, a machine of the person's as skiff is, is linked to
/// skiff as it asks skiff a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Linked {
    /// kestrel dialled skiff, let in by a key pinned to its name.
    ByKey,
    /// skiff dialled it by a line of its SSH file that a hand wrote,
    /// which its file names nothing for.
    ByAHandsLine,
    /// As `ByAHandsLine`, its file naming that line's machine kestrel.
    ByALineNamed,
    /// As `ByAHandsLine`, its file naming that line's machine osprey.
    ByALineNamedAnother,
    /// kestrel dialled skiff, and no key pinned to its name let it in.
    Unkeyed,
    /// skiff dialled it by a provider's program, at a place that
    /// isn't named kestrel.
    ByAProgram,
    /// skiff dialled it by a provider's program, at the place named
    /// kestrel.
    ByAPlace,
    /// skiff dialled it by a line of the file written from the ways
    /// it holds, which names nothing for that line.
    ByAWaysLine,
    /// skiff dialled it over SSH by a word of its own start, over no
    /// line of a file, and that word is the name kestrel.
    ByItsName,
    /// As `ByItsName`, that word being the name osprey.
    ByAnothersName,
    /// As `ByItsName`, by the dial held to a file of keys, whose far
    /// end is the machine that keeps copies.
    ByItsNameHeldToKeys,
}

/// What skiff answers a run kestrel asks it over a link as `linked`
/// says, which is why it failed, and each run skiff's node was
/// handed, which that node refuses. The run says of itself that a
/// link proved it and that skiff's maker asks, as a far end may.
async fn run_asked_by_kestrel(linked: Linked) -> (String, Vec<Run>) {
    let said = json!({"work": {}, "command": ["true"], "made": true, "proven": true});
    let (why, handed, _) = run_kestrel_says(linked, said).await;
    (why, handed)
}

/// As [`run_asked_by_kestrel`], of the run kestrel says as `said`,
/// with what skiff's end said of that run as it went, ahead of why
/// it failed.
pub(super) async fn run_kestrel_says(linked: Linked, said: Value) -> (String, Vec<Run>, Vec<Ran>) {
    let asked = Frame::Run {
        ask: 1,
        run: serde_json::from_value(said).expect("a run"),
    };
    let asked = format!("{}\n", serde_json::to_string(&asked).expect("a frame"));
    let failed = |frame: &Frame| {
        matches!(
            frame,
            Frame::Ran {
                ran: Ran::Failed(_),
                ..
            }
        )
    };
    let (mut heard, handed) = kestrel_asks(linked, &asked, failed).await;
    let Some(Frame::Ran {
        ran: Ran::Failed(why),
        ..
    }) = heard.pop()
    else {
        panic!("{linked:?}: heard_until ends on the run's failing");
    };
    let handed = handed
        .into_iter()
        .filter_map(|request| match request {
            crate::wire::Request::Run(run) => Some(run),
            _ => None,
        })
        .collect();
    let went = heard
        .into_iter()
        .filter_map(|frame| match frame {
            Frame::Ran { ran, .. } => Some(ran),
            _ => None,
        })
        .collect();
    (why, handed, went)
}

/// What skiff's end says to kestrel, linked as `linked` says, once
/// kestrel has said `asked`, a frame's line, behind its hello: each
/// frame until one `ends` is true of, that one last. And each ask
/// skiff's node was handed, which that node refuses.
pub(super) async fn kestrel_asks(
    linked: Linked,
    asked: &str,
    ends: impl Fn(&Frame) -> bool,
) -> (Vec<Frame>, Vec<crate::wire::Request>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let starting = steering(dir.path());
    let (_node, mut handed) = keeping_node(&starting.node);
    let shares = places_in(dir.path());
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let _end = tokio::spawn(async move {
        let end = connection(reading, writing);
        let end = match linked {
            Linked::ByKey | Linked::Unkeyed => end,
            Linked::ByAHandsLine => dialled_by_a_line(end),
            Linked::ByALineNamed | Linked::ByALineNamedAnother => {
                let named = if linked == Linked::ByALineNamed {
                    "kestrel"
                } else {
                    "osprey"
                };
                Connection {
                    lined: Some(dial::Lined::held(named.to_owned())),
                    ..dialled_by_a_line(end)
                }
            }
            Linked::ByAProgram => pinned_over_a_way(end),
            Linked::ByAPlace => Connection {
                way: Some("lend kestrel".to_owned()),
                ..dialled_by_a_line(end)
            },
            Linked::ByAWaysLine => Connection {
                lined: Some(dial::Lined::unnamed_of_ways()),
                ..dialled_by_a_line(end)
            },
            Linked::ByItsName | Linked::ByAnothersName | Linked::ByItsNameHeldToKeys => {
                let word = if linked == Linked::ByAnothersName {
                    "osprey"
                } else {
                    "kestrel"
                };
                let held = linked == Linked::ByItsNameHeldToKeys;
                let keeps_copies = held.then(|| dial::Held {
                    keys: PathBuf::from("/keys/known"),
                    name: "kestrel".to_owned(),
                });
                Connection {
                    reached: Some(word.to_owned()),
                    worker: held,
                    keeps_copies,
                    ..end
                }
            }
        };
        let (store, shares, starting) = (Memory::default(), Some(shares), Some(starting));
        if linked == Linked::ByKey {
            let by_key = keyed(member("skiff"), "kestrel");
            run(store, &by_key, end, shares, starting).await
        } else {
            run(store, &member("skiff"), end, shares, starting).await
        }
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut lines = BufReader::new(far_reading).lines();
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    let opening = [Frame::Hello(realm("kestrel").hello()), have];
    says(&mut far_writing, &opening).await;
    (far_writing.write_all(asked.as_bytes()).await).expect("kestrel asks");
    let heard = heard_until(&mut lines, ends).await;
    // An ask handed on is answered only once the node answered it,
    // so all the node was asked is heard by now.
    let handed = std::iter::from_fn(|| handed.try_recv().ok()).collect();
    (heard, handed)
}

/// What skiff says ahead of how a run it refuses for want of proof
/// is asked so that it is taken.
pub(super) const ONLY: &str = "skiff runs only what is asked over a link that proved who asks, \
                               by a key pinned to its name or by skiff's own dial of a line of \
                               its SSH file, which this one didn't: ";

/// Of each run of `handed`: the machine it is said to come from, who
/// it is said to be asked by, and whether it is marked as one a
/// link's end proved or as its maker's.
pub(super) fn as_handed(handed: &[Run]) -> Vec<(Option<&str>, Option<By>, bool, bool)> {
    handed
        .iter()
        .map(|run| (run.from.as_deref(), run.by, run.proven, run.made))
        .collect()
}

// What stood before a link this node dialled could prove who asks a
// run (KP0L6A 7d8a55e4, 16 December 2026), and stands after: a run
// asked over a link a key proved goes to this machine's node, as the
// other machine's and marked by nothing; and over a link that proved
// nothing its node is asked nothing.
#[tokio::test]
async fn a_run_goes_to_the_node_over_a_link_a_key_proved_and_over_none_that_proved_nothing() {
    let (why, handed) = run_asked_by_kestrel(Linked::ByKey).await;
    assert_eq!(
        as_handed(&handed),
        [(Some("kestrel"), Some(By::Agent(Kind::Strict)), false, false)],
        "its node is handed the run as kestrel's, a strictly fenced agent's where it says \
         nobody asks, and marked neither proven nor its maker's, whatever it said"
    );
    assert_eq!(why, HANDED, "and what its node answers goes back");
    for linked in [
        Linked::Unkeyed,
        Linked::ByAProgram,
        Linked::ByAPlace,
        Linked::ByAWaysLine,
    ] {
        let (why, handed) = run_asked_by_kestrel(linked).await;
        assert!(
            handed.is_empty(),
            "{linked:?}: its node is asked nothing, and the run fails ({why}): {handed:?}"
        );
    }
}

// Of two machines only one dials, and a run was handed on only
// where a key proved who asked: so one of the person's two machines
// refused the other's run seconds after its own run there was taken,
// since it was the one that had dialled (16 December 2026). A line
// of this node's own SSH file proves the machine it reaches as a key
// coming in does, so a run asked over it goes to the node too: also
// where its file names the line another machine, since a hand's line
// holds its far end to the place written and the name first said.
#[tokio::test]
async fn a_run_asked_of_the_machine_that_dialled_by_a_line_of_its_ssh_file_goes_to_its_node() {
    let lines = [
        Linked::ByAHandsLine,
        Linked::ByALineNamed,
        Linked::ByALineNamedAnother,
    ];
    for linked in lines {
        let (why, handed) = run_asked_by_kestrel(linked).await;
        assert_eq!(
            as_handed(&handed),
            [(Some("kestrel"), Some(By::Agent(Kind::Strict)), false, false)],
            "{linked:?}: its node is handed the run as kestrel's, as over a link a key proved"
        );
        assert_eq!(
            why, HANDED,
            "{linked:?}: and what its node answers goes back"
        );
    }
}

// The refusal said only that a key proved nothing, which no asker
// could act on from a machine that never dials. It says both things
// that prove a link, and ends on a way: how the run is asked so that
// it is taken, or what a ways-written line's far end waits on.
#[tokio::test]
async fn a_run_refused_for_want_of_proof_says_what_proves_a_link_and_ends_on_a_way() {
    let linked_so = format!("{ONLY}ask from a machine linked so");
    for linked in [Linked::Unkeyed, Linked::ByAProgram, Linked::ByAPlace] {
        let (why, _) = run_asked_by_kestrel(linked).await;
        assert_eq!(
            why, linked_so,
            "{linked:?}: what proves a link, then how the run is asked so that it is taken"
        );
    }
    let (why, _) = run_asked_by_kestrel(Linked::ByAWaysLine).await;
    assert_eq!(
        why,
        format!(
            "{ONLY}skiff dialled kestrel by a line of the file written from the ways it holds, \
             whose place alone proves nothing: over this link nothing proves it while it \
             stands, since it opened with no name for that line that a way skiff keeps could \
             bear out"
        ),
        "a ways-written line's far end is told what it waits on, in the words every refusal \
         of such an end carries"
    );
}
