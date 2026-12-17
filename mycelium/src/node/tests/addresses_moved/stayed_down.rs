//! The tests of what the log says of a way that has stayed down.
//! Every failed dial is said, and a machine that moves between
//! networks fails some, so those lines tell nothing apart; a way no
//! link has stood over for five minutes is what hurts, and the first
//! dial to fail then says so, once. Time stands still in each but
//! for what the test waits on.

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

#[tokio::test(start_paused = true)]
async fn a_way_no_link_stood_over_says_once_that_it_has_stayed_down_five_minutes() {
    let _way = undialled().await;
    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "nine failed dials in 250 seconds say nothing of a way that has stayed down"
    );

    // The tenth dial fails meanwhile, 302 seconds after the first.
    tokio::time::sleep(Duration::from_secs(60)).await;

    let stayed = "the link over a provider's way in to wren has stayed down 5 minutes and \
                  hasn't stood since this node started, and this node goes on dialling it";
    assert_eq!(
        said_down(),
        [stayed],
        "the dial that fails five minutes on says the way has stayed down, and that no link \
         stood over it"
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
            "the link over a provider's way in to wren has stayed down 5 minutes since it last \
          stood, and this node goes on dialling it"
        ],
        "the dial that fails five minutes after its link dropped says how long since it stood"
    );
}
