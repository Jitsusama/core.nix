//! The tests of a run a machine beside asks of a machine that keeps which
//! one made it: taken on the word of its link's end alone, where no person
//! works too, as a strictly fenced agent's begun in the scratch of the
//! quest it names, counted apart from what is asked here, and held to how
//! much it says and how long it runs.
//!
//! Long because its cases share the machine, the run handed on and what is
//! heard of it that its helpers make, and each bar on such a run is a case
//! of its own.

use super::makers::{BESIDE, Keeps, a_machine};
use super::*;

/// The quest skiff shares, which the machine that made it gave it.
pub(super) const QUEST: &str = "QEST-20261206-TIDING";

/// Two more machines beside skiff.
const OTHERS: [&str; 2] = ["osprey", "kestrel"];

/// What every run asked from another machine was refused with here
/// before a machine beside's was taken, and any other still is.
pub(super) const NOTHING: &str = "runs nothing asked from another machine but the one its link's end says \
                       made it, and what that end let of a room beside it";

/// A run that goes on until it is stopped.
pub(super) const GOES_ON: &str = "exec sleep 600";

/// Skiff, an agents' machine no person works on that keeps tern as the
/// machine that made it, its asker a link's end, sharing [`QUEST`] as a
/// machine given it does, with tern and no machine beside, which no
/// exchange writes into a ledger, and keeping a scratch for it under `dir`.
pub(super) fn a_machine_sharing(dir: &Path) -> Shared<Memory> {
    a_machine_sharing_where(dir, false)
}

/// Skiff as [`a_machine_sharing`] makes it, a person working on it where
/// `attended` says so.
fn a_machine_sharing_where(dir: &Path, attended: bool) -> Shared<Memory> {
    let (mut link, _) = a_machine(dir, Keeps::AsAWorker, attended);
    link.scratch = Some(dir.join("scratch"));
    let places = link.shares.clone().expect("it shares");
    shares_quest(&places, QUEST, &["tern"]);
    link
}

/// What `link` hands back of `asked` once it takes it: a place is
/// given back as its run's process is gone, which is a moment after
/// its asker hears how it ended.
pub(super) async fn taken(link: &Shared<Memory>, asked: Run) -> mpsc::Receiver<Ran> {
    let taking = async {
        loop {
            if let Ok((_, said)) = link.run(asked.clone()).await {
                break said;
            }
            tokio::task::yield_now().await;
        }
    };
    (tokio::time::timeout(PATIENCE, taking).await).expect("it is taken once a place is free")
}

/// How many bytes a run said on its two outputs together, and how it
/// ended.
async fn heard_of_both(mut said: mpsc::Receiver<Ran>) -> (usize, Ran) {
    let mut bytes = 0;
    loop {
        let ran = tokio::time::timeout(PATIENCE, said.recv()).await;
        match ran.expect("the run ends in time") {
            Some(Ran::Out(piece) | Ran::Err(piece)) => {
                bytes += run::bytes(&piece).expect("base64").len();
            }
            Some(ended) => return (bytes, ended),
            None => panic!("the run says how it ended"),
        }
    }
}

/// The process a run wrote the id of to `kept`.
fn left(kept: &Path) -> rustix::process::Pid {
    let pid = fs::read_to_string(kept).expect("the run kept its process id");
    let pid = pid
        .trim()
        .parse()
        .ok()
        .and_then(rustix::process::Pid::from_raw);
    pid.expect("a process id")
}

/// Waits until the process a run wrote the id of to `kept` is gone.
async fn gone(kept: &Path) {
    let pid = left(kept);
    let going = async {
        while rustix::process::test_kill_process(pid).is_ok() {
            tokio::task::yield_now().await;
        }
    };
    (tokio::time::timeout(PATIENCE, going).await).expect("the run's process is gone");
}

/// A run of `script` on skiff as its link's end hands on one that
/// `machine`, a machine beside it, asked for [`QUEST`].
pub(super) fn handed_on(machine: &str, script: &str) -> Run {
    Run {
        folder: None,
        by: Some(By::Agent(crate::declared::Kind::Strict)),
        from: Some(machine.to_owned()),
        quest: Some(QUEST.to_owned()),
        proven: true,
        ..run_of("skiff", script)
    }
}

/// What a run said on its output, and how it ended.
pub(super) async fn heard(mut said: mpsc::Receiver<Ran>) -> (Vec<u8>, Ran) {
    let mut out = Vec::new();
    loop {
        let ran = tokio::time::timeout(PATIENCE, said.recv()).await;
        match ran.expect("the run ends in time") {
            Some(Ran::Out(piece)) => out.extend(run::bytes(&piece).expect("base64")),
            Some(Ran::Err(_)) => {}
            Some(ended) => return (out, ended),
            None => panic!("the run says how it ended"),
        }
    }
}

/// Why `link` runs nothing of `asked`.
pub(super) async fn refused(link: &Shared<Memory>, asked: Run) -> String {
    match link.run(asked).await {
        Ok((machine, _)) => panic!("it ran on {machine}"),
        Err(why) => why,
    }
}

// KP0L6A, 6 December 2026 (ad533d30), on what a build its room's door
// turns away needs to reach the room beside: each room's end of a link
// let a sibling room's run and marked it `proven` (#1168, #1222), a
// seat could ask one (#1240), and no room ran any, since where no
// person works a node ran nothing asked from another machine but its
// maker. Such a node now takes the mark, of a link's end alone, and
// runs it strictly fenced in the scratch of the quest it names.
#[tokio::test]
async fn a_machine_no_person_works_on_runs_what_its_links_end_says_a_machine_beside_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let says = "echo ${FENCED:-unfenced}; pwd -P; echo \"$TMPDIR\"";
    let (on, said) = (link.run(handed_on(BESIDE, says)).await).expect("it is taken");
    assert_eq!(on, "skiff", "it runs on the machine it was asked of");
    let scratch = dir.path().join("scratch").join(QUEST).join("tmp");
    let real = fs::canonicalize(&scratch).expect("its quest's scratch was made");
    let (out, ended) = heard(said).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        format!("strict\n{}\n{}\n", real.display(), scratch.display()),
        "strictly fenced, begun in the scratch of its quest, which it is told as its \
         temporary folder"
    );
    assert_eq!(ended, Ran::Exited(0), "and it says how it ended");
    // KP0L6A's bar (548d700a): one line of the record of runs a run,
    // naming the room that asked and its quest.
    let strict = By::Agent(crate::declared::Kind::Strict);
    let kept = fs::read_to_string(&link.runs.journal).expect("the record of runs");
    let lines = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let begun: Vec<Value> = lines.filter(|line| line["command"].is_array()).collect();
    assert_eq!(begun.len(), 1, "one line says it began: {kept}");
    assert_eq!(
        (&begun[0]["from"], &begun[0]["quest"], &begun[0]["by"]),
        (&json!(BESIDE), &json!(QUEST), &json!(strict)),
        "naming the room beside, its quest and its fence: {kept}"
    );
    // Whoever it says asks: its link's end says a strictly fenced
    // agent, and a node takes no laxer word of it.
    let fence = By::Agent(crate::declared::Kind::Fence);
    for by in [None, Some(fence), Some(By::Person)] {
        let laxer = Run {
            by,
            ..handed_on(BESIDE, SAYS_ITS_FENCE)
        };
        let (_, said) = link.run(laxer).await.expect("it is taken");
        let (out, _) = heard(said).await;
        assert_eq!(
            String::from_utf8_lossy(&out),
            "strict\n",
            "one saying {by:?} is strictly fenced too"
        );
    }
}

// The mark is believed as the maker's word is: only of an asker that
// speaks for a link, where sessions run as an account of their own, so
// no session or fenced process here opens this socket to say a link
// proved a machine beside asked. One unmarked is refused as it ever was.
#[tokio::test]
async fn a_run_marked_a_machine_besides_is_believed_only_of_a_links_end() {
    let marked = "it came marked as one a room beside asked";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(dir.path());
    let unmarked = Run {
        proven: false,
        ..handed_on(BESIDE, SAYS_ITS_FENCE)
    };
    let why = refused(&link, unmarked).await;
    assert!(
        why.contains(NOTHING) && !why.contains(marked),
        "one no end marked runs nothing, as before: {why}"
    );
    link.starts_apart = false;
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains(marked)
            && why.ends_with("sessions here run as this node's own account"),
        "where sessions run as its node's account the mark is no proof, and it says \
         which bar held: {why}"
    );
    link.starts_apart = true;
    link.client = Some(50);
    link.client_started = Some(500);
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains(marked)
            && why.contains("its asker isn't a link's end, since "),
        "a fenced process saying a link proved its run runs nothing: {why}"
    );
    // The mark is the maker's word at one remove, so it is believed on
    // no looser reading of which machine made this one than the
    // maker's own run is: not on a record kept on the first word of an
    // end that said it made it, which a machine beside says as readily.
    let first = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(first.path());
    fs::write(first.path().join("state").join("said-made-by"), "tern").expect("the mark");
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains(marked)
            && why.contains("was kept on the first word of an end that said it did"),
        "a room whose maker is known only by an end's first word takes no mark: {why}"
    );
    // Nor on a record it can't read, which is kept, yet names nothing.
    let unread = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(unread.path());
    let record = unread.path().join("state").join("made-by");
    fs::remove_file(&record).expect("its record is taken away");
    fs::create_dir(&record).expect("and a folder stands in its place");
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains(NOTHING)
            && why.contains(marked)
            && why.ends_with("its record of which machine made it couldn't be read"),
        "a room that can't read which machine made it takes no mark: {why}"
    );
    // A link's end lets a machine beside's run on the word of the machine
    // that made this one, so an agents' machine keeping none takes no mark.
    let other = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(other.path(), Keeps::None, false);
    link.scratch = Some(other.path().join("scratch"));
    shares_quest(&link.shares.clone().expect("it shares"), QUEST, &[BESIDE]);
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.ends_with("runs nothing asked from another machine"),
        "a room that keeps no maker runs nothing so marked, as before: {why}"
    );
    // And the mark makes no maker's run a machine beside's: one its end
    // says the machine that made this one asked is the person's still,
    // whatever else it came marked.
    let made = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(made.path());
    let makers = Run {
        from: Some("tern".to_owned()),
        by: Some(By::Person),
        made: true,
        folder: Some(std::env::temp_dir()),
        ..handed_on(BESIDE, SAYS_ITS_FENCE)
    };
    let (_, said) = link.run(makers).await.expect("its maker's runs");
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        "unfenced\n",
        "as the person's, in the folder it names"
    );
}

