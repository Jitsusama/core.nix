//! A park dated before now steered through the node's socket to
//! DOZING, which rests parked on skiff: it is answered as put and
//! written nowhere, where the session's presence names its holder's
//! wake file, where only its park marker does, and where it ended
//! saying no park and its marker alone says it. The park is written
//! to the inbox as any steer is once something may be on its way to
//! wake the session: a wake file standing, a steer unread in the
//! inbox of an address the session says, such an inbox that can't be
//! listed, or a turn the node holds for the session. It is written
//! too once another session here that says DOZING, listed by it or
//! not, is not parked, and one that says no DOZING changes nothing;
//! and once DOZING, its wake named by its park marker alone, says it
//! is parked in a host; and while the presence of a session here
//! that said DOZING is not read. A park written so counts as no steer
//! that waits, and a turn the session is done with holds nothing: the
//! next park is written nowhere again. No such park wakes anything,
//! and every other steer for the resting session is written and wakes
//! it.

use super::*;

/// Skiff's node running for one case, DOZING parked there this boot
/// under the holder e0r1, whose record says its program is parked.
pub(super) struct Resting {
    _dir: tempfile::TempDir,
    pub(super) socket: PathBuf,
    store: Memory,
    pub(super) wake: PathBuf,
    watching: Speaking,
    _node: (
        tokio::sync::oneshot::Sender<()>,
        tokio::task::JoinHandle<io::Result<()>>,
    ),
    _let_go: LetGo,
}

impl Resting {
    /// Skiff with DOZING resting, its presence saying `also` beside
    /// its park and leaving unsaid what `also` says null of. Its
    /// holder's wake file is named by its presence or, where `marked`,
    /// by its park marker alone.
    pub(super) async fn laid(marked: bool, also: &Value) -> Self {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("skiff").join("work.sock");
        let store = Memory::default();
        let node = alone(&store, "skiff", &socket);
        let held = held_of(&socket);
        let wake = hold::wake(&held, "e0r1");
        let mut presence = json!({"session": "s-dozing", "addresses": ["DOZING"],
                                  "state": "parked", "at": jiff::Timestamp::now().to_string()});
        let said = presence.as_object_mut().expect("an object");
        said.extend(also.as_object().expect("an object").clone());
        said.retain(|_, said| !said.is_null());
        if marked {
            let names = json!({"session": "s-dozing", "addresses": ["DOZING"], "wake": wake});
            fs::create_dir_all(parks_of(&socket)).expect("the parks' folder is made");
            fs::write(parks_of(&socket).join("s-dozing.json"), names.to_string())
                .expect("a marker is written");
        } else {
            presence["wake"] = json!(wake);
        }
        let mut watching = watching_sessions(&socket).await;
        store.start_here("s-dozing", presence, false);
        let let_go = held_parked(&held, "e0r1");
        changed_to(&mut watching, &["session:s-dozing"], |_| true).await;
        Self {
            _dir: dir,
            socket,
            store,
            wake,
            watching,
            _node: node,
            _let_go: let_go,
        }
    }

    /// The steers waiting in the inbox of `address`.
    pub(super) fn waiting(&self, address: &str) -> Vec<Value> {
        held_in(&inboxes(&self.socket).join(address))
    }

    /// Leaves words in the inbox of `address`, as a steer delivered
    /// there and not yet read.
    fn left_unread(&self, address: &str) {
        let inbox = inboxes(&self.socket).join(address);
        fs::create_dir_all(&inbox).expect("the inbox is made");
        let words = json!({"text": "carry on", "from": "OAR001"});
        fs::write(inbox.join("1.json"), words.to_string()).expect("words are left unread");
    }

    /// Steers a park dated before now to DOZING, answering the park
    /// once the node has answered it as put and left no wake that
    /// didn't stand before.
    pub(super) async fn parked_again(&self) -> Value {
        let stood = self.wake.exists();
        let mut client = Speaking::greeted(&self.socket).await;
        let park = json!({"act": "park", "at": PAST, "from": "OAR001"});
        let put = steered(&mut client, 1, &park).await;
        assert_eq!(
            put["steered"]["machine"],
            json!("skiff"),
            "a park for a parked session is answered as put: {put}"
        );
        assert_eq!(self.wake.exists(), stood, "a park writes no wake");
        park
    }

    /// Says DOZING's presence again as parked, at a time after the one
    /// it said before, and waits until the node has read that one.
    async fn heard_again(&mut self) {
        let presence = json!({"session": "s-dozing", "addresses": ["DOZING"], "wake": self.wake,
                              "state": "parked", "step": "parked again",
                              "at": jiff::Timestamp::now().to_string()});
        self.store.start_here("s-dozing", presence, false);
        let again = |one: &Value| one["presence"]["step"] == "parked again";
        changed_to(&mut self.watching, &["session:s-dozing"], again).await;
    }

