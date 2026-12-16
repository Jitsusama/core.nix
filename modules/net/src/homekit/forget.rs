//! `home devices NAME forget [here]`: unpairing an accessory, and what
//! net forgets here by what the accessory answered.

use std::io;

use serde_json::json;
use terminal_kit::layout::spaced;
use terminal_kit::{Context, Exit, Failure};

use super::http;
use super::kept::{Pairing, Shelf};
use super::pairing::{self, Missed};
use super::{ANSWERED, address, mac, missed, said, unopened, unopened_for, verifying, word_for};
use crate::model::Device;
use crate::television::kept::Unopened;

/// Whether the words after `forget` ask it to forget here alone; none
/// for words it doesn't take.
pub fn here(words: &[&str]) -> Option<bool> {
    match words {
        [] => Some(false),
        ["here"] => Some(true),
        _ => None,
    }
}

/// `home devices NAME forget [here]`: asks the accessory to forget this
/// machine, then forgets the pairing here, as `forgetting` decides.
pub fn forget(context: &Context, device: &Device, here: bool) -> Result<(), Failure> {
    let mac = mac(device)?;
    let forgot = match Shelf::HOMEKIT.open(mac) {
        Ok(None) => {
            return Err(Failure::new(
                Exit::Usage,
                format!("{} isn't paired with this machine", device.name),
            ));
        }
        Ok(Some(pairing)) => forgetting(device, removed(device, &pairing), here)?,
        // A pairing sealed elsewhere or damaged is no use to anything, so
        // forgetting it helps; one that can't be opened just now isn't.
        Err(why @ (Unopened::Unsealed | Unopened::Unread)) => {
            Forgot::Here(unopened(&device.name, &why).to_string())
        }
        Err(why) => return Err(unopened_for(device, &why)),
    };
    Shelf::HOMEKIT.forget(mac).map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("net couldn't forget its pairing with {}", device.name),
        )
        .because(error.to_string())
    })?;
    let line = forgot_line(&device.name, &forgot);
    let why_not = match &forgot {
        Forgot::Here(why) => Some(why),
        Forgot::Both | Forgot::Before => None,
    };
    said(
        context,
        &json!({
            "schema": "net.forgotten/1",
            "device": device.id,
            "accessory_forgot": why_not.is_none(),
            "why_not": why_not,
        }),
        &line,
    )
}

/// What `forget` says it forgot of the accessory `name`.
fn forgot_line(name: &str, forgot: &Forgot) -> String {
    let name = spaced(name);
    match forgot {
        Forgot::Both => format!("Forgot {name}, and it forgot this machine.\n"),
        Forgot::Before => format!("Forgot {name} here; it had already forgotten this machine.\n"),
        Forgot::Here(why) => format!(
            "Forgot {name} here, but it didn't say it forgot this machine: {}.\n  \
             Disconnect it from HomeKit on its own screen before pairing again.\n",
            spaced(why)
        ),
    }
}

/// What `forget` forgets here, once the accessory was asked.
#[derive(Debug, PartialEq)]
enum Forgot {
    /// It forgot this machine when asked.
    Both,
    /// It had forgotten this machine already, refusing verify's proof
    /// after proving itself.
    Before,
    /// Here alone, for the reason given: told `here`, or the pairing is
    /// no use to anything.
    Here(String),
}

/// Whether `forget` forgets the pairing with `device` here once the
/// accessory was `asked`: where it forgot this machine, then or before;
/// otherwise only when told `here`, since it may still hold the pairing
/// and can be asked again. An impostor at its address can't prove
/// itself, so it can't make net forget, though one on the path between
/// the two still could, as `Missed::Forgotten` says.
fn forgetting(
    device: &Device,
    asked: Result<(), Unverified>,
    here: bool,
) -> Result<Forgot, Failure> {
    match asked {
        Ok(()) => Ok(Forgot::Both),
        Err(unasked) if unasked.forgot_us() => Ok(Forgot::Before),
        Err(unasked) if here => Ok(Forgot::Here(unasked.said(&device.name).to_string())),
        Err(unasked) => Err(kept_because(device, unasked)),
    }
}