// HBZALA's row for a sibling room's run (0de6c93b): where it runs is
// chosen here, from its quest's id alone. A link's end hands on none
// that names a folder, the person's ask, or more of a machine than this one,
// and the node holds one so marked to the same, since the mark is all
// that lets it run; one whose quest keeps no scratch here, or that
// this machine doesn't share itself, begins nowhere, never in the
// node's home. G2E0EI's read on two rooms (a9301d0c) is why the quest
// counts on the word of the link's end: no room is written into a
// room beside's ledger, so a node that asked for it there ran none.
#[tokio::test]
async fn a_worker_machine_besides_run_begins_only_where_this_machine_puts_it() {
    /// What a case changes of a run its link's end would hand on.
    type Changed = fn(&mut Run);
    let cases: [(&str, Changed, &str); 13] = [
        (
            "naming a folder",
            |run| run.folder = Some(std::env::temp_dir()),
            "names a folder to run in",
        ),
        ("naming no hypha", |run| run.quest = None, "names no hypha"),
        (
            "said asked by the person",
            |run| run.asked_by = Some(By::Person),
            "is said asked by the person",
        ),
        (
            "needing cores",
            |run| {
                let four = std::num::NonZeroU32::new(4).expect("four is no zero");
                run.work.needs.push(Need::Cores(four));
            },
            "needs other of a machine than that it is skiff",
        ),
        (
            "pinned to no machine",
            |run| run.work.needs.clear(),
            "needs other of a machine than that it is skiff",
        ),
        (
            "declaring a fence",
            |run| {
                run.work.fence = Some(DeclaredFence {
                    kind: FenceKind::Fence,
                    from: FenceFrom::Spawn,
                });
            },
            "declares a fence",
        ),
        (
            "needing another machine",
            |run| run.work.needs = vec![Need::Machine("osprey".to_owned())],
            "needs other of a machine than that it is skiff",
        ),
        (
            "preferring a machine",
            |run| run.work.prefers.push(Need::Machine("skiff".to_owned())),
            "prefers or tolerates something of a machine",
        ),
        (
            "tolerating a taint",
            |run| run.work.tolerates.push("lent".to_owned()),
            "prefers or tolerates something of a machine",
        ),
        (
            "for a quest this machine doesn't share",
            |run| run.quest = Some("QEST-20261206-UNSHRD".to_owned()),
            "QEST-20261206-UNSHRD isn't one this machine shares",
        ),
        (
            "for a hypha this machine keeps aside",
            |run| run.quest = Some("QEST-20261206-ASIDES".to_owned()),
            "QEST-20261206-ASIDES isn't one this machine shares",
        ),
        (
            "for a hypha this machine shares only as one above another",
            |run| run.quest = Some("QEST-20261206-ABOVES".to_owned()),
            "QEST-20261206-ABOVES isn't one this machine shares",
        ),
        (
            "for what is no hypha's id",
            |run| run.quest = Some("../../home".to_owned()),
            "names no hypha's scratch",
        ),
    ];
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let ledgers = dir.path().join("state").join("shared");
    for (quest, how) in [("ASIDES", "aside"), ("ABOVES", "above")] {
        let ledger = json!({"files": {}, "theirs": {"tern": {}, "wren": {}}, how: true});
        let named = format!("QEST-20261206-{quest}.json");
        fs::write(ledgers.join(named), ledger.to_string()).expect("a ledger");
    }
    for (what, change, missed) in cases {
        let mut asked = handed_on(BESIDE, SAYS_ITS_FENCE);
        change(&mut asked);
        let why = refused(&link, asked).await;
        assert!(
            why.contains("handed on as \"wren\"'s, a room beside") && why.contains(missed),
            "one {what} runs nothing, and says which: {why}"
        );
    }
}

// And it begins nowhere where this machine keeps no scratch at all, or
// where the scratch of its quest is a link someone planted.
#[tokio::test]
async fn a_machine_besides_run_begins_nowhere_without_a_scratch_of_its_quests_own() {
    let other = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing(other.path());
    link.scratch = None;
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere") && why.contains("keeps no scratch"),
        "with no scratch to begin it in it runs nothing: {why}"
    );
    // It kept no temporary folder of the node's, being refused, so
    // that is never said of it, nor kept as said: a machine beside asking
    // over and over would else empty what this node has said once.
    let cause = why.split("begins nowhere: ").nth(1).expect("its cause");
    assert!(
        link.untold.first(cause),
        "its cause isn't kept as one said of a run that kept the node's folder: {why}"
    );
    let planted = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(planted.path());
    let quests = planted.path().join("scratch").join(QUEST);
    fs::create_dir_all(&quests).expect("its quest's folder");
    std::os::unix::fs::symlink(planted.path(), quests.join("tmp")).expect("a planted link");
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere") && why.contains("is no folder of its own"),
        "through a planted link it runs nothing: {why}"
    );
}

// The scratch is told as a path, which a run of that quest may change
// between the node's making it and the run's entering it. So the
// folder entered is read again, by the kernel's own path for it: asked
// over and over while its scratch is swapped for a link and back, a
// run begins in the scratch of its quest or not at all, and one whose
// folder was swapped is refused, saying so. A folder renamed away as
// it was opened is refused in the same words as a link followed, so
// it is asked on past the first refusal: what holds is that none
// taken began anywhere else.
//
// A run says where it began by the mark it finds beside it or above
// it, which the kernel answers from the folder it stands in: a shell
// asked `pwd -P` may read again, by name, the path it was started
// under, and say the link's end of a run that stands in its scratch.
//
// A swap is refused in one of three sentences, by where the node met
// it ([`Met`]), a race inside the node, so all three count toward the
// twenty; only the read-back's shows a swap landed after the node made
// the scratch, so it is met once at least. The asking ends by a count,
// twenty asks for each refusal wanted, and by no clock; each ask has
// its own patience. Few or none are taken in the swapping, so one more
// is asked once it ends, and begins in its scratch.
#[tokio::test]
async fn a_machine_besides_run_enters_the_scratch_of_its_quest_itself() {
    use std::sync::atomic::{AtomicBool, Ordering};
    const ASKS: u32 = 400;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let quests = dir.path().join("scratch").join(QUEST);
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(quests.join("tmp")).expect("its scratch");
    fs::create_dir_all(&elsewhere).expect("another folder");
    fs::write(quests.join("within"), "").expect("the quest's mark");
    fs::write(elsewhere.join("strayed"), "").expect("the other folder's mark");
    // The asking says each folder for what it is, so none strays unsaid.
    let asked = [
        (quests.join("tmp"), "here\n"),
        (elsewhere.clone(), "strayed\n"),
        (dir.path().to_owned(), "neither\n"),
    ];
    for (folder, says) in asked {
        let said = (std::process::Command::new("/bin/sh").args(["-c", WHERE]))
            .current_dir(&folder)
            .output()
            .expect("a shell");
        let said = String::from_utf8_lossy(&said.stdout);
        assert_eq!(said, says, "asked in {}", folder.display());
    }
    let done = Arc::new(AtomicBool::new(false));
    let swaps = {
        let done = done.clone();
        std::thread::spawn(move || {
            let (tmp, held) = (quests.join("tmp"), quests.join("held"));
            // Each step may find the node's own making in its way, so
            // none is checked: the next pass sets it right.
            while !done.load(Ordering::Relaxed) {
                let _ = fs::rename(&tmp, &held);
                let _ = std::os::unix::fs::symlink(&elsewhere, &tmp);
                std::thread::yield_now();
                let _ = fs::remove_file(&tmp);
                let _ = fs::rename(&held, &tmp);
                std::thread::yield_now();
            }
        })
    };
    let met = std::cell::RefCell::new(Met::default());
    // Where a run strayed or an ask went unanswered, said once the swapping has ended.
    let strayed = async {
        let mut asks = 0..ASKS;
        while !met.borrow().enough() && asks.next().is_some() {
            let ask = tokio::time::timeout(PATIENCE, link.run(handed_on(BESIDE, WHERE)));
            match ask.await {
                Err(_) => return Some(format!("no answer in {PATIENCE:?}")),
                Ok(Ok((_, said))) => {
                    // One that can't read the folder above its own, as
                    // one swapped away under it may not, says nothing.
                    let (out, _) = heard(said).await;
                    match String::from_utf8_lossy(&out).trim() {
                        "here" => met.borrow_mut().began += 1,
                        "" => {}
                        other => return Some(other.to_owned()),
                    }
                }
                Ok(Err(why)) => met.borrow_mut().refused(why),
            }
            tokio::task::yield_now().await;
        }
        None
    };
    let strayed = strayed.await;
    done.store(true, Ordering::Relaxed);
    swaps.join().expect("the swapping ends");
    let met = met.into_inner();
    assert_eq!(
        strayed, None,
        "one taken begins in the scratch of its quest, and each ask is answered: {met:?}"
    );
    assert!(
        met.enough(),
        "the asks met too little of the swapping in {ASKS} asks: {met:?}"
    );
    let after = tokio::time::timeout(PATIENCE, link.run(handed_on(BESIDE, WHERE))).await;
    let (_, said) = after
        .expect("an answer")
        .expect("a run is taken once the swapping ends");
    let out = heard(said).await.0;
    let began = String::from_utf8_lossy(&out).trim().to_owned();
    assert_eq!(began, "here", "and it begins in the scratch of its quest");
}

