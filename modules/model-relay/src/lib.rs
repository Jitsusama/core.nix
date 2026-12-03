//! The relay pi's model requests share, so a machine's many sessions reach
//! their model's origin over a few long-lived connections.
//!
//! Each pi sends its model requests over HTTP/1.1, one connection for each
//! request in flight, so sixty sessions uploading at once hold some ninety
//! connections to one origin. On an uplink of about ten megabits, ninety
//! flows each hold about one segment a round trip, and any fair queue on
//! the way drops about one segment in five: measured on 16 November, a
//! fifth to a quarter of what the agents sent went twice. A few connections
//! carrying every request as HTTP/2's streams hold windows that a queue can
//! shape without dropping, so the same bytes cross once.
//!
//! So the relay answers pi on a socket only its account can reach, in
//! HTTP/1.1, and forwards each request to its one origin over at most a
//! few HTTP/2 connections it keeps open, opening each as it's first needed
//! and again whenever the origin lets it go. What it forwards is the
//! request as pi made it: its method, path and query, every header but
//! the ones that belong to the connection (HTTP/2 forbids them), and its
//! body byte for byte. The one exception is a plain JSON body, which goes
//! coded as zstd, as pi codes its own: the node's lend sends its bodies
//! plain, since its lender reads each to charge it, and on 30 November
//! they were 872 MB an hour up the uplink. One the origin won't take
//! coded, answering 415, goes once more plain, and none is coded for ten
//! minutes after, as pi's own coding rests, unless the origin refuses it
//! plain too. It holds no credential and adds none: each request's own
//! authorization goes as it came. A request
//! naming any other host is refused with a 421 and goes nowhere.
//!
//! A request never waits on a connection being opened while another is
//! open: it takes the open one, and the missing one is opened behind it.
//! Only when none is open does a request wait, and then on one attempt per
//! connection, so when the origin can't be reached every request waiting
//! hears so as that attempt fails, rather than each making its own in turn.
//! A connection that fails to open behind others isn't tried again for a
//! while, so an origin that takes fewer connections isn't asked on every
//! request. A request hyper hands back unsent, as when its connection was
//! retired before it went, goes again on another; one the origin dropped
//! after it went is said as a 502, for pi's retry. One the origin reset
//! before its answer began retires the connection it went on, which may be
//! refusing every request it's given. Reset saying its stream was refused
//! or a protocol error, it goes once more on another: one opened since,
//! another already open, or one opened for it, shared by every request
//! reset there with it, never the one that reset it. So does one the
//! origin's goodbye left out saying nothing was wrong, as a drain before a
//! deploy or a connection's rotation does, or a protocol error, since that
//! promises, as a refused stream does, the origin did nothing with it; the
//! connection that goodbye ended is let go rather than retired. Reset
//! saying anything else, it's a 502. Reset again the same way, left out
//! again by such a goodbye, lost some other way when
//! sent again, or with no other connection to go on, as when its slot
//! retired one lately or none would open, it's the relay's own 421, so pi
//! sends it direct at once, rather than retry a 502 a minute on down the
//! path that failed it; reset again saying anything else, such as to calm
//! down, it's a 502, as that's the origin's verdict. Nothing of an answer came, and
//! one bad connection would otherwise fail every request on it, each a
//! turn some agent retries whole. A reset saying a protocol error doesn't
//! promise the origin acted on nothing, so a model's answer may now and
//! then be asked for twice, or three times, which pi's own retry of the
//! whole turn would do anyway. To send one again, it reads each body whole, to
//! 64 MiB, before it goes, from pi on this machine, and holds it until its
//! answer begins. After the machine sleeps, the connections it held are
//! retired and opened afresh, since the network they ran on may be gone
//! and pings would take their time to say so, and the kernel probes each
//! one still carrying an answer, however it was retired, so one whose
//! network has gone fails about ten seconds after its first probe, for pi
//! to ask again, and one that survived carries on. One with data
//! unacknowledged, an unanswered ping's included, isn't probed and waits
//! on its ping.
//! A ping is what finds a lost connection, and an unanswered one
//! fails every request on it, so below
//! h2 each layer holds little ahead of one: a body goes in short frames,
//! through few records and a kernel holding little unsent, and on a slow
//! uplink a ping is answered in time.
//!
//! It never stands down from its origin as a whole: each request it can't
//! carry is sent direct alone, as above, so no failing burst sends every
//! pi on the machine past the relay. One that stood down on a share
//! failed was tried. Its 33 stand-downs before a reset request went again
//! on another connection lasted 1 to 6 minutes each, while the origin kept
//! resetting through them, so they spared little, and in the day after,
//! none came at all.
//!
//! It says on stderr only what a reader may keep: each connection opened
//! and retired, why one couldn't be made, and counts of what it served,
//! every ten minutes and as it leaves, idle or stopped, unless a shutdown,
//! or a logout where the account doesn't linger, kills it first. Leaving,
//! it says them once it has dropped what it cut, so its last counts hold
//! every cut.
//! Nothing of a request's or an answer's headers or body is said, a failure
//! included, but for the size of a body the origin reset or left out of its
//! goodbye, and nothing is written to disk. A request it couldn't carry is
//! answered as a 502, or a 504 when the origin couldn't be reached in time,
//! or the 421 that sends pi direct once one reset or left out couldn't be
//! carried again, never by closing the socket, so pi decides what follows. A
//! body over 64 MiB is a 413, one pi leaves unfinished a 400 and one
//! still coming after a minute a 408, both counted as pi's cancel.
//!
//! Stopped by systemd, with SIGTERM, it leaves at once rather than once
//! idle: it closes each connection it holds as its answer ends, and sends
//! every request on one taken meanwhile direct with a 421, since nothing
//! else can answer them before it's gone. It takes connections until those
//! answers have ended or `--drain-within` runs out, and cuts the answers
//! still going then. It gives those it sent direct a few seconds more and
//! leaves, all inside the unit's stop timeout; a pi connecting in those
//! seconds waits on the socket for the relay systemd starts next. A second
//! SIGTERM cuts everything at once.
//!
//! A second socket, `--lend-socket`, answers a client that has no way to
//! the origin but the relay: the node's lend, carrying a cloud room's
//! requests, which can't follow a 421 direct and on 27 November failed
//! each one it was sent. There, wherever pi would be sent direct, the
//! request goes once more alone instead, on a connection opened for it and
//! closed with its answer, and failing that too it's a 502, for the lend's
//! own retry. An origin the relay can't carry to at all, its certificate
//! untrusted or its HTTP/2 missing, is a 502 at once, as alone it would
//! fail the same way. At most `ALONE_AT_MOST` go alone at once, past which
//! it's a 502 too, so a run of resets can't open a connection for each.
//! Those it saves are counted as answered, not failed. The lend's socket
//! takes no connection once the relay begins to leave: they wait on it for
//! the relay systemd starts next, since one taken would hold the leaving
//! relay for its whole answer. A request on one taken before goes alone,
//! and its answer is waited on as any other is.
//!
//! A switch doesn't restart a running relay, since a restart would send
//! every request direct until each answer still streaming ended, and cut
//! those that outlast the drain. It hands it over instead (src/main.rs
//! says how): the build the machine now names starts beside it on the same
//! sockets, and once that one listens, this one takes no more connections
//! and closes each it holds as its answer ends, carrying every request on
//! them meanwhile, so no pi is sent direct and no answer is cut but one
//! still streaming after `HANDED_OVER_ANSWERS_WITHIN`. It also leaves on
//! its own once nothing has been forwarded for a while, with no answer in
//! flight: it stops taking connections, gives one it took just then a
//! moment to say its request, then closes each as its answer ends. systemd
//! keeps the socket, so whoever asks next is answered by whatever build
//! and origin the machine now names. A request refused as another host's
//! isn't counted, so a relay left naming an origin the machine no longer
//! does still leaves.
//!
//! Long because the pool, the drain and the forwarding each read and set
//! the same few counters and slots under one relay, and split apart they
//! would hand each other its insides to keep one account of what is open.

use std::convert::Infallible;
use std::fmt;
use std::io;
use std::net::SocketAddr;
use std::path::Path;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex as Held, PoisonError, Weak};
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime};

use bytes::{Buf, Bytes};
use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt, Full, LengthLimitError, Limited};
use hyper::body::{Body as HttpBody, Frame, Incoming, SizeHint};
use hyper::client::conn::TrySendError;
use hyper::client::conn::http2::SendRequest;
use hyper::header::{self, HeaderMap, HeaderName};
use hyper::http::uri::{Authority, PathAndQuery, Scheme};
use hyper::{Request, Response, StatusCode, Uri, Version};
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use tokio::net::{TcpStream, UnixListener};
use tokio::sync::{Mutex, Notify, mpsc, oneshot, watch};
use tokio_rustls::TlsConnector;

mod line;

pub use line::{HELD_AT_MOST, SentCount};
use line::{Line, watch_the_line};

/// The port an https origin names when it names none.
const HTTPS_PORT: u16 = 443;
/// How long a connection to the origin may take to open, TLS included,
/// unless the relay is told otherwise.
pub const CONNECT_WITHIN: Duration = Duration::from_secs(10);
/// How long the relay waits, asked nothing and answering nothing, before
/// it leaves, unless told otherwise.
pub const IDLE_EXIT: Duration = Duration::from_secs(120);
/// How long a stopped relay waits on the answers it holds before it cuts
/// them, unless told otherwise: past most turns' answers, and with
/// `SAYS_GO_DIRECT_WITHIN` after it, under the stop timeout its unit sets,
/// so it leaves on its own and says its counts rather than being killed.
pub const DRAINS_WITHIN: Duration = Duration::from_secs(80);
/// How often an open connection is pinged, so one the network lost is
/// found before a request is sent down it, unless the relay is told
/// otherwise.
pub const PING_EVERY: Duration = Duration::from_secs(20);
/// How long a ping may wait for its answer before the connection is closed,
/// with every request on it. Long enough for a lossy uplink's resends to
/// back off a few times, since closing a live connection fails each request
/// it carries. One the network lost is found at most a minute after its
/// last frame was read, `PING_EVERY` and this together. Told to ping at
/// another pace, a relay waits on each ping as many times its pace.
const PING_ANSWERED_WITHIN: Duration = Duration::from_secs(40);
/// How long a request the person waits on may go without its answer
/// beginning before it goes once more, on a connection opened since. On a
/// lossy uplink a connection's pings take a minute to call it lost, and
/// pi's own retry waits more: on 2 December two sessions Joel typed to sat
/// 147 s and 225 s for a first word while 11 to 21% of the tunnel's
/// packets were lost. Told to ping at another pace, a relay waits as many
/// times this.
const FIRST_WORD_WITHIN: Duration = Duration::from_secs(30);
/// The header the harness marks a request the person waits on with. Only
/// the harness may set it, and it's the relay's alone, so it's taken off
/// before the origin.
const ATTENDED: &str = "x-pi-attended";
/// What `ATTENDED` says on a request the person waits on.
const ATTENDED_SAYS: &str = "1";
/// How often it reads how much the machine has sent, to tell whether the
/// line is full.
const LINE_READ_EVERY: Duration = Duration::from_secs(1);
/// The most each layer beneath h2's queue holds ahead of a ping: the one
/// DATA frame h2 is writing, rustls's records, and the kernel's unsent
/// bytes. hyper pings once nothing has been read for `PING_EVERY`, which
/// on an upload is the whole send, and h2 writes a pending ping before its
/// next frame, but behind whatever those layers already hold. Left alone,
/// a frame is as long as the stream's window (the origin allows 64 KiB
/// and frames to 16 MiB), rustls holds 64 KiB, and the kernel what
/// `net.ipv4.tcp_notsent_lowat` says, 128 KiB on our machines: measured on
/// 17 November, 128 KB waited on a connection moving 70 kbit/s, the ping
/// went unanswered within 20 s, and hyper closed the connection with every
/// request on it. At 16 KiB a layer, 48 KiB at most is ahead of a ping,
/// about six seconds at that rate, besides what is already in flight,
/// which the connection's window bounds and a lossy uplink keeps small.
const HELD_AHEAD_AT_MOST: usize = 16 * 1024;
/// How much of one answer the origin may send ahead of the relay reading
/// it. As of h2 0.4.20 (`Counts::record_data_frame`), each DATA frame
/// shorter than 256 bytes, but for a stream's last, is charged 256 less its
/// length against an allowance for the whole connection, half the
/// connection's window. The charge comes back as the relay reads the frame,
/// or drops its stream, and once the allowance is spent h2 ends the
/// connection with every request on it (`too_many_data_frames`, which 40
/// connections were retired on from 19 to 21 November). A streamed answer
/// is mostly such frames, and a pi too busy to read leaves them unread, so
/// this window bounds what one stalled answer costs: 192 KiB in 64-byte
/// frames. Shorter frames cost more, up to 255 bytes for each byte of
/// window, so an answer in frames of a few bytes could spend 16 MiB alone;
/// most of a model's streamed events are longer than 64 bytes. Empty frames
/// take no window and fall under h2's other limit, 100 over a connection's
/// life, which no setting reaches. The window still carries about two and
/// a half megabits a stream over a 200 ms round trip, far past a model's
/// streamed answer.
const STREAM_WINDOW: u32 = 64 * 1024;
/// How much of every answer on a connection the origin may send ahead of
/// the relay reading it. Past the stream windows of the answers it carries
/// it buffers nothing more, so what it sets is h2's allowance, its half:
/// 32 MiB, about 170 stalled answers in 64-byte frames. That is past the
/// ninety or so requests sixty sessions hold, even when retired connections
/// leave them all on one, all stalled at once on a machine under load.
/// Unread payload stays at most 64 KiB an answer, about 6 MiB for ninety;
/// h2 adds a record for each frame held, and small frames can keep the
/// buffers they were read into alive, so the memory held is more than that.
/// hyper's adaptive window started it at 64 KiB, an allowance of 32 KiB,
/// which about 300 unread frames of 150 bytes spent.
const CONNECTION_WINDOW: u32 = 64 * 1024 * 1024;
/// The most of an error's account the journal keeps for one line, since
/// the origin's goodbye carries debug data of its choosing.
const SAID_AT_MOST: usize = 300;
/// How often the counts are said, when anything was asked since.
const COUNTS_EVERY: Duration = Duration::from_secs(600);
/// How long it waits before accepting again after an accept fails, so a
/// machine out of descriptors isn't spun on.
const ACCEPT_AGAIN_AFTER: Duration = Duration::from_millis(100);
/// The most times a request hyper handed back unsent goes again.
const SENT_AGAIN_AT_MOST: usize = 2;
/// The most of the lend's requests going alone at once, each on a
/// connection of its own past the slots' retire allowance. Resets ran at
/// 16 an hour on 28 November with every slot's connection open, so a
/// handful is room for a burst, and a storm gets 502s for the lend's own
/// retry rather than a TLS handshake each.
const ALONE_AT_MOST: usize = 4;
/// How long after an attempt to open a connection failed before one is
/// opened behind others again.
const OPEN_BEHIND_AGAIN_AFTER: Duration = Duration::from_secs(30);
/// How long a leaving relay still takes connections, to send each direct,
/// when its idle time is longer.
const TAKES_LATE_CONNECTIONS_FOR: Duration = Duration::from_secs(10);
/// How long a stopped relay, its answers ended, gives the connections it
/// was sending direct to finish their 421: a few lines each, so a few
/// seconds is plenty on a loaded machine.
const SAYS_GO_DIRECT_WITHIN: Duration = Duration::from_secs(5);
/// How long a connection taken just as the relay leaves has to say its
/// request, which pi sends as it connects.
const LEAVING_GRACE: Duration = Duration::from_millis(500);
/// How long a relay handed over waits on the answers it holds before it
/// cuts them. Nothing waits on it to leave, so it's longer than a stop's
/// drain: a model's answer that streams for ten minutes is a stuck one.
pub const HANDED_OVER_ANSWERS_WITHIN: Duration = Duration::from_secs(600);
/// How far the wall clock may run ahead of the relay's own between two
/// requests before the machine is taken to have slept.
const SLEPT_AT_LEAST: Duration = Duration::from_secs(10);

/// What a relay answers with: the origin's body, or a line of its own.
type Body = BoxBody<Bytes, hyper::Error>;
/// What a relay sends to its origin: pi's body, read whole and sent in
/// pieces, so it can go again.
type Sent = InPieces<Full<Bytes>>;

/// A body handed on in pieces of at most `HELD_AHEAD_AT_MOST`, so that no
/// DATA frame h2 writes is longer, since h2 cuts a frame from one piece
/// and never joins two. `handed` is told once its last piece is handed
/// on, which h2 does only as the origin's flow-control window opens, so
/// the origin then holds all of it but a window's worth.
struct InPieces<B> {
    body: B,
    rest: Bytes,
    handed: Arc<Notify>,
}

impl<B: HttpBody> InPieces<B> {
    /// `body`, to be handed on in pieces; one with nothing in it is handed
    /// on already.
    fn new(body: B) -> Self {
        let handed = Arc::new(Notify::new());
        if body.is_end_stream() {
            handed.notify_one();
        }
        Self {
            body,
            rest: Bytes::new(),
            handed,
        }
    }
}

impl<B> InPieces<B> {
    /// The next piece of what's left of the last frame read, if any is.
    fn piece(&mut self) -> Option<Bytes> {
        if self.rest.is_empty() {
            return None;
        }
        let length = self.rest.len().min(HELD_AHEAD_AT_MOST);
        Some(self.rest.split_to(length))
    }
}

impl<B> HttpBody for InPieces<B>
where
    B: HttpBody<Data = Bytes> + Unpin,
{
    type Data = Bytes;
    type Error = B::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, B::Error>>> {
        let next = if let Some(piece) = self.piece() {
            Poll::Ready(Some(Ok(Frame::data(piece))))
        } else {
            match Pin::new(&mut self.body).poll_frame(cx) {
                Poll::Ready(Some(Ok(frame))) => match frame.into_data() {
                    Ok(data) => {
                        self.rest = data;
                        // An empty frame read stays an empty frame.
                        let piece = self.piece().unwrap_or_default();
                        Poll::Ready(Some(Ok(Frame::data(piece))))
                    }
                    Err(trailers) => Poll::Ready(Some(Ok(trailers))),
                },
                read => read,
            }
        };
        if next.is_ready() && self.is_end_stream() {
            self.handed.notify_one();
        }
        next
    }

    fn is_end_stream(&self) -> bool {
        self.rest.is_empty() && self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        let left = self.body.size_hint();
        let held = self.rest.len() as u64;
        let mut hint = SizeHint::new();
        hint.set_lower(left.lower().saturating_add(held));
        if let Some(upper) = left.upper() {
            hint.set_upper(upper.saturating_add(held));
        }
        hint
    }
}

/// The one https origin a relay forwards to.
#[derive(Clone, Debug)]
pub struct Origin {
    authority: Authority,
    host: String,
    port: u16,
}

impl Origin {
    /// Reads an origin, an https URL naming a host and maybe a port alone.
    ///
    /// # Errors
    ///
    /// When it isn't a URL, isn't https, or carries credentials, a path or
    /// a query, none of which an origin has.
    pub fn parse(text: &str) -> Result<Origin, String> {
        let uri: Uri = text.parse().map_err(|_| format!("{text} isn't a URL"))?;
        if uri.scheme() != Some(&Scheme::HTTPS) {
            return Err("it forwards over https alone".to_owned());
        }
        let authority = uri.authority().ok_or("it names no host")?.clone();
        if authority.as_str().contains('@') {
            return Err("an origin carries no credentials".to_owned());
        }
        if uri
            .path_and_query()
            .is_some_and(|asked| asked.as_str() != "/")
        {
            return Err("an origin is a host alone, with no path or query".to_owned());
        }
        let host = authority
            .host()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned();
        let port = port_of(&authority).ok_or("its port isn't one")?;
        Ok(Origin {
            authority,
            host,
            port,
        })
    }

    /// Whether a request naming `asked` as its host is asking this origin.
    fn is_named_by(&self, asked: &str) -> bool {
        asked.parse::<Authority>().is_ok_and(|named| {
            named.host().eq_ignore_ascii_case(self.authority.host())
                && port_of(&named) == Some(self.port)
        })
    }
}

/// The port `authority` names, or https's when it names none; nothing when
/// what follows its host isn't a port, as `:84433` isn't, which the http
/// crate reads as no port at all.
fn port_of(authority: &Authority) -> Option<u16> {
    let text = authority.as_str();
    let host = authority.host();
    let after = text.rfind(host).map_or("", |at| &text[at + host.len()..]);
    if after.is_empty() {
        return Some(HTTPS_PORT);
    }
    after.strip_prefix(':')?.parse().ok()
}

/// The roots a relay trusts the origin's certificate to chain to.
pub struct Roots(rustls::RootCertStore);

impl Roots {
    /// The public roots, as Mozilla's programme keeps them.
    #[must_use]
    pub fn public() -> Roots {
        Roots(rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        })
    }

    /// Only the roots a PEM file holds.
    ///
    /// # Errors
    ///
    /// When the file can't be read, or holds no certificate a root can be.
    pub fn from_pem(file: &Path) -> Result<Roots, String> {
        let mut store = rustls::RootCertStore::empty();
        for certificate in CertificateDer::pem_file_iter(file).map_err(|why| why.to_string())? {
            store
                .add(certificate.map_err(|why| why.to_string())?)
                .map_err(|why| why.to_string())?;
        }
        if store.is_empty() {
            return Err(format!("{} holds no certificate", file.display()));
        }
        Ok(Roots(store))
    }
}

