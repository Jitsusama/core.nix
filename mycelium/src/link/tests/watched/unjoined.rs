//! A held session no terminal is joined to, as its machine's end
//! tells it to an end that is no worker: nobody shows it, so what
//! it says for a viewer to draw waits out the minute, and all else
//! it says keeps the pace. Its holder's count is what says so, read
//! by the end that tells it and by no frame of the other end's.
//!
//! Kestrel is the machine that tells here. It holds `0e50`, and
//! skiff is a machine that linked it and is no worker of its own.
//! Each case moves what `0e50` says once a pace has gone by since
//! it last went, then starts a session on kestrel whose name sorts
//! after it: a pass tells its sessions in the order of their names,
//! so whatever was due of `0e50` is kept by skiff by the time that
//! one is.

use super::*;

/// The hold kestrel keeps `0e50` in.
const HOLD: &str = "5e551011";

/// Kestrel linked with skiff, and what keeps the link standing.
struct Linked {
    /// Kestrel's store, which holds `0e50`.
    kestrel: Memory,
    /// Skiff's store, which keeps what kestrel's end tells.
    skiff: Memory,
    /// The record of the hold `0e50` is kept in.
    record: PathBuf,
    /// The two ends, the node kestrel's end asks, and its folder.
    _kept: (
        [tokio::task::JoinHandle<io::Result<()>>; 2],
        watch::Sender<Naming>,
        tempfile::TempDir,
    ),
}

/// What `0e50` says at its `step`, beside `more`, a field and what
/// it says under it: its holder's process, which is how kestrel's
/// end finds its hold.
pub(super) fn saying(step: &str, more: Option<(&str, Value)>) -> Value {
    let mut body = json!({"session": "0e50", "owner": {"pid": 4242}, "step": step});
    if let Some((field, said)) = more {
        body[field] = said;
    }
    body
}

/// Kestrel before its end runs: its store, the record of the hold
/// `0e50` is kept in, how its end starts, and its node and folder.
pub(super) struct Holding {
    /// Kestrel's store, which holds `0e50`.
    pub kestrel: Memory,
    /// The record of the hold `0e50` is kept in.
    pub record: PathBuf,
    /// How kestrel's end starts, on a link the other end dialled.
    pub starting: Starting,
    /// The node kestrel's end asks, and its folder.
    pub kept: (watch::Sender<Naming>, tempfile::TempDir),
}

/// Kestrel holding `0e50`, which says `first`, in a hold that
/// counts `joined` terminals, or that says no count as a holder
/// from before the count does.
pub(super) fn holding(first: Value, joined: Option<u32>) -> Holding {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (naming, named_as) = watch::channel(Naming::Nobody);
    let (holding, _held) = mpsc::unbounded_channel();
    naming_node(&node, named_as, holding);
    let held = dir.path().join("held");
    std::fs::create_dir(&held).expect("the held folder");
    let holds = hold::Held {
        id: HOLD.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.path().to_owned(),
        holder: std::process::id(),
        pid: 4242,
        parked: false,
        since: "2026-11-22T06:00:00Z".to_owned(),
        joined,
        unjoined_since: joined
            .filter(|joined| *joined == 0)
            .map(|_| "2026-12-09T03:30:00Z".to_owned()),
        windows: Vec::new(),
    };
    let record = held.join(format!("{HOLD}.json"));
    std::fs::write(&record, serde_json::to_vec(&holds).expect("a record")).expect("the hold");
    std::fs::write(held.join(format!("{HOLD}.sock")), "").expect("its socket stands");
    let kestrel = Memory::default();
    kestrel.start_here("0e50", first, true);
    let starting = Starting {
        asking: None,
        ..dialled_starting(dir.path(), node)
    };
    Holding {
        kestrel,
        record,
        starting,
        kept: (naming, dir),
    }
}

/// Runs kestrel's end of a link over `far`, telling what `kestrel`
/// holds and starting as `starting` says.
pub(super) fn tells(
    kestrel: &Memory,
    starting: Starting,
    far: DuplexStream,
) -> tokio::task::JoinHandle<io::Result<()>> {
    let (reading, writing) = tokio::io::split(far);
    let telling = kestrel.clone();
    tokio::spawn(async move {
        let kestrel = realm("kestrel");
        run(
            telling,
            &kestrel,
            connection(reading, writing),
            None,
            Some(starting),
        )
        .await
        .map(|_| ())
    })
}

