//! Dialling a D-Bus bus, waited on no longer than a call is. zbus bounds
//! a call by its method timeout, but not the dial: the socket's handshake
//! and the bus's Hello wait for ever on a bus that takes the socket and
//! never answers, which would hold the guard's step, or a command, with
//! it. Every bus the guard connects to is dialled here.

use std::sync::{Arc, mpsc};
use std::time::Instant;
use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;

/// How a bus is dialled.
type Dial = Arc<dyn Fn() -> zbus::Result<Connection> + Send + Sync>;

/// What a dial still under way answers on.
type Dialling = mpsc::Receiver<zbus::Result<Connection>>;

/// What is said of a dial whose thread ended without sending its answer,
/// which only a panic in the dial brings.
const ENDED: &str = "ended without an answer";

/// The account's session bus, as patient as every connection the guard
/// makes.
pub fn session_bus() -> zbus::Result<Connection> {
    crate::desktop::patient(Builder::session()?)
}

/// The system bus, as patient.
pub fn system_bus() -> zbus::Result<Connection> {
    crate::desktop::patient(Builder::system()?)
}

/// A bus connected by its dial, which runs on a thread of its own and is
/// waited on no longer than a call's patience. One still under way when
/// the wait runs out is kept, for the next connect to wait on in turn
/// rather than dial again: at most one runs, and a bus slow to answer is
/// taken up once it does.
pub struct Dialler {
    bus: &'static str,
    dial: Dial,
    dialling: Option<Dialling>,
}

impl Dialler {
    /// One that dials `bus`, as what it says names it, by `dial`.
    #[must_use]
    pub fn new(
        bus: &'static str,
        dial: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
    ) -> Dialler {
        Dialler {
            bus,
            dial: Arc::new(dial),
            dialling: None,
        }
    }

    /// A connection, waited on one patience at most. A kept dial that
    /// failed, or ended without an answer, may have done so long before,
    /// and says nothing of the bus now, so a fresh dial takes what is left
    /// of the patience both share; if that one runs it out too, what the
    /// kept one said is said with it, as it may be the only word of why
    /// the bus won't connect.
    pub fn connect(&mut self) -> Result<Connection, String> {
        let by = Instant::now() + crate::desktop::PATIENCE;
        let bus = self.bus;
        let mut before = None;
        if let Some(kept) = self.dialling.take() {
            match kept.recv_timeout(by.saturating_duration_since(Instant::now())) {
                Ok(Ok(connection)) => return Ok(connection),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    self.dialling = Some(kept);
                    return Err(unconnected(bus, None));
                }
                Ok(Err(error)) => before = Some(format!("the dial before it failed: {error}")),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    before = Some(format!("the dial before it {ENDED}"));
                }
            }
        }
        let (answered, answer) = mpsc::channel();
        let dial = Arc::clone(&self.dial);
        std::thread::Builder::new()
            .name("disk-guard-dial".to_owned())
            .spawn(move || answered.send(dial()))
            .map_err(|error| format!("{bus} wasn't dialled: {error}"))?;
        match answer.recv_timeout(by.saturating_duration_since(Instant::now())) {
            Ok(connected) => connected.map_err(|error| error.to_string()),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                self.dialling = Some(answer);
                Err(unconnected(bus, before.as_deref()))
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(format!("{bus}'s dial {ENDED}")),
        }
    }
}

/// What a connect says when its dial outlasted its patience, with what
/// the dial before it said, if one failed in the meantime.
fn unconnected(bus: &str, before: Option<&str>) -> String {
    let unconnected = format!("{bus} didn't connect within its patience");
    if let Some(before) = before {
        format!("{unconnected}; {before}")
    } else {
        unconnected
    }
}