/// Why `forget` kept the pairing with `device`, said by what kept it,
/// offering what could change the outcome: `forget` again where a second
/// ask may land (it broke off, or put the ask off), `forget here` where
/// the accessory can't or won't be asked, and nothing where neither
/// helps. `forget here` is offered
/// where what answered couldn't prove itself too, since an accessory
/// reset on its own screen signs with a new key and reads so, and
/// withholding it stops no impostor, which is offered it by going
/// silent; it's Joel's own word, and costs only pairing anew. Where
/// `forget` again is offered, why says in words that adding `here`
/// forgets it here alone, since an accessory that keeps putting it off
/// or breaking off would otherwise be offered the same ask for ever.
/// It names no command, which only the try line does, drawn whole.
fn kept_because(device: &Device, unasked: Unverified) -> Failure {
    let word = word_for(device);
    let ask_again = format!("home devices {word} forget");
    let here = Some(format!("home devices {word} forget here"));
    let again = Some(ask_again.clone());
    let (what, offered) = match &unasked {
        Unverified::Missed(why) if why.passing() => {
            ("wasn't asked to forget this machine yet", again)
        }
        Unverified::Removing(why) if why.passing() => ("put off forgetting this machine", again),
        // Its exit already says a second ask may land; one that never
        // does is still forgotten here at Joel's word, as why says.
        Unverified::Missed(Missed::Unreached(_)) => ("broke off before being asked", again),
        // The kept key is mended only by pairing anew, which forgetting
        // here begins.
        Unverified::Unreached(_) | Unverified::Missed(Missed::Unkept) => {
            ("couldn't be asked to forget this machine", here)
        }
        Unverified::Missed(Missed::Forged) => (
            "couldn't prove it's the accessory paired here (one reset since can't)",
            here,
        ),
        // Whatever answers isn't HomeKit's, so neither a second ask nor
        // forgetting here reaches the accessory; it's found first.
        Unverified::Missed(Missed::Unlike(_)) => {
            ("couldn't prove it's the accessory paired here", None)
        }
        // A key net draws afresh failed it, which another ask or
        // forgetting the pairing here wouldn't mend.
        Unverified::Missed(Missed::Unrandom | Missed::Unsealed) => {
            ("wasn't asked to forget this machine", None)
        }
        Unverified::Missed(_) => ("wouldn't be asked to forget this machine", here),
        // The next ask finds out: one that forgot refuses verify's proof,
        // which forgets it here; one that didn't is asked again. An
        // answer that came but can't be read may follow a forgetting as
        // well as not, so it's asked again too. A frame the session
        // refused isn't that answer, so it's lost.
        Unverified::Removing(Missed::Unreached(error)) if http::is_unlike(error) => (
            "was asked to forget this machine, but its answer can't be read",
            again,
        ),
        Unverified::Removing(Missed::Unreached(_)) => (
            "was asked to forget this machine, but its answer was lost",
            again,
        ),
        Unverified::Removing(_) => ("refused to forget this machine", here),
    };
    let unlike = matches!(
        unasked,
        Unverified::Missed(Missed::Unlike(_)) | Unverified::Removing(Missed::Unlike(_))
    );
    let why = unasked.said(&device.name);
    // An answer unlike HAP's is what answered, not net, so it's a
    // refusal by forget's exits rather than a fault here.
    let exit = if unlike { Exit::Refused } else { why.exit };
    let because = if offered.as_deref() == Some(ask_again.as_str()) {
        format!(
            "{why}; if it keeps on, the same ask with the word \"here\" added forgets it here alone"
        )
    } else {
        why.to_string()
    };
    let kept = Failure::new(
        exit,
        format!("{} {what}, so its pairing is kept", device.name),
    )
    .because(because);
    match offered {
        Some(command) => kept.try_this(command),
        None => kept,
    }
}

/// Asks the paired accessory `device` to forget this machine.
fn removed(device: &Device, pairing: &Pairing) -> Result<(), Unverified> {
    let address = address(device).map_err(Unverified::Unreached)?;
    let mut session = verifying(&device.name, pairing, address, ANSWERED)?;
    pairing::remove(&mut session, &pairing.controller).map_err(Unverified::Removing)
}

/// Why forget's ask didn't land: the accessory couldn't be found or
/// reached, verify missed, or remove-pairing missed inside the session
/// verify made.
#[derive(Debug)]
pub(super) enum Unverified {
    Unreached(Failure),
    Missed(Missed),
    Removing(Missed),
}

impl Unverified {
    /// Whether the accessory, having proved itself, said it no longer
    /// knows this machine.
    fn forgot_us(&self) -> bool {
        matches!(self, Unverified::Missed(Missed::Forgotten))
    }

    /// Why, said for Joel, of the accessory `name`. HAP's error 2 at
    /// remove-pairing comes inside the session, from an accessory that
    /// proved itself at verify, which takes remove-pairing only from a
    /// controller it holds as its admin.
    pub(super) fn said(self, name: &str) -> Failure {
        match self {
            Unverified::Unreached(failure) => failure,
            Unverified::Removing(Missed::Said(Missed::AUTHENTICATION)) => Failure::new(
                Exit::Refused,
                format!("{name} won't take remove-pairing from this machine"),
            )
            .because("it takes it only from a controller it holds as its admin"),
            // Inside the session the accessory has proved itself, so these
            // are its own word. HAP gives them for pairing anew, and has
            // remove-pairing answer error 2 alone, so pair's reading of
            // them (another home, a full list, too many tries) can't be
            // true of one that has just taken this machine's pairing:
            // each is said as the code it said.
            Unverified::Removing(Missed::Said(
                code @ (Missed::MAX_TRIES | Missed::UNAVAILABLE | Missed::MAX_PEERS),
            )) => Failure::new(
                Exit::Refused,
                format!("{name} refused, with HomeKit's error {code}"),
            )
            .because(
                "HomeKit gives that error when pairing anew, so it says no more of forgetting",
            ),
            // A sealed answer that opened yet won't read as HTTP, or as
            // HTTP net holds, is the proven accessory's, not a break, so
            // it's said as unreadable.
            Unverified::Removing(Missed::Unreached(error)) if http::is_unlike(&error) => {
                Failure::new(
                    Exit::TryAgain,
                    format!("{name} answered with what net can't read as HTTP"),
                )
                .because(error.to_string())
            }
            // A frame the session refused, its tag failed or its length
            // past HAP's, proved nothing, so its loss names no sender:
            // only the session's refusals carry this kind here, HTTP's own
            // being caught above.
            Unverified::Removing(Missed::Unreached(error))
                if error.kind() == io::ErrorKind::InvalidData =>
            {
                Failure::new(
                    Exit::TryAgain,
                    format!("the session with {name} lost an answer"),
                )
                .because(error.to_string())
            }
            Unverified::Missed(why) | Unverified::Removing(why) => missed(name, why),
        }
    }
}

#[cfg(test)]
#[path = "forget_tests.rs"]
mod tests;
