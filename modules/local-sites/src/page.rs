//! One page's feed: a WebSocket at `/feed/<name>`, each text message one
//! line of the daemon interface. What the page asks goes through the gate
//! (gate.rs); a watch joins the one the server holds on the daemon
//! (upstream.rs); a get, a list or a health is asked of the daemon once,
//! on a connection of its own, and its answer trimmed to what the feed
//! shows; it waits for the daemon on a thread of its own, so where the
//! machine gives none, or as many already wait on that daemon as one may
//! keep waiting, the page is told so at once and nothing ends. An act
//! the gate passed is written as a steer (act.rs) and asked the same way,
//! counted among those asks, but held to five seconds from the ask for
//! the connection and the answer both, and told apart where it never
//! left; a second for the same session meanwhile is refused. The
//! connection reads with a short timeout so it can also send
//! what the watches hear, since a WebSocket over a plain stream can't be
//! read on one thread and written on another.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

use crate::act::{self, Act, Missed};
use crate::config::Feed;
use crate::gate::{self, Passed};
use crate::upstream::{self, Leave, Reader, Upstreams};

/// How long a read waits before the page's watches are heard: the most a
/// change waits on its way to the page.
const TURN: Duration = Duration::from_millis(20);

/// How long a daemon has to answer an ask asked once.
const PATIENCE: Duration = Duration::from_secs(10);

/// Why an ask asked once goes unanswered where the machine gives no
/// thread for it to wait on, and where as many asks already wait on its
/// daemon as one may keep waiting (upstream.rs).
const UNTHREADED: &str = "the sites' server has no thread to ask the daemon on";
const CROWDED: &str = "too many asks already wait on the daemon";

/// Why a second act for a session is refused while the first waits.
const ALREADY: &str = "already asked";

/// What an act is told of a node whose socket took no connection, and of
/// one that took the steer and said nothing, in the time an act has.
const UNTAKEN: &str = "the node's socket didn't take the connection in five seconds";
const SILENT: &str = "the node gave none in five seconds";

/// One page's feed: its name, what it declares, why its page may not
/// act, in the words it is refused in, or none where it may, the origin
/// of the pages that may, where the page's own name bars it and the
/// server has one (door.rs), the link that proves its browser, where
/// only that bars it (proof.rs), and the origin its own handshake said,
/// which a kept line says an act was asked from.
pub struct Opened<'a> {
    pub name: &'a str,
    pub feed: &'a Feed,
    pub barred: Option<String>,
    pub acting: Option<String>,
    pub prove: Option<&'static str>,
    pub origin: String,
}

impl Opened<'_> {
    /// What the page is answered when it says hello under `id`: the
    /// feed's kinds, and the acts it may ask now, which are the feed's
    /// where nothing bars the page and none where something does, so a
    /// barred page reads as one of a feed that takes none. A page its
    /// name bars from a feed that does take acts is told `acting` too,
    /// the origin that may ask them, so it can go there; one only its
    /// browser bars is told `prove`, the link that proves it.
    fn hello(&self, id: &Value) -> Value {
        let may = self.barred.is_none();
        let acts: &[String] = if may { &self.feed.acts } else { &[] };
        let mut said = json!({
            "id": id,
            "version": 1,
            "domain": "local-sites",
            "feed": self.name,
            "kinds": self.feed.kinds.keys().collect::<Vec<_>>(),
            "acts": acts,
        });
        let elsewhere = self
            .acting
            .as_ref()
            .filter(|_| !may && !self.feed.acts.is_empty());
        if let Some(acting) = elsewhere {
            said["acting"] = json!(acting);
        }
        let unproven = self.prove.filter(|_| !may && !self.feed.acts.is_empty());
        if let Some(link) = unproven {
            said["prove"] = json!(link);
        }
        said
    }
}