/// Says `strayed` where the folder it runs in holds a file of that
/// name, `here` where the folder above it holds one named `within`,
/// `neither` in any other whose folder above it can be read, and
/// nothing where it can't: names read from the folder stood in, never
/// a path read again.
const WHERE: &str = "if [ -e ./strayed ]; then echo strayed; \
     elif [ -e ../within ]; then echo here; elif [ -d .. ]; then echo neither; fi";

/// What a machine beside's asks met while the scratch of their quest
/// was swapped for a link and back: each refusal by where the node met
/// the swap, the runs taken, and what was refused in other words, which
/// no swap earns. Said whole where the case fails.
#[derive(Debug, Default)]
struct Met {
    /// Refused as the node opened the scratch: a link stood where the
    /// folder was, or nothing did.
    opening: u32,
    /// Refused as the folder was opened to be judged, nothing standing
    /// at its name just then.
    judging: u32,
    /// Refused as the folder entered was read back: another than the
    /// scratch, swapped in since the node opened it.
    read_back: u32,
    /// Taken, and begun in the scratch.
    began: u32,
    /// Refused in other words, and the first of those.
    otherwise: u32,
    first_otherwise: Option<String>,
}

impl Met {
    /// Counts a refusal by the sentence `why` holds.
    fn refused(&mut self, why: String) {
        if why.contains("is no folder of its own") {
            self.opening += 1;
        } else if why.contains("can't be opened to be judged") {
            self.judging += 1;
        } else if why.contains("isn't the scratch of its hypha itself") {
            self.read_back += 1;
        } else {
            self.otherwise += 1;
            self.first_otherwise.get_or_insert(why);
        }
    }

    /// Whether the swapping was met enough to show it refused: twenty
    /// times in all, once at least where only reading back catches it.
    fn enough(&self) -> bool {
        self.opening + self.judging + self.read_back >= 20 && self.read_back >= 1
    }
}

// The scratch of its quest is a machine beside's to begin in only as
// a plain folder. Where a session here holds that folder as a work
// tree of a quest shared with the machine that asks, a far agent's run
// is let into the tree and spared by its fence; one beside's begins nowhere.
#[tokio::test]
async fn a_machine_besides_run_begins_in_no_work_tree() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let places = link.shares.clone().expect("it shares");
    shares_quest(&places, QUEST, &["tern", BESIDE]);
    let tree = dir.path().join("scratch").join(QUEST);
    let trees = &link.runs.trees;
    for made in [&tree, &trees.records, &trees.sessions] {
        fs::create_dir_all(made).expect("made");
    }
    fs::write(
        trees.records.join("scratch.json"),
        json!({"path": tree, "sessions": ["s-near"]}).to_string(),
    )
    .expect("the tree's record");
    fs::write(
        trees.sessions.join("s-near.json"),
        json!({"quest": QUEST}).to_string(),
    )
    .expect("its holder's quest");
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("begins nowhere") && why.contains("isn't the scratch of its hypha itself"),
        "in a work tree, though shared with the room that asks, it runs nothing: {why}"
    );
}

/// What `folder` is kept open to: its mode, the bit that hands its
/// group down among them.
fn open_to(folder: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    let kept = fs::metadata(folder).expect("it is there");
    kept.permissions().mode() & 0o7777
}

/// Gives `folder` this account's own group, which a folder made on
/// Linux has from the start. A Mac gives a new folder its parent's
/// group, and an account outside a folder's group has the bit that
/// hands the group down dropped with no word of it, so a folder is
/// never asked for the bit as another group's.
fn given_this_accounts_group(folder: &Path) -> io::Result<()> {
    let group = rustix::process::getegid().as_raw();
    std::os::unix::fs::chown(folder, None, Some(group))
}

/// Keeps `folder` open as `mode` says, given this account's own group
/// first, and proves the kernel kept it whole: an account outside a
/// folder's group has the bit that hands the group down dropped with
/// no word of it. The group is given whatever the mode (our council
/// 000158, 7 December 2026): a Mac gives a folder its parent's group,
/// which this account may be outside of, and the node opens nothing
/// to a group its account is outside of whatever the mode says, so a
/// case asking that a mode shares nothing could pass there with the
/// node's reading of the mode broken.
fn keep(folder: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    given_this_accounts_group(folder).expect("given this account's group");
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).expect("kept so");
    assert_eq!(open_to(folder), mode, "{} is kept so", folder.display());
}

/// What asking a folder of this account's own group to hand its
/// group down showed.
#[derive(Debug, PartialEq)]
enum HandedDown {
    /// The asking was taken and the folder reads back kept whole.
    Kept,
    /// No shared scratch can be stood here, one of the two ways seen:
    /// the asking refused for want of the right to ask it, or taken
    /// and the folder kept with that one bit dropped and no word.
    NotHere(String),
    /// Neither: an answer no system seen gives, so a fault of the
    /// fixture or the system that a case must fail on, not pass over.
    Unknown(String),
}

/// What `asked`, the answer to asking `2770` of a folder, and `kept`,
/// how the folder reads back, show ([`HandedDown`]) on a Mac (`mac`)
/// or on another system. Each answer is passed over only on the kind
/// of system it was seen on: a refusal off a Mac, the bit dropped
/// with no word on one.
fn handed_down(asked: &io::Result<()>, kept: u32, mac: bool) -> HandedDown {
    match asked {
        Err(why) if !mac && why.kind() == io::ErrorKind::PermissionDenied => {
            HandedDown::NotHere(format!("the asking was refused: {why}"))
        }
        Err(why) => HandedDown::Unknown(format!("the asking failed: {why}")),
        Ok(()) if kept == 0o2770 => HandedDown::Kept,
        Ok(()) if mac && kept == 0o770 => {
            HandedDown::NotHere(format!("it was kept {kept:04o} with no word"))
        }
        Ok(()) => HandedDown::Unknown(format!(
            "it was kept {kept:04o}, neither as asked nor, on a Mac, with that one bit dropped"
        )),
    }
}

// A Mac's build at main's 473rd (CGFUHT, 7 December 2026) took the
// group and the mode with no error and kept the folder `0770`, though
// the folder was this account's own group's; the same hour, as the
// person's own account there, a fresh folder set `2770` read back
// `2770`. So whether a shared scratch can be stood is what the kernel
// keeps, never what it answers. Our council 000156 the same day: the
// reading passed over every error and every other mode alike, so a
// fault no system gives skipped four cases with no word; only the
// two answers seen are passed over. Our council 000158 the same day:
// each was passed over on the system it was not seen on as well, so
// a Linux room that dropped the bit with no word, or a Mac that
// refused, skipped the four the same; each is held to its system.
#[test]
fn a_folder_hands_its_group_down_only_where_it_reads_back_kept_whole() {
    let failing = |kind: io::ErrorKind| Err(io::Error::from(kind));
    let refusal = || failing(io::ErrorKind::PermissionDenied);
    let passed_over = |shown: HandedDown, words: &str| match shown {
        HandedDown::NotHere(why) => assert!(why.contains(words), "{why}"),
        other => panic!("{other:?} is passed over, saying {words}"),
    };
    let failed_on = |shown: HandedDown, words: &str| match shown {
        HandedDown::Unknown(why) => assert!(why.contains(words), "{why}"),
        other => panic!("{other:?} is failed on, saying {words}"),
    };
    for mac in [false, true] {
        let kept = handed_down(&Ok(()), 0o2770, mac);
        assert_eq!(kept, HandedDown::Kept, "kept whole");
        failed_on(handed_down(&Ok(()), 0o2775, mac), "kept 2775");
        failed_on(handed_down(&Ok(()), 0o700, mac), "kept 0700");
        failed_on(handed_down(&Ok(()), 0o2750, mac), "kept 2750");
        let lost = handed_down(&failing(io::ErrorKind::NotFound), 0o700, mac);
        failed_on(lost, "the asking failed");
        let lost = handed_down(&failing(io::ErrorKind::NotFound), 0o2770, mac);
        failed_on(lost, "the asking failed");
    }
    passed_over(handed_down(&Ok(()), 0o770, true), "kept 0770 with no word");
    failed_on(handed_down(&Ok(()), 0o770, false), "kept 0770");
    let refused = |kept: u32| handed_down(&refusal(), kept, false);
    passed_over(refused(0o700), "the asking was refused");
    passed_over(refused(0o2770), "the asking was refused");
    failed_on(handed_down(&refusal(), 0o700, true), "the asking failed");
}

/// Whether a shared scratch can be stood, by what asking `2770` of
/// the fresh folder `lay` `shown`: it can where the folder kept the
/// bit, and can't, which is said, where it showed one of the answers
/// seen. Any other answer fails the case, saying where the folder
/// lay.
fn a_shared_scratch_stands(shown: HandedDown, lay: &Path) -> bool {
    const ASKED: &str = "2770 was asked of a folder of this account's own group";
    match shown {
        HandedDown::Kept => true,
        HandedDown::NotHere(why) => {
            eprintln!(
                "no folder keeps the bit that hands its group down here, so no shared \
                 scratch is asked of: {ASKED}, and {why}"
            );
            false
        }
        HandedDown::Unknown(why) => panic!("{ASKED}, {}, and {why}", lay.display()),
    }
}

