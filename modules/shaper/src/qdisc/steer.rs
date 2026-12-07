//! Moves what a link or a VPN receives between the ways `qdisc::Way`
//! names: through its IFB or straight in, past Joel's CAKE or through it,
//! and agents' cap on or off. Each move runs its commands through a
//! runner it's given, `sh` in the shaper and a stand-in for tc in the
//! tests, so a tc that refuses is proved without a kernel.

use std::time::{Duration, Instant};

use crate::qdisc::{self, Way};

/// How long a move that failed waits before it's tried again, so a tc
/// that keeps refusing runs once a second rather than at each step, as
/// the journal and the status say.
pub const AGAIN: Duration = Duration::from_secs(1);

/// Whether tc's `error` taking something away says it wasn't there.
fn gone_already(error: &str) -> bool {
    ["Cannot find", "not found", "No such file"]
        .iter()
        .any(|said| error.contains(said))
}

/// Moves what `dev` receives through `ifb` from the way it `was` to the
/// way it goes `now`, stopping at the first move that fails, since each is
/// put in an order that keeps what nothing limits out of the CAKE only if
/// every one before it took. A filter or a turn to take away that's
/// already gone is nothing to tell. When agents' cap won't go on, what
/// arrives goes the way it would with the cap off, so a cap that fails
/// never keeps a limit's CAKE from Joel's download nor lets what passes
/// stand alone. Gives the way it reached, `now` when every move took, and
/// what the first command to fail said. `run` runs each command as `sh`
/// does, giving what it printed or what it said as it failed.
pub fn steer(
    run: &mut impl FnMut(&[String]) -> Result<String, String>,
    (dev, ifb): (&str, &str),
    was: Way,
    now: Way,
) -> (Way, Option<String>) {
    let (reached, failed) = steer_to(run, (dev, ifb), was, now);
    if reached == now || !now.holds_cap() || reached.holds_cap() {
        return (reached, failed);
    }
    let (reached, again) = steer_to(run, (dev, ifb), reached, now.uncapped());
    (reached, failed.or(again))
}

/// `steer`'s moves alone, giving where the last whole step left it and
/// what stopped it there.
fn steer_to(
    run: &mut impl FnMut(&[String]) -> Result<String, String>,
    (dev, ifb): (&str, &str),
    was: Way,
    now: Way,
) -> (Way, Option<String>) {
    let mut reached = was;
    for (way, commands) in qdisc::steps(dev, ifb, was, now) {
        for command in commands {
            let taking_away = command.get(2).is_some_and(|verb| verb == "del");
            match run(&command) {
                Err(e) if taking_away && gone_already(&e) => {}
                Err(e) => {
                    // A turn whose filter was refused leaves a bare ingress
                    // qdisc, which a restart would read as a turn that
                    // stands, so it's taken away again.
                    if way.turned && !reached.turned {
                        let _ = run(&qdisc::unturn(dev));
                    }
                    return (reached, Some(e));
                }
                Ok(_) => {}
            }
        }
        reached = way;
    }
    (reached, None)
}

/// Whether what a VPN receives is turned now: as its `queues` say when
/// it's met first, as a restart leaves it, and otherwise only while the
/// way `kept` for it says so too, since what a refused turn left turns
/// nothing.
pub fn turned_now(queues: bool, kept: Option<Way>) -> bool {
    queues && kept.is_none_or(|way| way.turned)
}

/// When a link's or a VPN's last move failed, if its next hasn't taken
/// since, so the next waits `AGAIN` and a fault that lasts says itself
/// once rather than every second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Retry(Option<Instant>);

impl Retry {
    /// `steer`, unless a move failed less than `AGAIN` before `at`, when
    /// what arrives stays as it `was`. Gives what a failure said only for
    /// the first in a row, for the journal.
    pub fn steer(
        &mut self,
        run: &mut impl FnMut(&[String]) -> Result<String, String>,
        devs: (&str, &str),
        (was, now): (Way, Way),
        at: Instant,
    ) -> (Way, Option<String>) {
        if was == now {
            self.0 = None;
            return (was, None);
        }
        if self
            .0
            .is_some_and(|failed| at.saturating_duration_since(failed) < AGAIN)
        {
            return (was, None);
        }
        let first = self.0.is_none();
        let (reached, failed) = steer(run, devs, was, now);
        self.0 = (reached != now).then_some(at);
        (reached, failed.filter(|_| first))
    }

    /// Forgets a failure once nothing is left to move, so the next run of
    /// them says itself again.
    pub fn clear(&mut self) {
        self.0 = None;
    }
}

#[cfg(test)]
mod tests;
