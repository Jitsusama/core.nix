//! What the link's tests make over and over, kept once: its own
//! tests and those of the files beside it write a case over these.

use super::*;
use crate::placement::Work;

/// A start that says nothing: no need, folder, command or word of
/// its own. A case of the link's writes over it only what it is
/// about (`..bare_start()`), so a word a start gains is said here once.
pub(in crate::link) fn bare_start() -> Start {
    let work = Work {
        needs: Vec::new(),
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    };
    Start::bare(work, Vec::new())
}

/// What skiff answers a worker its node dialled that asks a start
/// it takes none of, which names the one start of a worker's it takes.
pub(in crate::link) const ONLY_A_SPROUT: &str =
    "skiff starts only a sprout with no repository for a worker";

/// A mission of the one shape a node keeps, as a session says what
/// it is for and what ends it.
pub(in crate::link) fn mission() -> Value {
    json!({
        "purpose": "Keep the far shore's lights lit",
        "end": {"when": "the last of them is lit"},
        "by": "cell", "at": "2026-01-02T03:04:05.678Z", "changes": 2,
    })
}

/// The start of a lane a session on tern sprouts on skiff with no
/// repository, as tern's node sends it: a sprout's own command,
/// declaring the strict fence, begun strictly in a folder of the
/// sprout's own.
pub(in crate::link) fn a_sprout() -> Start {
    use crate::placement::{DeclaredFence, FenceFrom, FenceKind};
    let fence = DeclaredFence {
        kind: FenceKind::Strict,
        from: FenceFrom::Spawn,
    };
    Start {
        work: Work {
            fence: Some(fence),
            ..bare_start().work
        },
        folder: Some(crate::sprout::own_folder(&crate::sprout::sprout_id())),
        strict: true,
        command: crate::sprout::command("hello", None),
        ..bare_start()
    }
}

/// How kestrel's end starts on a link skiff dialled, apart from
/// kestrel's node on `node`, as SSH starts it.
pub(in crate::link) fn dialled_starting(dir: &std::path::Path, node: PathBuf) -> Starting {
    Starting {
        guarded: Guarded::of(&[]).into(),
        node,
        held: dir.join("held"),
        asking: Some(Asking::Dialled),
        steers: dir.join("steer"),
        parked: dir.join("parked"),
        health: None,
        sources: None,
        measure: None,
        lender: None,
        gates: None,
        relays: false,
        shown: None,
    }
}

/// The end of a link `machine` runs apart from any home, started
/// as `starting` says, once the other end has greeted it with
/// `hello`: what that end reads of it, and where it writes to it.
pub(in crate::link) async fn greeted(
    machine: &str,
    starting: Starting,
    hello: Hello,
) -> (FarLines, WriteHalf<DuplexStream>) {
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let own = realm(machine);
    tokio::spawn(async move {
        let end = connection(reading, writing);
        run(Memory::default(), &own, end, None, Some(starting)).await
    });
    let (far_reading, mut far) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(Vec::new()),
    };
    says(&mut far, &[Frame::Hello(hello), have]).await;
    (BufReader::new(far_reading).lines(), far)
}

/// Lays the record that tern made the machine kept in `kept`, as
/// a machine's making does.
pub(in crate::link) fn made_by_tern(kept: &std::path::Path) {
    let state = places_in(kept).state;
    std::fs::create_dir_all(&state).expect("its state");
    std::fs::write(state.join("made-by"), "tern").expect("its maker kept");
}

/// Says a line of skiff's own session to a name nobody answers to
/// and hears it cross `lines`. A link's first catch-up lists the
/// lines its store holds away from the link's loop, and a line said
/// while that listing is out may be sent by it: then a presence the
/// case says next can reach the loop ahead of a line the case said
/// before it, which goes at once and is never held back. Of 200
/// links whose listing was held so, 10 lost a line let go that way,
/// and none did once a first line was heard. So a case that says a
/// line to be held back says it after this: the catch-up is over
/// by then, and the loop alone judges what is said from there.
async fn first_line_heard(skiff: &Memory, lines: &mut FarLines) {
    let first = recent(0, "16V6F4", 9);
    said(skiff, &first, "@CIJMZQ");
    heard_until(lines, |frame| message_of(frame, &first)).await;
}