// Our council 000158: the decision was held by a case of its own and
// what the probe does with it by none, so a probe gone back to
// passing over an answer no system gave would have failed nothing.
#[test]
#[should_panic(expected = "/nowhere/lay, and it was kept 2750")]
fn an_answer_no_system_was_seen_to_give_fails_the_case() {
    let unknown = handed_down(&Ok(()), 0o2750, false);
    a_shared_scratch_stands(unknown, Path::new("/nowhere/lay"));
}

#[test]
fn a_shared_scratch_stands_only_where_a_folder_kept_the_bit() {
    let lay = Path::new("/nowhere/lay");
    assert!(a_shared_scratch_stands(HandedDown::Kept, lay));
    let dropped = handed_down(&Ok(()), 0o770, true);
    assert!(!a_shared_scratch_stands(dropped, lay), "passed over");
}

/// Whether a folder keeps the bit that hands its group down here,
/// so a shared scratch can be stood to ask anything of. A fresh
/// folder is given this account's own group, which every system
/// seen takes and which fails the case where it isn't taken, and is
/// then asked for `2770`; the answer is how that folder reads back
/// ([`handed_down`]): a sandbox a Linux build runs its tests in
/// refuses the asking outright, and a Mac's build took it and kept
/// the folder without the bit, with no word. Either way no scratch
/// reads as shared there, the node opens nothing to a group, and
/// the case says so and asks nothing. Any other answer fails the
/// case, as `keep` does on any later folder that loses the bit
/// where this one kept it. Why the Mac's build lost it isn't known:
/// the folder was this account's own group's, so reading it as an
/// account outside the folder's group was wrong (main's 473rd), and
/// the person's own account on the same Mac kept the bit, in
/// another temporary folder and with groups come by another way.
fn a_group_is_handed_down_here() -> bool {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    given_this_accounts_group(dir.path()).expect("its owner gives it the owner's own group");
    let asked = fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o2770));
    let shown = handed_down(&asked, open_to(dir.path()), cfg!(target_os = "macos"));
    a_shared_scratch_stands(shown, dir.path())
}

/// A quests' scratch under `dir` kept open as `mode` says.
fn a_scratch_kept(dir: &Path, mode: u32) -> PathBuf {
    let scratch = dir.join("scratch");
    fs::create_dir_all(&scratch).expect("the scratch");
    keep(&scratch, mode);
    scratch
}

// A made room keeps its quests' scratch for two accounts: its node's
// and the one its launcher runs a session's or a run's command as,
// which share a group the scratch is kept open to and hands down (read
// on a made room, 6 December 2026: the scratch `2770` with that group,
// each folder a session made in it the same, and one the node made
// `2700`, which the launcher's account can't enter). So the first run
// a room beside asks for a quest with no seat there, which is the
// build its own door turned away, was refused: the node made the
// scratch of that quest for its own account alone. It is made open to
// that group where the scratch is, and to no other account ever; a
// scratch that doesn't hand its group down, or keeps it from writing,
// shares nothing, so there it is this account's alone as before. So
// does one kept any wider or asking more: a group's folder every
// account reads has those two bits too, and nothing of this account's
// is opened on their look. And a link laid where the folder should be
// is refused before anything is opened, what it names left as it was.
#[tokio::test]
async fn a_machine_besides_run_begins_in_a_scratch_open_as_the_quests_scratch_is_shared() {
    if !a_group_is_handed_down_here() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let (_, said) = (link.run(handed_on(BESIDE, "pwd -P")).await).expect("it is taken");
    let (_, ended) = heard(said).await;
    assert_eq!(ended, Ran::Exited(0), "it ran");
    for made in [scratch.join(QUEST), scratch.join(QUEST).join("tmp")] {
        assert_eq!(
            open_to(&made),
            0o2770,
            "{} is open to the group its scratch is shared with, and no wider",
            made.display()
        );
    }
    nothing_is_shared_under(&[0o2750, 0o2700, 0o2775, 0o2777, 0o3770]).await;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let elsewhere = dir.path().join("elsewhere");
    fs::create_dir_all(scratch.join(QUEST)).expect("its quest's folder");
    fs::create_dir(&elsewhere).expect("a folder of this account's elsewhere");
    keep(&elsewhere, 0o700);
    std::os::unix::fs::symlink(&elsewhere, scratch.join(QUEST).join("tmp")).expect("a link");
    let why = refused(&link, handed_on(BESIDE, "pwd -P")).await;
    assert!(
        why.contains("is no folder of its own"),
        "through a link laid in a shared scratch it runs nothing: {why}"
    );
    assert_eq!(open_to(&elsewhere), 0o700, "what the link names is left");
}

/// A run a machine beside asks under a scratch kept each of `unshared` in
/// turn: it runs, and the quest's folder and its `tmp` are this account's
/// alone.
async fn nothing_is_shared_under(unshared: &[u32]) {
    for &unshared in unshared {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let link = a_machine_sharing(dir.path());
        let scratch = a_scratch_kept(dir.path(), unshared);
        let (_, said) = (link.run(handed_on(BESIDE, "pwd -P")).await).expect("it is taken");
        let (_, ended) = heard(said).await;
        assert_eq!(ended, Ran::Exited(0), "it ran");
        for made in [scratch.join(QUEST), scratch.join(QUEST).join("tmp")] {
            assert_eq!(
                open_to(&made) & 0o777,
                0o700,
                "under a scratch kept {unshared:o}, {} is this account's alone",
                made.display()
            );
        }
    }
}

// Our council 000156, 7 December 2026: a scratch open to its group
// that doesn't hand the group down shares nothing, and the two such
// modes that ask no bit of the kernel stood behind the probe with
// those that do, so where no folder keeps the bit no check asked
// whether the node opens its folders on a group's bits alone. These
// two a sandbox keeps and a Mac's build keeps, so they are asked
// wherever the tests run.
#[tokio::test]
async fn a_scratch_open_to_a_group_it_doesnt_hand_down_shares_nothing_anywhere() {
    nothing_is_shared_under(&[0o770, 0o755]).await;
}

