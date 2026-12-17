//! A kind of line the links of one node say together: what each of
//! them tells the log of what it holds for its machine is said by
//! one of them in a minute, and the next line said counts those
//! kept from the log since and names the first.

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