/// Serves one page's feed until it closes.
pub fn serve(mut socket: WebSocket<TcpStream>, opened: &Opened, upstreams: &Arc<Upstreams>) {
    if socket.get_ref().set_read_timeout(Some(TURN)).is_err() {
        return;
    }
    let (to, heard) = mpsc::channel::<Value>();
    // The page's watches by the id it gave each: the kind and the number
    // the server's watch knows it by.
    let mut watches: BTreeMap<String, (String, u64)> = BTreeMap::new();
    loop {
        match socket.read() {
            Ok(Message::Text(line)) => {
                let answer = asked(line.as_str(), opened, upstreams, &to, &mut watches);
                if let Some(answer) = answer
                    && socket.send(Message::text(answer.to_string())).is_err()
                {
                    break;
                }
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(tungstenite::Error::Io(why))
                if matches!(
                    why.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
        let mut sent = true;
        while let Ok(line) = heard.try_recv() {
            if socket.write(Message::text(line.to_string())).is_err() {
                sent = false;
                break;
            }
        }
        if !sent || socket.flush().is_err() {
            break;
        }
    }
    for (kind, number) in watches.values() {
        upstreams.unwatch(opened.name, kind, *number);
    }
}

/// What the page's `line` asks, answered now where it can be; a watch's
/// and an ask's answers come by `to`.
fn asked(
    line: &str,
    opened: &Opened,
    upstreams: &Arc<Upstreams>,
    to: &Sender<Value>,
    watches: &mut BTreeMap<String, (String, u64)>,
) -> Option<Value> {
    let (name, feed) = (opened.name, opened.feed);
    match gate::pass(feed, opened.barred.as_deref(), line) {
        Passed::Refused(answer) => Some(match gate::act_said(line) {
            Some((act, address)) => keeps(&opened.origin, &act, &address, answer),
            None => answer,
        }),
        Passed::Hello { id } => Some(opened.hello(&id)),
        Passed::Unwatch { id } => {
            if let Some((kind, number)) = watches.remove(&id.to_string()) {
                upstreams.unwatch(name, &kind, number);
            }
            None
        }
        Passed::Watch {
            id,
            kind,
            keys,
            fields,
        } => {
            if watches.contains_key(&id.to_string()) {
                return Some(gate::error(&id, "refused", "a watch with this id is open"));
            }
            let declared = &feed.kinds[&kind];
            let reader = Reader {
                id: id.clone(),
                keys: keys.map(|keys| keys.into_iter().collect()),
                fields,
                to: to.clone(),
            };
            let number = upstreams.watch(name, feed, (&kind, declared), reader);
            watches.insert(id.to_string(), (kind, number));
            None
        }
        Passed::Once { id, asked } => {
            let Some(leave) = upstreams.leave_to_ask(name) else {
                return Some(gate::error(&id, "unavailable", CROWDED));
            };
            let (feed, to, told) = (feed.clone(), to.clone(), id.clone());
            let asking = thread::Builder::new().spawn(move || {
                let answer = once(&feed.socket, &asked).map_or_else(
                    |why| {
                        gate::error(
                            &told,
                            "unavailable",
                            &format!("{} doesn't answer: {why}", feed.socket.display()),
                        )
                    },
                    |answer| trimmed(&feed, answer, &told),
                );
                // Given back before the page is told, so that an ask it
                // makes on hearing this one answered finds the leave free.
                drop(leave);
                // The page may have closed meanwhile; nobody's left to tell.
                let _ = to.send(answer);
            });
            // The ask went with the thread it was to wait on.
            asking
                .err()
                .map(|_| gate::error(&id, "unavailable", UNTHREADED))
        }
        Passed::Act { id, act } => acted(&id, act, opened, upstreams, to),
    }
}

/// Asks the feed's daemon for `act`, a page's under `id`, answered by
/// `to` once the daemon has, or now where it isn't asked at all. Either
/// way a line is kept of it before the page is told.
fn acted(
    id: &Value,
    act: Act,
    opened: &Opened,
    upstreams: &Arc<Upstreams>,
    to: &Sender<Value>,
) -> Option<Value> {
    let socket = opened.feed.socket.clone();
    let (origin, name, address) = (opened.origin.clone(), act.name, act.address.clone());
    let unasked = |code, why| {
        Some(keeps(
            &opened.origin,
            name,
            &address,
            gate::error(id, code, why),
        ))
    };
    let Some(awaited) = upstreams.leave_to_act(&socket, &act.address) else {
        return unasked("refused", ALREADY);
    };
    let Some(leave) = upstreams.leave_to_ask(opened.name) else {
        return unasked("unavailable", CROWDED);
    };
    let (steer, talk) = act.steer(upstreams.acted_at(upstream::now()));
    let (to, told) = (to.clone(), id.clone());
    let asking = thread::Builder::new().spawn(move || {
        let said = steered(socket, &steer, leave);
        let answer = act.answer(&told, talk.as_deref(), said);
        let answer = keeps(&origin, act.name, &act.address, answer);
        // Let go before the page is told, so that an act it asks on
        // hearing this one answered isn't refused as asked already.
        drop(awaited);
        let _ = to.send(answer);
    });
    match asking {
        Ok(_) => None,
        Err(_) => unasked("unavailable", UNTHREADED),
    }
}

/// Keeps a line of the act named `act` a page at `origin` asked for the
/// session at `address` and was answered `answer`, on standard error,
/// where the server's journal holds it with its time, and gives the
/// answer back for the page.
fn keeps(origin: &str, act: &str, address: &str, answer: Value) -> Value {
    // Nothing is left to say it to once standard error has closed.
    let _ = writeln!(io::stderr(), "{}", act::kept(origin, act, address, &answer));
    answer
}

/// Asks the node at `socket` for `steer` and gives its answer, or why
/// there is none and whether the steer had left by then. The node has
/// [`act::PATIENCE`] from now for both: to take the connection, which is
/// made on a thread of its own holding `leave`, since a socket that takes
/// none keeps a connect for as long as it likes and nothing here can give
/// one up; and then to answer. A connection taken too late finds nobody
/// waiting and is let go with nothing written, so no steer leaves after
/// the page was told it never did.
fn steered(socket: PathBuf, steer: &Value, leave: Leave) -> Result<Value, Missed> {
    let until = Instant::now() + act::PATIENCE;
    let (connected, connecting) = mpsc::channel();
    thread::Builder::new()
        .spawn(move || {
            let _ = connected.send((UnixStream::connect(socket), leave));
        })
        .map_err(|_| Missed::unsent(UNTHREADED))?;
    let left = || until.saturating_duration_since(Instant::now());
    let (mut stream, _leave) = match connecting.recv_timeout(left()) {
        Ok((Ok(stream), leave)) => (stream, leave),
        Ok((Err(why), _)) => return Err(Missed::unsent(why)),
        Err(_) => return Err(Missed::unsent(UNTAKEN)),
    };
    asks(&mut stream, steer).map_err(Missed::unsent)?;
    let waits = || Some(left()).filter(|left| !left.is_zero());
    answered(stream, waits).map_err(|why| match why.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Missed::sent(SILENT),
        _ => Missed::sent(why),
    })
}

/// Asks the daemon at `socket` one thing after the hello, and answers what
/// it said to it.
fn once(socket: &Path, asked: &Value) -> io::Result<Value> {
    let mut stream = UnixStream::connect(socket)?;
    asks(&mut stream, asked)?;
    answered(stream, || Some(PATIENCE))
}

/// Says hello on `stream`, and then `asked` under the id 2.
fn asks(stream: &mut UnixStream, asked: &Value) -> io::Result<()> {
    let mut ask = asked.clone();
    ask["id"] = json!(2);
    writeln!(stream, "{}\n{ask}", json!({"id": 1, "ask": "hello"}))
}

/// What the daemon on `stream` says to the ask under the id 2, each line
/// waited for as long as `waits` gives, and no longer once it gives none.
fn answered(stream: UnixStream, waits: impl Fn() -> Option<Duration>) -> io::Result<Value> {
    let mut lines = BufReader::new(stream);
    loop {
        let wait = waits().ok_or(io::ErrorKind::TimedOut)?;
        lines.get_ref().set_read_timeout(Some(wait))?;
        let mut line = String::new();
        if lines.read_line(&mut line)? == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "it hung up before answering",
            ));
        }
        // A daemon outside the interface ends this ask in the same words
        // it ends a watch in, rather than leaving it to time out.
        if let Some(answer) = daemon_serve::watch::spoken(&line)?
            && answer.get("id") == Some(&json!(2))
        {
            return Ok(answer);
        }
    }
}

/// A daemon's answer under the page's id, its records trimmed to what the
/// feed shows.
fn trimmed(feed: &Feed, mut answer: Value, id: &Value) -> Value {
    answer["id"] = id.clone();
    if let Some(records) = answer.get_mut("records").and_then(Value::as_array_mut) {
        *records = records
            .iter()
            .filter_map(|record| gate::shown(feed, record))
            .collect();
    }
    answer
}