// The same reading: an agents' machine that ran a quest's command before
// this keeps a scratch of it the node made for its own account alone, and
// one folder of the two may be a session's making. What this account
// made is opened as the scratch is shared the next time it is told,
// so a quest whose scratch stood before is no worse off than one with
// none, unless its `tmp` holds something; what is open already is left
// as it is. It is kept exactly as its scratch is, so a quest's folder
// this account made open to every account, as a folder made with no
// mode asked is, is shut to those outside the group. And each folder is kept as the one above it, whatever
// the scratch: a quest's folder a session shares with a group is one
// a launcher's account must enter the `tmp` of.
#[test]
fn a_scratch_the_node_made_for_itself_alone_is_opened_as_its_root_is_shared() {
    use std::os::unix::fs::DirBuilderExt;
    if !a_group_is_handed_down_here() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let tmp = scratch.join(QUEST).join("tmp");
    let mut alone = fs::DirBuilder::new();
    alone.recursive(true).mode(0o700);
    alone
        .create(&tmp)
        .expect("made before, for this account alone");
    keep(&scratch.join(QUEST), 0o755);
    keep(&tmp, 0o700);
    assert_eq!(temporary_of(&scratch, QUEST), Ok(tmp.clone()));
    for made in [scratch.join(QUEST), tmp] {
        assert_eq!(
            open_to(&made),
            0o2770,
            "{} is kept as the scratch is shared, and no wider",
            made.display()
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = a_scratch_kept(dir.path(), 0o700);
    fs::create_dir(scratch.join(QUEST)).expect("a session's making");
    keep(&scratch.join(QUEST), 0o2770);
    let tmp = scratch.join(QUEST).join("tmp");
    assert_eq!(temporary_of(&scratch, QUEST), Ok(tmp.clone()));
    assert_eq!(open_to(&tmp), 0o2770, "kept as the folder above it is");
    assert_eq!(open_to(&scratch), 0o700, "and its scratch as it was");
    // Only one holding nothing is opened at that name, as one the
    // node made for a run does, no other account having entered it.
    // An account of the group may rename what a shared quest's folder
    // holds, so another of this account's own closed folders can be
    // stood there; what it holds is then left to this account alone.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let tmp = scratch.join(QUEST).join("tmp");
    alone.create(&tmp).expect("another of this account's own");
    keep(&scratch.join(QUEST), 0o2770);
    keep(&tmp, 0o700);
    // A name begun with a dot holds it too, as what this account is
    // midway through writing is named.
    let held = tmp.join(".kept.taking-1");
    fs::write(&held, "for this account").expect("it holds something");
    assert_eq!(temporary_of(&scratch, QUEST), Ok(tmp.clone()));
    assert_eq!(open_to(&tmp), 0o700, "one holding something is left closed");
    fs::remove_file(&held).expect("it is emptied");
    assert_eq!(temporary_of(&scratch, QUEST), Ok(tmp.clone()));
    assert_eq!(open_to(&tmp), 0o2770, "and opened once it holds nothing");
}

// Which folder the node opens to a group was three guards in a row
// and a look at its mode, and two of the three no test could stand:
// a folder another account owns and an account outside the group
// both want root. So what turns each is one plain function, held
// here by a table: each guard alone leaves the folder as it is.
#[test]
fn only_a_folder_of_this_accounts_and_the_shared_group_is_opened() {
    use rustix::fs::Mode;
    const ACCOUNT: u32 = 1001;
    const GROUP: u32 = 1500;
    let alone = Mode::RWXU;
    let stood = |owner, group, kept| Stood { owner, group, kept };
    let account = |acts_as, others: &[u32]| Account {
        id: ACCOUNT,
        acts_as,
        others: others.to_vec(),
    };
    let of = account(ACCOUNT, &[GROUP]);
    let outside = account(ACCOUNT, &[GROUP + 1]);
    let table = [
        (
            stood(ACCOUNT, GROUP, alone),
            &of,
            true,
            "its own, the group's, and of the group",
        ),
        (
            stood(ACCOUNT, GROUP, alone),
            &account(GROUP, &[]),
            true,
            "of the group it acts as",
        ),
        (
            stood(ACCOUNT, GROUP, Mode::from_raw_mode(0o2700)),
            &of,
            true,
            "made below a shared one",
        ),
        (
            stood(ACCOUNT, GROUP, Mode::from_raw_mode(0o2777)),
            &of,
            true,
            "kept wider, so narrowed",
        ),
        (
            stood(ACCOUNT, GROUP, Mode::from_raw_mode(0o770)),
            &of,
            true,
            "handing no group down",
        ),
        (
            stood(ACCOUNT + 1, GROUP, alone),
            &of,
            false,
            "another account's",
        ),
        (stood(0, GROUP, alone), &of, false, "root's"),
        (
            stood(ACCOUNT, GROUP + 1, alone),
            &of,
            false,
            "of another group",
        ),
        (
            stood(ACCOUNT, ACCOUNT, alone),
            &of,
            false,
            "of the account's own group",
        ),
        (
            stood(ACCOUNT, GROUP, alone),
            &outside,
            false,
            "where the account isn't of the group",
        ),
        (
            stood(ACCOUNT, GROUP, alone),
            &account(ACCOUNT, &[]),
            false,
            "where the account has no other group",
        ),
        (stood(ACCOUNT, GROUP, SHARED), &of, false, "kept so already"),
        (
            stood(GROUP, ACCOUNT, alone),
            &of,
            false,
            "owner and group the wrong way round",
        ),
        (
            stood(ACCOUNT + 1, GROUP + 1, SHARED),
            &outside,
            false,
            "nothing of it holding",
        ),
    ];
    for (stood, account, opened, which) in table {
        assert_eq!(
            opens(stood, account, GROUP),
            opened,
            "a folder {which}: {stood:?}"
        );
    }
}

/// A folder of this account's kept as `mode` says, opened, with how
/// it stood; its temporary folder is kept with it.
fn a_folder_kept(mode: u32) -> (tempfile::TempDir, PathBuf, std::os::fd::OwnedFd, Stood) {
    use rustix::fs::{Mode, OFlags};
    use std::os::unix::fs::MetadataExt;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let below = dir.path().join("below");
    fs::create_dir(&below).expect("a folder of this account's");
    keep(&below, mode);
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    let folder = rustix::fs::open(&below, flags, Mode::empty()).expect("opened");
    let stood = Stood::of(&folder).expect("looked at");
    let shown = fs::metadata(&below).expect("it is there");
    assert_eq!(
        (stood.owner, stood.group),
        (shown.uid(), shown.gid()),
        "its owner and its group, each as itself"
    );
    (dir, below, folder, stood)
}

/// An account that owns what `stood` so and acts as its group.
fn its_account(stood: Stood) -> Account {
    Account {
        id: stood.owner,
        acts_as: stood.group,
        others: Vec::new(),
    }
}

// A mode the kernel didn't keep whole as it was set left a folder
// half opened with no word: its group let in, and what is made in it
// next shut to them, since the bit that hands the group down is the
// one dropped. Nothing read the mode back. Now it is, and a folder
// not kept as set is put back and refused, saying how it was set, how
// it was kept and how it is left. Until 7 December 2026 that last
// was said "as it stood" of whatever the first look saw, so one found
// half opened already was said to stand so; it is the mode read now.
#[test]
fn a_folder_the_kernel_didnt_keep_as_set_is_put_back_and_refused() {
    use rustix::fs::Mode;
    let (_dir, below, folder, stood) = a_folder_kept(0o700);
    let (account, group) = (its_account(stood), stood.group);
    let look = || Stood::of(&folder);
    // As the kernel sets a mode for an account outside the group.
    let dropping = |mode: Mode| rustix::fs::fchmod(&folder, mode.difference(Mode::SGID));
    let why = kept_shared(&account, group, look, dropping).expect_err("refused");
    assert_eq!(
        why, "set 2770, it was kept 0770, and is back at 0700",
        "it says how it was set, how it was kept and how it is left"
    );
    assert_eq!(open_to(&below), 0o700, "and it is as it stood");
    keep(&below, 0o770);
    let why = kept_shared(&account, group, look, dropping).expect_err("refused");
    assert_eq!(
        why, "set 2770, it was kept 0770, and is back at 0770",
        "one found half opened is said as it is left, never as how it should stand"
    );
    assert_eq!(open_to(&below), 0o770);
}

// The same: the put-back goes through the kernel that had just
// dropped a bit, and until 7 December 2026 it went unread, so a
// folder it didn't put back whole was said to be "put back as it
// stood". It is read back too, and the refusal says how the folder
// is left, as it does where it can't be put back or read at all.
#[test]
fn a_put_back_the_kernel_didnt_keep_either_says_how_the_folder_is_left() {
    use rustix::fs::Mode;
    use rustix::io::Errno;
    let (_dir, below, folder, stood) = a_folder_kept(0o700);
    let (account, group) = (its_account(stood), stood.group);
    let look = || Stood::of(&folder);
    // A bit dropped from each mode set: the one that hands the group
    // down from the first, the owner's leave to write from the next.
    let halved = |mode: Mode| {
        let lost = if mode == SHARED {
            Mode::SGID
        } else {
            Mode::WUSR
        };
        rustix::fs::fchmod(&folder, mode.difference(lost))
    };
    let why = kept_shared(&account, group, look, halved).expect_err("refused");
    assert_eq!(
        why,
        "set 2770, it was kept 0770, and is left 0500, since 0700 wasn't kept either"
    );
    assert_eq!(open_to(&below), 0o500, "left as the kernel kept it");
    // One that can't be put back says so, and how it is left: the
    // mode read after the put-back, which here is neither how it was
    // kept nor how it stood.
    keep(&below, 0o700);
    let stuck = |mode: Mode| {
        if mode == SHARED {
            rustix::fs::fchmod(&folder, mode.difference(Mode::SGID))
        } else {
            rustix::fs::fchmod(&folder, Mode::from_raw_mode(0o750))?;
            Err(Errno::PERM)
        }
    };
    let why = kept_shared(&account, group, look, stuck).expect_err("refused");
    assert_eq!(
        why,
        format!(
            "set 2770, it was kept 0770, and is left 0750, since it couldn't be put back: {}",
            Errno::PERM
        )
    );
    assert_eq!(open_to(&below), 0o750, "left as the kernel left it");
    // A mode that can't be set at all is refused with the kernel's word.
    keep(&below, 0o700);
    let unset = |_: Mode| Err(Errno::PERM);
    let why = kept_shared(&account, group, look, unset).expect_err("refused");
    assert_eq!(why, Errno::PERM.to_string());
    assert_eq!(open_to(&below), 0o700, "and nothing of it changed");
}

// The table holds what the guards decide, and until 7 December 2026
// nothing held that they are asked of the account a caller names: it
// swapped for a constant passed every case, each folder stood being
// this account's own, and whether the account is of the group was the
// real answer for whatever group a temporary folder got. So each is
// named here, and a folder one of them leaves is never set at all.
#[test]
fn a_folder_is_set_only_for_the_account_and_the_membership_named() {
    use rustix::fs::Mode;
    let (_dir, below, folder, stood) = a_folder_kept(0o700);
    let (owner, group) = (its_account(stood), stood.group);
    let another = Account {
        id: owner.id + 1,
        ..owner.clone()
    };
    let outside = Account {
        acts_as: group + 1,
        ..owner.clone()
    };
    for (account, group, set, which) in [
        (&owner, group, true, "of this account's, of its group"),
        (&another, group, false, "of another account's"),
        (&owner, group + 1, false, "of another group"),
        (&outside, group, false, "whose group this account isn't of"),
    ] {
        let asked = std::cell::Cell::new(false);
        let noted = |_: Mode| {
            asked.set(true);
            Err(rustix::io::Errno::PERM)
        };
        let kept = kept_shared(account, group, || Stood::of(&folder), noted);
        assert_eq!(asked.get(), set, "a folder {which}");
        assert_eq!(kept.is_ok(), !set, "a folder {which}: {kept:?}");
        assert_eq!(open_to(&below), 0o700, "a folder {which} is as it stood");
    }
}

// The same: whether an account is of a group is its own groups' word,
// the one it acts as and its others, and no other group's.
#[test]
fn an_account_is_of_its_own_groups_and_of_no_other() {
    let account = Account {
        id: 1001,
        acts_as: 1001,
        others: vec![100, 1500],
    };
    for group in [1001, 100, 1500] {
        assert!(account.of(group), "of {group}, one of its own");
    }
    for group in [0, 1, 1000, 1002, 1499, 1501, u32::MAX] {
        assert!(!account.of(group), "of {group}, none of its own");
    }
}

/// A look at `folder` that fails on its `nth`, as one that can't be
/// read then.
fn failing_on(
    folder: &std::os::fd::OwnedFd,
    nth: u32,
) -> impl Fn() -> rustix::io::Result<Stood> + '_ {
    let looked = std::cell::Cell::new(0);
    move || {
        looked.set(looked.get() + 1);
        if looked.get() == nth {
            Err(rustix::io::Errno::IO)
        } else {
            Stood::of(folder)
        }
    }
}

// The same: every look goes through the kernel too, and until 7
// December 2026 no case could fail one. A folder set and then not
// read back was refused with the kernel's bare word and left as set,
// no put-back tried; and one that couldn't be read after its put-back
// didn't say whether that put-back was taken. Each is said now, the
// folder put back wherever it was set.
#[test]
fn a_folder_that_cant_be_read_is_put_back_and_says_what_was_tried() {
    use rustix::fs::Mode;
    use rustix::io::Errno;
    let (_dir, below, folder, stood) = a_folder_kept(0o700);
    let (account, group) = (its_account(stood), stood.group);
    let dropping = |mode: Mode| rustix::fs::fchmod(&folder, mode.difference(Mode::SGID));
    let unasked = |_: Mode| -> rustix::io::Result<()> { panic!("nothing is set unlooked at") };
    let why = kept_shared(&account, group, failing_on(&folder, 1), unasked).expect_err("refused");
    assert_eq!(why, Errno::IO.to_string(), "one that can't be looked at");
    let why = kept_shared(&account, group, failing_on(&folder, 2), dropping).expect_err("refused");
    assert_eq!(
        why,
        format!(
            "set 2770, it couldn't be read back: {}, and is back at 0700",
            Errno::IO
        )
    );
    assert_eq!(open_to(&below), 0o700, "put back unread");
    let why = kept_shared(&account, group, failing_on(&folder, 3), dropping).expect_err("refused");
    assert_eq!(
        why,
        format!(
            "set 2770, it was kept 0770, and was set back to 0700 unread, \
             since it can't be read again: {}",
            Errno::IO
        )
    );
    assert_eq!(open_to(&below), 0o700, "put back all the same");
    let stuck = |mode: Mode| {
        if mode == SHARED {
            rustix::fs::fchmod(&folder, mode.difference(Mode::SGID))
        } else {
            Err(Errno::PERM)
        }
    };
    let why = kept_shared(&account, group, failing_on(&folder, 3), stuck).expect_err("refused");
    assert_eq!(
        why,
        format!(
            "set 2770, it was kept 0770, and could be neither put back ({}) \
             nor read again: {}",
            Errno::PERM,
            Errno::IO
        )
    );
    assert_eq!(open_to(&below), 0o770, "left as the kernel kept it");
}

// The same: a refusal names the folder refused. Until 7 December
// 2026 it named the quest's `tmp` whichever of the two it was, so a
// mode "left" was said of a folder not yet made where the quest's
// own was the one refused.
#[test]
fn a_refusal_names_the_folder_refused() {
    use rustix::fs::Mode;
    use std::os::fd::OwnedFd;
    if !a_group_is_handed_down_here() {
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let scratch = a_scratch_kept(dir.path(), 0o2770);
    let (quest, tmp) = (scratch.join(QUEST), scratch.join(QUEST).join("tmp"));
    let this = Account::this();
    // As the kernel sets that mode for an account outside the group.
    let drops = |folder: &OwnedFd, mode: Mode| {
        let lost = if mode == SHARED {
            Mode::SGID
        } else {
            Mode::empty()
        };
        rustix::fs::fchmod(folder, mode.difference(lost))
    };
    let refused = |folder: &Path| {
        format!(
            "{} couldn't be opened to the group the folder above it is shared with: \
             set 2770, it was kept 0770, and is back at {:04o}",
            folder.display(),
            open_to(folder)
        )
    };
    let why = temporary_as(&scratch, QUEST, &this, drops).expect_err("refused");
    assert_eq!(why, refused(&quest), "the quest's own");
    assert_eq!(open_to(&quest) & 0o777, 0o700, "which is closed again");
    assert!(!tmp.exists(), "and nothing is made in it");
    let sets = std::cell::Cell::new(0);
    let then_drops = |folder: &OwnedFd, mode: Mode| {
        sets.set(sets.get() + 1);
        if sets.get() == 1 {
            rustix::fs::fchmod(folder, mode)
        } else {
            drops(folder, mode)
        }
    };
    let why = temporary_as(&scratch, QUEST, &this, then_drops).expect_err("refused");
    assert_eq!(why, refused(&tmp), "its tmp");
    assert_eq!(open_to(&quest), 0o2770, "the quest's own opened before it");
    assert_eq!(open_to(&tmp) & 0o777, 0o700, "and the tmp closed again");
}

// The same: the account the guards are asked of is read once, from
// the kernel, and until 7 December 2026 the one case of it built what
// it expected from the calls the reading makes. It is held here to
// two other words: the owner of a folder this account makes, and what
// the kernel says of this process where it says it in words.
#[test]
fn the_account_read_is_the_one_the_kernel_and_a_folder_made_say() {
    use std::os::unix::fs::MetadataExt;
    let account = Account::this();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let made = fs::metadata(dir.path()).expect("it is there");
    assert_eq!(account.id, made.uid(), "the owner of what it makes");
    #[cfg(target_os = "linux")]
    {
        let status = fs::read_to_string("/proc/self/status").expect("its own status");
        let said = |name: &str| -> Vec<u32> {
            let line = status.lines().find_map(|line| line.strip_prefix(name));
            let ids = line.expect("its line").split_whitespace();
            ids.map(|id| id.parse().expect("an id")).collect()
        };
        assert_eq!(said("Uid:").get(1), Some(&account.id), "the one it acts as");
        assert_eq!(said("Gid:").get(1), Some(&account.acts_as), "its group");
        let (mut read, mut others) = (account.others.clone(), said("Groups:"));
        read.sort_unstable();
        others.sort_unstable();
        assert_eq!(read, others, "and its others, each of them");
    }
}

// The same: the two folders of a quest are opened as the account
// handed in, and until 7 December 2026 no case stood a scratch for
// any but this account, so its own word swapped in one call up
// passed them all. An account that doesn't own them, and one outside
// the group the scratch is shared with, leave both closed, made all
// the same; this account's own opens both.
#[test]
fn a_scratch_is_opened_only_as_the_account_handed_in() {
    use rustix::fs::Mode;
    use std::os::fd::OwnedFd;
    if !a_group_is_handed_down_here() {
        return;
    }
    let set = |folder: &OwnedFd, mode: Mode| rustix::fs::fchmod(folder, mode);
    let this = Account::this();
    // The group each scratch below is given as it is kept, which a
    // bare temporary folder's is not on a Mac.
    let group = rustix::process::getegid().as_raw();
    let another = Account {
        id: this.id + 1,
        ..this.clone()
    };
    let outside = Account {
        id: this.id,
        acts_as: group + 1,
        others: vec![group + 2],
    };
    for (account, opened, which) in [
        (&another, false, "another account"),
        (&outside, false, "an account outside its group"),
        (&this, true, "this account"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = a_scratch_kept(dir.path(), 0o2770);
        let tmp = scratch.join(QUEST).join("tmp");
        assert_eq!(
            temporary_as(&scratch, QUEST, account, set),
            Ok(tmp.clone()),
            "as {which} it is made"
        );
        for made in [scratch.join(QUEST), tmp] {
            let kept = open_to(&made);
            let (whole, alone) = (kept == 0o2770, kept & 0o777 == 0o700);
            assert_eq!(
                (whole, alone),
                (opened, !opened),
                "as {which}, {} is kept {kept:o}",
                made.display()
            );
        }
    }
}

/// What skiff says in its own facts of the runs it takes for the
/// machines beside it.
pub(super) fn says_beside(link: &Shared<Memory>) -> Value {
    let facts = serde_json::to_value(link.measure()).expect("its facts write");
    facts["beside"].clone()
}

/// Waits until skiff says `wanted` of the runs it takes for the machines
/// beside it: a place is given back a moment after a run's asker
/// hears how it ended.
async fn says_beside_in_time(link: &Shared<Memory>, wanted: &Value) {
    let saying = async {
        while says_beside(link) != *wanted {
            tokio::task::yield_now().await;
        }
    };
    let said = tokio::time::timeout(PATIENCE, saying).await;
    assert!(
        said.is_ok(),
        "it says {wanted} in time, not {}",
        says_beside(link)
    );
}

// The person's words, 6 December 2026, passed on by WCJQSG (a4abfcb4):
// "i go days and sometimes a week without seeing anything actually
// wired through". A build a full room's door turns away runs on the
// room beside it, and until now only that room's record of runs said
// so. A room says in its own facts, which every machine of the realm
// hears, how many runs go on it for each room beside and how many it
// has taken since its node started, so the machine the person works
// on can say where such a build went. One that has taken none says
// nothing of it, as every node before this one does.
#[tokio::test]
async fn a_machine_says_what_it_runs_for_the_machines_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    assert_eq!(says_beside(&link), Value::Null, "none taken, none said");
    let facts = serde_json::to_value(link.measure()).expect("its facts write");
    assert!(facts.get("beside").is_none(), "nor said as null: {facts}");
    // One refused once its place was counted never began, so it is
    // none taken: a quest this machine doesn't share begins nowhere.
    let unshared = Run {
        quest: Some("QEST-20261206-UNSHRD".to_owned()),
        ..handed_on(BESIDE, GOES_ON)
    };
    let why = refused(&link, unshared.clone()).await;
    assert!(
        why.contains("begins nowhere"),
        "it is refused where it would begin, its place counted: {why}"
    );
    assert_eq!(
        says_beside(&link),
        Value::Null,
        "one refused as it would begin is none taken"
    );
    let (_, going) = (link.run(handed_on(BESIDE, GOES_ON)).await).expect("it is taken");
    assert_eq!(
        says_beside(&link),
        json!({"going": {BESIDE: 1}, "ran": 1}),
        "one goes for the room that asked"
    );
    // Each machine's are counted as its own, two machines at once.
    let (_, second) = (link.run(handed_on(BESIDE, GOES_ON)).await).expect("it is taken");
    let (_, third) = (link.run(handed_on(OTHERS[1], GOES_ON)).await).expect("it is taken");
    assert_eq!(
        says_beside(&link),
        json!({"going": {BESIDE: 2, OTHERS[1]: 1}, "ran": 3}),
        "two go for one room and one for another"
    );
    let (_, quick) = (link.run(handed_on(OTHERS[0], "true")).await).expect("it is taken");
    let (_, ended) = heard(quick).await;
    assert_eq!(ended, Ran::Exited(0), "another room's ran to its end");
    says_beside_in_time(
        &link,
        &json!({"going": {BESIDE: 2, OTHERS[1]: 1}, "ran": 4}),
    )
    .await;
    drop(second);
    says_beside_in_time(
        &link,
        &json!({"going": {BESIDE: 1, OTHERS[1]: 1}, "ran": 4}),
    )
    .await;
    drop((going, third));
    says_beside_in_time(&link, &json!({"ran": 4})).await;
    // One refused is none taken, before its place is counted or after.
    let unlet = Run {
        quest: None,
        ..handed_on(BESIDE, "true")
    };
    refused(&link, unlet).await;
    refused(&link, unshared).await;
    assert_eq!(
        says_beside(&link),
        json!({"ran": 4}),
        "one refused isn't counted"
    );
}

// The same row: a machine beside's runs are counted apart from what this
// machine's own sessions ask, four at once for one machine and eight for
// all of them, so no sibling fills an agents' machine its own sessions work
// on, and a place is free again once a run's asker lets go of it.
#[tokio::test]
async fn a_machine_besides_runs_are_counted_apart_and_capped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    // One that ended, and five refused once counted, hold no place.
    let said = taken(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert_eq!(heard(said).await.1, Ran::Exited(0), "one runs to its end");
    for _ in 0..5 {
        let unshared = Run {
            quest: Some("QEST-20261206-UNSHRD".to_owned()),
            ..handed_on(BESIDE, GOES_ON)
        };
        let why = refused(&link, unshared).await;
        assert!(
            why.contains("begins nowhere"),
            "refused once counted: {why}"
        );
    }
    let mut going = Vec::new();
    for _ in 0..4 {
        going.push(taken(&link, handed_on(BESIDE, GOES_ON)).await);
    }
    let fifth = refused(&link, handed_on(BESIDE, GOES_ON)).await;
    assert!(
        fifth.contains("4 runs for it go here already"),
        "a fifth for one room at once is refused: {fifth}"
    );
    for _ in 0..4 {
        // Another machine's are counted apart from wren's.
        going.push(taken(&link, handed_on(OTHERS[0], GOES_ON)).await);
    }
    let ninth = refused(&link, handed_on(OTHERS[1], GOES_ON)).await;
    assert!(
        ninth.contains("8 runs for rooms beside go here already"),
        "a ninth for all of them at once is refused: {ninth}"
    );
    let (_, said) = (link.run(run_of("skiff", SAYS_ITS_FENCE)).await)
        .expect("what is asked here is no room beside's, so it counts against none");
    assert_eq!(heard(said).await.1, Ran::Exited(0), "and runs to its end");
    // Wren's first is let go, as its link dropping lets it go, and
    // its place is free once it has stopped.
    drop(going.remove(0));
    let said = taken(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert_eq!(heard(said).await.1, Ran::Exited(0), "and the next runs");
}

// A place is given back once its run has stopped, not once it is asked
// to, and its run is all it started here: one that leaves work going
// past the word to end is counted until that is killed, so an agents'
// machine that asks and lets go over and over still runs four at once and
// no more.
#[tokio::test]
async fn a_machine_besides_run_is_counted_until_it_has_stopped() {
    // It ends at the word to, leaving one it started that is deaf to
    // that word, and gone by itself only long after the place must be
    // free, if nothing kills it.
    const DEAF: &str = "(trap '' TERM; echo deaf; exec sleep 60) & wait";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let mut deaf = taken(&link, handed_on(BESIDE, DEAF)).await;
    let first = tokio::time::timeout(PATIENCE, deaf.recv()).await;
    assert!(
        matches!(first, Ok(Some(Ran::Out(_)))),
        "it says it is deaf to the word to end: {first:?}"
    );
    let mut going = Vec::new();
    for _ in 0..3 {
        going.push(taken(&link, handed_on(BESIDE, GOES_ON)).await);
    }
    drop(deaf);
    // Asked for every so often, not as fast as the node can refuse.
    let often = Duration::from_millis(50);
    let early = async {
        while link.run(handed_on(BESIDE, SAYS_ITS_FENCE)).await.is_err() {
            tokio::time::sleep(often).await;
        }
    };
    assert!(
        (tokio::time::timeout(run::GRACE / 5, early).await).is_err(),
        "let go, it still goes, so it keeps its place"
    );
    let killed = async {
        loop {
            if let Ok((_, said)) = link.run(handed_on(BESIDE, SAYS_ITS_FENCE)).await {
                break said;
            }
            tokio::time::sleep(often).await;
        }
    };
    // Well before it would end by itself.
    let said = (tokio::time::timeout(run::GRACE * 2, killed).await)
        .expect("its place is free once it is killed");
    assert_eq!(heard(said).await.1, Ran::Exited(0), "and the next runs");
}

// A run's place and its bounds are of the run whole. One that puts its
// work behind it and ends would else keep no place and outlast its two
// hours, asked over and over: so what it started and left going as it
// ended goes with it, before its asker hears that it ended.
#[tokio::test]
async fn a_machine_besides_run_leaves_nothing_going_as_it_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let kept = dir
        .path()
        .join("scratch")
        .join(QUEST)
        .join("tmp")
        .join("pid");
    let leaves = "sleep 60 > /dev/null 2>&1 & echo $! > pid";
    let said = taken(&link, handed_on(BESIDE, leaves)).await;
    assert_eq!(heard(said).await.1, Ran::Exited(0), "it ends at once");
    // Here the dead answer for their group until they are reaped, so
    // a run heard to have ended was waited out, and nothing of it
    // is left by then. A Mac may answer for the dead a moment more.
    #[cfg(target_os = "linux")]
    assert_eq!(
        rustix::process::test_kill_process(left(&kept)),
        Err(rustix::io::Errno::SRCH),
        "and what it left going is gone by then"
    );
    // Long before it would end by itself.
    gone(&kept).await;
    // What it left going may hold the run's outputs open, as work
    // put behind a script with no more care does: that goes as its
    // leader ends too, so its asker isn't left waiting on it, nor its
    // place kept, until it is done.
    let holds = "sleep 60 & echo $! > pid";
    let said = taken(&link, handed_on(BESIDE, holds)).await;
    let ended = heard(said).await.1;
    assert_eq!(ended, Ran::Exited(0), "it ends at once, whatever it left");
    gone(&kept).await;
}

// What a run started may leave its group, which is its fence's to
// end, and never wait on what it started before it left: the dead it
// left in the group answer for as long as it lives, and no kill ends
// the dead. They hold nothing, so a grace on from the kill the run
// has ended: its asker is told how, and its place is free, not kept
// for as long as what left goes on. Until then what answers may be
// alive, so the run hasn't ended, and its asker isn't told it has.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_machine_besides_run_has_ended_though_its_dead_are_never_reaped() {
    // One it started leaves the group, having started another that
    // stays, and says so; its leader ends once it has.
    const LEAVES: &str = "(sh -c 'sleep 30 & exec setsid sh -c \"echo \\$\\$ > pid; exec sleep 60\"') \
                          > /dev/null 2>&1 & while [ ! -s pid ]; do sleep 0.1; done";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let kept = dir
        .path()
        .join("scratch")
        .join(QUEST)
        .join("tmp")
        .join("pid");
    let mut said = taken(&link, handed_on(BESIDE, LEAVES)).await;
    let early = tokio::time::timeout(run::GRACE / 2, said.recv()).await;
    assert!(
        early.is_err(),
        "while its group answers within the grace it hasn't ended: {early:?}"
    );
    let ended = tokio::time::timeout(run::GRACE * 2, said.recv()).await;
    let ends = rustix::process::kill_process(left(&kept), rustix::process::Signal::KILL);
    assert!(
        matches!(ended, Ok(Some(Ran::Exited(0)))),
        "it has ended though its dead are there still: {ended:?}"
    );
    assert_eq!(ends, Ok(()), "which what left its group, going on, kept so");
}

// The same row: what comes back is bounded. A run that says more than
// sixteen mebibytes, on its two outputs together, is stopped, its
// process gone, and its asker told why, never sent more; one that
// says just that much is left to its end. KP0L6A's bar (548d700a) is
// that it stops at the bound, not one past, so the edge is a byte.
#[tokio::test]
async fn a_machine_besides_run_is_stopped_once_it_says_too_much() {
    const MOST: usize = 16 * 1024 * 1024;
    const HALF: usize = MOST / 2;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let kept = dir
        .path()
        .join("scratch")
        .join(QUEST)
        .join("tmp")
        .join("pid");
    let whole = format!("head -c {HALF} /dev/zero; head -c {HALF} /dev/zero >&2");
    let said = taken(&link, handed_on(BESIDE, &whole)).await;
    assert_eq!(
        heard_of_both(said).await,
        (MOST, Ran::Exited(0)),
        "one that says the most, half on each output, says it whole"
    );
    let (over, more) = (MOST + 1, HALF + 1);
    for (floods, stops) in [
        (format!("exec head -c {over} /dev/zero"), false),
        (format!("exec head -c {over} /dev/zero >&2"), false),
        (
            format!("head -c {HALF} /dev/zero; exec head -c {more} /dev/zero >&2"),
            false,
        ),
        // Far past the bound, so it ends only by being stopped.
        (
            "echo $$ > pid; exec head -c 40000000 /dev/zero".to_owned(),
            true,
        ),
        (
            "echo $$ > pid; exec head -c 40000000 /dev/zero >&2".to_owned(),
            true,
        ),
    ] {
        let said = taken(&link, handed_on(BESIDE, &floods)).await;
        let (bytes, ended) = heard_of_both(said).await;
        assert!(
            bytes <= MOST,
            "{floods}: no more than the most is handed on: {bytes}"
        );
        assert!(
            matches!(&ended, Ran::Failed(why) if why.contains("said more than 16 MiB")),
            "{floods}: it is stopped, and says why: {ended:?}"
        );
        if stops {
            gone(&kept).await;
        }
    }
}

// And the run is bounded in time: one going two hours is stopped and
// its asker told why. The clock here is the test's, so the two hours
// pass the moment nothing else is left to do.
#[tokio::test(start_paused = true)]
async fn a_machine_besides_run_is_stopped_once_it_runs_too_long() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let began = tokio::time::Instant::now();
    // Gone by itself soon, so a bound that never came fails this in
    // seconds: the test's clock can bound no wait of its own here.
    let goes = handed_on(BESIDE, "exec sleep 30");
    let (_, mut said) = link.run(goes).await.expect("taken");
    let ended = loop {
        match said.recv().await {
            Some(Ran::Out(_) | Ran::Err(_)) => {}
            Some(ended) => break ended,
            None => panic!("the run says how it ended"),
        }
    };
    assert!(
        matches!(&ended, Ran::Failed(why) if why.contains("ran longer than two hours")),
        "it is stopped, and says why: {ended:?}"
    );
    let most = Duration::from_secs(2 * 60 * 60);
    assert!(
        began.elapsed() >= most && began.elapsed() < most + Duration::from_secs(60),
        "at its two hours, no sooner and no later: {:?}",
        began.elapsed()
    );
}