/// How long a relay gives things: a connection to open, itself to sit
/// idle before it leaves (never, when none), and its answers to end once
/// stopped.
#[derive(Clone, Copy, Debug)]
pub struct Clocks {
    /// How long a connection to the origin may take to open.
    pub connect_within: Duration,
    /// How long it sits asked nothing before it leaves, if ever.
    pub idle_exit: Option<Duration>,
    /// How long, once stopped, it waits on the answers it holds.
    pub drains_within: Duration,
    /// How often it pings an open connection; each ping waits on its
    /// answer `PING_ANSWERED_WITHIN` to `PING_EVERY` of that.
    pub ping_every: Duration,
}

impl Clocks {
    /// How long a ping may wait for its answer at this pace.
    fn ping_answered_within(&self) -> Duration {
        PING_ANSWERED_WITHIN.mul_f64(self.ping_every.div_duration_f64(PING_EVERY))
    }

    /// How long a request the person waits on may wait for its answer to
    /// begin at this pace.
    fn first_word_within(&self) -> Duration {
        FIRST_WORD_WITHIN.mul_f64(self.ping_every.div_duration_f64(PING_EVERY))
    }

    /// How often it reads the line at this pace.
    fn line_read_every(&self) -> Duration {
        LINE_READ_EVERY.mul_f64(self.ping_every.div_duration_f64(PING_EVERY))
    }
}

impl Default for Clocks {
    fn default() -> Clocks {
        Clocks {
            connect_within: CONNECT_WITHIN,
            idle_exit: Some(IDLE_EXIT),
            drains_within: DRAINS_WITHIN,
            ping_every: PING_EVERY,
        }
    }
}

/// What a relay that has left says last: its counts, once its runtime
/// has dropped the answers it cut, which count only then. Said earlier,
/// they'd say none was cut just before a later line said some were.
#[must_use = "a relay's last counts are said only when its last word is"]
pub struct LastWord(Arc<Counts>);

impl LastWord {
    /// Says the counts as they stand once everything it cut has ended.
    pub fn say(&self) {
        self.0.say();
    }
}

/// What a relay has done, as counts alone.
#[derive(Default)]
struct Counts {
    asked: AtomicU64,
    refused: AtomicU64,
    failed: AtomicU64,
    reset: AtomicU64,
    /// Requests reset, left out of a goodbye or lost to their pings before
    /// their answers began, sent once more and answered, so the ones a
    /// resend saved; those reset or left out it didn't save are with the
    /// failed ones reset or left out, and those lost to their pings with
    /// the failed alone, unless a reset ended them as they went again.
    again: AtomicU64,
    cancelled: AtomicU64,
    /// Answers the relay cut as it was stopped, rather than pi, so a
    /// restart's cuts aren't read as Escape pressed.
    cut: AtomicU64,
    /// Whether an answer dropped unfinished from now on was cut by the
    /// relay's stop rather than given up by pi.
    cutting: AtomicBool,
    opened: AtomicU64,
    open: AtomicUsize,
    /// Answers broken off midway, so streams that broke show in the
    /// counts as well as resets do.
    broken: AtomicU64,
    /// What the counts were when last said, but for how many connections
    /// were taking requests.
    said_as: Held<[u64; 9]>,
    /// Plain bodies the origin was sent coded, so what coding saved the
    /// uplink reads from its journal: how many, their bytes plain and the
    /// bytes that went for them, and how many the origin refused coded and
    /// was sent plain too. One coded that went nowhere, or went alone
    /// plain, isn't among them, so an outage can't read as a saving. The
    /// bytes that went count the whole body at each send, though a send
    /// the origin refused as a stream may have taken none of it, so they
    /// are at least what went: a saving read from them is never too large.
    /// A refused body's plain bytes count as it's handed to go plain, and
    /// again at each further send, its going alone among them.
    coded: AtomicU64,
    coded_from: AtomicU64,
    coded_to: AtomicU64,
    refused_coded: AtomicU64,
    /// What the coding counts were when last said.
    coding_said_as: Held<[u64; 4]>,
}

impl Counts {
    /// Says the counts, when any has moved since they were last said: a
    /// request asked before then may have ended since.
    fn say(&self) {
        if let Some(line) = self.line() {
            eprintln!("{line}");
        }
        if let Some(line) = self.coding_line() {
            eprintln!("{line}");
        }
    }

    /// A refused body's `plain` bytes, sent plain once more after it went
    /// coded.
    fn sent_plain_too(&self, plain: usize) {
        self.coded_to
            .fetch_add(u64::try_from(plain).unwrap_or(u64::MAX), Ordering::Relaxed);
    }

    /// A plain body of `from` bytes that went to the origin as `to`.
    fn coded(&self, from: usize, to: usize) {
        self.coded.fetch_add(1, Ordering::Relaxed);
        self.coded_from
            .fetch_add(u64::try_from(from).unwrap_or(u64::MAX), Ordering::Relaxed);
        self.coded_to
            .fetch_add(u64::try_from(to).unwrap_or(u64::MAX), Ordering::Relaxed);
    }

    /// What coding has done, said on a line of its own so the counts' line
    /// reads as it did, or none when none has moved since it last was.
    fn coding_line(&self) -> Option<String> {
        let now = [
            &self.coded,
            &self.coded_from,
            &self.coded_to,
            &self.refused_coded,
        ]
        .map(|count| count.load(Ordering::Relaxed));
        {
            let mut said_as = self
                .coding_said_as
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if *said_as == now {
                return None;
            }
            *said_as = now;
        }
        let [coded, from, to, refused] = now;
        Some(format!(
            "model-relay: {coded} plain bodies sent coded, {from} bytes that went as {to}; \
             {refused} of them refused coded and sent plain too"
        ))
    }

    /// The counts as said, or none when none has moved since they last
    /// were.
    fn line(&self) -> Option<String> {
        let now = [
            &self.asked,
            &self.refused,
            &self.failed,
            &self.reset,
            &self.again,
            &self.cancelled,
            &self.cut,
            &self.opened,
            &self.broken,
        ]
        .map(|count| count.load(Ordering::Relaxed));
        {
            let mut said_as = self.said_as.lock().unwrap_or_else(PoisonError::into_inner);
            if *said_as == now {
                return None;
            }
            *said_as = now;
        }
        let [
            asked,
            refused,
            failed,
            reset,
            again,
            cancelled,
            cut,
            opened,
            broken,
        ] = now;
        Some(format!(
            "model-relay: {asked} asked, {refused} refused, {failed} failed, {reset} of them \
             reset or left out; {again} reset, left out or lost and sent again; pi cancelled \
             {cancelled}; {cut} cut as it was stopped; {opened} connections opened, {} taking \
             requests; {broken} broken off midway",
            self.open.load(Ordering::Relaxed),
        ))
    }
}

/// What's open for a request reset to go once more on.
enum ForAgain {
    /// A connection, other than the one that reset it.
    Open(usize, Kept),
    /// None, as its slot kept the one that reset it and no other is open.
    Kept,
    /// None, with the one that reset it retired, so one may be opened.
    Closed,
}

/// A request asked that nothing else counts yet: while its body is read,
/// and while it waits on a connection to go on, first or once more after a
/// reset. Should pi leave meanwhile, hyper drops the request with nothing
/// said, so it's counted as pi's cancel, or as cut when a stop's cut drops
/// it; otherwise it would be counted as asked and nothing else.
struct Uncounted<'a>(Option<&'a Counts>);

impl<'a> Uncounted<'a> {
    /// A request starting to wait, for `counts`.
    fn new(counts: &'a Counts) -> Self {
        Uncounted(Some(counts))
    }

    /// Its wait is over, with or without a connection.
    fn over(mut self) {
        self.0 = None;
    }
}

