//! The tests of what the log says of a way that has stayed down.
//! Every failed dial is said, and a machine that moves between
//! networks fails some, so those lines tell nothing apart; a way no
//! link has stood over for five minutes while another link of the
//! node's stood is what hurts, and the first dial to fail then says
//! so, once. A machine with no network fails every way at once, so
//! time with no other link standing counts for nothing. Nor does
//! time a way is left undialled on purpose: while another way
//! carries its machine, while it rests on a link that machine
//! dialled, and while it waits on what its way in said. And of how
//! long a dial took: no line says when one begins, so the line of one
//! that failed and of a hello that came are each followed by how long
//! after its dial that was, where it was a second or more. Time stands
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
    /// How long after that first dial wren's end says its hello.
    greets_after: Duration,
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
        let (drops, greets_after) = (Arc::clone(&self.drops), self.greets_after);
        tokio::spawn(async move {
            // Nothing is said over the link meanwhile: its hello comes
            // this long after its dial, on the case's own clock.
            tokio::time::sleep(greets_after).await;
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
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let ((keeping, _naming), (drops, _asks)) = greeted(Duration::ZERO, &store, dir.path());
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

/// A way in that says what `first` says the one time, as it is first
/// dialled, and whose every later dial reaches nothing.
struct SaidOnce {
    first: Saying,
    dialled: AtomicBool,
}

impl SaidOnce {
    /// One that says `said` of its machine, or that this machine is
    /// turned away.
    fn saying(said: refused::Said) -> Self {
        let first = Saying {
            said,
            ..Saying::gone(mpsc::unbounded_channel().0, false)
        };
        Self {
            first,
            dialled: AtomicBool::new(false),
        }
    }
}

impl Dial for SaidOnce {
    fn describe(&self) -> String {
        "a way in that said so once".to_owned()
    }

    fn dial(&self, realm: &str) -> impl Future<Output = io::Result<Connection>> + Send {
        let first = !self.dialled.swap(true, Ordering::SeqCst);
        let said = first.then(|| self.first.dial(realm));
        async move {
            match said {
                Some(said) => said.await,
                None => Err(io::Error::new(
                    io::ErrorKind::NetworkUnreachable,
                    "no network reaches its machine",
                )),
            }
        }
    }

    fn there(&self, words: &[String]) -> Vec<String> {
        self.first.there(words)
    }
}

/// A provider's way in to wren that knows its machine's name, as one
/// whose link came up before does, and whose every dial reaches
/// nothing.
fn unreached_wren() -> Dropped {
    Dropped {
        way: Placed {
            dialled: mpsc::unbounded_channel().0,
            named: Arc::new(OnceLock::from("wren".to_owned())),
            answering: false,
        },
        dialled: AtomicBool::new(true),
        drops: Arc::default(),
        greets_after: Duration::ZERO,
    }
}

/// The node of the machine `here` keeping `way` linked over `store`
/// from now, with what it `carries`: the folders it shares, what it
/// starts through and what it keeps of its ways in. Answers what
/// keeps it, which gives it up as the test ends, and what names its
/// machine afresh.
fn kept_from_now(
    way: impl Dial,
    store: &Memory,
    here: &str,
    carries: (Option<Places>, Starting, Refusals),
) -> (tokio::task::JoinHandle<Linked>, link::discovery::Naming) {
    let membership = Realm {
        name: "work".to_owned(),
        machine: here.to_owned(),
    };
    let (naming, named) = link::discovery::naming(1);
    let whose = Whose::Given(named);
    let linked = keep_linked(
        Arc::new(way),
        store.clone(),
        membership,
        carries,
        whose,
        || false,
    );
    (tokio::spawn(linked), naming)
}

/// Holds that the way `described`, which no link stood over and
/// which is dialled from about now, having been left undialled ten
/// minutes as `how` says, counts its time down from this dial: every
/// dial of it fails from here, heron linked the while.
async fn counted_from_this_dial(described: &str, how: &str) {
    // Nine dials fail meanwhile, each wait twice the last up to a
    // minute.
    tokio::time::sleep(Duration::from_secs(250)).await;
    assert_eq!(
        said_down(),
        Vec::<String>::new(),
        "wanted nothing said of a way staying down that {how} and has been dialled 250 \
         seconds since"
    );

    // The tenth fails meanwhile, 302 seconds after the first, and
    // the one after it a minute on.
    tokio::time::sleep(Duration::from_secs(120)).await;
    assert_eq!(
        said_down(),
        [format!(
            "the link over {described} has stayed down 5 minutes while another link of this \
             node's stood: it hasn't stood since this node started, and this node goes on \
             dialling it"
        )],
        "wanted the minutes of a way that {how} counted from its first dial since, and \
         said the once"
    );
}

// A way in that turns this machine away isn't dialled until that
// is withdrawn, however long that takes, and no dial failed
// meanwhile: said as time down, a key let in a day later would
// have its way's first lost dial say it had stayed down a day.
#[tokio::test(start_paused = true)]
async fn a_way_dialled_again_once_its_refusal_is_withdrawn_counts_its_time_down_from_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let turned = "someone@wren: Permission denied (publickey).".to_owned();
    let way = SaidOnce::saying(refused::Said::TurnedAway(turned));
    let words = way.there(&[]);
    let refusals = Refusals {
        look_every: Duration::from_secs(1),
        ..Refusals::kept_in(dir.path().join("refused"))
    };
    let (starting, _asks) = asking_in(dir.path());
    let carries = (None, starting, refusals.clone());
    let (_keeping, _naming) = kept_from_now(way, &store, "skiff", carries);
    // Its way in turns skiff away at its first dial, and it is left
    // undialled meanwhile.
    tokio::time::sleep(Duration::from_secs(600)).await;
    assert!(
        refusals.stands(&words),
        "wanted the refusal its way in said kept until it is withdrawn"
    );

    refusals.forget(&words).expect("the refusal is withdrawn");

    counted_from_this_dial("a way in that said so once", "waited on a refusal").await;
}

// A machine its way in says is stopped isn't dialled until what
// names it names it afresh.
#[tokio::test(start_paused = true)]
async fn a_way_whose_stopped_machine_is_named_afresh_counts_its_time_down_from_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let said = "mycelium-stopped: wren is TERMINATED".to_owned();
    let way = SaidOnce::saying(refused::Said::Stopped(said));
    let (starting, _asks) = asking_in(dir.path());
    let carries = (None, starting, Refusals::default());
    let (_keeping, naming) = kept_from_now(way, &store, "skiff", carries);
    // Its way in says its machine is stopped at its first dial, and
    // it is left undialled meanwhile.
    tokio::time::sleep(Duration::from_secs(600)).await;

    naming.afresh(2);

    counted_from_this_dial(
        "a way in that said so once",
        "waited on a machine said stopped",
    )
    .await;
}