// The row holds wherever the mark lets a run go. An agents' machine a
// person works on ran a machine beside's as any run a proven machine asks:
// where it named, counted with nothing and bounded by nothing. It holds one
// so marked to the same as a machine no person works on does, and still
// believes the mark of none but a link's end.
#[tokio::test]
async fn a_machine_a_person_works_on_holds_a_machine_besides_run_to_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut link = a_machine_sharing_where(dir.path(), true);
    let says = "echo ${FENCED:-unfenced}; pwd -P";
    let (_, said) = (link.run(handed_on(BESIDE, says)).await).expect("it is taken");
    let scratch = dir.path().join("scratch").join(QUEST).join("tmp");
    let real = fs::canonicalize(&scratch).expect("its quest's scratch was made");
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        format!("strict\n{}\n", real.display()),
        "strictly fenced, begun in the scratch of its quest"
    );
    let named = Run {
        folder: Some(std::env::temp_dir()),
        ..handed_on(BESIDE, SAYS_ITS_FENCE)
    };
    let why = refused(&link, named).await;
    assert!(
        why.contains("names a folder to run in"),
        "one naming a folder runs nothing: {why}"
    );
    let mut going = Vec::new();
    for _ in 0..4 {
        going.push(taken(&link, handed_on(BESIDE, GOES_ON)).await);
    }
    let fifth = refused(&link, handed_on(BESIDE, GOES_ON)).await;
    assert!(
        fifth.contains("4 runs for it go here already"),
        "a fifth for one room at once is refused: {fifth}"
    );
    drop(going);
    // A session's process forked away from the pi that fenced it.
    link.client = Some(50);
    link.client_started = Some(500);
    let why = refused(&link, handed_on(BESIDE, SAYS_ITS_FENCE)).await;
    assert!(
        why.contains("only a link to another machine says a run was asked from there"),
        "an agent here saying a link proved its run runs nothing, as before: {why}"
    );
}