impl Drop for Uncounted<'_> {
    fn drop(&mut self) {
        if let Some(counts) = self.0 {
            if counts.cutting.load(Ordering::SeqCst) {
                counts.cut.fetch_add(1, Ordering::Relaxed);
            } else {
                counts.cancelled.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

/// What one connection to the origin has carried: the requests sent down
/// it, and how many of those pi gave up on before their answers ended.
/// hyper cancels each of those at the origin, if it had reached it, and on
/// 18 November the origin reset every stream on a connection at once,
/// several connections in the same second, whatever their age: an origin
/// that counts the cancels a connection carries would do that, and a
/// shared connection gathers the cancels of every session on it.
///
/// It says its last count once nothing holds it, the connection retired
/// and every answer it carried ended or given up on, since an answer can
/// still be read after its connection has gone.
#[derive(Default)]
struct Tally {
    at: usize,
    number: u64,
    asked: AtomicU64,
    cancelled: AtomicU64,
    cut: AtomicU64,
}

impl Tally {
    /// The tally of connection `at`'s `number`.
    fn of(at: usize, number: u64) -> Tally {
        Tally {
            at,
            number,
            asked: AtomicU64::new(0),
            cancelled: AtomicU64::new(0),
            cut: AtomicU64::new(0),
        }
    }

    /// How the log says it so far.
    fn said(&self) -> String {
        format!(
            "after {} asked and {} cancelled on it",
            self.asked.load(Ordering::Relaxed),
            self.cancelled.load(Ordering::Relaxed)
        )
    }
}

impl Drop for Tally {
    fn drop(&mut self) {
        let asked = self.asked.load(Ordering::Relaxed);
        // A connection that never opened, or carried nothing, has nothing
        // to say.
        if asked > 0 {
            eprintln!(
                "model-relay: connection {}.{} carried {asked} asked, {} of them cancelled \
                 and {} cut",
                self.at,
                self.number,
                self.cancelled.load(Ordering::Relaxed),
                self.cut.load(Ordering::Relaxed)
            );
        }
    }
}

/// One request on a connection, from when it's sent down it until its
/// answer ends or fails. Dropped before either, pi gave up on it, and it's
/// counted as cancelled, or the relay's stop cut it, and it's counted as
/// cut.
struct OnTheWay {
    tally: Arc<Tally>,
    counts: Arc<Counts>,
    ended: AtomicBool,
}

impl OnTheWay {
    /// A request sent down the connection `tally` counts for.
    fn sent(tally: &Arc<Tally>, counts: &Arc<Counts>) -> OnTheWay {
        tally.asked.fetch_add(1, Ordering::Relaxed);
        OnTheWay {
            tally: Arc::clone(tally),
            counts: Arc::clone(counts),
            ended: AtomicBool::new(false),
        }
    }

    /// It came to an end of its own: answered whole, or failed. Says
    /// whether it ended just now, rather than before.
    fn end(&self) -> bool {
        !self.ended.swap(true, Ordering::Relaxed)
    }

    /// hyper handed it back unsent, so it was never this connection's.
    fn unsent(&self) {
        self.tally.asked.fetch_sub(1, Ordering::Relaxed);
        self.end();
    }

    /// It failed: handed back `unsent`, or on its way.
    fn failed(&self, unsent: bool) {
        if unsent {
            self.unsent();
        } else {
            self.end();
        }
    }
}

impl Drop for OnTheWay {
    fn drop(&mut self) {
        if self.ended.load(Ordering::Relaxed) {
            return;
        }
        if self.counts.cutting.load(Ordering::SeqCst) {
            self.tally.cut.fetch_add(1, Ordering::Relaxed);
            self.counts.cut.fetch_add(1, Ordering::Relaxed);
        } else {
            self.tally.cancelled.fetch_add(1, Ordering::Relaxed);
            self.counts.cancelled.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// An answer's body, whose request ends once the body has: read to its
/// end, or as far as its length said, or failed, so one broken off midway
/// is counted as broken rather than as pi's cancel.
struct Answering<B> {
    body: B,
    on_the_way: OnTheWay,
    left: Option<u64>,
}

impl<B: HttpBody> Answering<B> {
    /// `body`, the answer to the request `on_the_way`.
    fn new(body: B, on_the_way: OnTheWay) -> Self {
        let left = body.size_hint().exact();
        let answering = Self {
            body,
            on_the_way,
            left,
        };
        if left == Some(0) {
            answering.ended(None);
        }
        answering
    }
}

impl<B> Answering<B> {
    /// Ends the request, answered whole or failing with `why`, counting
    /// it broken off once when it failed.
    fn ended(&self, why: Option<&(dyn std::error::Error + 'static)>) {
        if self.on_the_way.end() && why.is_some() {
            self.on_the_way
                .counts
                .broken
                .fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl<B> HttpBody for Answering<B>
where
    B: HttpBody + Unpin,
    B::Error: std::error::Error + 'static,
{
    type Data = B::Data;
    type Error = B::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<B::Data>, B::Error>>> {
        let read = Pin::new(&mut self.body).poll_frame(cx);
        match &read {
            Poll::Ready(None) => self.ended(None),
            Poll::Ready(Some(Err(why))) => {
                self.ended(Some(why as &(dyn std::error::Error + 'static)));
            }
            Poll::Ready(Some(Ok(frame))) => {
                let length = frame.data_ref().map_or(0, |data| data.remaining() as u64);
                // hyper stops reading an answer once it has written the
                // length it was given, before the frame that ends it.
                if let Some(left) = self.left.as_mut() {
                    *left = left.saturating_sub(length);
                    if *left == 0 {
                        self.ended(None);
                    }
                }
            }
            Poll::Pending => {}
        }
        read
    }

    fn is_end_stream(&self) -> bool {
        // hyper stops reading a body that says it has ended, so this is
        // where an answer read whole may be heard of last.
        let ended = self.body.is_end_stream();
        if ended {
            self.ended(None);
        }
        ended
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

/// What a relay is doing now: the requests it has in hand, their answers
/// included, and when it last had none.
struct Busy {
    now: AtomicUsize,
    quiet_since: Held<Instant>,
}

impl Busy {
    /// One request more in hand, until what's returned is dropped.
    fn one(self: &Arc<Busy>) -> InHand {
        self.now.fetch_add(1, Ordering::SeqCst);
        InHand(Arc::clone(self))
    }

    /// How long it has had nothing in hand, or none while it has.
    fn quiet_for(&self) -> Option<Duration> {
        let since = *self
            .quiet_since
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (self.now.load(Ordering::SeqCst) == 0).then(|| since.elapsed())
    }
}

/// A request in hand, from when it's asked until its answer is sent or
/// given up on.
struct InHand(Arc<Busy>);

/// What keeps a relay from leaving idle while it holds work no request
/// does, as a hand-over under way.
#[derive(Clone)]
pub struct Stay(Arc<Busy>);

impl Stay {
    /// Kept from leaving idle until what's returned is dropped.
    #[must_use]
    pub fn keep(&self) -> Staying {
        Staying {
            _in_hand: self.0.one(),
        }
    }
}

/// A relay kept from leaving idle, until it's dropped.
pub struct Staying {
    _in_hand: InHand,
}

impl Drop for InHand {
    fn drop(&mut self) {
        if self.0.now.fetch_sub(1, Ordering::SeqCst) == 1 {
            *self
                .0
                .quiet_since
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Instant::now();
        }
    }
}

/// The relay's own words for a request it can't carry, which pi goes
/// direct on.
const CANT_CARRY: &str = "this relay can't carry a request to its origin, so go directly\n";

/// Why a connection to the origin couldn't be had.
#[derive(Clone, Copy)]
enum Unreachable {
    /// It wasn't made in the time it had.
    Late,
    /// It was refused, or failed on the way.
    Refused,
    /// The origin's name couldn't be looked up, as when the network the
    /// machine looks names up through is down, so pi's person reads that,
    /// not the origin, as what failed.
    Unnamed,
    /// It was reached, but not as this relay can carry a request to it:
    /// its certificate isn't one the relay trusts, or it doesn't speak
    /// HTTP/2. pi reaches it directly instead, as it would with no relay.
    Unfit,
}

impl Unreachable {
    /// What pi is answered: a 504 or a 502 for its retry, or a 421 that
    /// sends it direct.
    fn said(self) -> Response<Body> {
        match self {
            Unreachable::Late => said(
                StatusCode::GATEWAY_TIMEOUT,
                "this relay couldn't reach its origin in time\n",
            ),
            Unreachable::Refused => said(
                StatusCode::BAD_GATEWAY,
                "this relay couldn't reach its origin\n",
            ),
            Unreachable::Unnamed => said(
                StatusCode::BAD_GATEWAY,
                "this relay couldn't look up its origin's name\n",
            ),
            Unreachable::Unfit => said(StatusCode::MISDIRECTED_REQUEST, CANT_CARRY),
        }
    }

    /// What the lend is answered: as pi is, but a 502 where pi's 421 would
    /// send it direct, since the lend can't go direct, and alone it would
    /// meet the same certificate or the same missing HTTP/2.
    fn said_to_the_lend(self) -> Response<Body> {
        match self {
            Unreachable::Unfit => said(
                StatusCode::BAD_GATEWAY,
                "this relay can't carry a request to its origin\n",
            ),
            reachable_later => reachable_later.said(),
        }
    }
}

/// Why a request wasn't carried.
enum NotCarried {
    /// What it's answered, counted already.
    Answered(Box<Response<Body>>),
    /// The lend's, which goes alone where pi's would go direct, counted by
    /// how that ends.
    GoesAlone,
}

/// Why a relay stops taking connections as it did.
enum Ends {
    /// It has had nothing in hand for its idle time.
    Idle,
    /// systemd stopped it.
    Stopped,
    /// Another build took its sockets over.
    HandedOver,
}

/// How far a relay is through leaving, as each connection it took hears.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Leave {
    /// It takes requests.
    Not,
    /// It closes each connection it holds as its answer ends.
    AsAnswersEnd,
    /// It cuts the answers it holds, its drain having run out.
    Now,
}

/// How many of pi's connections a relay holds, and a way to hear when it
/// holds none.
#[derive(Default)]
struct Connections {
    now: AtomicUsize,
    none: Notify,
}

impl Connections {
    /// One more connection, held until what it gives back is dropped.
    fn one(self: &Arc<Connections>) -> Holding {
        self.now.fetch_add(1, Ordering::SeqCst);
        Holding(Arc::clone(self))
    }

    /// Ends once no connection is held.
    async fn none_held(&self) {
        loop {
            let none = self.none.notified();
            tokio::pin!(none);
            none.as_mut().enable();
            if self.now.load(Ordering::SeqCst) == 0 {
                return;
            }
            none.await;
        }
    }
}

/// A connection a relay holds.
struct Holding(Arc<Connections>);

impl Drop for Holding {
    fn drop(&mut self) {
        if self.0.now.fetch_sub(1, Ordering::SeqCst) == 1 {
            self.0.none.notify_waiters();
        }
    }
}

/// One of the connections a relay keeps: the one open, if it is, how many
/// it has kept, and the lock whoever opens it holds, so it's opened once.
struct Slot<S = SendRequest<Sent>> {
    open: Held<Option<Kept<S>>>,
    kept: AtomicU64,
    opening: Mutex<()>,
    retired: Held<Option<Instant>>,
    /// Which of its connections a reset last lost a request beneath, and
    /// when the first of them heard it.
    lost: Held<Option<(u64, Instant)>>,
}

/// An attempt to open a connection that failed: when its dial began, when
/// it failed and why.
#[derive(Clone, Copy)]
struct Failed {
    dialled: Instant,
    when: Instant,
    why: Unreachable,
}

/// How seldom a slot retires a connection for a reset, at most. One bad
/// connection is retired at its first reset, and its fresh one isn't
/// retired again for this long. A retired connection stays up while its
/// answers stream, minutes for a long one, so an origin resetting on every
/// connection would otherwise have the relay hold a connection for each
/// reset, where it means to hold a few.
const RETIRED_FOR_A_RESET_AT_MOST_EVERY: Duration = Duration::from_secs(60);

/// The largest body the relay reads, which it holds whole until its answer
/// begins so a reset request can go again. pi's turns run to a few
/// megabytes, images and all, and the socket is the account's alone, so
/// this only keeps a runaway sender from taking the relay's memory.
const BODY_AT_MOST: usize = 64 * 1024 * 1024;
/// How long the relay waits on a body to end. pi writes its whole body at
/// once over a socket on this machine, so one still coming after this was
/// left unfinished, and a request in hand would otherwise keep the relay,
/// and its build, from ever leaving.
const BODY_WITHIN: Duration = Duration::from_secs(60);

/// A connection a slot keeps: its sender, which of the slot's it is, so
/// what retires it can't retire one opened since, and what it has carried.
#[derive(Clone)]
struct Kept<S = SendRequest<Sent>> {
    number: u64,
    sender: S,
    tally: Arc<Tally>,
    /// When its dial began, so a request its connection's reset lost goes
    /// only on one dialled since the loss.
    opened: Instant,
}

/// What a slot keeps of a connection: something to send down, which says
/// when the connection beneath it has closed.
trait Sender: Clone {
    /// Whether its connection has closed.
    fn is_closed(&self) -> bool;
}

impl Sender for SendRequest<Sent> {
    fn is_closed(&self) -> bool {
        SendRequest::is_closed(self)
    }
}

/// How soon after the machine wakes the kernel first probes a connection
/// still open, once it has heard nothing on it for this long. A
/// stream whose network went while the machine slept hears nothing more,
/// and hyper's ping, timed on a clock that stopped while it slept, would
/// wait until `PING_EVERY` had passed awake, then `PING_ANSWERED_WITHIN`.
const PROBED_AFTER_A_SLEEP: Duration = Duration::from_secs(1);
/// How often the kernel probes such a connection again while unanswered.
const PROBED_EVERY_AFTER_A_SLEEP: Duration = Duration::from_secs(2);
/// How many probes go unanswered before the kernel ends the connection,
/// about ten seconds after the first, for pi to ask again. Long enough for
/// a network and its tunnel to come back, as one did within five seconds
/// of waking on 25 November, so an answer that survived isn't cut. The
/// kernel counts the probes alone, since no user timeout is set: tcp(7)
/// says one would override this count, from the last segment heard before
/// the sleep.
const PROBES_AFTER_A_SLEEP: u32 = 5;
/// How long after a sleep the kernel is asked to stop probing, past the
/// end of a connection no probe was answered on, so one that survived is
/// left to its pings again and a later lapse doesn't end it in seconds.
const PROBED_FOR_AFTER_A_SLEEP: Duration = Duration::from_secs(15);

/// The TCP connections to the origin a relay has put in its slots, each
/// held weakly so it still closes once hyper lets it go, to be probed once
/// the machine has slept; and how many times it has slept.
///
/// Its lock is taken before any slot's, never after, so a connection goes
/// into its slot and here under it, and a sleep retires every slot under
/// it too. The relay's runtime has one thread, and nothing awaits between
/// a connection opening and its keeping, which holds that already; the
/// nesting keeps it holding on a runtime of several.
#[derive(Default)]
struct Probes {
    watched: Held<Vec<Watched>>,
    sleeps: AtomicU64,
}

/// A connection watched to be probed: its name, and the sleep that last
/// had it probed, if one has.
struct Watched {
    named: Named,
    tcp: Weak<TcpStream>,
    probed_by: Option<u64>,
}

/// The connections one sleep had probed, to say which and to stop
/// probing once it has done its work.
struct Probing {
    named: Vec<Named>,
    sleep: u64,
}

impl Probes {
    /// Watches `tcp`, `named`, to be probed after a sleep, as `keeping` puts
    /// it in its slot, forgetting those closed since. A sleep finds it
    /// both watched here and in its slot, or neither.
    fn keep<T>(&self, named: Named, tcp: &Arc<TcpStream>, keeping: impl FnOnce() -> T) -> T {
        let mut watching = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        watching.retain(|watched| watched.tcp.strong_count() > 0);
        watching.push(Watched {
            named,
            tcp: Arc::downgrade(tcp),
            probed_by: None,
        });
        keeping()
    }

    /// Has `retiring` retire every connection, then the kernel probe each
    /// watched one still open, once it has gone `PROBED_AFTER_A_SLEEP` unheard,
    /// so one whose network went while the machine slept fails in seconds
    /// and one that survived carries on.
    ///
    /// Each still open carries an answer or soon closes, whether this
    /// sleep retired it or a reset, a goodbye or a sleep before did. The
    /// kernel probes only while all that was sent has been acknowledged,
    /// so one with data in flight, as an upload or an unanswered ping has,
    /// lasts until its ping fails, as it did before. One still opening as
    /// the machine slept isn't watched yet, so isn't probed: it takes
    /// requests.
    fn probe(&self, retiring: impl FnOnce()) -> Probing {
        let soon = socket2::TcpKeepalive::new()
            .with_time(PROBED_AFTER_A_SLEEP)
            .with_interval(PROBED_EVERY_AFTER_A_SLEEP)
            .with_retries(PROBES_AFTER_A_SLEEP);
        let mut watching = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        retiring();
        let sleep = self.sleeps.fetch_add(1, Ordering::SeqCst) + 1;
        let mut named = Vec::new();
        for watched in watching.iter_mut() {
            let Some(tcp) = watched.tcp.upgrade() else {
                continue;
            };
            // Marked either way, since a failure may come once keepalive is
            // on, partway through its settings, and only a stop turns it off.
            watched.probed_by = Some(sleep);
            match socket2::SockRef::from(&*tcp).set_tcp_keepalive(&soon) {
                Ok(()) => named.push(watched.named),
                // It then lasts until its ping fails, as it would have.
                Err(why) => eprintln!("model-relay: {} couldn't be probed: {why}", watched.named),
            }
        }
        Probing { named, sleep }
    }

    /// Has the kernel stop probing those still open that `probing` began
    /// on, as a connection opened does, and says how many of those it
    /// named. One whose probe failed is stopped too, in case it failed
    /// partway, but isn't counted, since the sleep didn't say it probed it.
    /// One a later sleep had probed again is left to that sleep's own end.
    fn stop(&self, probing: &Probing) -> usize {
        let mut watching = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        let mut stopped = 0;
        for watched in watching
            .iter_mut()
            .filter(|watched| watched.probed_by == Some(probing.sleep))
        {
            watched.probed_by = None;
            let Some(tcp) = watched.tcp.upgrade() else {
                continue;
            };
            match socket2::SockRef::from(&*tcp).set_keepalive(false) {
                Ok(()) if probing.named.contains(&watched.named) => stopped += 1,
                Ok(()) => {}
                Err(why) => eprintln!(
                    "model-relay: {}'s probes couldn't be stopped: {why}",
                    watched.named
                ),
            }
        }
        stopped
    }
}

impl Probing {
    /// How many connections are probed.
    fn len(&self) -> usize {
        self.named.len()
    }
}

impl fmt::Display for Probing {
    /// Which connections are probed, as the log names them after what it
    /// says of them, or nothing when none is.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, named) in self.named.iter().enumerate() {
            let between = if index == 0 { ": " } else { ", " };
            write!(f, "{between}{named}")?;
        }
        Ok(())
    }
}

/// A TCP connection to the origin, shared with the `Probes` that may
/// probe it, so the relay can reach its socket while TLS and hyper own
/// the stream. It closes once this is dropped, as the probes hold it
/// weakly.
struct Probed(Arc<TcpStream>);

impl tokio::io::AsyncRead for Probed {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            std::task::ready!(self.0.poll_read_ready(cx))?;
            match self.0.try_read(buf.initialize_unfilled()) {
                Ok(read) => {
                    buf.advance(read);
                    return Poll::Ready(Ok(()));
                }
                // Readiness was stale, and trying cleared it.
                Err(why) if why.kind() == io::ErrorKind::WouldBlock => {}
                Err(why) => return Poll::Ready(Err(why)),
            }
        }
    }
}

impl tokio::io::AsyncWrite for Probed {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        loop {
            std::task::ready!(self.0.poll_write_ready(cx))?;
            match self.0.try_write(buf) {
                // Readiness was stale, and trying cleared it.
                Err(why) if why.kind() == io::ErrorKind::WouldBlock => {}
                written => return Poll::Ready(written),
            }
        }
    }

    // TLS writes its records as several buffers at once, which would
    // otherwise go one write, and with no delay one segment, each.
    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        loop {
            std::task::ready!(self.0.poll_write_ready(cx))?;
            match self.0.try_write_vectored(bufs) {
                // Readiness was stale, and trying cleared it.
                Err(why) if why.kind() == io::ErrorKind::WouldBlock => {}
                written => return Poll::Ready(written),
            }
        }
    }

    fn is_write_vectored(&self) -> bool {
        true
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        // A socket holds nothing of its own to flush.
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(socket2::SockRef::from(&*self.0).shutdown(std::net::Shutdown::Write))
    }
}

impl<S> Slot<S> {
    /// A slot with no connection yet.
    fn new() -> Self {
        Slot {
            open: Held::new(None),
            kept: AtomicU64::new(0),
            opening: Mutex::new(()),
            retired: Held::new(None),
            lost: Held::new(None),
        }
    }

    /// The number the next connection opened in this slot is known by.
    fn next_number(&self) -> u64 {
        self.kept.fetch_add(1, Ordering::Relaxed)
    }

    /// When a reset of connection `number` beneath a request was first
    /// heard: now for the first request it lost, and that same moment for
    /// every other, so a burst lost together takes the one connection
    /// the first began to dial, rather than each turning down the last.
    fn lost_beneath(&self, number: u64) -> Instant {
        let mut lost = self.lost.lock().unwrap_or_else(PoisonError::into_inner);
        match *lost {
            Some((was, when)) if was == number => when,
            _ => lost.insert((number, Instant::now())).1,
        }
    }
}

impl<S: Sender> Slot<S> {
    /// This connection, while it takes requests.
    fn sender(&self) -> Option<Kept<S>> {
        self.open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .filter(|kept| !kept.sender.is_closed())
            .cloned()
    }

    /// Keeps `sender` as this connection's, counted by `tally`.
    #[cfg(test)]
    fn keep(&self, number: u64, sender: S, tally: Arc<Tally>) -> Kept<S> {
        self.keep_from(Instant::now(), number, sender, tally)
    }

    /// Keeps `sender` as `keep` does, as opened when its dial began, at
    /// `opened`.
    fn keep_from(&self, opened: Instant, number: u64, sender: S, tally: Arc<Tally>) -> Kept<S> {
        let kept = Kept {
            number,
            sender,
            tally,
            opened,
        };
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = Some(kept.clone());
        kept
    }

    /// Takes no more requests down connection `number` for a reset, if
    /// it's still the one taking them and the slot hasn't retired one
    /// within `RETIRED_FOR_A_RESET_AT_MOST_EVERY`, and says what came of it.
    /// Answers already on it carry on. One closed already spends none of
    /// the slot's allowance, nor does one a goodbye left a request out of,
    /// which is let go instead.
    fn retire(&self, number: u64) -> Retiring {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if open
            .as_ref()
            .is_none_or(|kept| kept.number != number || kept.sender.is_closed())
        {
            return Retiring::Gone;
        }
        let mut retired = self.retired.lock().unwrap_or_else(PoisonError::into_inner);
        if retired.is_some_and(|when| when.elapsed() < RETIRED_FOR_A_RESET_AT_MOST_EVERY) {
            return Retiring::Kept;
        }
        *open = None;
        *retired = Some(Instant::now());
        Retiring::Retired
    }

    /// Takes no more requests down connection `number`, as the origin's
    /// goodbye on it said, spending none of the slot's allowance for
    /// resets: hyper may not read it as closed yet, while answers begun
    /// before the goodbye finish on it.
    fn let_go(&self, number: u64) -> Retiring {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        if open.as_ref().is_none_or(|kept| kept.number != number) {
            return Retiring::Gone;
        }
        *open = None;
        Retiring::LetGo
    }

    /// What a request's failure with `why` does to connection `number`:
    /// one a goodbye left it out of is let go, a reset retires it.
    fn end_for(&self, number: u64, why: &(dyn std::error::Error + 'static)) -> Retiring {
        if goodbye_saying(why).is_some() {
            self.let_go(number)
        } else {
            self.retire(number)
        }
    }
}

/// How a request was first lost, before it went again: said in the lines
/// about it, and counted with the resets but for a ping's silence or an
/// answer late to begin, neither a reset of the origin's or the tunnel's;
/// one lost so is counted reset only if, as it goes again, the origin or
/// the tunnel resets it or a goodbye leaves it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FirstLost {
    /// The origin or the tunnel reset it.
    Reset,
    /// The origin's goodbye left it out.
    LeftOut,
    /// Its connection stopped answering its pings.
    Unanswered,
    /// The person waits on it, and its answer didn't begin in time.
    Late,
}

impl FirstLost {
    /// How a request failing with `why` was lost, taken as a reset unless
    /// a goodbye left it out or its pings went unanswered.
    fn of(why: &hyper::Error) -> FirstLost {
        if goodbye_saying(why).is_some() {
            FirstLost::LeftOut
        } else if why.is_timeout() {
            FirstLost::Unanswered
        } else {
            FirstLost::Reset
        }
    }

    /// How the log says it, after "a request".
    fn said(self) -> &'static str {
        match self {
            FirstLost::Reset => "reset",
            FirstLost::LeftOut => "left out",
            FirstLost::Unanswered => "lost to its pings",
            FirstLost::Late => "unanswered in time",
        }
    }

    /// Whether a request lost so, then failed some way other than a reset
    /// or a goodbye, counts as a reset one.
    fn counts_as_reset(self) -> bool {
        matches!(self, FirstLost::Reset | FirstLost::LeftOut)
    }
}

/// What a reset or a goodbye did to the connection it came on. Told apart
/// in the log because a spell's later resets mostly come on requests still
/// in flight on a connection already out of use, and said as kept they
/// read as the relay holding on to a bad connection.
#[derive(Debug, PartialEq, Eq)]
enum Retiring {
    /// It takes no more requests.
    Retired,
    /// It takes no more requests, as the origin's goodbye ended it, with
    /// none of the slot's allowance for resets spent.
    LetGo,
    /// It takes no more requests already: retired or let go before, let go
    /// after a sleep, or closed by the origin's goodbye. Said as out of use
    /// rather than retired, as a goodbye's burst would read as resets.
    Gone,
    /// It's still taking requests, as the slot retired one lately.
    Kept,
}

impl Retiring {
    /// How the log says it.
    fn said(&self) -> &'static str {
        match self {
            Retiring::Retired => "so it's retired",
            Retiring::LetGo => "so it's let go",
            Retiring::Gone => "already out of use",
            Retiring::Kept => "kept, as one was retired lately",
        }
    }
}

/// A relay: its origin, how it reaches it, and the connections it keeps.
pub struct Relay {
    origin: Origin,
    tls: TlsConnector,
    clocks: Clocks,
    slots: Vec<Slot>,
    next: AtomicUsize,
    /// When an attempt to open a connection last failed, and why.
    failed: Held<Option<Failed>>,
    /// The relay's clock and the wall's when a request was last taken, a
    /// connection last asked for, or the machine last checked on for a
    /// sleep, to tell when it slept between.
    asked_at: Held<(Instant, SystemTime)>,
    /// The connections it has kept to the origin, to probe once the
    /// machine has slept.
    probes: Arc<Probes>,
    /// Whether it has begun to leave, when a request is sent direct.
    leaving: AtomicBool,
    connections: Arc<Connections>,
    /// Those of `connections` taken before it began to leave, whose
    /// answers a stopped relay waits on.
    kept: Arc<Connections>,
    /// Those of `connections` taken once it had begun to leave, each
    /// sending what it's asked direct.
    late: Arc<Connections>,
    counts: Arc<Counts>,
    busy: Arc<Busy>,
    /// How many connections it has opened for one of the lend's requests
    /// alone, each said as one past the slots.
    alone: AtomicU64,
    /// Those of the lend's requests going alone now, each held until its
    /// answer has streamed or failed.
    alone_now: Arc<Connections>,
    /// When the origin last refused a body coded, so none is coded for
    /// `CODING_RESTS_FOR` after, unless it refused that body plain too.
    coding_refused: Held<Option<Instant>>,
    /// Whether it has been told to send every body as it came.
    plain: Arc<AtomicBool>,
    /// The uplink its agents' sends yield to while it's full, when it's
    /// been told where to read it.
    line: Option<Arc<Line>>,
}

/// What tells a relay to code plain bodies or to send every body as it
/// came, taken before it serves, so it can be told while it does: a test
/// of what coding saves is a pair of hours each way, and a flip here is no
/// restart, which would send every agent past the relay as it drained.
#[derive(Clone)]
pub struct Plain(Arc<AtomicBool>);

impl Plain {
    /// Sets what it starts doing, and says so on its journal whichever it
    /// is, so each start, a hand-over's or a restart's, names what it codes
    /// and a build that says nothing of it is known to predate the telling;
    /// `told` when it's what the build it took over from was told.
    pub fn start(&self, plain: bool, told: bool) {
        self.0.store(plain, Ordering::Relaxed);
        let why = if told {
            ", as the build it took over from was told"
        } else {
            ""
        };
        if plain {
            eprintln!("model-relay: starts sending each body as it came, so none is coded{why}");
        } else {
            eprintln!("model-relay: starts coding plain JSON bodies{why}");
        }
    }

    /// Whether it has been told to send every body as it came.
    #[must_use]
    pub fn sends_plain(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Tells it to send every body as it came, or to code plain ones
    /// again, and says so on its journal when that changes what it does,
    /// so a test's edges are read rather than guessed.
    pub fn set(&self, plain: bool) {
        if self.0.swap(plain, Ordering::Relaxed) == plain {
            return;
        }
        if plain {
            eprintln!("model-relay: told to send each body as it came, so none is coded");
        } else {
            eprintln!("model-relay: told to code plain bodies again");
        }
    }
}

/// The sockets a relay answers: pi's, and the lend's when it's given one.
struct Ears {
    agents: UnixListener,
    lend: Option<UnixListener>,
}

/// A connection just opened: what to send requests down, and the TCP
/// connection beneath, to be probed after a sleep once it's kept.
type Opened = (SendRequest<Sent>, Arc<TcpStream>);

/// Which connection one opened is, as it's said: by its slot and its
/// number there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Named {
    at: usize,
    number: u64,
}

impl Named {
    /// What one that couldn't be made is said as: by its slot alone, as
    /// the number goes to the next one tried.
    fn tried(self) -> String {
        format!("connection {}", self.at)
    }
}

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "connection {}.{}", self.at, self.number)
    }
}

impl Relay {
    /// A relay for `origin`, keeping at most `connections` connections to
    /// it, trusting `roots`, on `clocks`.
    ///
    /// # Errors
    ///
    /// When TLS can't be set up with the protocol versions it's safe to
    /// offer, which only a broken build of rustls would do.
    pub fn new(
        origin: Origin,
        connections: usize,
        roots: Roots,
        clocks: Clocks,
    ) -> Result<Relay, String> {
        let mut config = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|why| why.to_string())?
        .with_root_certificates(roots.0)
        .with_no_client_auth();
        config.alpn_protocols = vec![b"h2".to_vec()];
        Ok(Relay {
            origin,
            tls: TlsConnector::from(Arc::new(config)),
            clocks,
            slots: (0..connections.max(1)).map(|_| Slot::new()).collect(),
            next: AtomicUsize::new(0),
            failed: Held::new(None),
            asked_at: Held::new((Instant::now(), SystemTime::now())),
            probes: Arc::new(Probes::default()),
            leaving: AtomicBool::new(false),
            connections: Arc::new(Connections::default()),
            kept: Arc::new(Connections::default()),
            late: Arc::new(Connections::default()),
            counts: Arc::new(Counts::default()),
            busy: Arc::new(Busy {
                now: AtomicUsize::new(0),
                quiet_since: Held::new(Instant::now()),
            }),
            alone: AtomicU64::new(0),
            alone_now: Arc::new(Connections::default()),
            coding_refused: Held::new(None),
            plain: Arc::new(AtomicBool::new(false)),
            line: None,
        })
    }

    /// Has its agents' sends yield to the line `watched` reads while it's
    /// full, none held past `held_at_most`, said on its journal so a start
    /// names it. The most is its own, rather than one of the clocks the
    /// ping's pace scales, so a test sets it to what it tells apart.
    #[must_use]
    pub fn yielding_to(mut self, watched: SentCount, held_at_most: Duration) -> Relay {
        eprintln!("model-relay: agents' sends yield to the line, read from {watched}");
        self.line = Some(Arc::new(Line::new(watched, held_at_most)));
        self
    }

    /// What tells it, while it serves, to send every body as it came or to
    /// code plain ones again; until told, it codes them.
    #[must_use]
    pub fn plain(&self) -> Plain {
        Plain(Arc::clone(&self.plain))
    }

    /// What keeps it from leaving idle, for work it holds that no request
    /// does.
    #[must_use]
    pub fn stay(&self) -> Stay {
        Stay(Arc::clone(&self.busy))
    }

    /// Answers `listener` until it has sat idle as long as its clocks say,
    /// or `stops` says, as systemd's stop does. Then it leaves: each
    /// connection it holds is closed as its answer ends, and while any is
    /// open, a request on a connection taken since is sent direct with a
    /// 421, so no pi waits on a relay that's going. Stopped, it takes them
    /// until its answers have ended or its drain runs out, since a
    /// restart's new relay can't answer them until this one is gone. It waits on its answers its
    /// clocks' `drains_within` at most and then cuts them, and a second
    /// stop cuts them at once. Those it sends direct get
    /// `SAYS_GO_DIRECT_WITHIN` once its answers have ended, as they do when
    /// it's stopped as it leaves idle. It says its counts as it begins to
    /// leave; what it hands back says them last, for the answers it cut,
    /// which end only as its runtime drops them.
    ///
    /// `lend`, when given, is answered alike, except that a request taken
    /// there goes alone where one of `listener`'s would go direct, as the
    /// module's documentation says. Once `handed_over` says so, it leaves
    /// as `leave_handed_over` says.
    pub async fn serve_until(
        self,
        listener: UnixListener,
        lend: Option<UnixListener>,
        mut stops: mpsc::Receiver<()>,
        handed_over: oneshot::Receiver<()>,
    ) -> LastWord {
        let listener = Ears {
            agents: listener,
            lend,
        };
        eprintln!(
            "model-relay: forwarding to {} over at most {} connections",
            self.origin.authority,
            self.slots.len()
        );
        let relay = Arc::new(self);
        tokio::spawn(say_counts(Arc::clone(&relay.counts)));
        tokio::spawn(notice_sleeps(Arc::downgrade(&relay)));
        if let Some(line) = &relay.line {
            tokio::spawn(watch_the_line(
                Arc::downgrade(line),
                relay.clocks.line_read_every(),
            ));
        }
        let (leave, leaving) = watch::channel(Leave::Not);
        // A sender dropped unsent is a hand-over that never comes.
        let handed_over = async move {
            if handed_over.await.is_err() {
                std::future::pending::<()>().await;
            }
        };
        tokio::pin!(handed_over);
        let was_stopped = loop {
            let ends = tokio::select! {
                never = relay.accept(&listener, &leaving) => match never {},
                () = relay.idle() => Ends::Idle,
                () = stopped(&mut stops) => Ends::Stopped,
                () = &mut handed_over => Ends::HandedOver,
            };
            match ends {
                // A stop leaves whatever comes, so it gives nothing more the
                // moment to begin an answer it would then wait on.
                Ends::Stopped => break true,
                Ends::HandedOver => {
                    relay.lets_the_line_go();
                    relay.counts.say();
                    let last_word = LastWord(Arc::clone(&relay.counts));
                    relay
                        .leave_handed_over(&listener, &leave, &leaving, &mut stops)
                        .await;
                    return last_word;
                }
                Ends::Idle => {}
            }
            // Taking no more, it gives a connection it took just now the
            // moment pi needs to say its request, which then holds it here.
            tokio::time::sleep(LEAVING_GRACE).await;
            if relay.is_idle() {
                break false;
            }
        };
        // Said as it leaves too, or the last stretch's would go unsaid.
        relay.counts.say();
        let last_word = LastWord(Arc::clone(&relay.counts));
        if was_stopped {
            relay.lets_the_line_go();
            relay
                .leave_as_stopped(&listener, &leave, &leaving, &mut stops)
                .await;
            return last_word;
        }
        let idle_for = relay.clocks.idle_exit.unwrap_or_default().as_secs();
        eprintln!("model-relay: idle for {idle_for} s, so it leaves; its socket starts it again");
        relay.leaving.store(true, Ordering::SeqCst);
        // Nobody is left to tell when every connection has gone already.
        let _ = leave.send(Leave::AsAnswersEnd);
        // Pis that keep connecting would keep a relay taking them going for
        // ever, so it takes them only a while; after that they wait on the
        // socket for whatever systemd starts next.
        let taking_for = relay
            .clocks
            .idle_exit
            .map_or(TAKES_LATE_CONNECTIONS_FOR, |idle| {
                idle.min(TAKES_LATE_CONNECTIONS_FOR)
            });
        let drained = relay.connections.none_held();
        tokio::pin!(drained);
        // Whether it was stopped as it left, when it's done taking pis.
        let taking = tokio::select! {
            never = relay.accept(&listener, &leaving) => match never {},
            () = tokio::time::sleep(taking_for) => None,
            // Handed over as it leaves, it takes no more, so the build it
            // handed over to answers pi's late connections on the same
            // socket rather than this one telling them to go direct.
            () = &mut handed_over => None,
            () = &mut drained => Some(false),
            () = stopped(&mut stops) => Some(true),
        };
        let stopped_as_it_left = if let Some(was) = taking {
            was
        } else {
            tokio::select! {
                () = &mut drained => false,
                () = stopped(&mut stops) => true,
            }
        };
        if stopped_as_it_left {
            eprintln!("model-relay: stopped as it left, so it ends what it was sending direct");
            relay.lets_the_late_finish(&mut stops).await;
            // What's still held, such as another origin's body still being
            // read, which holds no idle leave back, is dropped with the
            // runtime by this stop, so it's cut, not pi's cancel.
            relay.counts.cutting.store(true, Ordering::SeqCst);
        }
        // Those refused while it left are said in its last word.
        last_word
    }

    /// Leaves once handed over to another build: it takes no more
    /// connections, since the build it handed over to takes them on the
    /// same sockets, and closes each it holds as its answer ends, carrying
    /// every request on them meanwhile, as nothing about its origin has
    /// changed. It cuts what's left after `HANDED_OVER_ANSWERS_WITHIN`, and
    /// stopped meanwhile, it leaves as a stopped relay does.
    async fn leave_handed_over(
        self: &Arc<Relay>,
        listener: &Ears,
        leave: &watch::Sender<Leave>,
        leaving: &watch::Receiver<Leave>,
        stops: &mut mpsc::Receiver<()>,
    ) {
        eprintln!(
            "model-relay: handed over, so it takes no more connections and leaves once the {} \
             it holds have answered, {} s at most",
            self.connections.now.load(Ordering::SeqCst),
            HANDED_OVER_ANSWERS_WITHIN.as_secs()
        );
        // Closed at once, an idle connection could drop a request pi had
        // just begun to write on it, so it gives pi the moment it gives a
        // late connection as it leaves idle; one written after that is
        // the race any keep-alive close runs.
        tokio::time::sleep(LEAVING_GRACE).await;
        // Nobody is left to tell when every connection has gone already.
        let _ = leave.send(Leave::AsAnswersEnd);
        let began = Instant::now();
        let ended = tokio::select! {
            () = self.connections.none_held() => Some(true),
            () = tokio::time::sleep(HANDED_OVER_ANSWERS_WITHIN) => Some(false),
            () = stopped(stops) => None,
        };
        match ended {
            Some(true) => eprintln!(
                "model-relay: the connections it held ended within {} s",
                began.elapsed().as_secs()
            ),
            Some(false) => {
                eprintln!(
                    "model-relay: {} connections it held hadn't ended within {} s, so they're cut",
                    self.connections.now.load(Ordering::SeqCst),
                    HANDED_OVER_ANSWERS_WITHIN.as_secs()
                );
                self.counts.cutting.store(true, Ordering::SeqCst);
                // Nobody is left to tell when every connection has gone.
                let _ = leave.send(Leave::Now);
            }
            None => self.leave_as_stopped(listener, leave, leaving, stops).await,
        }
    }

    /// Leaves as `serve_until` says once stopped, leaving its last counts
    /// to the word `serve_until` hands back.
    async fn leave_as_stopped(
        self: &Arc<Relay>,
        listener: &Ears,
        leave: &watch::Sender<Leave>,
        leaving: &watch::Receiver<Leave>,
        stops: &mut mpsc::Receiver<()>,
    ) {
        let drains_within = self.clocks.drains_within;
        eprintln!(
            "model-relay: stopped with {} connections taken, so it sends what it's asked direct \
             until their answers have ended, {} s at most",
            self.kept.now.load(Ordering::SeqCst),
            drains_within.as_secs()
        );
        self.leaving.store(true, Ordering::SeqCst);
        // Nobody is left to tell when every connection has gone already.
        let _ = leave.send(Leave::AsAnswersEnd);
        let began = Instant::now();
        let ended = tokio::select! {
            never = self.accept(listener, leaving) => match never {},
            () = self.kept.none_held() => true,
            () = tokio::time::sleep(drains_within) => false,
            () = stopped(stops) => {
                eprintln!(
                    "model-relay: stopped again, so it leaves now, cutting the {} connections \
                     it had taken and the {} it was sending direct",
                    self.kept.now.load(Ordering::SeqCst),
                    self.late.now.load(Ordering::SeqCst)
                );
                self.counts.cutting.store(true, Ordering::SeqCst);
                return;
            }
        };
        if ended {
            eprintln!(
                "model-relay: the connections it had taken ended within {} s",
                began.elapsed().as_secs()
            );
        } else {
            eprintln!(
                "model-relay: {} connections it had taken hadn't ended within {} s, so they're cut",
                self.kept.now.load(Ordering::SeqCst),
                drains_within.as_secs()
            );
            self.counts.cutting.store(true, Ordering::SeqCst);
            // Nobody is left to tell when every connection has gone already.
            let _ = leave.send(Leave::Now);
        }
        self.lets_the_late_finish(stops).await;
    }

    /// Taking no more, gives those it was sending direct the moment they
    /// need to finish saying so, and cuts one taking longer, or every one
    /// at a second stop.
    async fn lets_the_late_finish(&self, stops: &mut mpsc::Receiver<()>) {
        let late = tokio::time::timeout(SAYS_GO_DIRECT_WITHIN, self.late.none_held());
        tokio::select! {
            finished = late => if finished.is_err() {
                self.counts.cutting.store(true, Ordering::SeqCst);
                eprintln!(
                    "model-relay: {} connections hadn't finished within {} s, so they're cut",
                    self.late.now.load(Ordering::SeqCst),
                    SAYS_GO_DIRECT_WITHIN.as_secs()
                );
            },
            () = stopped(stops) => {
                self.counts.cutting.store(true, Ordering::SeqCst);
                eprintln!(
                    "model-relay: stopped again, so it cuts the {} connections it was \
                     sending direct",
                    self.late.now.load(Ordering::SeqCst)
                );
            }
        }
    }

    /// Answers each connection either of `ears` takes, for as long as it's
    /// asked to, as `accept_on` says.
    async fn accept(
        self: &Arc<Relay>,
        ears: &Ears,
        leaving: &watch::Receiver<Leave>,
    ) -> Infallible {
        let Some(lend) = &ears.lend else {
            return self.accept_on(&ears.agents, false, leaving).await;
        };
        tokio::select! {
            never = self.accept_on(&ears.agents, false, leaving) => never,
            never = self.accept_on(lend, true, leaving) => never,
        }
    }

    /// Answers each connection `listener` takes, for as long as it's asked
    /// to, as the lend's when it `lends`. One taken before `leaving` says
    /// so is closed as its answer ends once it does, or cut when it says
    /// to; one of pi's taken after answers a request and closes.
    ///
    /// The lend's listener takes nothing once `leaving` says so. Its
    /// connections wait on the socket, which systemd holds, for the relay
    /// it starts next, rather than holding this one: pi can be sent direct
    /// meanwhile, but the lend can't, so each one taken would hold a stop's
    /// drain, or an idle leave, for its whole answer while pi's waited.
    async fn accept_on(
        self: &Arc<Relay>,
        listener: &UnixListener,
        lends: bool,
        leaving: &watch::Receiver<Leave>,
    ) -> Infallible {
        loop {
            let taken = if lends {
                let mut told = leaving.clone();
                tokio::select! {
                    taken = listener.accept() => taken,
                    _ = told.wait_for(|leave| *leave != Leave::Not) => {
                        return std::future::pending().await;
                    }
                }
            } else {
                listener.accept().await
            };
            match taken {
                Ok((stream, _)) => {
                    let relay = Arc::clone(self);
                    let mut leaving = leaving.clone();
                    // Told apart here, not in the task, so a stop sees each
                    // connection taken before it as kept, on any runtime.
                    let holding = self.connections.one();
                    let late = *leaving.borrow_and_update() != Leave::Not;
                    // The lend's taken just as the relay began leaving was
                    // taken before it, as far as the lend can tell, so a
                    // stop waits on its answer as on any other kept.
                    let which = if late && !lends {
                        &self.late
                    } else {
                        &self.kept
                    };
                    let which = which.one();
                    tokio::spawn(async move {
                        let (_holding, _which) = (holding, which);
                        let service = hyper::service::service_fn(move |request| {
                            let relay = Arc::clone(&relay);
                            async move { Ok::<_, Infallible>(relay.forward(request, lends).await) }
                        });
                        let connection = hyper::server::conn::http1::Builder::new()
                            .timer(TokioTimer::new())
                            .keep_alive(!late)
                            .serve_connection(TokioIo::new(stream), service);
                        tokio::pin!(connection);
                        // A pi that hangs up mid-answer ends only its own
                        // connection, and there's nobody left to tell.
                        if late {
                            let _ = connection.await;
                            return;
                        }
                        tokio::select! {
                            _ = connection.as_mut() => return,
                            _ = leaving.wait_for(|leave| *leave != Leave::Not) => {
                                connection.as_mut().graceful_shutdown();
                            }
                        }
                        // Dropped, the connection and its answer are cut.
                        tokio::select! {
                            _ = connection.as_mut() => {}
                            _ = leaving.wait_for(|leave| *leave == Leave::Now) => {}
                        }
                    });
                }
                Err(why) => {
                    eprintln!("model-relay: couldn't accept a connection: {why}");
                    tokio::time::sleep(ACCEPT_AGAIN_AFTER).await;
                }
            }
        }
    }

    /// Ends once the relay has had nothing in hand for its idle time, or
    /// never, when it has none.
    async fn idle(&self) {
        let Some(idle_exit) = self.clocks.idle_exit else {
            return std::future::pending().await;
        };
        let look_every = (idle_exit / 4).max(Duration::from_millis(100));
        loop {
            tokio::time::sleep(look_every).await;
            if self.is_idle() {
                return;
            }
        }
    }

    /// Whether it has had nothing in hand for its idle time.
    fn is_idle(&self) -> bool {
        self.clocks.idle_exit.is_some_and(|idle_exit| {
            self.busy
                .quiet_for()
                .is_some_and(|quiet| quiet >= idle_exit)
        })
    }

    /// Carries one request to the origin and its answer back, as the
    /// lend's when it `lends`.
    async fn forward(self: &Arc<Relay>, request: Request<Incoming>, lends: bool) -> Response<Body> {
        self.counts.asked.fetch_add(1, Ordering::Relaxed);
        let (mut parts, body) = request.into_parts();
        let host = parts
            .headers
            .get(header::HOST)
            .and_then(|value| value.to_str().ok());
        let names_origin = host.is_some_and(|named| self.origin.is_named_by(named))
            && parts
                .uri
                .authority()
                .is_none_or(|named| self.origin.is_named_by(named.as_str()));
        // Another origin's request is no work of the relay's, so it's no
        // reason to stay, even while its body is read.
        let in_hand = names_origin.then(|| self.busy.one());
        // Its body read whole before any 421, so pi isn't writing one the
        // relay has stopped reading, failing on a broken pipe, when the
        // 421 would send it direct. A body too large still gets the 421, as
        // it was never to go to the origin anyway. A stop that cuts it
        // midway counts it as cut; a read that ends counts itself below.
        let reading = Uncounted::new(&self.counts);
        let read = read_whole(body).await;
        reading.over();
        // A body pi left, or one still coming past its deadline, which pi
        // would have written at once, is a cancel whatever else, as nobody
        // waits on a 421 for it. The tests can't wait out the deadline, so
        // a late body's place here is held by reading alone.
        if let Err(why @ (Unread::Gone | Unread::Late)) = read {
            return self.unread(why);
        }
        // The lend's too: its client names the origin it asks, so one
        // naming another is no request of the lend's to carry, and nothing
        // sent alone would answer it either.
        if !names_origin {
            self.counts.refused.fetch_add(1, Ordering::Relaxed);
            return said(
                StatusCode::MISDIRECTED_REQUEST,
                "this relay forwards to its own origin alone\n",
            );
        }
        let leaving = self.leaving.load(Ordering::SeqCst);
        if leaving && !lends {
            self.counts.refused.fetch_add(1, Ordering::Relaxed);
            return said(
                StatusCode::MISDIRECTED_REQUEST,
                "this relay is leaving, so go directly\n",
            );
        }
        if !leaving {
            self.retire_after_a_sleep();
        }
        let whole = match read {
            Ok(whole) => whole,
            Err(unread) => return self.unread(unread),
        };
        if let Err(refused) = self.pointed(&mut parts) {
            return *refused;
        }
        if leaving {
            eprintln!("model-relay: the lend asked as it leaves, so its request goes alone");
            return self.alone(&parts, &whole, in_hand).await;
        }
        // A plain body goes coded, as pi codes its own; the origin refusing
        // the coding has the plain one go after it, once.
        self.carried(&parts, &whole, lends, in_hand).await
    }

    /// Carries a request to the origin on the slots' connections, coded
    /// when its body is worth coding, and answers what the origin says.
    async fn carried(
        self: &Arc<Relay>,
        parts: &hyper::http::request::Parts,
        whole: &Bytes,
        lends: bool,
        in_hand: Option<InHand>,
    ) -> Response<Body> {
        let mut refused = None;
        let coded = self.coded(parts, whole).await;
        // One turn a request, of the bytes it first goes up as, so neither a
        // body sent plain after a 415 nor one sent again after a reset takes
        // a second.
        let goes_up_as = coded.as_ref().map_or(whole.len(), |(_, body)| body.len());
        self.yields_to_the_line(parts, goes_up_as).await;
        if let Some(coded) = coded {
            match self.carry_coded(parts, whole.len(), &coded, lends).await {
                Coded::Carried(answer, on_the_way) => {
                    return answered(answer, on_the_way, in_hand);
                }
                Coded::Answered(answer) => return *answer,
                // Alone, it goes plain, as nothing alone would take a 415
                // back to send it plain again.
                Coded::GoesAlone => return self.alone(parts, whole, in_hand).await,
                Coded::Refused(rest) => refused = Some(rest),
            }
        }
        // Counted as it's handed over, so a plain send that then fails
        // still counts as having gone, and a 415 can't read as a saving.
        let plain_too = |sends: usize| {
            if refused.is_some() {
                self.counts.sent_plain_too(whole.len() * sends);
            }
        };
        plain_too(1);
        let (answer, on_the_way, went) = match self.carry(parts, whole, lends).await {
            Ok(carried) => carried,
            Err(NotCarried::GoesAlone) => {
                plain_too(1);
                return self.alone(parts, whole, in_hand).await;
            }
            Err(NotCarried::Answered(answer)) => return *answer,
        };
        plain_too(went - 1);
        if let Some(rest) = refused
            && answer.status() == StatusCode::UNSUPPORTED_MEDIA_TYPE
        {
            self.coding_goes_on(parts, rest);
        }
        answered(answer, on_the_way, in_hand)
    }

    /// Lifts the rest a refused body's 415 began, now the origin has
    /// refused it plain too, which says it refused something other than
    /// the coding, and puts back the rest it took the place of. A rest
    /// begun since, by another body's refusal, stands.
    fn coding_goes_on(&self, parts: &hyper::http::request::Parts, rest: Rest) {
        let mut refused = self
            .coding_refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *refused != Some(rest.began) {
            return;
        }
        *refused = rest.replaced;
        drop(refused);
        eprintln!(
            "model-relay: the origin refused {} plain too, so its refusal coded rests no coding",
            parts.uri.path()
        );
    }

    /// The request with its body coded as zstd, when it's plain JSON worth
    /// coding and the origin hasn't lately refused one coded: a lend's, or
    /// a pi's whose coding is off. The origin takes zstd from every pi on
    /// the machine already, and the lend's go plain because its lender
    /// reads them to charge them, so coding here, after the lender, is the
    /// one place they can be. Coded off the runtime's thread, as a body may
    /// be up to `BODY_AT_MOST`.
    async fn coded(
        &self,
        parts: &hyper::http::request::Parts,
        whole: &Bytes,
    ) -> Option<(hyper::http::request::Parts, Bytes)> {
        let json = parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|kind| {
                kind.trim_start()
                    .to_ascii_lowercase()
                    .starts_with("application/json")
            });
        if !json
            || whole.len() < CODED_FROM
            || parts.headers.contains_key(header::CONTENT_ENCODING)
            || self.plain.load(Ordering::Relaxed)
        {
            return None;
        }
        let resting = self
            .coding_refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some_and(|refused| refused.elapsed() < CODING_RESTS_FOR);
        if resting {
            return None;
        }
        let plain = whole.clone();
        let coded = tokio::task::spawn_blocking(move || zstd::bulk::compress(&plain, CODED_AT))
            .await
            .ok()?
            .ok()?;
        if coded.len() >= whole.len() {
            return None;
        }
        let (mut coded_parts, ()) = Request::new(()).into_parts();
        coded_parts.method = parts.method.clone();
        coded_parts.uri = parts.uri.clone();
        coded_parts.version = parts.version;
        coded_parts.headers = parts.headers.clone();
        coded_parts.headers.insert(
            header::CONTENT_ENCODING,
            header::HeaderValue::from_static("zstd"),
        );
        coded_parts.headers.insert(
            header::CONTENT_LENGTH,
            header::HeaderValue::from(coded.len()),
        );
        Some((coded_parts, Bytes::from(coded)))
    }

    /// Carries a request coded from a body of `plain` bytes, and says what
    /// that came to, counting it once the origin answers it. The origin
    /// refusing it coded rests coding for `CODING_RESTS_FOR`, as pi's own
    /// coding does, and its refusal is read to its end before the request
    /// is ended, so the stream closes as an answer rather than as a cancel;
    /// one that won't end inside `REFUSAL_READ_WITHIN` is let go as a
    /// cancel, and counted as one.
    async fn carry_coded(
        self: &Arc<Relay>,
        parts: &hyper::http::request::Parts,
        plain: usize,
        (coded_parts, coded_whole): &(hyper::http::request::Parts, Bytes),
        lends: bool,
    ) -> Coded {
        let (answer, on_the_way, went) = match self.carry(coded_parts, coded_whole, lends).await {
            Ok(carried) => carried,
            Err(NotCarried::GoesAlone) => return Coded::GoesAlone,
            Err(NotCarried::Answered(answer)) => return Coded::Answered(answer),
        };
        let went = coded_whole.len() * went;
        self.counts.coded(plain, went);
        if answer.status() != StatusCode::UNSUPPORTED_MEDIA_TYPE {
            return Coded::Carried(answer, on_the_way);
        }
        self.counts.refused_coded.fetch_add(1, Ordering::Relaxed);
        // It rests at once, so no other body goes coded while this one
        // waits on its plain answer, and stays rested if that never comes.
        let began = Instant::now();
        let replaced = self
            .coding_refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .replace(began);
        let rest = Rest { began, replaced };
        let read = tokio::time::timeout(
            REFUSAL_READ_WITHIN,
            Limited::new(answer.into_body(), REFUSAL_AT_MOST).collect(),
        )
        .await;
        if matches!(read, Ok(Ok(_))) {
            on_the_way.end();
        }
        eprintln!(
            "model-relay: the origin refused {} coded, {} bytes from {plain}, so it goes again \
             plain and none is coded for {} s",
            parts.uri.path(),
            coded_whole.len(),
            CODING_RESTS_FOR.as_secs(),
        );
        Coded::Refused(rest)
    }

    /// Sends the lend's request once on a connection opened for it alone,
    /// where pi's would go direct, and answers what the origin says, or a
    /// 502 when that fails too. The connection isn't one of the slots', so
    /// it's asked nothing more, and closes once its answer has streamed.
    async fn alone(
        self: &Arc<Relay>,
        parts: &hyper::http::request::Parts,
        whole: &Bytes,
        in_hand: Option<InHand>,
    ) -> Response<Body> {
        let going = self.alone_now.one();
        if self.alone_now.now.load(Ordering::SeqCst) > ALONE_AT_MOST {
            self.counts.failed.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "model-relay: {ALONE_AT_MOST} of the lend's requests already go alone, so one \
                 more is answered 502"
            );
            return not_answered();
        }
        let named = Named {
            at: self.slots.len(),
            number: self.alone.fetch_add(1, Ordering::Relaxed) + 1,
        };
        let Ok((mut sender, _)) = self.connect(named).await else {
            // `connect` has said why.
            self.counts.failed.fetch_add(1, Ordering::Relaxed);
            eprintln!(
                "model-relay: the lend's request had no connection to go alone on, so it's \
                 answered 502"
            );
            return not_answered();
        };
        let tally = Arc::new(Tally::of(named.at, named.number));
        let on_the_way = OnTheWay::sent(&tally, &self.counts);
        let sent = match sender.ready().await {
            Ok(()) => sender.send_request(sendable(parts, whole)).await,
            Err(why) => Err(why),
        };
        match sent {
            Ok(answer) => {
                eprintln!("model-relay: the lend's request went alone on {named}");
                answered(answer, on_the_way, (in_hand, going))
            }
            Err(why) => {
                on_the_way.end();
                self.counts.failed.fetch_add(1, Ordering::Relaxed);
                eprintln!(
                    "model-relay: the lend's request went alone on {named} and couldn't be \
                     carried, so it's answered 502: {}",
                    with_causes(&why)
                );
                not_answered()
            }
        }
    }
}

