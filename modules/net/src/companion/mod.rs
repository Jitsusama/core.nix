//! An Apple TV over Companion Link, the protocol Apple's own Remote speaks
//! to it on the home network, with nothing asked of Apple's servers.
//!
//! - `opack`: Apple's binary encoding, which every message is written in.
//! - `link`: the frames messages go in, and pairing through them.
//! - `session`: the sealed frames past pair-verify, and asking over them.
//! - `remote`: the apps, opening one and the remote's keys.
//! - `playing`: whether it's awake and what it plays, read.
//!
//! Pairing is `HomeKit`'s own pair-setup (homekit/pairing.rs), framed for
//! Companion Link: the Apple TV shows a four-digit code at the first step,
//! and the code typed in proves the rest. The pairing is kept sealed on a
//! shelf of its own beside the accessories'.

pub mod link;
pub mod opack;
pub mod playing;
pub mod remote;
pub mod session;

use std::io;

use ring::rand::SystemRandom;
use terminal_kit::{Context, Exit, Failure};

use crate::homekit::discover::{self, Service};
use crate::homekit::kept::{Pairing, Shelf};
use crate::homekit::pairing::{self, Controller};
use crate::homekit::{self, ANSWERED};
use crate::model::Device;
use crate::sources::airplay;

/// Whether `device` is an Apple TV: one whose `AirPlay` receiver answered
/// as one, which eero's guess alone doesn't make it.
pub fn is_apple_tv(device: &Device) -> bool {
    device.detail.contains_key(airplay::NAME)
}

/// The code as an Apple TV shows it, its four digits, spaces left out.
fn pin(typed: &str) -> Option<String> {
    let digits: String = typed.chars().filter(|c| *c != ' ').collect();
    (digits.len() == 4 && digits.chars().all(|c| c.is_ascii_digit())).then_some(digits)
}

/// `home devices NAME pair` for an Apple TV: asks it to pair, which shows
/// a code on its screen, then takes the code typed in and keeps the
/// pairing. A code given on the line is refused, since none shows until
/// the Apple TV is asked.
pub fn pair(context: &Context, device: &Device, typed: Option<&str>) -> Result<(), Failure> {
    if typed.is_some() {
        return Err(Failure::new(
            Exit::Usage,
            format!(
                "{} shows its code only once it's asked to pair",
                device.name
            ),
        )
        .because("leave the code off, and type it when it shows"));
    }
    let mac = homekit::unshelved(device, Shelf::APPLE_TV)?;
    let address = homekit::address(device)?;
    let port = discover::listening_for(address, Service::COMPANION)
        .map_err(|error| unlistening(device, &error))?;
    let random = SystemRandom::new();
    let controller = Controller::new(&random).map_err(|why| homekit::missed(&device.name, why))?;
    let mut stream = homekit::connected(&device.name, address, port, ANSWERED)?;
    let mut framed = link::Plain(&mut stream, homekit::whole(ANSWERED));
    let begun = pairing::begin(&mut framed).map_err(|why| homekit::unpaired(&device.name, why))?;
    let typed = homekit::typed_in(context, "code", &device.name)?;
    let code = pin(&typed).ok_or_else(|| {
        Failure::new(Exit::Usage, "an Apple TV's code is four digits")
            .because("it shows on the Apple TV's screen while it waits to pair")
    })?;
    let accessory = pairing::finish(&mut framed, &begun, &code, &controller, &random)
        .map_err(|why| homekit::unpaired(&device.name, why))?;
    let pairing = Pairing {
        controller,
        accessory,
    };
    homekit::shelved(context, device, (Shelf::APPLE_TV, mac), &pairing)
}

/// The bytes `text` spells in hex, two digits each, for the frames the
/// tests here write out as Apple's own captures give them.
#[cfg(test)]
fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex"))
        .collect()
}

/// Why the Apple TV `device` wasn't asked: it didn't say over mDNS where
/// it takes Companion Link, for the reason `error`.
fn unlistening(device: &Device, error: &io::Error) -> Failure {
    Failure::new(
        Exit::Unavailable,
        format!("{} didn't say where it takes Companion Link", device.name),
    )
    .because(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_apple_tvs_code_is_four_digits_however_spaced() {
        let cases = [
            ("4821", Some("4821")),
            (" 48 21 ", Some("4821")),
            ("482", None),
            ("48210", None),
            ("48a1", None),
            ("123-45-678", None),
        ];
        for (typed, read) in cases {
            assert_eq!(pin(typed).as_deref(), read, "{typed:?}");
        }
    }
}