/// Kestrel linked with skiff, kestrel [`holding`] `0e50`. It ends
/// once skiff keeps `0e50`, and a pace after that, so a move of
/// what a far end reads of it is held back no longer.
async fn kestrel_holding(first: Value, joined: Option<u32>) -> Linked {
    let held = holding(first, joined);
    let skiff = Memory::default();
    let (near, far) = tokio::io::duplex(1 << 16);
    let near = end(&skiff, "skiff", near);
    let far = tells(&held.kestrel, held.starting, far);
    until(&skiff, |store| standing(store, "0e50")).await;
    tokio::time::advance(paced::PACE).await;
    Linked {
        kestrel: held.kestrel,
        skiff,
        record: held.record,
        _kept: ([near, far], held.kept.0, held.kept.1),
    }
}

impl Linked {
    /// What skiff keeps of `0e50` once it keeps `mark`, a session
    /// kestrel starts now: all kestrel's end told of `0e50` by the
    /// pass that told of `mark`.
    async fn kept_by(&self, mark: &str) -> Value {
        self.kestrel
            .start_here(mark, json!({"session": mark}), true);
        until(&self.skiff, |store| standing(store, mark)).await;
        let kept = self.skiff.presences();
        let its = kept.iter().find(|one| one.session == "0e50");
        its.map(|one| Value::clone(&one.body))
            .expect("skiff keeps 0e50")
    }

    /// Writes into the hold's record that `joined` terminals are
    /// joined to it, as its holder does when one joins or leaves.
    fn counts(&self, joined: u32) {
        let said = std::fs::read(&self.record).expect("its record");
        let mut kept: Value = serde_json::from_slice(&said).expect("a record");
        kept["joined"] = joined.into();
        kept["unjoined_since"] = Value::Null;
        let said = serde_json::to_vec(&kept).expect("a record");
        std::fs::write(&self.record, said).expect("its record written");
    }
}

/// Kestrel holding `0e50` with no terminal joined, once its step
/// moved alone a pace after it last went and skiff was seen to keep
/// the step it had: the move is held back.
async fn a_step_held_back() -> Linked {
    let linked = kestrel_holding(saying("reads", None), Some(0)).await;
    linked
        .kestrel
        .start_here("0e50", saying("writes", None), true);
    let kept = linked.kept_by("zulu-1").await;
    assert_eq!(
        kept["step"], "reads",
        "the step skiff keeps of 0e50 a pace after it last went and under a minute, \
         no terminal joined to its hold: {kept}"
    );
    linked
}

// A session nobody is joined to has no viewer drawing its step, and
// every machine that links its own pays to hear each one: so a step
// that moves alone waits for the minute and goes then.
#[tokio::test(start_paused = true)]
async fn a_step_alone_of_a_session_nobody_is_joined_to_waits_out_the_minute() {
    let linked = a_step_held_back().await;
    tokio::time::advance(paced::REFRESH).await;
    let kept = linked.kept_by("zulu-2").await;
    assert_eq!(
        kept["step"], "writes",
        "the step skiff keeps of 0e50 a minute after it last went: {kept}"
    );
}

// A terminal that joins is a viewer come to draw it, so the count
// moving takes the step held back with it at once: he never opens
// a session onto a step a minute old.
#[tokio::test(start_paused = true)]
async fn a_terminal_joining_takes_the_step_held_back_at_once() {
    let linked = a_step_held_back().await;
    linked.counts(1);
    let kept = linked.kept_by("zulu-2").await;
    assert_eq!(
        (&kept["joinedAs"]["joined"], &kept["step"]),
        (&json!(1), &json!("writes")),
        "the count and the step skiff keeps of 0e50 once a terminal joined, inside \
         the minute its step was held back for: {kept}"
    );
}

/// What a session says of its load this hour: the lines it was
/// `heard` to be handed whole and the model `calls` it made.
fn load(heard: u32, calls: u32) -> Value {
    json!({"now": {"hour": "2026-12-16T21", "heard": heard, "calls": calls, "forOthers": 1}})
}

