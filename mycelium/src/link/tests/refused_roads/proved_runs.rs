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
enum Linked {
    /// kestrel dialled skiff, let in by a key pinned to its name.
    ByKey,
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
}

/// What skiff answers a run kestrel asks it over a link as `linked`
/// says, which is why it failed, and each run skiff's node was
/// handed, which that node refuses. The run says of itself that a
/// link proved it and that skiff's maker asks, as a far end may.
async fn run_asked_by_kestrel(linked: Linked) -> (String, Vec<Run>) {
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
            Linked::ByAProgram => pinned_over_a_way(end),
            Linked::ByAPlace => Connection {
                way: Some("lend kestrel".to_owned()),
                ..dialled_by_a_line(end)
            },
            Linked::ByAWaysLine => Connection {
                lined: Some(dial::Lined::unnamed_of_ways()),
                ..dialled_by_a_line(end)
            },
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
    let said = json!({"work": {}, "command": ["true"], "made": true, "proven": true});
    let asked = Frame::Run {
        ask: 1,
        run: serde_json::from_value(said).expect("a run"),
    };
    let opening = [Frame::Hello(realm("kestrel").hello()), have, asked];
    says(&mut far_writing, &opening).await;
    let failed = |frame: &Frame| {
        matches!(
            frame,
            Frame::Ran {
                ran: Ran::Failed(_),
                ..
            }
        )
    };
    let mut heard = heard_until(&mut lines, failed).await;
    let Some(Frame::Ran {
        ran: Ran::Failed(why),
        ..
    }) = heard.pop()
    else {
        panic!("{linked:?}: heard_until ends on the run's failing");
    };
    // A run handed on fails only once the node answered it, so all
    // the node was asked is heard by now.
    let handed = std::iter::from_fn(|| handed.try_recv().ok())
        .filter_map(|request| match request {
            crate::wire::Request::Run(run) => Some(run),
            _ => None,
        })
        .collect();
    (why, handed)
}

/// Of each run of `handed`: the machine it is said to come from, who
/// it is said to be asked by, and whether it is marked as one a
/// link's end proved or as its maker's.
fn as_handed(handed: &[Run]) -> Vec<(Option<&str>, Option<By>, bool, bool)> {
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