/// The origin's `answer` as pi is handed it, what it `holds` (its request
/// in hand, so the relay never leaves mid-answer, and for the lend's alone
/// its place among those) held until the answer is sent or given up on.
fn answered<H: Send + Sync + 'static>(
    answer: Response<Incoming>,
    on_the_way: OnTheWay,
    holds: H,
) -> Response<Body> {
    let (mut parts, body) = answer.into_parts();
    parts.version = Version::HTTP_11;
    without_connection_headers(&mut parts.headers);
    let body = Answering::new(body, on_the_way).map_err(move |why| {
        let _ = &holds;
        why
    });
    Response::from_parts(parts, body.boxed())
}

impl Relay {
    /// Points a request pi asked of the origin at the origin itself, or
    /// says why pi is refused.
    fn pointed(&self, parts: &mut hyper::http::request::Parts) -> Result<(), Box<Response<Body>>> {
        let path = parts
            .uri
            .path_and_query()
            .cloned()
            .unwrap_or_else(|| PathAndQuery::from_static("/"));
        let Ok(uri) = Uri::builder()
            .scheme(Scheme::HTTPS)
            .authority(self.origin.authority.clone())
            .path_and_query(path)
            .build()
        else {
            self.counts.refused.fetch_add(1, Ordering::Relaxed);
            return Err(Box::new(said(
                StatusCode::BAD_REQUEST,
                "this relay couldn't read the request's path\n",
            )));
        };
        parts.uri = uri;
        parts.version = Version::HTTP_2;
        without_connection_headers(&mut parts.headers);
        Ok(())
    }

