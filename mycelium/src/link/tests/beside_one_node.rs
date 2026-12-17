//! What the links of one node do together. A kind of line: what
//! each of them tells the log of what it holds for its machine is
//! said by one of them in a minute, and the next line said counts
//! those kept from the log since and names the first. And the
//! measure of their machine: the links a node keeps in its own
//! process say one measure where their keeps come close together,
//! and each measures anew as it opens, as the node says a move and
//! once the last measure is no longer new.

use super::*;

/// Wren reached as gull is: a worker this end's own dial reached.
const WREN: Far = Far {
    machine: "wren",
    ..DIALLED
};

/// What a line said ends with where one line of `machine`'s link,
/// which counted `all`, was kept from the log since the last of its
/// kind.
fn one_unsaid(machine: &str, all: usize) -> String {
    format!(
        "kept from the log since a line of this kind was last said: 1 more by this node's \
         links, counting {all} in all, the first {machine}'s"
    )
}

/// Skiff's links with gull and with wren, both run beside the one
/// node whose folder is `kept`, wren's begun ten seconds after
/// gull's: a keep of the one comes inside a minute of the other's.
async fn linking_gull_then_wren(
    skiff: &Memory,
    kept: &std::path::Path,
) -> (SkiffsLink, SkiffsLink) {
    let gull = skiff_linking(skiff, (kept, false), DIALLED).await;
    tokio::time::advance(Duration::from_secs(10)).await;
    let wren = skiff_linking(skiff, (kept, false), WREN).await;
    (gull, wren)
}

/// Has the far end that writes over `writing` say a line of `from`
/// that names heron as its path, its `n`th, and one after it, and
/// waits until skiff keeps the later, by when the path is noted.
async fn says_a_line_gone_on(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    from: &str,
    n: usize,
) {
    let (id, body) = line_to(2 * n, from, "@HERN01");
    says_pathed(writing, &id, json!({"body": body, "path": ["heron"]})).await;
    let (after, body) = line_to(2 * n + 1, from, "@HERN01");
    says_pathed(writing, &after, json!({"body": body})).await;
    until(skiff, |store| store.message(&after).is_some()).await;
}

/// Has `time` pass on the links' clocks once each link has done
/// all it can before then. A stopped clock moved on by hand moves
/// at once, while a link that has just said its machine is still
/// opening, and that link's keeps are then counted from the later
/// time: two links begun so, any time apart, keep together.
async fn passes(time: Duration) {
    // No event is waited on: the stopped clock is moved on by `time`.
    tokio::time::sleep(time).await;
}

/// Has the links' clocks run on a keep and an eighth of one, so
/// each keep due in that minute is done as this returns: a stopped
/// clock moves to what is due next only once all due before it is
/// done. Which link's keep a minute holds first is its links' to
/// say, and no case here rests on it.
async fn a_keep_runs() {
    tokio::time::sleep(KEEP_EVERY + KEEP_EVERY / 8).await;
}

/// Has the links' clocks run on a keep at a time, sixty at most,
/// until the log holds `many` lines of the kind `said` gathers.
async fn keeps_run_until(said: impl Fn() -> Vec<String>, many: usize) {
    for _ in 0..60 {
        if said().len() >= many {
            break;
        }
        a_keep_runs().await;
    }
}

/// What is wrong with `said`, the lines of one kind the two links
/// said, where it is not the line of one of them, whichever kept
/// first, and then a line that ends by counting one more, of the
/// other's link, which counted `all`.
fn said_apart(said: &[String], all: usize) -> Option<String> {
    let [first, next] = said else {
        return Some(format!("{} lines of the kind, not two", said.len()));
    };
    if first.contains("kept from the log") {
        return Some("the first line said counts lines kept from the log before it".to_owned());
    }
    let kept = if first.contains("gull") {
        "wren"
    } else {
        "gull"
    };
    let unsaid = one_unsaid(kept, all);
    (!next.ends_with(&unsaid)).then(|| format!("the next line doesn't end «{unsaid}»"))
}

// A home's node links scores of machines, and each link said these
// lines at a pace of its own: 388 of whose word was taken, 271 of
// what is held unkept and 203 of what was set aside in one hour of
// one node's log, to a journal that keeps each on the drive. The
// links of one node say a kind together: one line in a minute, and
// the next counts what the others had to say.
#[tokio::test(start_paused = true)]
async fn two_links_of_one_node_say_whose_word_they_took_in_one_line_a_minute() {
    let before = crate::lines::said().len();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let ((_gull, _gulls, mut gull), (_wren, _wrens, mut wren)) =
        linking_gull_then_wren(&skiff, dir.path()).await;
    says(&mut gull, &[reached_by("lane-2", &["GULL02"])]).await;
    says(&mut wren, &[reached_by("lane-3", &["WREN03"])]).await;
    let kept = |store: &Memory, lane: &str| store.presences().iter().any(|one| one.session == lane);
    until(&skiff, |store| {
        kept(store, "lane-2") && kept(store, "lane-3")
    })
    .await;
    says_a_line_gone_on(&skiff, &mut gull, "GULL02", 0).await;
    says_a_line_gone_on(&skiff, &mut wren, "WREN03", 0).await;
    let took = || said_past(before, "of its lines went on to heron");
    keeps_run_until(took, 1).await;
    // The other link's keep of that minute is done before more is
    // said, so what it had to say is counted behind the first.
    a_keep_runs().await;
    says_a_line_gone_on(&skiff, &mut gull, "GULL02", 1).await;
    keeps_run_until(took, 2).await;
    let said = took();
    assert_eq!(
        said_apart(&said, 1),
        None,
        "two links of one node each took a worker's word in one minute: {said:?}"
    );
}

