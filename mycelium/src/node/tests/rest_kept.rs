//! What keeps a rest honest once links rest: a rest goes with the way
//! that waited on it, none is taken while something is asked of its
//! machine, and a start that names a machine at rest dials it though
//! its link also ended lately. And what a way in said its machine
//! rests by goes with the way as it is taken out, though the way's
//! words have moved since it began.

use super::rests_more::{MACHINES, linking};
use super::*;

/// Why the node lets a link rest, as these cases ask one.
const WHY: &str = "nothing is on it, and a room beside names it";

/// How often the log of this test's thread says `line`.
fn times_said(line: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|one| *one == line).count()
}

/// A way to wren kept linked by a node of skiff's.
struct Way {
    /// What keeps it linked.
    keeping: tokio::task::JoinHandle<Linked>,
    /// The rests it shares.
    at_rest: link::at_rest::AtRest,
    /// Told at each dial.
    dials: mpsc::UnboundedReceiver<tokio::time::Instant>,
    /// What names its machine, for as long as this is kept.
    _naming: link::discovery::Naming,
}

/// A way to wren kept linked by a node of skiff's, in `dir`.
fn kept_way(dir: &Path) -> Way {
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (store, refusals) = (Memory::default(), Refusals::default());
    let (dialled, dials) = mpsc::unbounded_channel();
    let way = Saying {
        named: true,
        ..Saying::gone(dialled, true)
    };
    let (naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store,
        membership,
        (None, starting_in(dir), refusals.clone()),
        Whose::Given(named),
        || false,
    ));
    Way {
        keeping,
        at_rest: refusals.at_rest,
        dials,
        _naming: naming,
    }
}

/// Waits for a way's next dial, told on `dials`, as long as a test
/// waits.
async fn a_dial(dials: &mut mpsc::UnboundedReceiver<tokio::time::Instant>) {
    let dial = tokio::time::timeout(PATIENCE, dials.recv()).await;
    let said = crate::lines::said();
    let came = matches!(dial, Ok(Some(_)));
    assert!(came, "the way dials in time: {dial:?}, its log: {said:?}");
}

/// Waits until `holds`, as long as a test waits.
async fn until_it(holds: impl Fn() -> bool, what: &str) {
    let waiting = async {
        while !holds() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    assert!(
        tokio::time::timeout(PATIENCE, waiting).await.is_ok(),
        "{what}: {:?}",
        crate::lines::said()
    );
}

// An agents' machine the node made is let go by what keeps it while its way
// waits on its rest: the way is dropped, and its rest, left standing, was
// said dialled again of a machine that was gone, and dropped the first link
// of a machine made again under the name, unsaid.
#[tokio::test(start_paused = true)]
async fn a_rest_goes_with_the_way_that_waited_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut way = kept_way(dir.path());
    a_dial(&mut way.dials).await;
    assert!(way.at_rest.ask("wren", WHY), "its rest is asked");
    let at_rest = way.at_rest.clone();
    until_it(
        || at_rest.of_machine("wren").is_some(),
        "its way takes the rest",
    )
    .await;

    way.keeping.abort();
    let _ended = way.keeping.await;

    assert_eq!(
        way.at_rest.of_machine("wren"),
        None,
        "its rest went with its way"
    );
    let why = "no room whose link is kept names it now";
    assert!(
        !way.at_rest.dial("wren", why),
        "so nothing says a dial of a room that is gone"
    );
}

// A rest asked while something is asked of the machine drops no
// link: the way hears the rest, takes none, and keeps its link, one
// line in the log saying so; asked again with nothing asked of the
// machine, it rests.
#[tokio::test(start_paused = true)]
async fn a_rest_asked_as_something_is_asked_of_the_machine_drops_no_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut way = kept_way(dir.path());
    a_dial(&mut way.dials).await;
    let asked = way.at_rest.asked_of("wren");

    assert!(way.at_rest.ask("wren", WHY), "its rest is asked");
    let line = "wren's link is not let rest: something is asked of it now";
    until_it(|| times_said(line) == 1, "the rest is taken back, said").await;
    assert_eq!(way.at_rest.of_machine("wren"), None, "it rests not");

    drop(asked);
    assert!(way.at_rest.ask("wren", WHY), "asked again");
    let at_rest = way.at_rest.clone();
    until_it(
        || at_rest.of_machine("wren").is_some(),
        "with nothing asked of it, its way takes the rest",
    )
    .await;
    assert_eq!(times_said(line), 1, "and the line was said the once");
    way.keeping.abort();
}