    /// What pi is answered for a body that wasn't read whole, counted and
    /// said.
    fn unread(&self, why: Unread) -> Response<Body> {
        match why {
            Unread::TooLarge => {
                self.counts.refused.fetch_add(1, Ordering::Relaxed);
                eprintln!("model-relay: a request's body passed 64 MiB, so it's refused");
                said(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "this relay carries a body of 64 MiB at most\n",
                )
            }
            // Still coming after the deadline, it's said, so a pi writing
            // slowly is told from one that left.
            Unread::Late => {
                self.counts.cancelled.fetch_add(1, Ordering::Relaxed);
                eprintln!(
                    "model-relay: a request's body was still coming after {} s, so it's \
                     dropped",
                    BODY_WITHIN.as_secs()
                );
                said(
                    StatusCode::REQUEST_TIMEOUT,
                    "this relay waited too long on the request's body\n",
                )
            }
            // pi went before its body ended, as it does when its person
            // presses Escape, so it's a cancel, and nobody hears the answer.
            Unread::Gone => {
                self.counts.cancelled.fetch_add(1, Ordering::Relaxed);
                said(
                    StatusCode::BAD_REQUEST,
                    "this relay couldn't read the request's body\n",
                )
            }
        }
    }

    /// Sends a request to the origin until its answer begins, with how many
    /// times its body went, or says what pi is answered when it never does,
    /// or for the lend's, when it `lends`, that it goes alone where pi's
    /// would go direct.
    async fn carry(
        self: &Arc<Relay>,
        parts: &hyper::http::request::Parts,
        whole: &Bytes,
        lends: bool,
    ) -> Result<(Response<Incoming>, OnTheWay, usize), NotCarried> {
        let direct = if lends {
            "the lend's request goes alone"
        } else {
            "pi goes directly"
        };
        let mut request = sendable(parts, whole);
        let first_word = self.first_word_within(parts, lends);
        let mut sent = 0;
        let mut taken = self.sender_waited_on().await;
        // The connection the origin reset this request on, once it has.
        // Sent again, it's answered or fails on that send, so a request
        // reset is one not yet sent again for as long as the loop goes.
        let mut reset_on: Option<(usize, u64)> = None;
        // How that first failure lost it: a reset, a goodbye, or pings.
        let mut first = FirstLost::Reset;
        // When its connection's reset lost it, if that was its first failure.
        let mut lost: Option<Instant> = None;
        let mut down;
        let answered = loop {
            let (
                at,
                Kept {
                    number,
                    mut sender,
                    tally,
                    ..
                },
            ) = match taken {
                Ok(taken) => taken,
                Err(why) => return Err(self.none_to_take(why, reset_on, first, direct, lends)),
            };
            // Dropped while it waits for the answer, as when pi hangs up, it's
            // counted as cancelled here.
            let on_the_way = OnTheWay::sent(&tally, &self.counts);
            down = (at, number, tally, Went::now(whole.len()));
            // Only its first send waits on a deadline, so one that goes
            // again waits on its answer as any other request does.
            let within = first_word.filter(|_| reset_on.is_none());
            let Some((failed, unread)) = begun_within(&mut sender, request, within).await else {
                on_the_way.end();
                first = FirstLost::Late;
                reset_on = Some((at, number));
                request = sendable(parts, whole);
                (lost, taken) = self.lost_on_its_way(&down, first).await;
                continue;
            };
            // Gone to the origin, it's said as sent again, answered or not.
            if let Some(was) = reset_on
                && unread.is_none()
            {
                Relay::said_sent_again(was, first, (at, number));
            }
            match failed {
                Ok(answer) => {
                    if reset_on.is_some() {
                        self.counts.again.fetch_add(1, Ordering::Relaxed);
                    }
                    // It went once, and once before on the connection
                    // that reset it, if one did; that send counts whole,
                    // though one refused as a stream may have taken none.
                    break Ok((answer, on_the_way, 1 + usize::from(reset_on.is_some())));
                }
                Err(failed) => {
                    on_the_way.failed(unread.is_some());
                    match unread {
                        // Its connection was retired before the request
                        // went, so it goes again, on a connection still open.
                        Some(unread) if sent < SENT_AGAIN_AT_MOST => {
                            sent += 1;
                            request = unread;
                            // Reset already, it never goes back to the
                            // connection that reset it, which `sender`
                            // could hand it.
                            taken = match (reset_on, lost) {
                                (Some((at, _)), Some(lost)) => self.reopened(at, lost).await,
                                (Some((at, number)), None) => self.another(at, number).await,
                                (None, _) => self.sender_waited_on().await,
                            };
                        }
                        // Reset before its answer began, saying the origin
                        // may be asked again, or left out of a goodbye
                        // not saying to calm down, so it goes once more, on
                        // another connection, if there's one it may go on.
                        None if reset_on.is_none() && goes_once_more(failed.error()) => {
                            let retiring = self.slots[at].end_for(number, failed.error());
                            // Said before any wait for a connection, so a
                            // pi that hangs up meanwhile leaves it said.
                            Relay::said_reset(
                                failed.error(),
                                &down,
                                &retiring,
                                "it goes once more, if another connection will take it",
                            );
                            reset_on = Some((at, number));
                            first = FirstLost::of(failed.error());
                            request = sendable(parts, whole);
                            taken = self.another(at, number).await;
                        }
                        // Lost with every other connection as the tunnel
                        // under them reset, or as their pings went
                        // unanswered, it goes once more, on one opened
                        // since, as pi would send its 502 again. An
                        // unanswered ping is the path's silence, never
                        // the origin's word, as an uplink too full to
                        // carry its answer gives: 162 requests an hour
                        // were lost so to copies up on 2 December. The
                        // origin may have read it whole and be at work on
                        // it still, but pi's client sends any 5xx's
                        // request again, so the origin is asked it no more
                        // often than before, only sooner, on a connection
                        // that can carry the answer back.
                        None if reset_on.is_none() && lost_on_the_path(failed.error()) => {
                            first = FirstLost::of(failed.error());
                            reset_on = Some((at, number));
                            request = sendable(parts, whole);
                            (lost, taken) = self.lost_on_its_way(&down, first).await;
                        }
                        _ => break Err(failed.into_error()),
                    }
                }
            }
        };
        answered.map_err(|why| self.not_carried(&why, &down, reset_on, first, direct, lends))
    }

    /// How long a request may wait for its answer to begin before it goes
    /// once more: a while for one the harness marks as waited on by the
    /// person, and for any other, or any of the lend's, for ever.
    fn first_word_within(
        &self,
        parts: &hyper::http::request::Parts,
        lends: bool,
    ) -> Option<Duration> {
        (attended(parts) && !lends).then(|| self.clocks.first_word_within())
    }

    /// Waits its turn under the line's ceiling while the line is full, for
    /// `bytes` of a request nobody waits on; one the person waits on, which
    /// the mark alone says since the lend's may be one too, goes at once,
    /// ahead of those waiting.
    async fn yields_to_the_line(&self, parts: &hyper::http::request::Parts, bytes: usize) {
        if let Some(line) = self.line.as_ref().filter(|_| !attended(parts)) {
            line.yields(bytes).await;
        }
    }

    /// Lets every agent's send waiting on the line go, and has none wait
    /// from now on, as it leaves.
    fn lets_the_line_go(&self) {
        if let Some(line) = &self.line {
            line.lets_go();
        }
    }

    /// Says a request `first` lost `down` its connection goes once more,
    /// with when that connection was first heard to lose one, and the
    /// connection opened since then that takes it, or why there's none.
    async fn lost_on_its_way(
        &self,
        down: &Down,
        first: FirstLost,
    ) -> (Option<Instant>, Result<(usize, Kept), Unreachable>) {
        let (at, number, _, ref went) = *down;
        // A late answer is no loss of its connection's, which goes on
        // carrying the rest, so it leaves no mark a later reset there would
        // read: any connection opened since it was sent will do.
        let since = if first == FirstLost::Late {
            went.when
        } else {
            self.slots[at].lost_beneath(number)
        };
        Relay::said_lost(down, first);
        (Some(since), self.reopened(at, since).await)
    }

    /// What pi, or the lend's when it `lends`, is answered for a request
    /// no connection would take for `why`: what that says, or, when it was
    /// `first` lost on `reset_on`, what one not sent again is.
    fn none_to_take(
        &self,
        why: Unreachable,
        reset_on: Option<(usize, u64)>,
        first: FirstLost,
        direct: &str,
        lends: bool,
    ) -> NotCarried {
        let Some(was) = reset_on else {
            self.counts.failed.fetch_add(1, Ordering::Relaxed);
            let said = if lends {
                why.said_to_the_lend()
            } else {
                why.said()
            };
            return NotCarried::Answered(Box::new(said));
        };
        if lends && matches!(why, Unreachable::Unfit) {
            return self.unfit_again(first);
        }
        self.not_sent_again(was, first, direct, lends)
    }

    /// What the lend is answered for a request `first` lost that met an
    /// origin it can't carry to on its way again: a 502 now, since alone it
    /// would meet the same, counted as a failed one, and a reset one unless
    /// its pings lost it.
    fn unfit_again(&self, first: FirstLost) -> NotCarried {
        self.counts.failed.fetch_add(1, Ordering::Relaxed);
        if first.counts_as_reset() {
            self.counts.reset.fetch_add(1, Ordering::Relaxed);
        }
        // Said as the lend's other 502s are, so cadence counts it with them.
        eprintln!(
            "model-relay: the lend's request was {} and no connection fit to carry it \
             again, so it's answered 502",
            first.said()
        );
        NotCarried::Answered(Box::new(Unreachable::Unfit.said_to_the_lend()))
    }

    /// What pi is answered for a request first failed on slot `was_at`'s
    /// connection `was` that no other connection would take again: the 421
    /// that sends pi direct, or for the lend's, when it `lends`, its going
    /// alone. `direct` says what follows the 421.
    fn not_sent_again(
        &self,
        (was_at, was): (usize, u64),
        first: FirstLost,
        direct: &str,
        lends: bool,
    ) -> NotCarried {
        eprintln!(
            "model-relay: a request {} on connection {was_at}.{was} couldn't be sent \
             again, as no other connection would take it; {direct}",
            first.said()
        );
        // The lend's is counted by how it ends alone.
        if lends {
            return NotCarried::GoesAlone;
        }
        // Reset or left out, and then not sent again, so it's counted failed
        // with the requests reset or left out that failed, and sent direct.
        self.counts.failed.fetch_add(1, Ordering::Relaxed);
        if first.counts_as_reset() {
            self.counts.reset.fetch_add(1, Ordering::Relaxed);
        }
        NotCarried::Answered(Box::new(goes_directly()))
    }

    /// A connection for a request reset on slot `at`'s `number` to go once
    /// more on, or why there's none: `fresh`'s, refused when it has none.
    /// It's counted as waiting on a connection until it has one, or hears
    /// why there's none.
    async fn another(&self, at: usize, number: u64) -> Result<(usize, Kept), Unreachable> {
        let waiting = Uncounted::new(&self.counts);
        let another = self.fresh(at, number).await.unwrap_or_else(|| {
            // Said, so a journal of these isn't read as an origin refusing
            // connections, when the relay chose to open none.
            eprintln!(
                "model-relay: slot {at} kept connection {at}.{number}, as it retired one \
                 lately, and no other is open, so none is opened for a request it reset"
            );
            Err(Unreachable::Refused)
        });
        waiting.over();
        another
    }

    /// A connection slot `at` opened since `lost`, when a reset of the
    /// connection beneath a request lost it, or why there's none. Never one
    /// opened before, in the slot or beside it, which the same reset may be
    /// ending: on 1 December two pushes of WARP's policy reset all 16
    /// within 8 s, while those opened 6 s after the second held. A burst of
    /// requests lost together shares the one opened for the first.
    async fn reopened(&self, at: usize, lost: Instant) -> Result<(usize, Kept), Unreachable> {
        let waiting = Uncounted::new(&self.counts);
        let waited_from = Instant::now();
        let _opening = self.slots[at].opening.lock().await;
        let since = self.slots[at].sender().filter(|kept| kept.opened >= lost);
        let failed = *self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        let reopened = match (since, failed) {
            (Some(kept), _) => Ok((at, kept)),
            // Only a dial begun since the loss says the origin is out of
            // reach: one begun before may have died of the same reset.
            (None, Some(failed)) if failed.when >= waited_from && failed.dialled >= lost => {
                Err(failed.why)
            }
            (None, _) => self.open_now(at).await.map(|kept| (at, kept)),
        };
        waiting.over();
        reopened
    }

    /// Says a request `first` lost on slot `was_at`'s connection `was` has
    /// gone again on slot `at`'s `number`.
    fn said_sent_again((was_at, was): (usize, u64), first: FirstLost, (at, number): (usize, u64)) {
        eprintln!(
            "model-relay: a request {} on connection {was_at}.{was} is sent again on \
             connection {at}.{number}",
            first.said()
        );
    }

    /// Says connection `at`'s `number` was reset beneath a request, or
    /// stopped answering its pings when that's how it was `first` lost, in
    /// words of its own: cadence counts "the origin reset" as the origin's
    /// refusal, which this isn't, and the journal holds the tunnel's side.
    fn said_lost((at, number, _, went): &Down, first: FirstLost) {
        let how = match first {
            FirstLost::Unanswered => "stopped answering its pings beneath a request",
            FirstLost::Late => "didn't begin the answer to a request pi waits on in time",
            FirstLost::Reset | FirstLost::LeftOut => "was reset beneath a request",
        };
        eprintln!(
            "model-relay: connection {at}.{number} {how}, its {} bytes handed over {:.1} s \
             before; it goes once more, on a connection opened since",
            went.bytes,
            went.when.elapsed().as_secs_f64(),
        );
    }

    /// What pi is answered for a request that went `down` a connection and
    /// came back with no answer, and won't be sent again; `reset_on` is the
    /// connection that reset it before, if one did and it was sent again,
    /// and `direct` what follows a 421, which for the lend's, when it
    /// `lends`, is its going alone, counted by how that ends.
    fn not_carried(
        &self,
        why: &hyper::Error,
        down: &Down,
        reset_on: Option<(usize, u64)>,
        first: FirstLost,
        direct: &str,
        lends: bool,
    ) -> NotCarried {
        let alone = lends && goes_direct(why, reset_on.is_some());
        // hyper's error says what failed, never what was sent, which a
        // test holds it to.
        if !alone {
            self.counts.failed.fetch_add(1, Ordering::Relaxed);
        }
        // Reset once and sent again, a request that still went unanswered
        // goes direct with the relay's own 421, rather than as a 502 pi
        // would retry: pi sends a 502's request again whole, so going
        // direct asks the origin nothing more, and asks it now, on a path
        // that answers, where pi's own retry waited up to a minute on
        // 19 November to fail on this one again. So does one a goodbye
        // left out again. Reset or left out again saying to calm down, or
        // with an error of the origin's own, is the origin's verdict rather
        // than the path's, so it's a 502, for pi's retry to wait out, as
        // `fails_the_path` tells them apart.
        let (answer, then) = if goes_direct(why, reset_on.is_some()) {
            (goes_directly(), direct)
        } else if lends {
            (not_answered(), "the lend's request is answered 502")
        } else {
            (not_answered(), "pi is answered 502")
        };
        if reset_by_the_origin(why) || goodbye_saying(why).is_some() {
            // Reset or left out the first time with a reason not to send it
            // again, it's a 502, since only a stream refused or a goodbye
            // promises the origin acted on nothing; again, it's the 421 or
            // the 502 chosen above. A goodbye's connection is let go, as on
            // the first try, so no other request is handed it meanwhile.
            let (at, number, _, _) = down;
            let retiring = self.slots[*at].end_for(*number, why);
            Relay::said_reset(why, down, &retiring, then);
            if !alone {
                self.counts.reset.fetch_add(1, Ordering::Relaxed);
            }
        } else if let Some((was_at, was)) = reset_on {
            // Reset or left out by a goodbye, then lost some other way, or
            // left out again, when it went again, so it's still counted
            // with the requests reset that failed, and said as the 421 or
            // the 502 chosen above. One first lost to its pings wasn't
            // reset, so it's counted failed alone, unless the tunnel reset
            // it as it went again.
            if !alone && (first.counts_as_reset() || lost_with_the_tunnel(why)) {
                self.counts.reset.fetch_add(1, Ordering::Relaxed);
            }
            let (at, number, _, _) = down;
            eprintln!(
                "model-relay: a request sent again from connection {was_at}.{was} couldn't be \
                 carried again on connection {at}.{number}, so {then}: {}",
                with_causes(why)
            );
        } else {
            // The connection is named so a reader can tie the call to what
            // that connection's own lines say ended it, a goodbye, a reset
            // or a ping unanswered, rather than guess from what else
            // happened near it.
            let (at, number, _, _) = down;
            eprintln!(
                "model-relay: a request on connection {at}.{number} couldn't be carried, so \
                 {then}: {}",
                with_causes(why)
            );
        }
        if alone {
            NotCarried::GoesAlone
        } else {
            NotCarried::Answered(Box::new(answer))
        }
    }