// The same of what a link's keeps set aside, which each link says
// once in ten minutes: the two links' lines come in one minute, as
// those of links begun together do, and one is said.
#[tokio::test(start_paused = true)]
async fn two_links_of_one_node_say_what_they_set_aside_in_one_line_a_minute() {
    let before = crate::lines::said().len();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    skiff.start_here("16V6F4", json!({"session": "16V6F4"}), true);
    let osprey = json!({"session": "osprey-1", "addresses": ["20KSI7"]});
    (skiff.put_presence("osprey-1", "osprey", &osprey)).expect("a memory store puts");
    for machine in ["gull", "wren"] {
        (skiff.mark_linked(machine, now() - 60_000)).expect("a memory store marks");
    }
    let (_gull, _wren) = linking_gull_then_wren(&skiff, dir.path()).await;
    for n in 0..2 {
        said(&skiff, &recent(2 * 3_600_000, "16V6F4", n), "@20KSI7");
    }
    let aside = || said_past(before, "of the messages held back from");
    keeps_run_until(aside, 1).await;
    a_keep_runs().await;
    said(&skiff, &recent(2 * 3_600_000, "16V6F4", 2), "@20KSI7");
    keeps_run_until(aside, 2).await;
    let said = aside();
    assert_eq!(
        said_apart(&said, 2),
        None,
        "two links of one node each set messages aside in one minute: {said:?}"
    );
}

/// Skiff's node as the links it keeps in its own process have it:
/// what it asks of them, its measure of skiff, and what that
/// measure reads.
struct Node {
    /// What the node asks of the links it keeps.
    asks: starts::Asks,
    /// The node's measure of skiff, the one each link is handed:
    /// each says which it is in its model, «measure 1» the first.
    measure: starts::Measure,
    /// How many times the measure has run.
    count: Arc<AtomicU64>,
    /// Whether the person is away from skiff, as its measure reads.
    away: Arc<AtomicBool>,
}

/// What the far end of a link of skiff's reads, and its writing
/// half, kept so the link stands.
type FarEnd = (
    tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    WriteHalf<DuplexStream>,
);

impl Node {
    /// A node whose measure has run no time, its person here.
    fn measuring() -> Self {
        let count = Arc::new(AtomicU64::new(0));
        let away = Arc::new(AtomicBool::new(false));
        let measure: starts::Measure = Arc::new({
            let (count, away) = (Arc::clone(&count), Arc::clone(&away));
            move || {
                let nth = count.fetch_add(1, Ordering::SeqCst) + 1;
                let mut machine = facts::measure("skiff", &facts::Sources::nowhere());
                machine.model = Some(format!("measure {nth}"));
                let marks = [facts::Here::Here, facts::Here::Away];
                let mark = marks[usize::from(away.load(Ordering::SeqCst))];
                let (written, heard) = (0, None);
                machine.here_mark = Some(facts::HereMark {
                    mark,
                    written,
                    heard,
                });
                machine
            }
        });
        Self {
            asks: starts::Asks::default(),
            measure,
            count,
            away,
        }
    }

    /// How many times the measure has run.
    fn measures(&self) -> u64 {
        self.count.load(Ordering::SeqCst)
    }

    /// A link with `far` the node keeps in its own process, begun
    /// now under `dir`, `far` taking facts: its far end, once skiff
    /// has said its machine as the link opens, with what it said.
    async fn links(&self, dir: &std::path::Path, far: &str) -> (FarEnd, Said) {
        let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
        let starting = Starting {
            asking: Some(Asking::Kept(self.asks.clone(), there)),
            measure: Some(Arc::clone(&self.measure)),
            ..starting_in(&dir.join(far))
        };
        let (near, far_end) = tokio::io::duplex(1 << 16);
        let (reading, writing) = tokio::io::split(near);
        let (here, made) = (realm("skiff"), connection(reading, writing));
        tokio::spawn(
            async move { run(Memory::default(), &here, made, None, Some(starting)).await },
        );
        let (far_reading, mut far_writing) = tokio::io::split(far_end);
        let hello = Hello {
            facts: true,
            ..realm(far).hello()
        };
        let have = Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        };
        says(&mut far_writing, &[Frame::Hello(hello), have]).await;
        let mut lines = BufReader::new(far_reading).lines();
        let opened = said_next(&mut lines, |_| true).await;
        ((lines, far_writing), opened)
    }
}