// A start that names a machine at rest dials it, though its link
// also ended lately: the ending was looked at first, and where it
// said the link dropped the rest was never dialled, so the start
// waited for a link nothing was bringing back. And the log says of
// such a link that it was let rest, not that it dropped.
#[tokio::test]
async fn a_start_dials_a_machine_at_rest_though_its_link_also_ended_lately() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut claims) = linking(dir.path(), &MACHINES);
    let now = jiff::Timestamp::now();
    let wren = (MACHINES.iter().position(|one| *one == "wren")).expect("a machine of the kit");
    drop(claims.remove(wren));
    (shared.store.mark_ended("wren", now.as_millisecond())).expect("its ending is kept");
    (shared.store.mark_ended("tern", now.as_millisecond())).expect("its ending is kept");
    assert!(shared.at_rest.ask("wren", WHY), "its rest is asked");
    shared
        .at_rest
        .taken("wren", now.as_second())
        .expect("and taken");

    let since = now.as_millisecond() - 1;
    assert_eq!(
        shared.start_awaits("wren", since),
        Some("which was let rest"),
        "waited for as a link let rest"
    );
    assert_eq!(shared.at_rest.of_machine("wren"), None, "and dialled");
    assert_eq!(
        times_said("wren's link, let rest, is dialled again: a start names it"),
        1,
        "said once: {:?}",
        crate::lines::said()
    );
    assert_eq!(
        shared.start_awaits("tern", since),
        Some("which dropped lately"),
        "one that only dropped is waited for as before"
    );
    assert_eq!(
        shared.start_awaits("gull", since),
        None,
        "and one that neither rested nor dropped isn't waited for"
    );
}

/// A way in to wren that says its machine is stopped ([`stopped`]),
/// whose words for a terminal there are others once `moved` is set,
/// as a provider's are once a links file names its program by
/// another path.
struct Moving {
    /// The way it stands in for.
    way: Saying,
    /// Set once its words are others.
    moved: Arc<std::sync::atomic::AtomicBool>,
}

impl Dial for Moving {
    fn describe(&self) -> String {
        self.way.describe()
    }

    fn machine(&self) -> Option<String> {
        self.way.machine()
    }

    fn lasting(&self) -> Option<String> {
        self.way.lasting()
    }

    fn dial(&self, realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        self.way.dial(realm)
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        if self.moved.load(std::sync::atomic::Ordering::SeqCst) {
            let mut there = vec!["into-wren-by-another-path".to_owned()];
            there.extend_from_slice(words);
            return there;
        }
        self.way.there(words)
    }
}

// What a way in said its machine rests by is kept under the words the
// way began with, for a node that starts again to read. A provider's
// words follow its links file, so a way taken out after they moved
// forgets the rest by the words it began with: under the words it has
// then nothing is kept, and the rest would stay for a line put back
// by the first path to wait behind.
#[tokio::test(start_paused = true)]
async fn a_way_taken_out_as_its_machine_rests_forgets_the_rest_though_its_words_moved_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (dialled, mut dials) = mpsc::unbounded_channel();
    let refusals = || Refusals::kept_in(dir.path().join("refused"));
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let moved = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let way = Moving {
        way: stopped(dialled),
        moved: Arc::clone(&moved),
    };
    let (naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        Memory::default(),
        membership,
        (None, starting_in(dir.path()), refusals()),
        Whose::Given(named),
        || false,
    ));
    a_dial(&mut dials).await;
    rest_kept(&refusals()).await;

    moved.store(true, std::sync::atomic::Ordering::SeqCst);
    naming.unname();
    let ended = tokio::time::timeout(PATIENCE, keeping)
        .await
        .expect("named no more, its link ends")
        .expect("the link's task ends well");

    assert_eq!(ended, Linked::Unnamed, "as one nothing names");
    assert_eq!(
        refusals().rested(&["into-wren".to_owned()]),
        None,
        "the rest kept under the words the way began with is forgotten"
    );
}