/// What `link`'s machine declares, as it is written.
pub(super) fn declared(link: &Shared<Memory>) -> Value {
    let said = fs::read(&link.declared).expect("it declares");
    serde_json::from_slice(&said).expect("it is JSON")
}

/// The words every strictly fenced run goes through on `link`'s
/// machine: its launcher's stand-in, a shell and its script.
pub(super) fn strict_runs(link: &Shared<Memory>) -> Vec<String> {
    let runs = declared(link)["fence"]["strict"]["runs"].clone();
    serde_json::from_value(runs).expect("its strict fence's words")
}

/// Declares on `link` the words a strictly fenced run a machine beside asks
/// goes through; none of them where `beside` is null.
fn declares_beside(link: &Shared<Memory>, beside: &Value) {
    let mut said = declared(link);
    said["fence"]["strict"]["runs_beside"] = beside.clone();
    fs::write(
        &link.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

// KP0L6A, 6 December 2026 (6ed7477d), on a room beside's run whose
// first word is the realm's agent: it would start a session no cell
// counts, and only the launcher can refuse it, which until now was
// never told a run was a room beside's. A machine declares the words
// such a run goes through, and its node puts every one through them,
// whatever the run says, so its launcher knows.
#[tokio::test]
async fn a_machine_besides_run_goes_through_the_words_declared_for_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing(dir.path());
    let runs = strict_runs(&link);
    // The stand-in's script tells what it starts, as a launcher told
    // a run is a machine beside's knows it.
    let mut told = runs.clone();
    told[2].insert_str(0, "export BESIDE=told; ");
    declares_beside(&link, &json!(told));
    let says = "echo ${FENCED:-unfenced} ${BESIDE:-untold}";
    let strict = By::Agent(crate::declared::Kind::Strict);
    for by in [Some(strict), None, Some(By::Person)] {
        let asked = Run {
            by,
            ..handed_on(BESIDE, says)
        };
        let (_, said) = link.run(asked).await.expect("it is taken");
        let (out, _) = heard(said).await;
        assert_eq!(
            String::from_utf8_lossy(&out),
            "strict told\n",
            "one saying {by:?} goes through the words declared for a room beside's run"
        );
    }
    let makers = Run {
        from: Some("tern".to_owned()),
        by: Some(strict),
        made: true,
        ..run_of("skiff", says)
    };
    let (_, said) = link.run(makers).await.expect("its maker's is taken");
    let (out, _) = heard(said).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        "strict untold\n",
        "a run no room beside asked goes through the words every other does"
    );
    // Words declared for one are held to all the others are: where
    // they are unfit the run is refused, never put through the others,
    // which would start what its launcher was to refuse.
    let outside = dir.path().join("fence");
    fs::write(&outside, "#!/bin/sh\nexec \"$@\"\n").expect("a program is written");
    let outside = outside.display().to_string();
    let (ended, unended) = runs.split_last().expect("they end");
    let spares = [unended, &["--shared-tree".to_owned(), ended.clone()]].concat();
    // Words declared as none at all are unfit as any are. Each
    // refusal names the words that were read, which aren't the ones
    // every other run goes through.
    let unfit = [
        (unended.to_vec(), "doesn't end with --"),
        (vec![outside, ended.clone()], "isn't in the Nix store"),
        (spares, "spares a tree"),
        (Vec::new(), "declares no way to run"),
    ];
    for (words, why) in unfit {
        declares_beside(&link, &json!(words));
        let refused = refused(&link, handed_on(BESIDE, says)).await;
        assert!(
            refused.contains(why) && refused.contains("`runs_beside`"),
            "{why}: {refused}"
        );
    }
    // Words that aren't a list of words spoil the fence they stand
    // in, as the others do misshapen, so such a run is refused too,
    // as by a machine that declares no fence.
    for misshapen in [json!("fence --"), json!(false), json!([ended, 1])] {
        declares_beside(&link, &misshapen);
        let refused = refused(&link, handed_on(BESIDE, says)).await;
        assert!(
            refused.contains("declares no way to run") && !refused.contains("`runs_beside`"),
            "{misshapen}: {refused}"
        );
    }
    // A machine is weighed for such a run by the words every other
    // goes through: fit words for a machine beside's don't stand in for
    // unfit ones there, and the refusal names what is unfit.
    let mut said = declared(&link);
    said["fence"]["strict"]["runs"] = json!(unended);
    said["fence"]["strict"]["runs_beside"] = json!(told);
    let written = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, written).expect("this machine's declaration is written");
    let weighed = refused(&link, handed_on(BESIDE, says)).await;
    assert!(
        weighed.contains("doesn't end with --") && !weighed.contains("`runs_beside`"),
        "unfit words every other run goes through: {weighed}"
    );
    said["fence"]["strict"]["runs"] = json!(runs);
    let written = serde_json::to_vec(&said).expect("it is JSON");
    fs::write(&link.declared, written).expect("this machine's declaration is written");
    // One that declares none for it runs it as before.
    declares_beside(&link, &Value::Null);
    let (_, said) = (link.run(handed_on(BESIDE, says)).await).expect("it is taken");
    let (out, _) = heard(said).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        "strict untold\n",
        "through the words every strictly fenced run goes through"
    );
    // An agents' machine a person works on puts one through the same words.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_sharing_where(dir.path(), true);
    let mut told = strict_runs(&link);
    told[2].insert_str(0, "export BESIDE=told; ");
    declares_beside(&link, &json!(told));
    let (_, said) = (link.run(handed_on(BESIDE, says)).await).expect("it is taken");
    let (out, _) = heard(said).await;
    assert_eq!(
        String::from_utf8_lossy(&out),
        "strict told\n",
        "where a person works too"
    );
}