    /// Says the origin reset a request on connection `at`'s `number`, what
    /// `retiring` it did to the connection, and what came of the request.
    fn said_reset(
        why: &hyper::Error,
        (at, number, tally, went): &Down,
        retiring: &Retiring,
        then: &str,
    ) {
        // On 18 November the origin reset 1,545 of 24,218 requests, each
        // within a second of its asking, in spells of minutes that took 10
        // to 15% of every session's: the shape one connection of several
        // refusing all it's given would make. Retired, such a connection
        // costs one request. The number says whether a fresh connection is
        // reset too, which one bad one wouldn't be, and the tally whether
        // the connections reset carried more of pi's cancels than those
        // left be. The body's size and how long since it went tell a reset
        // the instant a request lands, a refusal, from one after a large
        // body has crawled up a busy line, which would be a stall.
        let done = retiring.said();
        let what = if goodbye_saying(why).is_some() {
            "left a request out of its goodbye"
        } else {
            "reset a request"
        };
        eprintln!(
            "model-relay: the origin {what} on connection {at}.{number}, {done}, \
             its {} bytes handed over {:.1} s before, {}: {}; {then}",
            went.bytes,
            went.when.elapsed().as_secs_f64(),
            tally.said(),
            with_causes(why)
        );
    }

    /// A connection other than slot `at`'s `number`, which the origin reset
    /// a request on, for the request to go once more: one opened in the
    /// slot since, another slot's that's open, or, with the reset one
    /// retired, one opened for it. None when the slot kept the reset one,
    /// as it retired one lately, and no other is open: opening one over it
    /// would undo that allowance. A burst of requests reset on one
    /// connection shares the one opened for the first, and when that
    /// attempt fails, those that waited on it hear so, as `open` has it.
    async fn fresh(&self, at: usize, number: u64) -> Option<Result<(usize, Kept), Unreachable>> {
        let waited_from = Instant::now();
        // Looked for before the slot's lock, which an open behind holds
        // while it connects, and again once it's held.
        match self.open_for_again(at, number) {
            ForAgain::Open(slot, kept) => return Some(Ok((slot, kept))),
            ForAgain::Kept => return None,
            ForAgain::Closed => {}
        }
        let _opening = self.slots[at].opening.lock().await;
        match self.open_for_again(at, number) {
            ForAgain::Open(slot, kept) => return Some(Ok((slot, kept))),
            ForAgain::Kept => return None,
            ForAgain::Closed => {}
        }
        let failed = *self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(failed) = failed
            && failed.when >= waited_from
        {
            return Some(Err(failed.why));
        }
        Some(self.open_now(at).await.map(|kept| (at, kept)))
    }

    /// What's open for a request reset on slot `at`'s `number` to go once
    /// more on, as `fresh` has it.
    fn open_for_again(&self, at: usize, number: u64) -> ForAgain {
        let kept = self.slots[at].sender();
        if let Some(kept) = &kept
            && kept.number > number
        {
            return ForAgain::Open(at, kept.clone());
        }
        match (self.open_beside(at), kept) {
            (Some((slot, other)), _) => ForAgain::Open(slot, other),
            (None, Some(_)) => ForAgain::Kept,
            (None, None) => ForAgain::Closed,
        }
    }

    /// A connection open in a slot other than `at`, the next after it first.
    fn open_beside(&self, at: usize) -> Option<(usize, Kept)> {
        let count = self.slots.len();
        (1..count)
            .map(|step| (at + step) % count)
            .find_map(|other| self.slots[other].sender().map(|kept| (other, kept)))
    }

    /// `sender`'s connection, with the request waiting on it counted should
    /// it be dropped meanwhile.
    async fn sender_waited_on(self: &Arc<Relay>) -> Result<(usize, Kept), Unreachable> {
        let waiting = Uncounted::new(&self.counts);
        let taken = self.sender().await;
        waiting.over();
        taken
    }

    /// A connection to send down: the next in turn if it's open, or any
    /// other that is while the next is opened behind it, or, with none
    /// open, the next not being opened already, once it's opened.
    async fn sender(self: &Arc<Relay>) -> Result<(usize, Kept), Unreachable> {
        self.retire_after_a_sleep();
        let count = self.slots.len();
        let at = self.next.fetch_add(1, Ordering::Relaxed) % count;
        if let Some(kept) = self.slots[at].sender() {
            return Ok((at, kept));
        }
        if let Some(taken) = self.open_beside(at) {
            self.open_behind(at);
            return Ok(taken);
        }
        // One being opened behind may be stuck on an origin that takes
        // no more connections, and another may open at once.
        let free = (0..count)
            .map(|step| (at + step) % count)
            .find(|&slot| self.slots[slot].opening.try_lock().is_ok())
            .unwrap_or(at);
        self.open(free).await.map(|kept| (free, kept))
    }

    /// Retires every connection when the wall clock ran ahead of the
    /// relay's own since it was last asked or heard, as it does while the machine
    /// sleeps: the network they ran on may be gone, and their pings would
    /// take up to `PING_EVERY` and `PING_ANSWERED_WITHIN` to say so. An
    /// answer already streaming on one carries on, while the kernel probes
    /// its connection for `PROBED_FOR_AFTER_A_SLEEP`, so it fails about ten
    /// seconds after the first probe if that network has gone.
    fn retire_after_a_sleep(&self) {
        let now = (Instant::now(), SystemTime::now());
        let then = std::mem::replace(
            &mut *self.asked_at.lock().unwrap_or_else(PoisonError::into_inner),
            now,
        );
        if !slept(then, now) {
            return;
        }
        let probing = self.probes.probe(|| self.retire_every());
        eprintln!(
            "model-relay: the machine slept, so its connections are opened afresh, and the {} \
             still open are probed{probing}",
            probing.len()
        );
        let probes = Arc::clone(&self.probes);
        tokio::spawn(async move {
            tokio::time::sleep(PROBED_FOR_AFTER_A_SLEEP).await;
            let stopped = probes.stop(&probing);
            if stopped > 0 {
                eprintln!(
                    "model-relay: the {stopped} probed after the sleep are left to their pings"
                );
            }
        });
    }

    /// Retires every connection, so each is opened afresh when next asked
    /// for. An answer already streaming on one carries on.
    fn retire_every(&self) {
        for slot in &self.slots {
            slot.open
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
        }
    }

    /// Opens connection `at` without anybody waiting on it, unless it's
    /// being opened already, or an attempt failed lately.
    fn open_behind(self: &Arc<Relay>, at: usize) {
        let lately = self
            .failed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some_and(|failed| failed.when.elapsed() < OPEN_BEHIND_AGAIN_AFTER);
        if lately {
            return;
        }
        let relay = Arc::clone(self);
        tokio::spawn(async move {
            let Ok(_opening) = relay.slots[at].opening.try_lock() else {
                return;
            };
            if relay.slots[at].sender().is_none() {
                // Its failure is kept as one opened in front is, so a
                // request that waited on this attempt hears it.
                let _ = relay.open_now(at).await;
            }
        });
    }

    /// Connection `at`, opened by this request or by the one before it
    /// that was opening it. A request that waited on an attempt that
    /// failed hears that failure, rather than making its own.
    async fn open(&self, at: usize) -> Result<Kept, Unreachable> {
        let waited_from = Instant::now();
        let _opening = self.slots[at].opening.lock().await;
        if let Some(kept) = self.slots[at].sender() {
            return Ok(kept);
        }
        let failed = *self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(failed) = failed
            && failed.when >= waited_from
        {
            return Err(failed.why);
        }
        self.open_now(at).await
    }

    /// Opens connection `at` and keeps it, or keeps why it couldn't be,
    /// for whoever waited on the attempt. Its opener holds its lock.
    async fn open_now(&self, at: usize) -> Result<Kept, Unreachable> {
        let number = self.slots[at].next_number();
        let tally = Arc::new(Tally::of(at, number));
        let named = Named { at, number };
        // Its dial's start, not its handshake's end, says when it opened,
        // so one a reset lost a request beside is never taken as since.
        let dialled = Instant::now();
        match self.connect(named).await {
            Ok((sender, tcp)) => {
                let kept = self.probes.keep(named, &tcp, || {
                    self.slots[at].keep_from(dialled, number, sender, tally)
                });
                // The origin is back, so others may be opened behind.
                *self.failed.lock().unwrap_or_else(PoisonError::into_inner) = None;
                Ok(kept)
            }
            Err(why) => {
                *self.failed.lock().unwrap_or_else(PoisonError::into_inner) = Some(Failed {
                    when: Instant::now(),
                    dialled,
                    why,
                });
                Err(why)
            }
        }
    }

    /// Opens a connection to the origin, saying so as it's `named`, and
    /// says when it's retired, counting it as one taking requests.
    async fn connect(&self, named: Named) -> Result<Opened, Unreachable> {
        let within = self.clocks.connect_within;
        let looked_up = AtomicBool::new(false);
        let opening = async {
            let on_the_way = |why: io::Error| {
                let unreachable = if why
                    .get_ref()
                    .is_some_and(<dyn std::error::Error + Send + Sync>::is::<Unnamed>)
                {
                    Unreachable::Unnamed
                } else if why.kind() == io::ErrorKind::TimedOut {
                    Unreachable::Late
                } else {
                    Unreachable::Refused
                };
                (why, unreachable)
            };
            let tcp = reach(&self.origin.host, self.origin.port, within, &looked_up)
                .await
                .map(Arc::new)
                .map_err(on_the_way)?;
            let probed = Arc::clone(&tcp);
            let tcp = Probed(tcp);
            let name = ServerName::try_from(self.origin.host.clone())
                .map_err(|why| (io::Error::other(why), Unreachable::Unfit))?;
            let held_ahead = |tls: &mut rustls::ClientConnection| {
                tls.set_buffer_limit(Some(HELD_AHEAD_AT_MOST));
            };
            let tls = self
                .tls
                .connect_with(name, tcp, held_ahead)
                .await
                .map_err(|why| {
                    // rustls refusing the origin is the relay's own doing; the
                    // network failing beneath it isn't.
                    if why
                        .get_ref()
                        .is_some_and(<dyn std::error::Error + Send + Sync>::is::<rustls::Error>)
                    {
                        (why, Unreachable::Unfit)
                    } else {
                        on_the_way(why)
                    }
                })?;
            if tls.get_ref().1.alpn_protocol() != Some(b"h2") {
                return Err((
                    io::Error::other("the origin doesn't speak HTTP/2"),
                    Unreachable::Unfit,
                ));
            }
            hyper::client::conn::http2::Builder::new(TokioExecutor::new())
                .timer(TokioTimer::new())
                .keep_alive_interval(self.clocks.ping_every)
                .keep_alive_timeout(self.clocks.ping_answered_within())
                .keep_alive_while_idle(true)
                .initial_stream_window_size(STREAM_WINDOW)
                .initial_connection_window_size(CONNECTION_WINDOW)
                .handshake(TokioIo::new(tls))
                .await
                .map(|(sender, connection)| (sender, connection, probed))
                .map_err(|why| (io::Error::other(why), Unreachable::Refused))
        };
        let (sender, connection, tcp) = match tokio::time::timeout(within, opening).await {
            Ok(Ok(opened)) => opened,
            Ok(Err((why, unreachable))) => {
                eprintln!(
                    "model-relay: {} couldn't be made: {}",
                    named.tried(),
                    with_causes(&why)
                );
                return Err(unreachable);
            }
            Err(_) => return Err(unmade(named, within, &looked_up)),
        };
        self.counts.opened.fetch_add(1, Ordering::Relaxed);
        let open = self.counts.open.fetch_add(1, Ordering::Relaxed) + 1;
        eprintln!("model-relay: {named} opened, {open} taking requests");
        let counts = Arc::clone(&self.counts);
        tokio::spawn(async move {
            // This ends once the connection takes no new requests, which
            // after the origin's goodbye may be before its last answers
            // have streamed: so the connection is said as retired, not
            // closed, and counted as no longer taking requests.
            let ended = connection.await;
            let open = counts.open.fetch_sub(1, Ordering::Relaxed) - 1;
            match ended {
                Ok(()) => {
                    eprintln!("model-relay: {named} retired, {open} taking requests");
                }
                Err(why) => {
                    eprintln!(
                        "model-relay: {named} retired on {}, {open} taking requests",
                        with_causes(&why)
                    );
                }
            }
        });
        Ok((sender, tcp))
    }
}

/// Whether the origin reset the request's stream rather than answer it,
/// as hyper says through the h2 error beneath its own.
fn reset_by_the_origin(why: &hyper::Error) -> bool {
    reset_saying(why).is_some()
}

/// Whether the origin left a request undone saying it may be asked again:
/// reset saying so, or left out of a goodbye, which promises, as a refused
/// stream does, it did nothing with it, saying nothing was wrong or the
/// path's failure. A goodbye saying to calm down, or with an error of the
/// origin's own, is its verdict, so that request isn't sent again at once.
fn goes_once_more(why: &hyper::Error) -> bool {
    reset_saying(why).is_some_and(goes_again)
        || goodbye_saying(why)
            .is_some_and(|reason| reason == h2::Reason::NO_ERROR || goes_again(reason))
}

/// Whether a reset giving `reason` is one to send again: its stream
/// refused, which promises the origin did nothing, or a protocol error, as
/// on 18 November. An error of the origin's own may come after its work
/// was done and billed, and one saying to calm down, or that it cancelled
/// the request, isn't one to send again at once.
fn goes_again(reason: h2::Reason) -> bool {
    [h2::Reason::REFUSED_STREAM, h2::Reason::PROTOCOL_ERROR].contains(&reason)
}

/// Whether a request failing with `why` was lost on the path rather than
/// by the origin's word: its connection reset beneath it, or its pings
/// unanswered.
fn lost_on_the_path(why: &hyper::Error) -> bool {
    lost_with_the_tunnel(why) || why.is_timeout()
}

