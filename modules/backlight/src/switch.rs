//! Joel's say over the built-in screen's warmth: whether it follows the
//! room, and whether the night light warms it after sunset, each a property
//! on the session's bus, which the shell's Warmth sets.
//!
//! ```sh
//! busctl --user set-property io.jitsusama.Backlight /io/jitsusama/Backlight \
//!   io.jitsusama.Backlight FollowsTheRoom b false
//! busctl --user set-property io.jitsusama.Backlight /io/jitsusama/Backlight \
//!   io.jitsusama.Backlight NightLight b false
//! ```
//!
//! What he says is kept in the daemon's state (main.rs), so it outlasts a
//! restart and a sign-in, as a setting does.
//!
//! On every machine with a backlight, the brightness he picks is asked of
//! the daemon here too, by his keys and the shell's Screens, so it's the
//! screen's one writer (pick.rs):
//!
//! ```sh
//! busctl --user call io.jitsusama.Backlight /io/jitsusama/Backlight \
//!   io.jitsusama.Backlight.Screen Pick s +5%
//! ```

use tokio::sync::{mpsc, oneshot, watch};
use zbus::{Connection, connection, fdo, interface};

use crate::pick::Change;

const NAME: &str = "io.jitsusama.Backlight";
const PATH: &str = "/io/jitsusama/Backlight";

/// Whether a kept choice says on. Only "off" says not, so a missing or
/// spoiled file leaves it on, as it starts.
pub fn says(kept: &str) -> bool {
    kept.trim() != "off"
}

/// What a choice is kept as.
pub fn kept(on: bool) -> &'static str {
    if on { "on\n" } else { "off\n" }
}

struct Switch {
    follows: watch::Sender<bool>,
    night: watch::Sender<bool>,
}

#[interface(name = "io.jitsusama.Backlight")]
impl Switch {
    /// Whether the built-in screen's warmth follows the room's light.
    #[zbus(property)]
    fn follows_the_room(&self) -> bool {
        *self.follows.borrow()
    }

    #[zbus(property)]
    fn set_follows_the_room(&mut self, follows: bool) {
        self.follows.send_replace(follows);
    }

    /// Whether the night light warms the built-in screen after sunset.
    #[zbus(property)]
    fn night_light(&self) -> bool {
        *self.night.borrow()
    }

    #[zbus(property)]
    fn set_night_light(&mut self, on: bool) {
        self.night.send_replace(on);
    }
}

/// A brightness Joel picked, and where the main loop answers what came of
/// it: the steps written, or why none were.
pub struct Asked {
    pub change: Change,
    pub answer: oneshot::Sender<Result<u32, String>>,
}

/// The brightness Joel picks, each sent to the main loop as it's asked.
struct Picks(mpsc::UnboundedSender<Asked>);

#[interface(name = "io.jitsusama.Backlight.Screen")]
impl Picks {
    /// Sets the screen to the brightness Joel picked, said as "70%", "+5%"
    /// or "5%-" (pick.rs), once any step of a move on its way has landed.
    /// Answered once it's written, with the steps it wrote, so the asker
    /// reads the panel at its pick and hears a refusal.
    async fn pick(&self, change: &str) -> fdo::Result<u32> {
        let Some(change) = Change::of(change) else {
            return Err(fdo::Error::InvalidArgs(format!(
                "{change:?} is no share of the brightest, such as 70%, +5% or 5%-"
            )));
        };
        let stopping = || fdo::Error::Failed("the backlight daemon is stopping".to_owned());
        let (answer, answered) = oneshot::channel();
        self.0
            .send(Asked { change, answer })
            .map_err(|_| stopping())?;
        answered
            .await
            .map_err(|_| stopping())?
            .map_err(fdo::Error::Failed)
    }
}

/// What Joel says through the bus: whether the warmth follows the room,
/// and whether the night light is on, where the switch is served; and the
/// brightness he picks.
pub struct Said {
    pub follows: Option<watch::Receiver<bool>>,
    pub night: Option<watch::Receiver<bool>>,
    pub picks: mpsc::UnboundedReceiver<Asked>,
}

/// Serves the picks, and the switch starting at `follows` and `night`
/// where `warms`, there being a panel's warmth to switch. Gives the bus it
/// holds its name on, to be kept for as long as it serves, and what Joel
/// says through it.
pub async fn serve(warms: Option<(bool, bool)>) -> zbus::Result<(Connection, Said)> {
    let (picked, picks) = mpsc::unbounded_channel();
    let mut bus = connection::Builder::session()?
        .name(NAME)?
        .serve_at(PATH, Picks(picked))?;
    let (mut follows_heard, mut night_heard) = (None, None);
    if let Some((follows, night)) = warms {
        let (follows, heard) = watch::channel(follows);
        follows_heard = Some(heard);
        let (night, heard) = watch::channel(night);
        night_heard = Some(heard);
        bus = bus.serve_at(PATH, Switch { follows, night })?;
    }
    Ok((
        bus.build().await?,
        Said {
            follows: follows_heard,
            night: night_heard,
            picks,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_off_turns_it_off() {
        assert!(!says("off\n"));
        assert!(says("on\n"));
        assert!(says(""), "nothing kept yet");
        assert!(says("of"), "a spoiled file");
    }

    #[test]
    fn a_choice_is_read_back_as_kept() {
        assert!(says(kept(true)));
        assert!(!says(kept(false)));
    }
}