// A sender on another machine weighs whether a line would overload
// a session by what its load says it was handed, whoever shows it,
// so that keeps the pace though nobody is joined.
#[tokio::test(start_paused = true)]
async fn what_a_session_nobody_is_joined_to_was_handed_keeps_the_pace() {
    let linked = kestrel_holding(saying("reads", Some(("load", load(2, 7)))), Some(0)).await;
    let handed = saying("reads", Some(("load", load(3, 7))));
    linked.kestrel.start_here("0e50", handed, true);
    let kept = linked.kept_by("zulu-1").await;
    assert_eq!(
        kept["load"]["now"]["heard"], 3,
        "the lines skiff keeps 0e50 as handed, one more a pace after it last went, \
         no terminal joined to its hold: {kept}"
    );
}

// A session at work counts each model call in its load, so that
// moves as often as its step does, and no sender weighs a line by
// it: counted alone of a session nobody is joined to, a call waits
// for the minute as the step does, or the step's wait saves nothing.
#[tokio::test(start_paused = true)]
async fn a_call_counted_alone_by_a_session_nobody_is_joined_to_waits_out_the_minute() {
    let linked = kestrel_holding(saying("reads", Some(("load", load(2, 7)))), Some(0)).await;
    let called = saying("reads", Some(("load", load(2, 8))));
    linked.kestrel.start_here("0e50", called, true);
    let kept = linked.kept_by("zulu-1").await;
    assert_eq!(
        kept["load"]["now"]["calls"], 7,
        "the calls skiff keeps 0e50 as having made a pace after it last went and \
         under a minute, no terminal joined to its hold: {kept}"
    );

    tokio::time::advance(paced::REFRESH).await;
    let kept = linked.kept_by("zulu-2").await;
    assert_eq!(
        kept["load"]["now"]["calls"], 8,
        "the calls skiff keeps 0e50 as having made a minute after it last went: {kept}"
    );
}

// Who shows a session is read from its holder's count, and only a
// count of none says nobody does. A session a terminal is joined to
// is shown, and its step goes on the pace as it did.
#[tokio::test(start_paused = true)]
async fn a_step_of_a_session_a_terminal_is_joined_to_keeps_the_pace() {
    let linked = kestrel_holding(saying("reads", None), Some(1)).await;
    linked
        .kestrel
        .start_here("0e50", saying("writes", None), true);
    let kept = linked.kept_by("zulu-1").await;
    assert_eq!(
        kept["step"], "writes",
        "the step skiff keeps of 0e50, moved a pace after it last went, one terminal \
         joined to its hold: {kept}"
    );
}

// A holder from before the count says none, which is not known and
// never nobody: a count that can't be read slows no session.
#[tokio::test(start_paused = true)]
async fn a_step_of_a_session_whose_holder_says_no_count_keeps_the_pace() {
    let linked = kestrel_holding(saying("reads", None), None).await;
    linked
        .kestrel
        .start_here("0e50", saying("writes", None), true);
    let kept = linked.kept_by("zulu-1").await;
    assert_eq!(
        kept["step"], "writes",
        "the step skiff keeps of 0e50, moved a pace after it last went, its holder \
         saying no count of the terminals joined: {kept}"
    );
}

// What a session says that is no word for a viewer to draw is read
// by more than a viewer, so it keeps the pace though nobody is
// joined: what it waits on, its title, and when the last turn of
// one not at work ended, which a node dates an idle lane by.
#[tokio::test(start_paused = true)]
async fn what_an_unjoined_session_says_beyond_a_viewers_words_keeps_the_pace() {
    let turn = |at: &str| json!({"turns": {"last": {"at": at}}});
    for (field, before, after) in [
        ("waits", json!([]), json!([{"job": "j1"}])),
        ("title", json!("Lay the keel"), json!("Step the mast")),
        ("usage", turn("18:00:00"), turn("18:00:09")),
    ] {
        let linked = kestrel_holding(saying("reads", Some((field, before))), Some(0)).await;
        let moved = saying("reads", Some((field, after.clone())));
        linked.kestrel.start_here("0e50", moved, true);
        let kept = linked.kept_by("zulu-1").await;
        assert_eq!(
            kept[field], after,
            "the {field} skiff keeps of 0e50, moved a pace after it last went, no \
             terminal joined to its hold: {kept}"
        );
    }
}