/// What a machine skiff said says: the measure it came of, as its
/// model names it, and whether it says its person away.
type Said = (String, bool);

/// The next machine skiff says over `lines`, of those `wanted`
/// holds for.
async fn said_next(
    lines: &mut tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>,
    wanted: impl Fn(&Said) -> bool,
) -> Said {
    let said = |frame: &Frame| match frame {
        Frame::Machine(machine) => {
            let mark = machine.here_mark.as_ref().map(|mark| mark.mark);
            let measure = machine.model.clone().unwrap_or_default();
            Some((measure, mark == Some(facts::Here::Away)))
        }
        _ => None,
    };
    let heard = heard_until(lines, |frame| said(frame).as_ref().is_some_and(&wanted)).await;
    heard.last().and_then(said).unwrap_or_default()
}

// A node that keeps thirty-five links has each measure the whole
// machine at its own keep, a sysctl and a fold of every tie
// thirty-five times a minute, where each link measures for itself:
// 221 of 5,338 samples of one laptop's node. The links a node
// keeps say one measure where their keeps come close together.
#[tokio::test(start_paused = true)]
async fn two_links_a_node_keeps_whose_keeps_come_close_say_one_measure() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = Node::measuring();
    let ((mut gull, _gulls), _) = node.links(dir.path(), "gull").await;
    passes(Duration::from_secs(10)).await;
    let ((mut wren, _wrens), _) = node.links(dir.path(), "wren").await;
    let before = node.measures();
    a_keep_runs().await;
    let said = (
        said_next(&mut gull, |_| true).await.0,
        said_next(&mut wren, |_| true).await.0,
    );
    assert_eq!(
        node.measures() - before,
        1,
        "the two keeps, ten seconds apart, cost the machine one measure: each said {said:?}"
    );
    assert_eq!(said.0, said.1, "and each link said that measure");
}

// A machine said is a minute old at the most where it is heard,
// and one measure standing for every keep after it would have it
// older: a keep that comes once the last measure is no longer new
// measures anew.
#[tokio::test(start_paused = true)]
async fn a_keep_that_comes_half_a_minute_after_the_last_measure_measures_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = Node::measuring();
    let ((mut gull, _gulls), _) = node.links(dir.path(), "gull").await;
    passes(Duration::from_secs(30)).await;
    let ((mut wren, _wrens), _) = node.links(dir.path(), "wren").await;
    a_keep_runs().await;
    let said = (
        said_next(&mut gull, |_| true).await.0,
        said_next(&mut wren, |_| true).await.0,
    );
    let each = ("measure 3".to_owned(), "measure 4".to_owned());
    assert_eq!(
        said, each,
        "each keep, half a minute apart, said a measure of its own"
    );
    assert_eq!(
        node.measures(),
        4,
        "the machine was measured as each link opened and at each keep"
    );
}

// What an end says first decides how all it says after is weighed,
// so a link that opens says its machine as it is then, however
// lately another link measured it.
#[tokio::test(start_paused = true)]
async fn a_link_that_opens_measures_its_machine_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = Node::measuring();
    let (_gull, first) = node.links(dir.path(), "gull").await;
    node.away.store(true, Ordering::SeqCst);
    passes(Duration::from_secs(1)).await;
    let (_wren, next) = node.links(dir.path(), "wren").await;
    let each = (
        ("measure 1".to_owned(), false),
        ("measure 2".to_owned(), true),
    );
    assert_eq!(
        (first, next),
        each,
        "a link opened a second after another said a measure of its own, its person away"
    );
}

// A move the node wakes its links for is what the machine says
// now, so no measure from before it stands, however new: the
// first link woken measures anew, once for them all.
#[tokio::test(start_paused = true)]
async fn a_move_the_node_says_is_measured_anew_and_once_for_its_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = Node::measuring();
    let ((mut gull, _gulls), _) = node.links(dir.path(), "gull").await;
    passes(Duration::from_secs(10)).await;
    let ((mut wren, _wrens), _) = node.links(dir.path(), "wren").await;
    // Each link has kept once, wren two seconds ago, by the measure
    // gull took twelve seconds ago: one that stands.
    tokio::time::sleep(KEEP_EVERY + Duration::from_secs(2)).await;
    let before = node.measures();
    node.away.store(true, Ordering::SeqCst);
    node.asks.machine_moved(Some(facts::Here::Away));
    let away = |said: &Said| said.1;
    let said = (
        said_next(&mut gull, away).await.0,
        said_next(&mut wren, away).await.0,
    );
    let each = ("measure 4".to_owned(), "measure 4".to_owned());
    assert_eq!(
        said, each,
        "each link said its person away by the one measure since the move"
    );
    assert_eq!(
        node.measures() - before,
        1,
        "the move cost the machine one measure for its two links"
    );
}