/// A skiff that knows osprey, linked to kestrel
/// ([`skiff_knowing_osprey`]), once a first line is heard over the
/// link ([`first_line_heard`]): the rig of a case that says a line
/// from before the link's reach and then a line within it, and takes
/// the second crossing to mean the link's loop judged the first. The
/// link's first catch-up lists from its reach, so where it lists
/// after both are said it sends the second and never reads the
/// first, which the loop then judges only if the link outlives the
/// case's wait. Beside 24 loops of the link's other cases, one such
/// case failed 60 runs of 4,000 so, and none of 100 run alone.
pub(super) async fn skiff_caught_up() -> SkiffLinked {
    let (skiff, skiff_end, far_writing, mut lines) = skiff_knowing_osprey().await;
    first_line_heard(&skiff, &mut lines).await;
    (skiff, skiff_end, far_writing, lines)
}

/// Skiff's end of a link with `far` and that end's reading and
/// writing, nothing said over it yet: over a pipe `wide` bytes wide
/// and a connection as `shaped` makes it, reached as a worker where
/// `far` is one, and let in by a key that proves `far` where it is
/// proved. Each rig that links skiff says its own opening over it.
pub(super) fn skiffs_end(
    skiff: &Memory,
    (kept, costs): (&std::path::Path, bool),
    far: Far,
    (wide, shaped): (usize, fn(Connection) -> Connection),
) -> SkiffsLink {
    let (near, pipe) = tokio::io::duplex(wide);
    let as_reached = move |connection| Connection {
        worker: far.reached_as_a_worker,
        ..shaped(connection)
    };
    let shares = (places_in(kept), as_reached);
    let end = if far.proved {
        let by = Proven {
            by: member("skiff"),
            far: far.machine.to_owned(),
        };
        end_admitting((skiff, by), near, (kept, costs), shares)
    } else {
        end_shaped((skiff, "skiff"), near, (kept, costs), shares)
    };
    let (reading, writing) = tokio::io::split(pipe);
    (end, BufReader::new(reading).lines(), writing)
}

/// Holds two asks refused alike to what refusing them leaves: each
/// answered `why`, skiff's node asked nothing, and what skiff's log
/// has said of `why` since it held `before` lines, which is returned.
pub(in crate::link) fn refused_alike(
    answers: &[Value],
    node_asked: &[Value],
    before: usize,
    why: &str,
) -> Vec<String> {
    let refused = json!({"Err": why});
    assert_eq!(
        answers,
        &[refused.clone(), refused][..],
        "each is refused: {why}"
    );
    assert!(
        node_asked.is_empty(),
        "and its node is asked nothing: {node_asked:?}"
    );
    let said = crate::lines::said().into_iter().skip(before);
    said.filter(|line| line.contains(why)).collect()
}

/// What skiff's end says to its node as it asks to carry what the
/// node asks of tern, whose link a key a hand pinned proved and
/// which says `opening` as it connects: started with the word that
/// tern keeps copies of the hyphae shared with it where `keeps`.
pub(in crate::link) async fn carry_said(keeps: bool, opening: &[Frame]) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("worker");
    std::fs::create_dir_all(&kept).expect("its folder");
    let declared = serde_json::to_vec(&declares(true)).expect("a declaration");
    std::fs::write(kept.join("declared.json"), declared).expect("what it declares");
    let starting = Starting {
        asking: Some(Asking::Dialled),
        ..steering(&kept)
    };
    let mut asks = standing_node(&starting.node);
    let shares = places_in(&kept);
    std::fs::create_dir_all(&shares.state).expect("its state");
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let _end = tokio::spawn(async move {
        let end = connection(reading, writing);
        let (store, shares, starting) = (Memory::default(), Some(shares), Some(starting));
        let proven = Proven {
            by: member("skiff"),
            far: "tern".to_owned(),
        };
        if keeps {
            let keeping = membership::KeepsCopies(proven);
            run(store, &keeping, end, shares, starting).await
        } else {
            run(store, &proven, end, shares, starting).await
        }
    });
    let (_far_reading, mut far_writing) = tokio::io::split(far_end);
    says(&mut far_writing, opening).await;
    loop {
        let asked = tokio::time::timeout(Duration::from_secs(30), asks.recv()).await;
        let asked = asked.expect("its node is asked in time");
        let asked = asked.expect("the node hears on");
        if asked.get("Carry").is_some() {
            return asked;
        }
    }
}

/// Waits until no link reaches tern through `asks`.
pub(in crate::link) async fn tern_unreached(asks: &starts::Asks) {
    tokio::time::timeout(PATIENCE, async {
        while asks.there("tern").is_some() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the link to tern ends");
}

/// A presence of `session` as `machine` said it, living and in
/// reach, or this machine's own where it names none.
pub(in crate::link) fn presence(session: &str, machine: Option<&str>) -> store::Presence {
    store::Presence {
        session: session.to_owned(),
        body: Arc::new(json!({ "session": session })),
        elsewhere: machine.map(str::to_owned),
        lives: true,
        unreachable_since: None,
    }
}
