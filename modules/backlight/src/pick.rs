//! A brightness Joel picks, asked of this daemon over the session's bus
//! (switch.rs) by his keys and the shell's Screens, so the daemon is the
//! screen's one writer. A pick another program wrote could land while a
//! step of the light's move was on its way to logind, and the step would
//! then write over it unheard (the desktop-shows-then-rests flake,
//! cf136512128a); asked here, a pick waits for the step to land and is
//! written after it, in the order the main loop hears them.
//!
//! It's said as brightnessctl's `set` took it, which the keys sent before:
//! "70%" a share of the panel's brightest, "+5%" and "5%-" that much more
//! or less than it shows.

use std::io;

use crate::screen::Screen;

/// A pick, as a share of the panel's brightest, in whole percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// To this share.
    To(u32),
    /// This much brighter.
    Up(u32),
    /// This much dimmer.
    Down(u32),
}

impl Change {
    /// What `said` asks, or none where it says no share of 100 or less in
    /// one of the three forms.
    #[must_use]
    pub fn of(said: &str) -> Option<Change> {
        let said = said.trim();
        let share = |part: &str| {
            part.strip_suffix('%')
                .filter(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|digits| digits.parse::<u32>().ok())
                .filter(|share| *share <= 100)
        };
        if let Some(rest) = said.strip_prefix('+') {
            share(rest).map(Change::Up)
        } else if let Some(rest) = said.strip_suffix('-') {
            share(rest).map(Change::Down)
        } else {
            share(said).map(Change::To)
        }
    }

    /// The steps it sets a panel showing `now` of `most`: never above its
    /// most, and never below one step, since none leaves the screen black,
    /// as the shell's Screens sets it too (modules/machine's `screen_acts`).
    #[must_use]
    pub fn steps(self, now: u32, most: u32) -> u32 {
        let of = |share: u32| (u64::from(share) * u64::from(most)).div_ceil(100);
        let now = u64::from(now);
        let steps = match self {
            Change::To(share) => of(share),
            Change::Up(share) => now + of(share),
            Change::Down(share) => now.saturating_sub(of(share)),
        };
        u32::try_from(steps.min(u64::from(most)))
            .unwrap_or(most)
            .max(1)
    }
}

/// Why a pick wasn't set.
#[derive(Debug)]
pub(crate) enum Unpicked {
    /// The panel couldn't be read.
    Unread(io::Error),
    /// logind wouldn't set it.
    Unset(zbus::Error),
}

/// Writes Joel's pick through `set`, from what the panel shows now, `seen`
/// kept as it then reads, so the watch waking for the write hears nothing
/// new (answering.rs's `pick_heard`). The steps written, for the pick to be
/// learned as any is.
pub(crate) async fn pick_toward<F, Set>(
    screen: &Screen,
    seen: &mut u32,
    change: Change,
    set: Set,
) -> Result<u32, Unpicked>
where
    Set: FnOnce(u32) -> F,
    F: Future<Output = zbus::Result<()>>,
{
    let now = screen.brightness().map_err(Unpicked::Unread)?;
    let steps = change.steps(now, screen.most());
    set(steps).await.map_err(Unpicked::Unset)?;
    *seen = steps;
    Ok(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_is_said_as_the_keys_said_it_to_brightnessctl() {
        assert_eq!(Change::of("70%"), Some(Change::To(70)));
        assert_eq!(Change::of("+5%"), Some(Change::Up(5)));
        assert_eq!(Change::of("5%-"), Some(Change::Down(5)));
        assert_eq!(Change::of(" 100%\n"), Some(Change::To(100)));
    }

    #[test]
    fn a_pick_saying_no_share_is_none() {
        for said in [
            "", "%", "70", "101%", "-5%", "+%", "5%+", "seventy%", "+-5%", "7 0%",
        ] {
            assert_eq!(Change::of(said), None, "{said:?} says no share");
        }
    }

    #[test]
    fn a_pick_sets_its_share_within_one_step_and_the_most() {
        assert_eq!(Change::To(70).steps(20, 100), 70);
        assert_eq!(Change::Up(5).steps(20, 100), 25);
        assert_eq!(Change::Down(5).steps(20, 100), 15);
        assert_eq!(
            Change::Up(5).steps(98, 100),
            100,
            "no brighter than its most"
        );
        assert_eq!(Change::Down(5).steps(3, 100), 1, "never black");
        assert_eq!(Change::To(0).steps(50, 100), 1, "never black");
        assert_eq!(
            Change::To(50).steps(0, 120_000),
            60_000,
            "a panel of many steps"
        );
        assert_eq!(Change::Up(1).steps(0, 7), 1, "a share of a step is one");
    }
}
