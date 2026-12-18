//! A lane a worker sprouts on the machine that dialled it.
//!
//! A worker is asked and asks nothing back, so a session on one could
//! begin a lane on every machine but the one whose node reached it. A
//! cell begins a cell wherever it runs: the end that dialled a worker
//! hands its node the lane that worker sprouts, said proven, so the
//! node books it as relayed from the worker, and takes that worker's
//! end of it for the cell that sprouted it. Every other start and end
//! a worker asks stays refused, the start in words that name the one
//! this machine takes.

use super::*;
use makers::{ONLY_A_SPROUT, a_sprout};

/// Tern heard as a worker skiff's node dialled, asked no carry, skiff
/// answering no gates.
const DIALLED: Back<'static> = Back {
    carry: None,
    ..Back::ASKED
};

/// What skiff answers the end of h-1 that tern, a worker skiff's
/// node dialled, asks for `by`, and the starter's end skiff's node is
/// asked, if any.
async fn an_end_its_worker_asks(by: hold::end::Asker) -> (Reply, Option<crate::wire::Request>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("node.sock");
    let (_node, mut heard) = keeping_node(&socket);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let starting = Starting {
        asking: None,
        ..dialled_starting(dir.path(), socket)
    };
    let skiff_end = tokio::spawn(async move {
        let end = Connection {
            worker: true,
            releases: true,
            named: Some(Arc::new(OnceLock::from("tern".to_owned()))),
            ..connection(reading, writing)
        };
        let (store, starting) = (Memory::default(), Some(starting));
        run(store, &realm("skiff"), end, None, starting).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let asked = Frame::End {
        ask: 1,
        held: "h-1".to_owned(),
        by,
    };
    says(
        &mut far_writing,
        &[Frame::Hello(realm("tern").hello()), asked],
    )
    .await;
    let mut lines = BufReader::new(far_reading).lines();
    let reply = started_for(&mut lines, &[1]).await.remove(&1);
    skiff_end.abort();
    // The end asks its node what this machine is too, which isn't
    // what this is about.
    let ended = std::iter::from_fn(|| heard.try_recv().ok())
        .filter(|request| matches!(request, crate::wire::Request::EndStart(_)))
        .last();
    (reply.expect("skiff answers the end"), ended)
}

// A session on a worker sprouts a lane on the machine whose node
// dialled that worker: its end hands the start to this machine's
// node, relayed from the worker and said proven, so the node books
// it and the worker can end it. So too where this end answers that
// worker's gates, which judge a gate's start and no sprout's.
#[tokio::test]
async fn a_lane_a_dialled_worker_sprouts_is_handed_to_this_machines_node_said_proven() {
    let gated = Back {
        gates: Some("tern\n"),
        ..DIALLED
    };
    for (what, back) in [("answering no gates", DIALLED), ("answering gates", gated)] {
        let (reply, handed) = start_asked_back(back, a_sprout()).await;

        assert!(
            matches!(reply, Ok(Response::Started(_))),
            "{what}: tern is answered what skiff's node began: {reply:?}"
        );
        let [(from, start, proven)] = handed.as_slice() else {
            panic!("{what}: skiff's node is handed the one start: {handed:?}");
        };
        assert_eq!(from, "tern", "{what}: said relayed from the worker");
        assert!(
            *proven,
            "{what}: said proven, so the node books it as tern's"
        );
        assert_eq!(
            start.command,
            a_sprout().command,
            "{what}: the sprout's own command, word for word"
        );
        assert!(start.strict, "{what}: begun strictly, as it was asked");
    }
}

// Only a sprout with no repository is taken of a worker: one that
// names a zone, for which a tree would be cut, or no folder of a
// sprout's own, or that isn't strict, declares no fence or the
// agent fence, which may open here what a worker's doesn't, marks a
// carry, or whose command is more or other than a sprout's, is
// refused whole, in words that name the start this machine takes,
// and its node is handed nothing.
#[tokio::test]
async fn a_workers_start_that_is_no_sprout_with_no_repository_is_refused_naming_one() {
    use crate::placement::FenceKind;
    let mut unfenced = a_sprout();
    unfenced.work.fence = None;
    let mut loosely = a_sprout();
    if let Some(fence) = loosely.work.fence.as_mut() {
        fence.kind = FenceKind::Fence;
    }
    let mut longer = a_sprout();
    longer.command.push("more".to_owned());
    let own = a_sprout().folder.expect("a folder of its own");
    let cases = [
        (
            "one that names a zone",
            Start {
                zone: Some("mycelium".into()),
                ..a_sprout()
            },
        ),
        (
            "one that names no folder",
            Start {
                folder: None,
                ..a_sprout()
            },
        ),
        (
            "one in a folder that is no sprout's own",
            Start {
                folder: Some("work".into()),
                ..a_sprout()
            },
        ),
        (
            "one in a folder below a sprout's own",
            Start {
                folder: Some(own.join("deeper")),
                ..a_sprout()
            },
        ),
        (
            "one that isn't strict",
            Start {
                strict: false,
                ..a_sprout()
            },
        ),
        ("one that declares no fence", unfenced),
        ("one that declares the agent fence", loosely),
        (
            "one that marks a carry",
            Start {
                carries: true,
                ..a_sprout()
            },
        ),
        ("one whose command says more", longer),
        (
            "one whose command is pi alone",
            Start {
                command: vec!["pi".to_owned()],
                ..a_sprout()
            },
        ),
    ];
    for (what, start) in cases {
        let (reply, handed) = start_asked_back(DIALLED, start).await;

        assert_eq!(
            reply,
            Err(ONLY_A_SPROUT.to_owned()),
            "{what} is refused, in words that name the start skiff takes"
        );
        assert!(
            handed.is_empty(),
            "{what}: skiff's node is handed nothing: {handed:?}"
        );
    }
}

// The cell that sprouted a lane ends it: the worker's end of that
// start, asked for its starter, goes to this machine's node as from
// that worker, and the node ends only what its book says the worker
// began here.
#[tokio::test]
async fn a_dialled_worker_asks_the_end_of_a_start_for_its_starter_of_this_machines_node() {
    let by = hold::end::Asker::Starter("OSPREY".to_owned());

    let (reply, ended) = an_end_its_worker_asks(by).await;

    assert_eq!(
        reply,
        Err("it starts nothing".to_owned()),
        "tern is answered what skiff's node says"
    );
    assert_eq!(
        ended,
        Some(crate::wire::Request::EndStart(crate::wire::EndStartAsked {
            held: "h-1".to_owned(),
            from: "tern".to_owned(),
            cell: "OSPREY".to_owned(),
        })),
        "skiff's node is asked the starter's end, as from tern"
    );
}
