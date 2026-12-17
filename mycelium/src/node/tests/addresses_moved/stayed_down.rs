//! The tests of what the log says of a way that has stayed down.
//! Every failed dial is said, and a machine that moves between
//! networks fails some, so those lines tell nothing apart; a way no
//! link has stood over for five minutes while another link of the
//! node's stood is what hurts, and the first dial to fail then says
//! so, once. A machine with no network fails every way at once, so
//! time with no other link standing counts for nothing. Time stands
//! still in each but for what the test waits on.

use std::sync::atomic::{AtomicBool, Ordering};

use super::*;

/// What the log says of a way that has stayed down, each line whole.
fn said_down() -> Vec<String> {
    crate::lines::said_holding(" has stayed down ")
}

/// A way in to wren whose first dial brings a link up, which stands
/// until `drops` is told, and whose every later dial reaches nothing.
struct Dropped {
    /// The way it is in all but how it is dialled.
    way: Placed,
    dialled: AtomicBool,
    drops: Arc<Notify>,
}

impl Dial for Dropped {
    fn describe(&self) -> String {
        self.way.describe()
    }

    fn machine(&self) -> Option<String> {
        self.way.machine()
    }

    fn lasting(&self) -> Option<String> {
        self.way.lasting()
    }

    fn dial(&self, _realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        if self.dialled.swap(true, Ordering::SeqCst) {
            return std::future::ready(Err(io::Error::new(
                io::ErrorKind::NetworkUnreachable,
                "no network reaches wren",
            )));
        }
        let (near, far) = tokio::io::duplex(1 << 16);
        let drops = Arc::clone(&self.drops);
        tokio::spawn(async move {
            tokio::select! {
                () = wrens_end(far, true) => {}
                () = drops.notified() => {}
            }
        });
        let mut connection = piped(near);
        connection.named = Some(Arc::clone(&self.way.named));
        connection.way = self.lasting();
        std::future::ready(Ok(connection))
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        self.way.there(words)
    }
}

/// Skiff's node keeping a way in to wren over `store` from now,
/// whose every dial fails at once; it is given up as this is dropped.
struct Failing {
    keeping: tokio::task::JoinHandle<Linked>,
    _dir: tempfile::TempDir,
}

impl Drop for Failing {
    fn drop(&mut self) {
        self.keeping.abort();
    }
}

/// [`Failing`], over `store`.
fn failing(store: Memory) -> Failing {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let way = Unreachable {
        dialled: mpsc::unbounded_channel().0,
        fails: Fails::Dialling(Duration::ZERO),
    };
    let (starting, _asks) = asking_in(dir.path());
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store,
        membership,
        (None, starting, Refusals::default()),
        Whose::Given(named),
        || false,
    ));
    Failing { keeping, _dir: dir }
}

/// The claim of heron held in `store`, as a link this node dialled
/// to heron holds it while it stands.
fn heron_linked(store: &Memory) -> store::Claim {
    let claim = store.claim("heron").expect("wanted the claim asked for");
    claim.expect("wanted heron's claim free to take")
}

#[tokio::test(start_paused = true)]
async fn a_way_no_link_stood_over_says_once_that_it_has_stayed_down_five_minutes() {
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let _way = failing(store);
    // Nine dials fail meanwhile, each wait twice the last up to a
    // minute.
    tokio::time::sleep(Duration::from_secs(250)).await;
    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "nine failed dials in 250 seconds say nothing of a way that has stayed down"
    );

    // The tenth dial fails meanwhile, 302 seconds after the first.
    tokio::time::sleep(Duration::from_secs(60)).await;

    let stayed = "the link over a provider's way in to wren has stayed down 5 minutes while \
                  another link of this node's stood: it hasn't stood since this node started, \
                  and this node goes on dialling it";
    assert_eq!(
        said_down(),
        [stayed],
        "the dial that fails five minutes on, heron linked the while, says the way has \
         stayed down and that no link stood over it"
    );
    // Ten more dials fail meanwhile, a minute apart.
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert_eq!(
        said_down(),
        [stayed],
        "no dial after it says so again while the way is still down"
    );
}

#[tokio::test(start_paused = true)]
async fn a_way_whose_link_dropped_says_it_has_stayed_down_since_that_link_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let drops = Arc::new(Notify::new());
    let way = Dropped {
        way: Placed {
            dialled: mpsc::unbounded_channel().0,
            named: Arc::default(),
            answering: true,
        },
        dialled: AtomicBool::new(false),
        drops: Arc::clone(&drops),
    };
    let (starting, _asks) = asking_in(dir.path());
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let (_naming, named) = link::discovery::naming(1);
    let keeping = tokio::spawn(keep_linked(
        Arc::new(way),
        store.clone(),
        membership,
        (None, starting, Refusals::default()),
        Whose::Given(named),
        || false,
    ));
    tokio::time::timeout(PATIENCE, async {
        while store.admitted_at("wren").is_none() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the link comes up");
    // The link stands meanwhile, as one does before it drops.
    tokio::time::sleep(Duration::from_secs(20)).await;

    drops.notify_one();
    // Each dial since the drop fails meanwhile, none five minutes on.
    tokio::time::sleep(Duration::from_secs(290)).await;
    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "a way down under five minutes since its link stood says nothing of staying down"
    );
    // The first dial five minutes on from the drop fails meanwhile.
    tokio::time::sleep(Duration::from_secs(120)).await;
    keeping.abort();

    assert_eq!(
        said_down(),
        [
            "the link over a provider's way in to wren has stayed down 5 minutes while \
             another link of this node's stood: it stood before, and this node goes on \
             dialling it"
        ],
        "the dial that fails five minutes after its link dropped, heron linked the while, \
         says how long and that a link stood over it"
    );
}

// A laptop awake with no network fails every way it dials at once,
// for as long as it is so, and none of those ways hurts: said of
// each, the line would tell a row that counts it of a machine that
// was only out of reach of everything.
#[tokio::test(start_paused = true)]
async fn a_way_down_while_no_link_of_the_node_stands_says_nothing_of_staying_down() {
    let _way = failing(Memory::default());

    // Each dial fails meanwhile, the later ones a minute apart.
    tokio::time::sleep(Duration::from_secs(910)).await;

    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "wanted nothing said of a way staying down while no other link stood"
    );
}

// The minutes a way says are those it was down while another link
// stood, so a row that reads them reads how long the way alone was
// out of reach: the time the whole machine was is no part of them.
#[tokio::test(start_paused = true)]
async fn a_way_counts_its_time_down_from_the_last_dial_that_failed_with_no_link_standing() {
    let store = Memory::default();
    let _way = failing(store.clone());
    // Ten dials fail meanwhile with no link standing, the last 302
    // seconds after the first.
    tokio::time::sleep(Duration::from_secs(310)).await;

    let _heron = heron_linked(&store);
    // Four dials fail meanwhile, a minute apart, heron linked: the
    // last 240 seconds after the tenth.
    tokio::time::sleep(Duration::from_secs(240)).await;
    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "wanted nothing said under five minutes down with another link standing"
    );

    // Two more fail meanwhile, the first 300 seconds after the tenth.
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(
        said_down(),
        [
            "the link over a provider's way in to wren has stayed down 5 minutes while another \
          link of this node's stood: it hasn't stood since this node started, and this node \
          goes on dialling it"
        ],
        "wanted the minutes counted from the last dial that failed with no link standing"
    );
}
