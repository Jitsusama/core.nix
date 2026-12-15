//! `home devices <name> power on|standby`: a TV's power set to stand as
//! asked, where its remote's power key only turns it either way. On is a
//! wake, which a TV on already answers at once. Standby presses the power
//! key only while the TV says on its page now that it's on, so a second
//! standby, or one asked of a TV its own remote turned off since net last
//! read it, leaves it as it is rather than turning it back on. What net's
//! record last said of it is never trusted for this: it's up to a minute
//! old, and a TV on that missed one read is in it as not answering.

use serde_json::{Value, json};
use terminal_kit::{Context, Exit, Failure};

use super::{ASKED, address, awake, pressed, said, woken, woken_line, word_for};
use crate::model::{Device, Network};

/// What setting a TV's power to a word comes to.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// Its wake, which a TV on already answers at once.
    Wake,
    /// Its power key, pressed while it says it's on.
    Press,
    /// Nothing: it isn't on, so it stands in standby already.
    Leave,
}

/// `home devices <name> power <to>`: sets the TV's power to `to`,
/// answering `net.powered/1`. `network` is the record the TV was found
/// in, which says whether this machine is home.
pub fn power(
    context: &Context,
    network: &Network,
    device: &Device,
    to: &str,
) -> Result<(), Failure> {
    let on_now = || address(device).is_some_and(|at| awake(at, ASKED));
    let name = terminal_kit::layout::spaced(&device.name);
    let (sent, heard, line) = match step(to, on_now).ok_or_else(|| unknown(device, to))? {
        Step::Wake => {
            let heard = woken(context, network, device)?;
            (true, heard, woken_line(device, heard))
        }
        // A key is pressed only once the TV took its connection, so it
        // was heard.
        Step::Press => {
            pressed(context, network, device, "power")?;
            (true, true, format!("{name} went to standby.\n"))
        }
        Step::Leave => (
            false,
            false,
            format!("{name} isn't on, so it's left in standby; nothing was pressed.\n"),
        ),
    };
    said(context, &powered_answer(device, to, sent, heard), &line)
}

/// What setting a TV's power to `to` comes to, asking `on_now` whether it
/// says it's on only for standby; none for a word that isn't a power.
fn step(to: &str, on_now: impl FnOnce() -> bool) -> Option<Step> {
    match to {
        "on" => Some(Step::Wake),
        "standby" if on_now() => Some(Step::Press),
        "standby" => Some(Step::Leave),
        _ => None,
    }
}

/// Why `to` isn't a power a TV is set to.
fn unknown(device: &Device, to: &str) -> Failure {
    Failure::new(
        Exit::Usage,
        format!("a TV's power is on or standby, not {to}"),
    )
    .try_this(format!("home devices {} power standby", word_for(device)))
}

/// `net.powered/1`: which TV's power was set to what, whether anything
/// was sent to it (nothing is to a TV in standby already), and whether
/// the TV was heard taking it: a wake sent to a TV eero gives no address
/// can't be.
fn powered_answer(device: &Device, to: &str, sent: bool, heard: bool) -> Value {
    json!({
        "schema": "net.powered/1", "device": device.id, "power": to,
        "sent": sent, "heard": heard,
    })
}

#[cfg(test)]
#[path = "power_tests.rs"]
mod tests;
