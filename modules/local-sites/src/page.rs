//! One page's feed: a WebSocket at `/feed/<name>`, each text message one
//! line of the daemon interface. What the page asks goes through the gate
//! (gate.rs); a watch joins the one the server holds on the daemon
//! (upstream.rs); a get, a list or a health is asked of the daemon once,
//! on a connection of its own, and its answer trimmed to what the feed
//! shows; it waits for the daemon on a thread of its own, so where the
//! machine gives none, or as many already wait on that daemon as one may
//! keep waiting, the page is told so at once and nothing ends. An act
//! the gate passed is written as a steer (act.rs), or as net's ask for an
//! act on the house (house.rs), and asked the same way, counted among
//! those asks, but held to what its road gives from the ask for the
//! connection and the answer both, and told apart where it never left;
//! a second for the same session or device meanwhile is refused. The
//! connection waits for what its page asks and for what its watches and
//! asks owe the page at once, and for nothing else (turn.rs), since a
//! WebSocket over a plain stream can't be read on one thread and written
//! on another.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

use crate::act::{self, Asking, Missed};
use crate::config::Feed;
use crate::gate::{self, Passed};
use crate::house::House;
use crate::proof::{self, Proof};
use crate::turn::{Owed, Teller, Turned};
use crate::upstream::{self, Leave, Reader, Upstreams};

/// How long a daemon has to answer an ask asked once.
const PATIENCE: Duration = Duration::from_secs(10);

/// Why an ask asked once goes unanswered where the machine gives no
/// thread for it to wait on, and where as many asks already wait on its
/// daemon as one may keep waiting (upstream.rs).
const UNTHREADED: &str = "the sites' server has no thread to ask the daemon on";
const CROWDED: &str = "too many asks already wait on the daemon";

/// Why a second act for a session is refused while the first waits.
const ALREADY: &str = "already asked";

/// One page's feed: its name, what it declares, why its page may not
/// act, in the words it is refused in, or none where it may, the origin
/// of the pages that may, where the page's own name bars it and the
/// server has one (door.rs), the link that proves its browser, where
/// only that bars it (proof.rs), the proof and the ticket its browser
/// said it was proven by freshly, which an unlock spends, and the origin
/// its own handshake said, which a kept line says an act was asked from.
pub struct Opened<'a> {
    pub name: &'a str,
    pub feed: &'a Feed,
    pub barred: Option<String>,
    pub acting: Option<String>,
    pub prove: Option<&'static str>,
    pub freshly: Option<(&'a Proof, String)>,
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

/// Serves one page's feed until it closes: what the page asks, and each
/// line told to `to`, which `owed` then holds for it.
pub fn serve(
    mut socket: WebSocket<Turned>,
    (to, owed): (Teller, Owed),
    opened: &Opened,
    upstreams: &Arc<Upstreams>,
) {
    // The handshake had a time to arrive in; a page admitted has none to
    // ask in, and its connection wakes only for it or for a line owed.
    socket.get_mut().waits_for_ever();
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
        while let Some(line) = owed.next() {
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
    to: &Teller,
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
                to.tell(answer);
            });
            // The ask went with the thread it was to wait on.
            asking
                .err()
                .map(|_| gate::error(&id, "unavailable", UNTHREADED))
        }
        Passed::Act { id, act } => acted(&id, act, opened, upstreams, to),
        Passed::House { id, house } => {
            unlocked(&id, &house, opened).or_else(|| acted(&id, house, opened, upstreams, to))
        }
    }
}

/// Why `house`, a page's under `id`, isn't asked of net, kept and told
/// now: an unlock from a browser that spends no proving of the last
/// minute (proof.rs). Any other act on the house, and an unlock that
/// spends one, is asked.
fn unlocked(id: &Value, house: &House, opened: &Opened) -> Option<Value> {
    let freshly = opened.freshly.as_ref();
    if !house.unlocks() || freshly.is_some_and(|(proof, ticket)| proof.spends(ticket)) {
        return None;
    }
    let refused = gate::error(id, "unproven", proof::STALE);
    Some(keeps(&opened.origin, &house.named(), house.whom(), refused))
}

/// Asks the feed's daemon for `act`, a page's under `id`, answered by
/// `to` once the daemon has, or now where it isn't asked at all. Either
/// way a line is kept of it before the page is told.
fn acted(
    id: &Value,
    act: impl Asking,
    opened: &Opened,
    upstreams: &Arc<Upstreams>,
    to: &Teller,
) -> Option<Value> {
    // What speaks as the person is asked of the launcher's daemon, every
    // other act of the feed's own.
    let (feed, road) = (opened.feed, act.road());
    let socket = feed.answers.as_ref().filter(|_| road == &act::DAEMON);
    let socket = socket.unwrap_or(&feed.socket).clone();
    let (origin, name, whom) = (opened.origin.clone(), act.named(), act.whom().to_owned());
    let unasked = |code, why| {
        Some(keeps(
            &opened.origin,
            &name,
            &whom,
            gate::error(id, code, why),
        ))
    };
    let Some(awaited) = upstreams.leave_to_act(&socket, &whom) else {
        return unasked("refused", ALREADY);
    };
    let Some(leave) = upstreams.leave_to_ask(opened.name) else {
        return unasked("unavailable", CROWDED);
    };
    let steer = act.ask(upstream::now());
    let (to, told, kept) = (to.clone(), id.clone(), (name.clone(), whom.clone()));
    let asking = thread::Builder::new().spawn(move || {
        let said = steered(socket, &steer, leave, road);
        let answer = act.answer(&told, said);
        let answer = keeps(&origin, &kept.0, &kept.1, answer);
        // Let go before the page is told, so that an act it asks on
        // hearing this one answered isn't refused as asked already.
        drop(awaited);
        to.tell(answer);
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
/// there is none and whether the steer had left by then. It has what its
/// `road` gives from now for both: to take the connection, which is
/// made on a thread of its own holding `leave`, since a socket that takes
/// none keeps a connect for as long as it likes and nothing here can give
/// one up; and then to answer. A connection taken too late finds nobody
/// waiting and is let go with nothing written, so no steer leaves after
/// the page was told it never did.
fn steered(
    socket: PathBuf,
    steer: &Value,
    leave: Leave,
    road: &act::Road,
) -> Result<Value, Missed> {
    let until = Instant::now() + road.patience;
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
        Err(_) => return Err(Missed::unsent(road.untaken)),
    };
    asks(&mut stream, steer).map_err(Missed::unsent)?;
    let waits = || Some(left()).filter(|left| !left.is_zero());
    answered(stream, waits).map_err(|why| match why.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Missed::sent(road.silent),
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