    /// Has the session s-awake listen here saying `addresses`, and
    /// waits until the node has read a presence of it that `heard`
    /// holds of.
    async fn awake_saying(&mut self, addresses: &[&str], heard: fn(&Value) -> bool) {
        let awake = json!({"session": "s-awake", "addresses": addresses, "busy": false,
                           "state": "listening", "at": jiff::Timestamp::now().to_string()});
        self.store.start_here("s-awake", awake, true);
        changed_to(&mut self.watching, &["session:s-awake"], heard).await;
    }

    /// Steers a park as [`Self::parked_again`] does while nothing is
    /// on its way to wake DOZING, so no file is kept of it.
    async fn parked_to_no_file(&self) {
        self.parked_again().await;
        assert_eq!(
            self.waiting("DOZING"),
            Vec::<Value>::new(),
            "no file is kept of a park that asks what is already so"
        );
    }
}

#[tokio::test]
async fn a_park_of_a_session_that_rests_parked_is_written_nowhere() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
}

#[tokio::test]
async fn a_park_of_one_resting_that_only_its_park_marker_names_is_written_nowhere() {
    let skiff = Resting::laid(true, &json!({})).await;
    skiff.parked_to_no_file().await;
}

#[tokio::test]
async fn a_park_of_one_that_ended_saying_no_park_is_written_nowhere_by_its_marker() {
    let skiff = Resting::laid(true, &json!({"state": null})).await;
    skiff.parked_to_no_file().await;
}

#[tokio::test]
async fn a_park_is_written_once_a_wake_file_stands_for_its_session() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    fs::write(&skiff.wake, "").expect("a wake is left for its holder");
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "a wake is on its way, so the park waits in the inbox"
    );
}

#[tokio::test]
async fn a_park_written_earlier_counts_as_no_steer_that_waits() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    fs::write(&skiff.wake, "").expect("a wake is left for its holder");
    let written = [skiff.parked_again().await];
    assert_eq!(skiff.waiting("DOZING"), written, "it is written");
    fs::remove_file(&skiff.wake).expect("the wake file is taken away");
    skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        written,
        "the park left in the inbox wakes nothing, so the next is written nowhere"
    );
}

#[tokio::test]
async fn a_park_is_written_once_a_steer_waits_unread_for_its_session() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    skiff.left_unread("DOZING");
    let park = skiff.parked_again().await;
    let waiting = skiff.waiting("DOZING");
    assert_eq!(waiting.len(), 2, "the words and the park: {waiting:?}");
    assert!(
        waiting.contains(&park),
        "words wait for it, so the park waits with them: {waiting:?}"
    );
}

#[tokio::test]
async fn a_park_is_written_once_a_steer_waits_unread_at_another_address_of_its_session() {
    let skiff = Resting::laid(false, &json!({"addresses": ["DOZING", "NAPPING"]})).await;
    skiff.parked_to_no_file().await;
    skiff.left_unread("NAPPING");
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "words wait for it at NAPPING, so the park waits in the inbox"
    );
}

#[tokio::test]
async fn a_park_is_written_once_an_inbox_of_its_session_cant_be_listed() {
    let skiff = Resting::laid(false, &json!({"addresses": ["DOZING", "NAPPING"]})).await;
    skiff.parked_to_no_file().await;
    fs::create_dir_all(inboxes(&skiff.socket)).expect("the inboxes are made");
    fs::write(inboxes(&skiff.socket).join("NAPPING"), "").expect("a file stands for an inbox");
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "what waits at NAPPING can't be told, so the park waits in the inbox"
    );
}

#[tokio::test]
async fn a_park_is_written_once_the_node_holds_a_turn_for_its_session() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    let turn = Request::Turn {
        session: "s-dozing".to_owned(),
    };
    let asked = ask(skiff.socket.clone(), turn).await;
    assert_eq!(asked, Ok(Response::Turn), "its holder is given its turn");
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "its holder is starting it, so the park waits in the inbox"
    );
}

#[tokio::test]
async fn a_park_is_written_nowhere_again_once_its_sessions_turn_is_done() {
    let mut skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    let turn = Request::Turn {
        session: "s-dozing".to_owned(),
    };
    let asked = ask(skiff.socket.clone(), turn).await;
    assert_eq!(asked, Ok(Response::Turn), "its holder is given its turn");
    let written = [skiff.parked_again().await];
    assert_eq!(skiff.waiting("DOZING"), written, "it is written");
    skiff.heard_again().await;
    skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        written,
        "its session parked again since its turn, so the next is written nowhere"
    );
}