/// Whether a request failing with `why` was lost as the connection under
/// it was reset, as WARP's tunnel resets every flow through it when its
/// policy changes: never the origin's word, which comes as h2's reset or
/// goodbye. A connection that fell with no word, or timed out, isn't
/// taken for one, as an origin may end one so on purpose.
///
/// A broken pipe is one too: the kernel tells of a reset once, to the
/// first read or write after it, and a write after that is told the pipe
/// is broken, so whether h2 says a reset or a broken pipe is which of its
/// reads and writes came first. A test origin that only ever ends its
/// connections in a reset was said as a broken pipe on 3 December.
///
/// So a connection the origin closed with no word can be taken for one
/// too, when the relay writes twice before it reads the close, as while a
/// large body goes up: the first write draws the origin's reset, the next
/// is told the pipe is broken. That request then goes once more, on a
/// connection opened since, rather than being answered 502, and is
/// counted reset. Pi sends a 502's request again whole itself, so the
/// origin is asked no more often than it would be, only sooner; a close
/// with no word the relay reads first is still a 502.
fn lost_with_the_tunnel(why: &(dyn std::error::Error + 'static)) -> bool {
    let reset = |io: &io::Error| {
        matches!(
            io.kind(),
            io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
        )
    };
    let mut beneath = Some(why);
    while let Some(cause) = beneath {
        if let Some(h2) = cause.downcast_ref::<h2::Error>() {
            return h2.get_io().is_some_and(reset);
        }
        if let Some(io) = cause.downcast_ref::<io::Error>() {
            return reset(io);
        }
        beneath = cause.source();
    }
    false
}

/// Whether a request failing with `why` failed for the relay's path to
/// the origin, and so goes direct once sent again: its connection lost,
/// or the origin resetting it or saying goodbye with a refused stream or
/// a protocol error, as on 18 November. The origin's own verdict, such as
/// to calm down or an error of its own, says nothing of the path, as it
/// would fail direct too. What hyper or h2 raise themselves fail the
/// path, whether a connection's task gone, which hyper calls the user's
/// error, or h2 refusing to send what was asked: the request's body is
/// whole in memory and can't fail, and pi direct speaks HTTP/1.1, so it
/// wouldn't meet h2's refusals, and sending it there is the cure.
fn fails_the_path(why: &(dyn std::error::Error + 'static)) -> bool {
    let mut beneath = Some(why);
    while let Some(cause) = beneath {
        if let Some(h2) = cause.downcast_ref::<h2::Error>() {
            return match h2.reason() {
                Some(reason) if h2.is_remote() => goes_again(reason),
                _ => true,
            };
        }
        beneath = cause.source();
    }
    true
}

/// Whether a request failing with `why`, and not sent again, goes direct
/// with the relay's own 421 rather than a 502: it was `resent`, and its
/// path failed again, or a goodbye saying nothing was wrong left it out
/// again, as a drain before a deploy that ends every connection does. A
/// request a goodbye left out was never begun, so direct is the safest
/// place for it, so an origin that drains every connection it's given
/// costs each request a connection or two before its 421.
fn goes_direct(why: &(dyn std::error::Error + 'static), resent: bool) -> bool {
    resent && (fails_the_path(why) || left_by_a_goodbye(why))
}

/// Whether the origin's goodbye, saying nothing was wrong, left the
/// request out of what it would answer.
fn left_by_a_goodbye(why: &(dyn std::error::Error + 'static)) -> bool {
    goodbye_saying(why) == Some(h2::Reason::NO_ERROR)
}

/// The reason the origin's goodbye gave, when it left the request out of
/// what it would answer, found in the h2 error beneath hyper's.
fn goodbye_saying(why: &(dyn std::error::Error + 'static)) -> Option<h2::Reason> {
    let mut beneath = Some(why);
    while let Some(cause) = beneath {
        if let Some(h2) = cause.downcast_ref::<h2::Error>() {
            return if h2.is_go_away() && h2.is_remote() {
                h2.reason()
            } else {
                None
            };
        }
        beneath = cause.source();
    }
    None
}

/// The reason the origin gave for resetting the request's stream, when it
/// reset it, found in the h2 error beneath hyper's.
fn reset_saying(why: &hyper::Error) -> Option<h2::Reason> {
    let mut beneath: Option<&(dyn std::error::Error + 'static)> = Some(why);
    while let Some(cause) = beneath {
        if let Some(h2) = cause.downcast_ref::<h2::Error>() {
            return if h2.is_reset() && h2.is_remote() {
                h2.reason()
            } else {
                None
            };
        }
        beneath = cause.source();
    }
    None
}

/// Readies a connection to the origin: each frame goes as it's written,
/// and the kernel holds no more than `HELD_AHEAD_AT_MOST` of them unsent.
fn fit(tcp: &TcpStream) -> io::Result<()> {
    tcp.set_nodelay(true)?;
    let unsent = u32::try_from(HELD_AHEAD_AT_MOST).map_err(io::Error::other)?;
    socket2::SockRef::from(tcp).set_tcp_notsent_lowat(unsent)
}

/// `why`, with every error beneath it, since hyper says only the kind of
/// failure on top ("http2 error") and which one beneath ("keep-alive timed
/// out", or the origin's goodbye). None of them holds what was sent.
fn with_causes(why: &dyn std::error::Error) -> String {
    let mut said = why.to_string();
    let mut beneath = why.source();
    while let Some(cause) = beneath {
        said.push_str(": ");
        said.push_str(&cause.to_string());
        beneath = cause.source();
    }
    if said.len() > SAID_AT_MOST {
        let mut end = SAID_AT_MOST;
        while !said.is_char_boundary(end) {
            end -= 1;
        }
        said.truncate(end);
        said.push_str("...");
    }
    said
}

/// What `named`, not made `within` its time, is said as. A lookup that
/// hangs rather than fails is the name's doing too, so one that hadn't
/// resolved by then is said as that, and lateness only once it had.
fn unmade(named: Named, within: Duration, looked_up: &AtomicBool) -> Unreachable {
    if looked_up.load(Ordering::Relaxed) {
        eprintln!(
            "model-relay: {} wasn't made within {} ms",
            named.tried(),
            within.as_millis()
        );
        Unreachable::Late
    } else {
        eprintln!(
            "model-relay: {} wasn't made within {} ms, before its origin's name resolved",
            named.tried(),
            within.as_millis()
        );
        Unreachable::Unnamed
    }
}

/// A name that couldn't be looked up, and why, if the lookup said.
#[derive(Debug)]
struct Unnamed {
    /// The name looked up.
    host: String,
    /// What the lookup failed with; none when it found no address.
    why: Option<io::Error>,
}

impl fmt::Display for Unnamed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.why {
            Some(_) => write!(f, "{} couldn't be looked up", self.host),
            None => write!(f, "{} resolved to no address", self.host),
        }
    }
}

impl std::error::Error for Unnamed {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.why
            .as_ref()
            .map(|why| why as &(dyn std::error::Error + 'static))
    }
}

/// A TCP connection to `host`'s `port`, from the first address the name
/// resolves to that answers, marking `looked_up` once the name has resolved.
async fn reach(
    host: &str,
    port: u16,
    within: Duration,
    looked_up: &AtomicBool,
) -> io::Result<TcpStream> {
    let unnamed = |why| {
        io::Error::other(Unnamed {
            host: host.to_owned(),
            why,
        })
    };
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|why| unnamed(Some(why)))?
        .collect();
    if addresses.is_empty() {
        return Err(unnamed(None));
    }
    looked_up.store(true, Ordering::Relaxed);
    let tcp = reach_any(&addresses, within).await?;
    fit(&tcp)?;
    Ok(tcp)
}

/// A TCP connection to one of `addresses`, trying each in turn with an
/// even share of what's left of `within`, so an address that never
/// answers can't hide one that would, and one that refuses at once leaves
/// its share to the rest. The error says it timed out only when every
/// address did, and otherwise says the last refusal.
///
/// One after another rather than racing them, as a browser does, since an
/// origin the relay is for resolves to one address family; one with an
/// address that never answers costs each opening that address's share.
async fn reach_any(addresses: &[SocketAddr], within: Duration) -> io::Result<TcpStream> {
    let started = Instant::now();
    let mut refused = None;
    for (tried, address) in addresses.iter().enumerate() {
        let left = within.saturating_sub(started.elapsed());
        let untried = u32::try_from(addresses.len() - tried).unwrap_or(u32::MAX);
        match tokio::time::timeout(left / untried, TcpStream::connect(address)).await {
            Ok(Ok(tcp)) => return Ok(tcp),
            Ok(Err(why)) => refused = Some(why),
            Err(_) => {}
        }
    }
    Err(refused
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "no address answered in time")))
}

/// Whether the machine slept between `then` and `now`, each the relay's
/// clock and the wall's: the wall ran more than `SLEPT_AT_LEAST` ahead.
/// This takes `Instant` to stand still in a suspend, as Linux's monotonic
/// clock does; a wall clock set back is no sleep. One stepped forward
/// reads as one, which costs connections opened afresh, and a few probes
/// on those still carrying an answer, which a healthy one replies to at
/// once.
fn slept(then: (Instant, SystemTime), now: (Instant, SystemTime)) -> bool {
    let on_the_wall = now.1.duration_since(then.1).unwrap_or_default();
    on_the_wall > now.0.duration_since(then.0) + SLEPT_AT_LEAST
}

/// An answer of the relay's own: a status and a line saying why.
///
/// A 421 of the relay's own is said when nothing of the request went to
/// the origin, or when one reset and sent once more failed again on the
/// relay's path, which pi would send again whole after a 502 anyway, as
/// pi sends a request the relay answers with one straight to the origin
/// itself. pi knows one only by its whole body being one of the four
/// sentences the tests pin, word for word, with its one line break or
/// none, so a reworded one fails pi's turn rather than sending it
/// direct, and a new one needs pi taught it too. A refusal once
/// something went is a 5xx.
fn said(status: StatusCode, why: &'static str) -> Response<Body> {
    let mut answer = Response::new(
        Full::new(Bytes::from_static(why.as_bytes()))
            .map_err(|never| match never {})
            .boxed(),
    );
    *answer.status_mut() = status;
    answer.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("text/plain"),
    );
    answer
}

/// Where a request went: the slot, the connection's number there, the
/// tally that counts what the connection carried, and what went.
type Down = (usize, u64, Arc<Tally>, Went);

/// A request's body as it went down a connection: its size, and when it
/// was handed to the connection to send.
struct Went {
    bytes: usize,
    when: Instant,
}

impl Went {
    /// A body of `bytes` handed to its connection now.
    fn now(bytes: usize) -> Went {
        Went {
            bytes,
            when: Instant::now(),
        }
    }
}

/// A body smaller than this goes as it is, as coding saves it next to
/// nothing.
const CODED_FROM: usize = 1024;

/// zstd's level for a coded body: pi's own, which coded a 546 KB body 3.3
/// times in about a millisecond.
const CODED_AT: i32 = 3;

/// How long coding rests after the origin refuses a body coded: pi's own
/// rest, so an origin that won't take it costs one refusal in that time.
const CODING_RESTS_FOR: Duration = Duration::from_secs(600);

/// How long a refusal of a coded body may take to end, read before its
/// request is ended.
const REFUSAL_READ_WITHIN: Duration = Duration::from_secs(5);

/// The most of a refusal read before its request is ended.
const REFUSAL_AT_MOST: usize = 64 * 1024;

/// What carrying a coded body came to.
enum Coded {
    /// The origin answered it.
    Carried(Response<Incoming>, OnTheWay),
    /// What it's answered, counted already.
    Answered(Box<Response<Body>>),
    /// The lend's, which goes alone, plain.
    GoesAlone,
    /// The origin refused it coded, so it goes plain, and coding rests.
    Refused(Rest),
}

/// The rest a 415 to a coded body began, and the one it took the place of,
/// to put back should the origin refuse the body plain too.
#[derive(Clone, Copy)]
struct Rest {
    began: Instant,
    replaced: Option<Instant>,
}

/// Whether the harness marks the request `parts` names as one the person
/// waits on. The lend's mark is taken as the node's lend forwards it, so
/// whatever another machine lending through it marks goes first too: the
/// lend's socket is the account's alone, as pi's is, so only what the
/// account runs can say it. A request falsely marked isn't paced at all,
/// so a lender marking every request would leave the line as unpaced as
/// before pacing; the lend's requests are given no clock on their first
/// word either way.
fn attended(parts: &hyper::http::request::Parts) -> bool {
    parts
        .headers
        .get(ATTENDED)
        .is_some_and(|value| value == ATTENDED_SAYS)
}

/// The request `parts` names with its body `whole`, made afresh each time
/// it goes, since sending one hands it to hyper.
fn sendable(parts: &hyper::http::request::Parts, whole: &Bytes) -> Request<Sent> {
    let mut request = Request::new(InPieces::new(Full::new(whole.clone())));
    *request.method_mut() = parts.method.clone();
    *request.uri_mut() = parts.uri.clone();
    *request.version_mut() = parts.version;
    *request.headers_mut() = parts.headers.clone();
    request.headers_mut().remove(ATTENDED);
    request
}

/// What sending `request` down `sender` came to once its answer began: the
/// answer, or the failure with the request when hyper handed it back
/// unsent. None when `within` passed first, counted from when its body was
/// handed on whole, which drops the send, and hyper cancels its stream.
/// Most of a large body's upload isn't counted, since on the lossy uplink
/// this is for it may take longer than `within` to go, and sent again it
/// would go from its first byte. Its last bytes are, though: handed on is
/// taken by hyper, which may still hold up to a stream's window and what's
/// held ahead of it, about 112 KiB, not yet sent, so a small body's whole
/// upload falls inside `within`, which allows for one that size.
async fn begun_within(
    sender: &mut SendRequest<Sent>,
    request: Request<Sent>,
    within: Option<Duration>,
) -> Option<Begun> {
    let handed = Arc::clone(&request.body().handed);
    let sending = sender.try_send_request(request);
    let tried = match within {
        Some(within) => {
            tokio::pin!(sending);
            let late = async {
                handed.notified().await;
                tokio::time::sleep(within).await;
            };
            tokio::select! {
                tried = &mut sending => tried,
                () = late => return None,
            }
        }
        None => sending.await,
    };
    Some(match tried {
        Ok(answer) => (Ok(answer), None),
        Err(mut failed) => {
            let unread = failed.take_message();
            (Err(failed), unread)
        }
    })
}

/// A request's answer once it began, or its failure, with the request
/// when hyper handed it back unsent.
type Begun = (
    Result<Response<Incoming>, TrySendError<Request<Sent>>>,
    Option<Request<Sent>>,
);

/// The headers that belong to one hop's connection, which HTTP/2 forbids
/// and the next hop mustn't read as its own: those any `Connection` line
/// names, and the standing ones, `Host` among them, since HTTP/2 names its
/// host as `:authority`. `TE` stays only as `trailers`, the one value
/// HTTP/2 allows.
fn without_connection_headers(headers: &mut HeaderMap) {
    let named: Vec<HeaderName> = headers
        .get_all(header::CONNECTION)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .filter_map(|name| HeaderName::from_bytes(name.trim().as_bytes()).ok())
        .collect();
    for name in named {
        headers.remove(name);
    }
    for name in [
        header::CONNECTION,
        header::HOST,
        header::TRANSFER_ENCODING,
        header::UPGRADE,
    ] {
        headers.remove(name);
    }
    for name in ["keep-alive", "proxy-connection"] {
        headers.remove(name);
    }
    let only_trailers = headers
        .get_all(header::TE)
        .iter()
        .all(|value| value.as_bytes().eq_ignore_ascii_case(b"trailers"));
    // hyper drops a TE spelt any way but "trailers" exactly before h2
    // sees it, so one kept is said that way, or it would be lost.
    if only_trailers && headers.contains_key(header::TE) {
        headers.insert(header::TE, header::HeaderValue::from_static("trailers"));
    } else {
        headers.remove(header::TE);
    }
}

/// Why a request's body wasn't read whole.
#[derive(Clone, Copy, Debug)]
enum Unread {
    /// It passed `BODY_AT_MOST`.
    TooLarge,
    /// It was still coming after `BODY_WITHIN`.
    Late,
    /// pi went before it ended.
    Gone,
}

/// Reads a request's body whole, so it can go again. pi's requests carry
/// no trailers to keep.
async fn read_whole<B>(body: B) -> Result<Bytes, Unread>
where
    B: hyper::body::Body<Data = Bytes>,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let reading = tokio::time::timeout(BODY_WITHIN, Limited::new(body, BODY_AT_MOST).collect());
    match reading.await {
        Ok(Ok(read)) => Ok(read.to_bytes()),
        Ok(Err(why)) if why.is::<LengthLimitError>() => Err(Unread::TooLarge),
        Err(_) => Err(Unread::Late),
        Ok(Err(_)) => Err(Unread::Gone),
    }
}

/// Ends at the next stop `stops` says, or never once nothing can say one.
async fn stopped(stops: &mut mpsc::Receiver<()>) {
    if stops.recv().await.is_none() {
        std::future::pending::<()>().await;
    }
}

/// How often a relay reads the clocks for a sleep while nothing asks it
/// anything, so an answer streaming as the machine slept is probed soon
/// after it wakes, not at the next request.
const SLEEPS_NOTICED_EVERY: Duration = Duration::from_secs(2);

/// Retires and probes `relay`'s connections whenever the machine has slept,
/// for as long as the relay is there.
async fn notice_sleeps(relay: Weak<Relay>) {
    loop {
        tokio::time::sleep(SLEEPS_NOTICED_EVERY).await;
        let Some(relay) = relay.upgrade() else {
            return;
        };
        relay.retire_after_a_sleep();
    }
}

/// Says the counts every `COUNTS_EVERY`, when any has moved since.
async fn say_counts(counts: Arc<Counts>) {
    loop {
        tokio::time::sleep(COUNTS_EVERY).await;
        counts.say();
    }
}

/// What pi is answered for a request the origin reset or left out, sent
/// again, and still didn't answer, or one with no other connection to go
/// on: the relay's own 421, sending pi direct.
fn goes_directly() -> Response<Body> {
    said(StatusCode::MISDIRECTED_REQUEST, CANT_CARRY)
}

