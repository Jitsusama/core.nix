//! How a reading ends the program, which is all sense-reader goes by in
//! taking or leaving what it said: it takes the lines of a program that
//! ended well or as having failed, and none of one that ended any other
//! way. So a reading GitHub answered any of ends as failed, however it
//! was cut short, and only one GitHub answered nothing of as one that
//! couldn't ask.

use terminal_kit::{Exit, Failure};

use crate::read::{Ended, Reading};

/// What the program ends as after `reading`, with `unread` lines of its
/// input naming no unit. `reached` says whether the broker gave its
/// token, so that a GitHub that couldn't be asked doesn't send anyone
/// to a broker that answered.
pub fn ending(reading: &Reading, unread: usize, reached: bool) -> Result<(), Failure> {
    let refused = reading.refused;
    let short = format!("{refused} refused, {unread} lines naming no unit");
    match (reading.ended(unread), &reading.unasked) {
        (Ended::Whole, _) => Ok(()),
        (Ended::Short, None) => {
            Err(Failure::new(Exit::Failed, "some units weren't read").because(short))
        }
        // Why the reading was cut short is said wherever it was, since
        // each line says only that GitHub couldn't be asked.
        (Ended::Short, Some(why)) => Err(Failure::new(Exit::Failed, "some units weren't read")
            .because(format!("{short}, since {why}"))),
        (Ended::Unasked, why) => {
            let failure = Failure::new(Exit::Unavailable, "GitHub couldn't be asked")
                .because(why.clone().unwrap_or_default());
            Err(if reached {
                failure
            } else {
                failure.try_this("systemctl --user status github-broker.socket")
            })
        }
    }
}