// Of two ways to one machine the one that carries it is dialled and
// the other gives way, for as long as the first keeps its link.
#[tokio::test(start_paused = true)]
async fn a_way_that_gave_way_to_another_counts_its_time_down_from_its_next_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let refusals = Refusals::default();
    let another = (refusals.carried).take("wren", "another way in to wren");
    let another = another.expect("wanted wren free for another way to carry");
    let (starting, _asks) = asking_in(dir.path());
    let carries = (None, starting, refusals);
    let (_keeping, _naming) = kept_from_now(unreached_wren(), &store, "skiff", carries);
    // It gives way meanwhile, undialled.
    tokio::time::sleep(Duration::from_secs(600)).await;

    drop(another);

    counted_from_this_dial("a provider's way in to wren", "gave way to another way").await;
}

// Of two machines beside each other the one whose name sorts first
// dials, and the other rests on that link for as long as it stands.
#[tokio::test(start_paused = true)]
async fn a_way_that_rested_on_its_machines_own_dial_counts_its_time_down_from_its_next_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    // Each of the two declares itself a worker, this node was given
    // wren and nothing says wren made this machine: wren is beside it.
    let worker = |name: &str| {
        let mut machine = fenced(name, &[]);
        machine.declared = Some(crate::declared::Declared {
            costs_money: true,
            ..crate::declared::Declared::default()
        });
        machine
    };
    store.put_machine(&worker("wren")).expect("wren is kept");
    let made = |name: &str| {
        let folder = dir.path().join(name);
        fs::create_dir_all(&folder).expect("a folder this machine shares is made");
        folder
    };
    let shares = Places {
        quests: made("quests"),
        scratch: made("scratch"),
        home: made("home"),
        state: made("state"),
    };
    let (mut starting, _asks) = asking_in(dir.path());
    let own = worker("wrentit");
    starting.measure = Some(Arc::new(move || own.clone()));
    // Wren's own dial of this machine stands: the end that serves it
    // holds wren's claim here.
    let theirs = store.claim("wren").expect("wanted the claim asked for");
    let theirs = theirs.expect("wanted wren's claim free to take");
    let carries = (Some(shares), starting, Refusals::default());
    let (_keeping, _naming) = kept_from_now(unreached_wren(), &store, "wrentit", carries);
    // It rests on that link meanwhile, undialled.
    tokio::time::sleep(Duration::from_secs(600)).await;

    let _heron = heron_linked(&store);
    drop(theirs);

    counted_from_this_dial(
        "a provider's way in to wren",
        "rested on its machine's own dial",
    )
    .await;
}