/// What pi is answered for a request the origin took and didn't answer: a
/// 502, for pi's own retry.
fn not_answered() -> Response<Body> {
    said(
        StatusCode::BAD_GATEWAY,
        "this relay's request to its origin failed\n",
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant, SystemTime};

    use bytes::Bytes;
    use http_body_util::{BodyExt, Full};
    use hyper::body::Body as _;

    use super::{
        BODY_WITHIN, Clocks, Counts, HELD_AHEAD_AT_MOST, InPieces, Named, Origin,
        PROBED_AFTER_A_SLEEP, PROBED_EVERY_AFTER_A_SLEEP, PROBED_FOR_AFTER_A_SLEEP,
        PROBES_AFTER_A_SLEEP, Probed, Probes, Probing, Relay, Retiring, Roots, SAID_AT_MOST,
        SLEPT_AT_LEAST, Sender, Slot, Unnamed, Unreachable, Unread, fails_the_path, goes_again,
        goes_direct, goes_once_more, lost_with_the_tunnel, reach, reach_any, read_whole, slept,
        unmade, with_causes,
    };

    /// How the origin ends a request it hasn't answered.
    #[derive(Clone, Copy)]
    enum Ending {
        /// A goodbye to the connection, having begun no request.
        Goodbye,
        /// A goodbye having begun the request, then the connection closed
        /// unanswered, as a drain that doesn't finish its streams does.
        GoodbyeHavingBegun,
        /// A reset of the request's own stream.
        Reset,
    }

    /// What hyper raises for a request an origin left out with an
    /// `ending` giving `reason`, over a real HTTP/2 connection. The origin
    /// writes its frames by hand, as h2's own server counts a request it
    /// has read as begun and won't leave it out: it reads the request's
    /// headers, then ends it.
    async fn left_out_by(ending: Ending, reason: h2::Reason) -> hyper::Error {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        /// The bytes a client opens HTTP/2 with, before its first frame.
        const PREFACE: usize = 24;
        /// A frame's head: its length, type, flags and stream.
        const HEAD: usize = 9;
        /// The type of a frame opening a request with its headers.
        const HEADERS: u8 = 1;

        let (near, mut far) = tokio::io::duplex(HELD_AHEAD_AT_MOST);
        let origin = tokio::spawn(async move {
            // Its own settings, none changed, then the client's taken.
            far.write_all(&[0, 0, 0, 4, 0, 0, 0, 0, 0])
                .await
                .expect("the origin's settings");
            let mut read = Vec::new();
            let mut at = PREFACE;
            loop {
                while read.len() >= at + HEAD {
                    let length = (usize::from(read[at]) << 16)
                        | (usize::from(read[at + 1]) << 8)
                        | usize::from(read[at + 2]);
                    if read[at + 3] == HEADERS {
                        // A goodbye names the last stream it began, none
                        // or the request's, the client's first; a reset
                        // names the request's.
                        let mut end = match ending {
                            Ending::Goodbye => vec![0, 0, 8, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                            Ending::GoodbyeHavingBegun => {
                                vec![0, 0, 8, 7, 0, 0, 0, 0, 0, 0, 0, 0, 1]
                            }
                            Ending::Reset => vec![0, 0, 4, 3, 0, 0, 0, 0, 1],
                        };
                        end.extend_from_slice(&u32::from(reason).to_be_bytes());
                        far.write_all(&end).await.expect("the origin's ending");
                        if let Ending::GoodbyeHavingBegun = ending {
                            // Closed with the request begun and unanswered.
                            return;
                        }
                        // Held open, so the goodbye is read before the end.
                        let mut rest = [0; 64];
                        while far.read(&mut rest).await.is_ok_and(|got| got > 0) {}
                        return;
                    }
                    at += HEAD + length;
                }
                let mut piece = [0; 1024];
                let got = far.read(&mut piece).await.expect("the client's frames");
                assert!(got > 0, "the client left before sending its request");
                read.extend_from_slice(&piece[..got]);
            }
        });
        let (mut sender, connection) = hyper::client::conn::http2::handshake::<_, _, Full<Bytes>>(
            hyper_util::rt::TokioExecutor::new(),
            hyper_util::rt::TokioIo::new(near),
        )
        .await
        .expect("a connection");
        tokio::spawn(connection);
        // Bounded, so an h2 that came to wait on a request left out fails
        // this rather than hanging it.
        let why = tokio::time::timeout(
            Duration::from_secs(10),
            sender.send_request(
                hyper::Request::get("https://origin/")
                    .body(Full::new(Bytes::new()))
                    .expect("a request"),
            ),
        )
        .await
        .expect("a request left out was neither answered nor failed within 10 s")
        .expect_err("a request answered though the origin's goodbye left it out");
        origin.abort();
        why
    }

    /// A request that a goodbye saying nothing was wrong left out goes once
    /// more, as no failure of the path's, since the goodbye promises the
    /// origin did nothing with it, and direct only once left out again; one
    /// saying to calm down is the origin's verdict, a 502; one saying a
    /// protocol error goes once more too, but as the path's failure, and
    /// direct once resent. A reset saying nothing was wrong is no drain, and
    /// a request the goodbye had begun is lost with its connection, the
    /// path's failure and not sent again.
    #[tokio::test(flavor = "current_thread")]
    async fn a_request_a_drain_left_out_goes_once_more_then_direct_unlike_other_endings() {
        let drained = left_out_by(Ending::Goodbye, h2::Reason::NO_ERROR).await;
        assert!(
            goes_once_more(&drained) && goes_direct(&drained, true) && !fails_the_path(&drained),
            "a request a drain left out wasn't sent once more, then direct, unfailed: {}",
            with_causes(&drained)
        );
        let calm = left_out_by(Ending::Goodbye, h2::Reason::ENHANCE_YOUR_CALM).await;
        assert!(
            !goes_once_more(&calm) && !goes_direct(&calm, true),
            "a request told to calm down was sent again or direct: {}",
            with_causes(&calm)
        );
        let broken = left_out_by(Ending::Goodbye, h2::Reason::PROTOCOL_ERROR).await;
        assert!(
            goes_once_more(&broken) && goes_direct(&broken, true) && fails_the_path(&broken),
            "a protocol error's goodbye wasn't sent once more, failed, then direct: {}",
            with_causes(&broken)
        );
        let reset = left_out_by(Ending::Reset, h2::Reason::NO_ERROR).await;
        assert!(
            !goes_once_more(&reset) && !goes_direct(&reset, true),
            "a reset saying nothing was wrong was sent again or direct as a drain: {}",
            with_causes(&reset)
        );
        let begun = left_out_by(Ending::GoodbyeHavingBegun, h2::Reason::NO_ERROR).await;
        assert!(
            !goes_once_more(&begun) && fails_the_path(&begun),
            "a request a goodbye had begun was read as left out of it: {}",
            with_causes(&begun)
        );
        // An error's goodbye is the one an origin closes after at once. h2
        // hands its own error only to streams past its last and to those
        // sent after it, none of them begun, so a begun one ends with the
        // connection, as here, never with the goodbye's error.
        let begun_broken =
            left_out_by(Ending::GoodbyeHavingBegun, h2::Reason::PROTOCOL_ERROR).await;
        assert!(
            !goes_once_more(&begun_broken) && fails_the_path(&begun_broken),
            "a request a protocol error's goodbye had begun was read as left out of it: {}",
            with_causes(&begun_broken)
        );
    }

    #[test]
    fn what_coding_did_is_said_apart_once_each_time_it_moves() {
        let counts = Counts::default();
        assert_eq!(counts.coding_line(), None, "coding that never ran was said");
        counts.coded(3000, 1000);
        counts.coded(600, 800);
        counts.refused_coded.store(1, Ordering::Relaxed);
        assert_eq!(
            counts.coding_line().as_deref(),
            Some(
                "model-relay: 2 plain bodies sent coded, 3600 bytes that went as 1800; 1 of them \
                 refused coded and sent plain too"
            ),
            "what coding did wasn't said as its counts read"
        );
        assert_eq!(
            counts.coding_line(),
            None,
            "coding that hadn't moved was said again"
        );
        assert_eq!(
            counts.line(),
            None,
            "coding alone moved the counts' own line"
        );
    }

    #[test]
    fn the_counts_are_said_once_each_time_they_move() {
        let counts = Counts::default();
        counts.opened.store(2, Ordering::Relaxed);
        counts.broken.store(3, Ordering::Relaxed);
        let line = counts.line().expect("counts that moved went unsaid");
        assert!(
            line.ends_with("; 2 connections opened, 0 taking requests; 3 broken off midway"),
            "the counts didn't say what was opened and broken off: {line}"
        );
        assert_eq!(
            counts.line(),
            None,
            "counts that hadn't moved were said again"
        );
        counts.broken.store(4, Ordering::Relaxed);
        assert!(
            counts.line().is_some(),
            "an answer broken off alone didn't move the counts"
        );
        counts.cut.store(1, Ordering::Relaxed);
        let line = counts
            .line()
            .expect("an answer cut alone didn't move the counts");
        assert!(
            line.contains("; pi cancelled 0; 1 cut as it was stopped;"),
            "the counts didn't say what the stop cut apart from pi's cancels: {line}"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_body_still_coming_past_its_deadline_is_late_and_one_pi_left_is_gone() {
        // A piece halfway, and the rest never, so a deadline on the whole
        // body is told from one on each piece.
        let (mut writing, body) = http_body_util::channel::Channel::<Bytes, std::io::Error>::new(1);
        let coming = tokio::spawn(async move {
            tokio::time::sleep(BODY_WITHIN / 2).await;
            let _ = writing.send_data(Bytes::from_static(b"hi")).await;
            // Held open for good, since letting go would end the body.
            std::future::pending::<()>().await;
        });
        let began = tokio::time::Instant::now();
        // Bounded itself, so a read_whole with no deadline fails here
        // rather than leaving paused time with nothing to wake it.
        let read = tokio::time::timeout(BODY_WITHIN * 2, read_whole(body))
            .await
            .expect("read_whole waited on a body with no deadline");
        let waited = began.elapsed();
        assert!(
            matches!(read, Err(Unread::Late))
                && (BODY_WITHIN..BODY_WITHIN + Duration::from_millis(5)).contains(&waited),
            "a body still coming past its deadline was read as {read:?} after {waited:?}"
        );
        coming.abort();

        let (writing, body) = http_body_util::channel::Channel::<Bytes, std::io::Error>::new(1);
        writing.abort(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        let read = read_whole(body).await;
        assert!(
            matches!(read, Err(Unread::Gone)),
            "a body pi left was read as {read:?}"
        );
    }

    #[test]
    fn only_a_reset_refusing_its_stream_or_saying_a_protocol_error_goes_again() {
        for reason in [h2::Reason::REFUSED_STREAM, h2::Reason::PROTOCOL_ERROR] {
            assert!(
                goes_again(reason),
                "a reset saying {reason:?} wasn't sent again"
            );
        }
        for reason in [
            h2::Reason::NO_ERROR,
            h2::Reason::INTERNAL_ERROR,
            h2::Reason::CANCEL,
            h2::Reason::ENHANCE_YOUR_CALM,
            h2::Reason::STREAM_CLOSED,
            h2::Reason::FLOW_CONTROL_ERROR,
        ] {
            assert!(
                !goes_again(reason),
                "a reset saying {reason:?} was sent again"
            );
        }
    }

    /// A connection kept for a test, closed only when the test closes it.
    #[derive(Clone, Default)]
    struct Line(Arc<AtomicBool>);

    impl Line {
        /// Closes it, as the origin's goodbye would.
        fn close(&self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    impl Sender for Line {
        fn is_closed(&self) -> bool {
            self.0.load(Ordering::Relaxed)
        }
    }

    #[test]
    fn a_reset_retires_only_the_connection_still_taking_requests() {
        let slot = Slot::new();
        let reset = slot.keep(slot.next_number(), Line::default(), Arc::default());
        let since = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(reset.number),
            Retiring::Gone,
            "a reset on a connection no longer kept wasn't said as one"
        );
        assert_eq!(
            slot.sender().map(|kept| kept.number),
            Some(since.number),
            "a reset that came late retired the connection opened since it"
        );
        assert_eq!(
            slot.retire(since.number),
            Retiring::Retired,
            "a connection's own reset didn't retire it"
        );
        assert!(
            slot.sender().is_none(),
            "a connection its own reset retired is still taking requests"
        );
        assert_eq!(
            slot.retire(since.number),
            Retiring::Gone,
            "a second reset on a connection already retired was said as kept"
        );
    }

    #[test]
    fn a_reset_on_a_connection_the_origin_closed_spends_no_allowance() {
        let slot = Slot::new();
        let closed = Line::default();
        let kept = slot.keep(slot.next_number(), closed.clone(), Arc::default());
        closed.close();
        assert_eq!(
            slot.retire(kept.number),
            Retiring::Gone,
            "a reset on a connection the origin closed wasn't said as gone"
        );
        let fresh = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(fresh.number),
            Retiring::Retired,
            "a closed connection's reset spent the slot's allowance for a bad one"
        );
    }

    #[test]
    fn a_connection_a_goodbye_left_a_request_out_of_is_let_go_spending_no_allowance() {
        let fresh_slot = Slot::new();
        let ended = fresh_slot.keep(fresh_slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            fresh_slot.let_go(ended.number),
            Retiring::LetGo,
            "a connection a goodbye ended wasn't said as let go"
        );
        let next = fresh_slot.keep(fresh_slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            fresh_slot.retire(next.number),
            Retiring::Retired,
            "a goodbye's let-go spent the slot's allowance for resets"
        );
        let slot = Slot::new();
        let first = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(first.number),
            Retiring::Retired,
            "a connection's first reset didn't retire it"
        );
        let drained = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.let_go(drained.number),
            Retiring::LetGo,
            "a connection a goodbye left a request out of wasn't said as let go"
        );
        assert!(
            slot.sender().is_none(),
            "a connection whose goodbye hyper hadn't read yet was kept, though a reset lately"
        );
        let fresh = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.let_go(drained.number),
            Retiring::Gone,
            "a late goodbye's let-go wasn't said as gone"
        );
        assert_eq!(
            slot.sender().map(|kept| kept.number),
            Some(fresh.number),
            "a late goodbye let go the connection opened since it"
        );
    }

    /// A goodbye's failure lets its connection go, though the slot retired
    /// one lately, where a reset's keeps it, since hyper may still read a
    /// connection its goodbye ended as open.
    #[tokio::test(flavor = "current_thread")]
    async fn a_goodbye_lets_its_connection_go_where_a_reset_lately_keeps_it() {
        let slot = Slot::new();
        let first = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(first.number),
            Retiring::Retired,
            "a connection's first reset didn't retire it"
        );
        let drained = slot.keep(slot.next_number(), Line::default(), Arc::default());
        let goodbye = left_out_by(Ending::Goodbye, h2::Reason::NO_ERROR).await;
        assert_eq!(
            (
                slot.end_for(drained.number, &goodbye),
                slot.sender().is_none()
            ),
            (Retiring::LetGo, true),
            "a goodbye's failure didn't let its connection go, as a reset lately had"
        );
        let reset = slot.keep(slot.next_number(), Line::default(), Arc::default());
        let broken = left_out_by(Ending::Reset, h2::Reason::PROTOCOL_ERROR).await;
        assert_eq!(
            slot.end_for(reset.number, &broken),
            Retiring::Kept,
            "a reset's failure retired a connection, though the slot retired one lately"
        );
    }

    #[test]
    fn a_slot_retires_a_connection_for_a_reset_at_most_so_often() {
        let slot = Slot::new();
        let first = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(first.number),
            Retiring::Retired,
            "a connection's first reset didn't retire it"
        );
        let fresh = slot.keep(slot.next_number(), Line::default(), Arc::default());
        assert_eq!(
            slot.retire(fresh.number),
            Retiring::Kept,
            "a fresh connection was retired at once, so resets everywhere would open one each"
        );
        assert_eq!(slot.sender().map(|kept| kept.number), Some(fresh.number));
    }

    #[test]
    fn an_origin_is_an_https_host_alone() {
        for origin in [
            "https://models.example",
            "https://models.example/",
            "https://models.example:8443",
        ] {
            assert!(Origin::parse(origin).is_ok(), "{origin} is an origin");
        }
        for not_one in [
            "http://models.example",
            "https://models.example/v1",
            "https://models.example/?q=1",
            "https://someone:secret@models.example",
            "models.example",
            "https://models.example:84433",
            "https://models.example:",
        ] {
            assert!(Origin::parse(not_one).is_err(), "{not_one} isn't an origin");
        }
    }

    #[test]
    fn a_request_names_its_origin_by_host_and_port() {
        let origin = Origin::parse("https://Models.Example").expect("an origin");
        for (asked, names_it) in [
            ("models.example", true),
            ("models.example:443", true),
            ("models.example:8443", false),
            ("models.example:65979", false),
            ("other.example", false),
            ("models.example.other.example", false),
            ("", false),
        ] {
            assert_eq!(origin.is_named_by(asked), names_it, "{asked:?}");
        }
    }

    #[test]
    fn a_sleep_is_a_wall_clock_running_ahead() {
        let then = (Instant::now(), SystemTime::now());
        let a_second = Duration::from_secs(1);
        let after = |own: Duration, wall: Duration| (then.0 + own, then.1 + wall);
        for (now, was_a_sleep) in [
            (after(a_second, a_second), false),
            (after(a_second, a_second + SLEPT_AT_LEAST), false),
            (
                after(
                    a_second,
                    a_second + SLEPT_AT_LEAST + Duration::from_millis(1),
                ),
                true,
            ),
            ((then.0 + a_second, then.1 - a_second), false),
        ] {
            assert_eq!(
                slept(then, now),
                was_a_sleep,
                "{:?} ahead",
                now.1.duration_since(then.1)
            );
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn an_address_that_refuses_leaves_the_rest_to_be_tried() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0").expect("a port");
        let refusing = closed.local_addr().expect("its address");
        drop(closed);
        let open = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let answering = open.local_addr().expect("its address");
        let within = Duration::from_secs(2);

        let reached = reach_any(&[refusing, answering], within).await;
        let none = reach_any(&[refusing], within).await;

        assert_eq!(
            reached.expect("the one that answers").peer_addr().ok(),
            Some(answering)
        );
        assert_eq!(
            none.err().map(|why| why.kind()),
            Some(std::io::ErrorKind::ConnectionRefused),
            "a refusal isn't said as a timeout"
        );
    }

    #[test]
    fn a_name_no_lookup_finds_is_unnamed_and_never_marked_looked_up() {
        let looked_up = AtomicBool::new(false);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");

        // The trailing dot makes the name whole, so no search domain the
        // machine's resolver adds can turn it into one that resolves.
        let reaching = reach(
            "model-relay.invalid.",
            443,
            Duration::from_secs(2),
            &looked_up,
        );
        // The budget given to reach bounds the connection, not the lookup,
        // which the relay bounds from outside; this bounds it here. The
        // lookup runs on a blocking thread a runtime's drop would wait on,
        // so the runtime is let go in the background, and a resolver that
        // never answers fails the test at the bound rather than hangs it.
        let outcome = runtime.block_on(async {
            // A timer is made within the runtime it runs on.
            tokio::time::timeout(Duration::from_secs(10), reaching).await
        });
        runtime.shutdown_background();
        let failed =
            outcome.expect("the machine's resolver took over 10 s to fail a name under .invalid");

        let unnamed = failed
            .err()
            .and_then(std::io::Error::into_inner)
            .is_some_and(|why| why.is::<Unnamed>());
        assert!(unnamed, "a name no lookup finds wasn't said as unnamed");
        assert!(
            !looked_up.load(Ordering::Relaxed),
            "a name no lookup finds was marked as looked up"
        );
    }

    #[test]
    fn a_connection_not_made_in_time_before_its_name_resolved_is_the_names_doing() {
        // Once the name resolved it is late instead, which the 504
        // integration test already shows end to end.
        let unresolved = unmade(
            Named { at: 0, number: 0 },
            Duration::from_secs(10),
            &AtomicBool::new(false),
        );

        assert!(
            matches!(unresolved, Unreachable::Unnamed),
            "a lookup outlasting the budget wasn't said as the name's"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_connection_to_the_origin_holds_few_bytes_unsent() {
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let port = origin.local_addr().expect("its address").port();

        let tcp = reach(
            "127.0.0.1",
            port,
            Duration::from_secs(2),
            &AtomicBool::new(false),
        )
        .await
        .expect("a connection");

        assert_eq!(
            socket2::SockRef::from(&tcp)
                .tcp_notsent_lowat()
                .ok()
                .map(|lowat| lowat as usize),
            Some(HELD_AHEAD_AT_MOST),
            "a ping would wait behind whatever the kernel holds unsent"
        );
        assert_eq!(
            tcp.nodelay().ok(),
            Some(true),
            "a small frame would wait on the one before"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn each_connection_watched_and_still_open_is_probed_then_left_to_its_pings() {
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let at = origin.local_addr().expect("its address");
        let first = tokio::net::TcpStream::connect(at)
            .await
            .map(Arc::new)
            .expect("a connection");
        let second = tokio::net::TcpStream::connect(at)
            .await
            .map(Arc::new)
            .expect("a connection");
        let _far = (origin.accept().await, origin.accept().await);
        let watching = Probes::default();
        let (named, other) = (Named { at: 0, number: 0 }, Named { at: 1, number: 0 });
        watching.keep(named, &first, || ());
        watching.keep(other, &second, || ());
        let mut retired = false;

        let probing = watching.probe(|| retired = true);

        let socket = socket2::SockRef::from(&*second);
        let asked = (
            socket.keepalive().ok(),
            socket.tcp_keepalive_time().ok(),
            socket.tcp_keepalive_interval().ok(),
            socket.tcp_keepalive_retries().ok(),
            socket.tcp_user_timeout().ok(),
        );
        assert!(retired, "the sleep didn't retire the connections it probed");
        assert_eq!(
            probing.named,
            [named, other],
            "the sleep didn't probe each connection watched and still open"
        );
        assert_eq!(
            asked,
            (
                Some(true),
                Some(PROBED_AFTER_A_SLEEP),
                Some(PROBED_EVERY_AFTER_A_SLEEP),
                Some(PROBES_AFTER_A_SLEEP),
                Some(None)
            ),
            "the kernel wasn't asked to probe it as the relay means to, by count alone"
        );
        let stopped = watching.stop(&probing);
        assert_eq!(
            (
                stopped,
                socket.keepalive().ok(),
                socket2::SockRef::from(&*first).keepalive().ok()
            ),
            (2, Some(false), Some(false)),
            "the kernel went on probing once the sleep's probes were done"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_sleep_soon_after_another_keeps_its_probes_past_the_first_ones_end() {
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let tcp = tokio::net::TcpStream::connect(origin.local_addr().expect("its address"))
            .await
            .map(Arc::new)
            .expect("a connection");
        let _far = origin.accept().await.expect("the far end");
        let watching = Probes::default();
        watching.keep(Named { at: 0, number: 0 }, &tcp, || ());
        let socket = socket2::SockRef::from(&*tcp);

        let first = watching.probe(|| ());
        let second = watching.probe(|| ());
        let first_ended = (watching.stop(&first), socket.keepalive().ok());
        let second_ended = (watching.stop(&second), socket.keepalive().ok());

        assert_eq!(
            first_ended,
            (0, Some(true)),
            "the first sleep's probes ending stopped the second's"
        );
        assert_eq!(
            second_ended,
            (1, Some(false)),
            "the second sleep's probes went on past their own end"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_connection_marked_but_not_named_is_stopped_but_not_counted() {
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let tcp = tokio::net::TcpStream::connect(origin.local_addr().expect("its address"))
            .await
            .map(Arc::new)
            .expect("a connection");
        let _far = origin.accept().await.expect("the far end");
        let watching = Probes::default();
        watching.keep(Named { at: 0, number: 0 }, &tcp, || ());
        // A sleep whose probe of a connection failed marks it but doesn't name it. Making the
        // kernel refuse a setting isn't portable, so a probe that went well marks it and a sleep
        // naming nothing stands in, which shows the stop's half alone.
        let probing = watching.probe(|| ());
        let failed = Probing {
            named: Vec::new(),
            sleep: probing.sleep,
        };

        let stopped = watching.stop(&failed);

        assert_eq!(
            (stopped, socket2::SockRef::from(&*tcp).keepalive().ok()),
            (0, Some(false)),
            "a connection marked but not named wasn't stopped, or was counted as probed"
        );
    }

    #[tokio::test(flavor = "current_thread", start_paused = true)]
    async fn a_relay_probes_what_it_watches_after_a_sleep_until_its_last_sleeps_end() {
        let relay = Relay::new(
            Origin::parse("https://model-relay.invalid").expect("an origin"),
            1,
            Roots::public(),
            Clocks::default(),
        )
        .expect("a relay");
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let tcp = tokio::net::TcpStream::connect(origin.local_addr().expect("its address"))
            .await
            .map(Arc::new)
            .expect("a connection");
        let _far = origin.accept().await.expect("the far end");
        relay.probes.keep(Named { at: 0, number: 0 }, &tcp, || ());
        let socket = socket2::SockRef::from(&*tcp);
        let sleep = || {
            let then = SystemTime::now()
                .checked_sub(SLEPT_AT_LEAST * 2)
                .expect("a time before now");
            *relay.asked_at.lock().expect("its clocks") = (Instant::now(), then);
            relay.retire_after_a_sleep();
        };
        let (gap, past) = (Duration::from_secs(5), Duration::from_secs(1));
        let began = tokio::time::Instant::now();

        sleep();
        let probed = socket.keepalive().ok();
        // The clock is paused, so these waits pass at once, in order with
        // the relay's own.
        tokio::time::sleep_until(began + gap).await;
        sleep();
        tokio::time::sleep_until(began + PROBED_FOR_AFTER_A_SLEEP + past).await;
        let past_the_first = socket.keepalive().ok();
        tokio::time::sleep_until(began + gap + PROBED_FOR_AFTER_A_SLEEP + past).await;
        let past_the_second = socket.keepalive().ok();

        assert_eq!(
            (probed, past_the_first, past_the_second),
            (Some(true), Some(true), Some(false)),
            "a relay that found the machine slept twice didn't probe the connection it watches \
             until the second sleep's probes ended"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_connection_let_go_once_probed_is_held_open_no_longer() {
        use tokio::io::AsyncReadExt as _;

        let origin = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a port");
        let tcp = tokio::net::TcpStream::connect(origin.local_addr().expect("its address"))
            .await
            .map(Arc::new)
            .map(Probed)
            .expect("a connection");
        let (mut far, _) = origin.accept().await.expect("the far end");
        let watching = Probes::default();
        watching.keep(Named { at: 0, number: 0 }, &tcp.0, || ());
        let probing = watching.probe(|| ());

        drop(tcp);
        let mut byte = [0; 1];
        // A close reaches the far end at once over loopback; the bound only
        // keeps a socket held open from hanging the test.
        let read = tokio::time::timeout(Duration::from_secs(5), far.read(&mut byte)).await;

        assert_eq!(probing.len(), 1, "the connection wasn't probed");
        assert!(
            matches!(read, Ok(Ok(0))),
            "the probes held a connection let go open: {read:?}"
        );
        assert_eq!(
            (watching.stop(&probing), watching.probe(|| ()).len()),
            (0, 0),
            "a connection let go was still probed"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_body_goes_on_in_pieces_no_longer_than_a_frame_may_be() {
        let whole: Vec<u8> = (0..=u8::MAX)
            .cycle()
            .take(2 * HELD_AHEAD_AT_MOST + 99)
            .collect();
        let mut body = InPieces::new(Full::new(Bytes::from(whole.clone())));
        let mut pieces = Vec::new();
        let mut sent = Vec::new();
        let mut ended = Vec::new();

        while let Some(frame) = body.frame().await {
            let piece = frame.expect("a frame").into_data().expect("data");
            pieces.push(piece.len());
            sent.extend_from_slice(&piece);
            ended.push(body.is_end_stream());
        }

        assert_eq!(
            pieces,
            [HELD_AHEAD_AT_MOST, HELD_AHEAD_AT_MOST, 99],
            "a frame would hold more ahead of a ping"
        );
        assert_eq!(
            ended,
            [false, false, true],
            "h2 would end the stream with pieces still held, or never end it"
        );
        assert!(sent == whole, "the body would change on its way");
    }

    #[test]
    fn an_error_is_said_with_what_lies_beneath_it() {
        let beneath = std::io::Error::other(Beneath(
            "keep-alive timed out",
            std::io::Error::other("no answer"),
        ));
        let why = std::io::Error::other(Beneath("http2 error", beneath));

        assert_eq!(
            with_causes(&why),
            "http2 error: keep-alive timed out: no answer",
            "the journal would say only the kind of failure, never which"
        );
    }

    #[test]
    fn an_error_says_no_more_than_a_line_may_hold() {
        // Two bytes a character, so the cut has to find a character's edge.
        let goodbye = "\u{e9}".repeat(SAID_AT_MOST);
        let why = std::io::Error::other(Beneath("http2 error", std::io::Error::other(goodbye)));

        let said = with_causes(&why);

        assert!(
            said.len() <= SAID_AT_MOST + "...".len(),
            "the origin's goodbye would fill the journal: {} bytes",
            said.len()
        );
        assert!(
            said.starts_with("http2 error: \u{e9}") && said.ends_with("\u{e9}..."),
            "the line would lose the error's kind, or not say it was cut: {said}"
        );
        assert!(
            said.len() > SAID_AT_MOST - "\u{e9}".len(),
            "the line would keep less than it may: {} bytes",
            said.len()
        );
    }

    /// The socket lost or a reason h2 gives itself fails the path, beneath
    /// hyper's error or alone. The origin's own verdicts come in a frame
    /// from it, which only the relay's tests can send, and h2's refusals
    /// can't be built outside it.
    #[test]
    fn what_the_socket_and_h2_raise_fails_the_path() {
        let lost = std::io::Error::from(std::io::ErrorKind::BrokenPipe);
        assert!(
            fails_the_path(&lost),
            "a socket lost wasn't the path's failure"
        );
        for reason in [
            h2::Reason::PROTOCOL_ERROR,
            h2::Reason::CANCEL,
            h2::Reason::INTERNAL_ERROR,
        ] {
            let raised = Beneath("http2 error", h2::Error::from(reason));
            assert!(
                fails_the_path(&raised),
                "h2's own {reason:?} wasn't the path's failure"
            );
        }
    }

    /// A reset is the tunnel's whether the kernel told of it as one or, to
    /// a write after, as a broken pipe; a connection that fell with no word
    /// is neither.
    #[test]
    fn a_reset_told_as_a_broken_pipe_is_the_tunnels() {
        for kind in [
            std::io::ErrorKind::ConnectionReset,
            std::io::ErrorKind::BrokenPipe,
        ] {
            let reset = Beneath("connection error", std::io::Error::from(kind));
            assert!(
                lost_with_the_tunnel(&reset),
                "a request lost to a {kind:?} wasn't lost with the tunnel"
            );
        }
        let fell = std::io::Error::from(std::io::ErrorKind::UnexpectedEof);
        assert!(
            !lost_with_the_tunnel(&fell),
            "a connection that fell with no word was taken for the tunnel's reset"
        );
    }

    /// A connection's task gone with a request in hand fails the path,
    /// though hyper calls it the user's error.
    #[tokio::test(flavor = "current_thread")]
    async fn a_connections_task_gone_fails_the_path() {
        use tokio::io::AsyncReadExt as _;

        let (near, mut far) = tokio::io::duplex(HELD_AHEAD_AT_MOST);
        let (mut sender, connection) = hyper::client::conn::http1::handshake::<_, Full<Bytes>>(
            hyper_util::rt::TokioIo::new(near),
        )
        .await
        .expect("a connection");
        let task = tokio::spawn(connection);
        let asked = sender.send_request(
            hyper::Request::get("/")
                .header(hyper::header::HOST, "origin")
                .body(Full::new(Bytes::new()))
                .expect("a request"),
        );
        // Its head written, so the connection's task holds the request.
        let mut piece = [0; 64];
        let read = far.read(&mut piece).await.expect("the request's head");
        assert!(read > 0, "the connection's task wrote nothing");
        task.abort();

        let why = asked
            .await
            .expect_err("a request answered once its connection's task went");
        assert!(
            why.is_user(),
            "hyper no longer calls it the user's error: {why:?}"
        );
        assert!(
            fails_the_path(&why),
            "a connection's task gone wasn't the path's failure: {why:?}"
        );
    }

    /// An error with one beneath it, as hyper's are.
    #[derive(Debug)]
    struct Beneath<E>(&'static str, E);

    impl<E> std::fmt::Display for Beneath<E> {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(self.0)
        }
    }

    impl<E: std::error::Error + 'static> std::error::Error for Beneath<E> {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.1)
        }
    }
}