#[tokio::test]
async fn a_park_is_written_once_another_session_by_its_address_is_not_parked() {
    let mut skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    skiff.awake_saying(&["DOZING"], |_| true).await;
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "s-awake reads that inbox too, so the park waits in it"
    );
}

#[tokio::test]
async fn a_park_is_written_once_a_session_that_says_its_address_second_is_not_parked() {
    let mut skiff = Resting::laid(false, &json!({})).await;
    skiff.awake_saying(&["AWAKE"], |_| true).await;
    skiff.parked_to_no_file().await;
    let says_both = |one: &Value| one["presence"]["addresses"][1] == "DOZING";
    skiff.awake_saying(&["AWAKE", "DOZING"], says_both).await;
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "s-awake is listed by AWAKE and reads DOZING's inbox too, so the park waits in it"
    );
}

#[tokio::test]
async fn a_park_is_written_while_the_presence_of_one_that_said_its_address_is_not_read() {
    let mut skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    skiff.awake_saying(&["DOZING"], |_| true).await;
    skiff.store.refuse_presences(&["s-awake"]);
    skiff.heard_again().await;
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "the reading that left s-awake out says nothing of it, so the park waits for it"
    );
}

#[tokio::test]
async fn a_park_is_written_once_one_only_its_park_marker_names_is_in_a_host() {
    let mut skiff = Resting::laid(true, &json!({})).await;
    skiff.parked_to_no_file().await;
    let hosted = json!({"session": "s-dozing", "addresses": ["DOZING"], "state": "parked",
                        "hosted": {"host": "harbour-background", "conversation": "c-01a1"},
                        "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here("s-dozing", hosted, false);
    let in_a_host = |one: &Value| one["presence"]["hosted"].is_object();
    changed_to(&mut skiff.watching, &["session:s-dozing"], in_a_host).await;
    let park = skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        [park],
        "its host wakes it, by what the node reads none of, so the park waits in the inbox"
    );
}

// A laid asks nothing of its session, so it costs a parked one no
// turn; but it tells the session what it doesn't hold, that its ask
// lies at the person's side, so it is kept for its next wake, where
// a park that asks what is already so is kept nowhere.
#[tokio::test]
async fn a_laid_for_a_session_that_rests_parked_is_written_and_wakes_none() {
    let skiff = Resting::laid(false, &json!({})).await;
    skiff.parked_to_no_file().await;
    let laid = json!({"act": "laid", "want": "to-do:a1b2c3", "raised": 3,
                      "from": "machine", "by": "to-do"});
    let mut client = Speaking::greeted(&skiff.socket).await;
    let put = steered(&mut client, 1, &laid).await;
    assert_eq!(
        put["steered"]["machine"],
        json!("skiff"),
        "a laid for a parked session is answered as put: {put}"
    );
    assert!(!skiff.wake.exists(), "a laid wakes no session that rests");
    let written = [laid];
    assert_eq!(
        skiff.waiting("DOZING"),
        written,
        "and waits in its inbox as steered"
    );
    skiff.parked_again().await;
    assert_eq!(
        skiff.waiting("DOZING"),
        written,
        "where it wakes nothing, so a park after it is written nowhere"
    );
}

#[tokio::test]
async fn every_other_steer_for_a_session_that_rests_parked_is_written_and_wakes_it() {
    let others = [
        json!({"act": "park", "at": "2999-01-01T00:00:00Z", "from": "OAR001"}),
        json!({"act": "pause", "from": "OAR001"}),
        json!({"act": "pause", "at": PAST, "from": "OAR001"}),
        json!({"act": "stop", "at": PAST, "from": "OAR001"}),
        json!({"act": "resume", "from": "OAR001"}),
        json!({"text": "carry on", "at": PAST, "from": "OAR001"}),
    ];
    for steer in others {
        let skiff = Resting::laid(false, &json!({})).await;
        skiff.parked_to_no_file().await;
        let mut client = Speaking::greeted(&skiff.socket).await;
        let put = steered(&mut client, 1, &steer).await;
        assert_eq!(
            put["steered"]["machine"],
            json!("skiff"),
            "{steer} for a parked session is answered as put: {put}"
        );
        assert!(skiff.wake.exists(), "{steer} wakes a session that rests");
        assert_eq!(
            skiff.waiting("DOZING"),
            [steer],
            "and waits in its inbox as steered"
        );
    }
}