// What a way stays down after it was left undialled on purpose is a
// stretch of its own, so it is said though the stretch before was.
#[tokio::test(start_paused = true)]
async fn a_way_that_said_it_stayed_down_says_so_again_of_the_time_since_it_gave_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _heron = heron_linked(&store);
    let refusals = Refusals::default();
    let (starting, _asks) = asking_in(dir.path());
    let carries = (None, starting, refusals.clone());
    let (_keeping, _naming) = kept_from_now(unreached_wren(), &store, "skiff", carries);
    // Ten dials fail meanwhile, the last 302 seconds after the first.
    tokio::time::sleep(Duration::from_secs(310)).await;
    let stayed = "the link over a provider's way in to wren has stayed down 5 minutes while \
                  another link of this node's stood: it hasn't stood since this node started, \
                  and this node goes on dialling it";
    assert_eq!(
        said_down(),
        [stayed],
        "wanted the way to say the once that it has stayed down five minutes"
    );

    let another = (refusals.carried).take("wren", "another way in to wren");
    let another = another.expect("wanted wren free between two dials of a way that fails");
    // It gives way meanwhile, undialled.
    tokio::time::sleep(Duration::from_secs(600)).await;
    drop(another);
    // Each dial fails meanwhile, none more than a minute after the
    // last, the first as it gives way no longer.
    tokio::time::sleep(Duration::from_secs(370)).await;

    assert_eq!(
        said_down(),
        [stayed, stayed],
        "wanted the way to say again that it has stayed down five minutes, counted from \
         its first dial since it gave way"
    );
}

/// Skiff's node keeping wren linked over `store` from now, by a way
/// whose first dial wren's end greets `greets_after` on, what it
/// starts through kept in `dir`. Answers what keeps it, which gives it
/// up as the test ends, with what names its machine afresh, and what
/// drops the link once it stands.
fn greeted(
    greets_after: Duration,
    store: &Memory,
    dir: &Path,
) -> (
    (tokio::task::JoinHandle<Linked>, link::discovery::Naming),
    (Arc<Notify>, Asks),
) {
    let drops = Arc::new(Notify::new());
    let way = Dropped {
        way: Placed {
            dialled: mpsc::unbounded_channel().0,
            named: Arc::default(),
            answering: true,
        },
        dialled: AtomicBool::new(false),
        drops: Arc::clone(&drops),
        greets_after,
    };
    let (starting, asks) = asking_in(dir);
    let carries = (None, starting, Refusals::default());
    (kept_from_now(way, store, "skiff", carries), (drops, asks))
}

// A machine started at need is dialled while it boots: one dial may
// be dead in fifteen seconds and the next in seventy-four, and with
// no line saying when either began, how long each took can't be read
// from the journal. A dial that never stood says how long it lasted,
// after the line that says it failed.
#[tokio::test(start_paused = true)]
async fn a_dial_that_never_stood_says_how_long_before_it_failed_it_was_dialled() {
    let _way = kept(Fails::Dialling(Duration::from_secs(74)));
    // The first dial hangs and fails meanwhile.
    tokio::time::sleep(Duration::from_secs(75)).await;

    assert_eq!(
        crate::lines::said_holding(" before it failed"),
        ["the link over a provider's way in to wren was dialled 74.0 s before it failed"],
        "wanted the dial that hung seventy-four seconds to say so as it failed"
    );
}

// And a link whose hello came says how long after its dial that was.
#[tokio::test(start_paused = true)]
async fn a_hello_that_came_late_says_how_long_after_its_dial_it_came() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let _kept = greeted(Duration::from_secs(12), &store, dir.path());
    // Wren's end says its hello meanwhile, twelve seconds on.
    tokio::time::sleep(Duration::from_secs(13)).await;

    assert_eq!(
        crate::lines::said_holding(" said hello "),
        ["wren said hello 12.0 s after its link was dialled"],
        "wanted the hello that came twelve seconds after the dial to say so"
    );
}

/// The lines the log holds of how long a dial took, each whole.
fn said_how_long() -> Vec<String> {
    let said = crate::lines::said().into_iter();
    said.filter(|line| line.contains(" before it failed") || line.contains(" said hello "))
        .collect()
}

// A dial that fails as it is made says no such thing, so a line
// unsaid reads as under a second.
#[tokio::test(start_paused = true)]
async fn a_dial_that_failed_as_it_was_made_says_nothing_of_how_long_it_took() {
    let _way = failing(Memory::default());
    // Four dials fail meanwhile, each as it is made.
    tokio::time::sleep(Duration::from_secs(20)).await;

    assert_eq!(
        said_how_long(),
        Vec::<String>::new(),
        "wanted no dial that failed as it was made to say how long that took"
    );
}

// Nor does a hello that came as its link was dialled, nor a link
// that stood and then failed, whose hello was its dial's one line.
#[tokio::test(start_paused = true)]
async fn a_link_greeted_at_once_that_stood_and_dropped_says_nothing_of_how_long() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (_kept, (drops, _asks)) = greeted(Duration::ZERO, &store, dir.path());
    // The link comes up and stands meanwhile.
    tokio::time::sleep(Duration::from_secs(20)).await;
    assert!(
        store.admitted_at("wren").is_some(),
        "wanted wren's link up before it drops"
    );

    drops.notify_one();
    // It drops, and the next dial of its way fails, meanwhile.
    tokio::time::sleep(Duration::from_secs(5)).await;

    assert_eq!(
        said_how_long(),
        Vec::<String>::new(),
        "wanted neither the hello that came at once nor the link that stood to say how long"
    );
}
