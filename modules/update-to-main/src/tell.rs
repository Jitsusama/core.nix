//! What the follower tells the person: that the machine can't update, once
//! each time it stops being able to, so a machine that keeps itself
//! current says so when it no longer does. An update that failed at new
//! heads is told, and a refusal only a person's ask gets past; a refusal
//! for being busy isn't, since it passes by itself, nor a build that lost
//! its builders while it's still asked for again soon.
//!
//! A machine that takes its systems from elsewhere is told once it has
//! taken none for an hour while the daemon refused them for the system or
//! the ask itself (`crate::update::NOT_TAKEN`): its key, its machine, its
//! commits. Those never pass by themselves, and the follower never builds
//! here in their place, so the machine would otherwise fall behind main in
//! silence. The hour runs from the first such refusal since an update went
//! through, across new heads and new systems and past any busy refusal
//! between, since each new main brings a new system the same cause
//! refuses; it's told once until an update goes through.
//!
//! A pause is told once it's a day old and the machine hasn't switched
//! for a day, and again each week it stands so. On 18 November a laptop's
//! follower was paused and its asks were refused once a minute for twelve
//! days, untold, while the machine sat on a generation sixteen days old:
//! a pause is a person's ask, so its refusal never passes by itself, but
//! one kept a minute or an hour on purpose shouldn't be told either. Nor
//! is one an asker updates the machine under, since a person's ask runs
//! through a pause: the notice is that the machine falls behind, and a
//! switch inside the day stands in for its keeping up, since whoever
//! made it was at the machine's updates, though a switch can be made
//! without reaching main. The day runs from the machine's last switch,
//! whoever asked for it, as its system profile says: the
//! follower's memory can't, since a switch starts it again knowing
//! nothing it told. An ask that ends unchanged switches nothing and
//! doesn't count, so an asker pinned to what the machine runs keeps no
//! pause untold. A rollback, and the way back from a switch that failed,
//! move the profile and count. A profile the clock says changed in time
//! yet to come says nothing, so the pause's own age counts. A
//! held file that couldn't be parsed pauses too, as by uid 0 at 0
//! (`crate::held`), and is told at once, whatever switched, since nobody
//! asked for it and its holds are gone, and again each week. Each is
//! told again a week after it was last told, and afresh once an update
//! the follower asked for has gone through; a person's ask is no sign a
//! pause ended, so theirs leaves a pause told as it was. The pause told
//! is kept beside what the machine runs once a command gave its notice
//! (`Told`), so a follower a switch, a login or a boot starts tells no
//! pause the last one told inside its week, an unreadable held file
//! among them. A notice that couldn't be given, or that only the log
//! took, is kept as told by nobody, so the next follower owes it; so is
//! every pause where there is no home to keep it in. A pause told is
//! forgotten once an ask is refused for another pause, which shows it
//! ended, and an unreadable held file's once one is refused for a hold
//! or for the system itself too, which the daemon judges only past a
//! pause: it comes back as the same pause and would be held off, and
//! after those the follower may ask nothing that goes through.
//! A notice that couldn't be given is tried again a minute on, and twice
//! as long each time after, up to a day, whether or not anything asks,
//! until an ask ends for another reason, which makes it stale, or, for a
//! pause someone asked for, the machine switches; one for systems not
//! taken stands until an update goes through, and one another notice
//! stood in for is raised again at the run's next refusal.
//!
//! A notice is to name no command, no file to make and no way to ask,
//! since a desktop has nowhere to do any of them: each says what holds
//! the machine back and what ends that. The words this module says
//! itself name none. A daemon's why, worded for whoever asked at a
//! terminal, is given only up to where it turns to what they do next
//! (`crate::update::THEN_DOES`) or to a line of Nix's
//! (`crate::elsewhere::NIX_SAID`), and without what it puts between
//! backticks, which is a command; one that opens with a command is left
//! to the follower's log, which keeps each why whole. That holds a why
//! worded with those marks, as each one read when this was written is;
//! one worded without them reaches a notice whole.
//!
//! Long because over half of it is the tests of when each notice is told,
//! each driving a `Follower` through the hours and retries this reads:
//! split, the timing rules and the cases that pin them would sit apart.

use crate::elsewhere::NIX_SAID;
use crate::follows::Followed;
use crate::held::{self, By};
use crate::update::{NEEDS_HOLD, NOT_TAKEN, THEN_DOES};
use serde::{Deserialize, Serialize};

/// What a daemon's `why` says is so, for a notice: its words up to where
/// they turn to what whoever asked does next or to a line of Nix's,
/// without each command it names between backticks, so a check that
/// failed is still told with whether the machine went back. None where
/// the why opens with a command, which leaves no subject, or leaves a
/// backtick unmatched.
fn so(why: &str) -> Option<String> {
    let turns = THEN_DOES.iter().chain([&NIX_SAID]);
    let turns = turns.filter_map(|then| why.find(then)).min();
    let so = turns.map_or(why, |at| &why[..at]);
    // Each second piece is between backticks, where they're matched.
    let pieces: Vec<&str> = so.split('`').collect();
    if pieces.len().is_multiple_of(2) || pieces[0].trim().is_empty() {
        return None;
    }
    let said: String = pieces.into_iter().step_by(2).collect();
    // The space a command left behind it, or before what followed it.
    let closed = [("  ", " "), (" :", ":"), (" ,", ","), (" ;", ";")];
    let said = closed
        .iter()
        .fold(said, |said, (gap, shut)| said.replace(gap, shut));
    Some(said.trim().to_owned())
}

/// How long a machine takes no system built elsewhere, refused each for
/// the system itself, before it's told, in seconds: main's newest is meant
/// to be live within the hour.
pub const NOT_TAKEN_TOLD_AFTER: u64 = 60 * 60;

/// How the notice for systems not taken opens (tells-on-a-mac.sh matches
/// it).
pub const NOT_TAKEN_OPENING: &str = "this machine has taken no system built elsewhere for";

/// How each pause's notice opens, a pause someone asked for first and an
/// unreadable held file's second, so a Mac's notice can tell them apart
/// (tells-on-a-mac.sh matches these).
pub const PAUSE_OPENINGS: [&str; 2] = [
    "updates have been paused",
    "updates are paused, since the file keeping what's held couldn't be read",
];

/// How old a pause is before it's told, in seconds.
pub const PAUSE_TOLD_AFTER: u64 = 24 * 60 * 60;

/// How often a pause that stands is told again, in seconds.
pub const PAUSE_TOLD_AGAIN: u64 = 7 * PAUSE_TOLD_AFTER;

/// How long after a notice that couldn't be given it's tried again, in
/// seconds, doubling each time it fails again up to a day, so a desktop
/// that wasn't up at login is told within a minute and one that never
/// answers isn't asked each minute for as long as the machine waits.
pub const RETELL_FIRST: u64 = 60;
pub const RETELL_AT_MOST: u64 = PAUSE_TOLD_AFTER;

/// The pause a follower told and when, in seconds since 1970, kept for
/// the next one: what it told otherwise goes with it at each start, and
/// a switch someone asks for under a pause starts it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Told {
    pub pause: By,
    pub at: u64,
}

/// How a notice went: given by the module's command; kept in the log
/// alone, where there's no command, which gives nobody a pause's; or not
/// given, since the command failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    ByCommand,
    ToLog,
    Not,
}

/// A notice that couldn't be given, kept to try again.
#[derive(Debug)]
struct Retell {
    why: String,
    /// Why the ask that raised it ended, so an ask that ends otherwise
    /// drops it as stale.
    from: String,
    /// When it's tried again, in seconds since 1970; never while it's
    /// being given.
    due: u64,
    /// How long it waited last, so the next wait is twice that.
    wait: u64,
}

/// The failures already told and the one still to tell.
#[derive(Debug, Default)]
pub struct Telling {
    /// The heads whose failure has been told, so heads that keep failing
    /// are told once however often they're asked for.
    told: Option<Followed>,
    /// Why the machine can't update, until it's been said, and why the
    /// ask that raised it ended.
    untold: Option<(String, String)>,
    /// Why the ask behind what `take` last gave ended, for `not_told`.
    taken: Option<String>,
    /// The pause last told, and when, in seconds since 1970, so each is
    /// told once a week.
    pause_told: Option<(By, u64)>,
    /// A notice that couldn't be given, to try again whether or not the
    /// follower asks again: a refusal that waits for a hold stops it
    /// asking, so no next refusal would bring it back.
    retell: Option<Retell>,
    /// Systems built elsewhere refused for themselves since an update last
    /// went through.
    untaken: Option<Untaken>,
    /// When the machine last switched, whoever asked for it, in seconds
    /// since 1970, as its system profile said: a pause isn't told inside
    /// a day of it.
    switched: Option<u64>,
    /// Whether the pause last told went to the log alone, with no
    /// command to give its notice, so it isn't kept as told.
    logged: bool,
}

/// A run of systems built elsewhere the daemon refused for themselves.
#[derive(Debug)]
struct Untaken {
    /// When the first was refused, in seconds since 1970.
    since: u64,
    /// How many were refused so.
    times: u32,
    /// Whether the run has been told.
    told: bool,
}

impl Telling {
    /// What a follower tells knowing the pause the last one told.
    pub fn knowing(told: Option<Told>) -> Self {
        Self {
            pause_told: told.map(|told| (told.pause, told.at)),
            ..Self::default()
        }
    }

    /// The pause told, to keep for the next follower: none while its
    /// notice is still to give, or where only the log took it, which the
    /// next follower then owes.
    pub fn kept(&self) -> Option<Told> {
        let a_pause = |from: &str| held::paused_by(from).is_some();
        let untold = self.untold.as_ref().map(|(_, from)| from);
        let retell = self.retell.as_ref().map(|retell| &retell.from);
        if self.logged || untold.into_iter().chain(retell).any(|from| a_pause(from)) {
            return None;
        }
        let (pause, at) = self.pause_told.clone()?;
        Some(Told { pause, at })
    }

    /// Counts an update at `heads` that failed for `why`.
    pub fn failed(&mut self, heads: &Followed, why: &str) {
        if self.told.as_ref() != Some(heads) {
            self.told = Some(heads.clone());
            let told = so(why)
                .unwrap_or_else(|| "an update failed, and the follower's log says why".to_owned());
            self.raise(told, why.to_owned());
        }
    }

    /// Counts a refusal for `why` that waits for a person's ask, told as
    /// what switching would change and who it waits for.
    pub fn waits(&mut self, why: &str) {
        let told = so(why).map_or_else(
            || {
                "an update is built and waits for this machine's work to be held; the \
                 follower's log says what switching would change"
                    .to_owned()
            },
            |so| {
                format!(
                    "{so}, so the update that's built waits: it goes on once this machine's \
                     work is held and whoever keeps the machine asks for the update"
                )
            },
        );
        self.raise(told, why.to_owned());
    }

    /// Sets `told` as the notice still to give, raised by an ask that ended
    /// for `from`. A notice of systems not taken it stands in for, untold,
    /// counts as never told, so the run's next refusal raises it again.
    fn raise(&mut self, told: String, from: String) {
        if let Some((_, was)) = self.untold.take() {
            self.not_taken_lost(&was);
        }
        self.untold = Some((told, from));
    }

    /// Counts a notice raised by `from`, dropped before it was given, as
    /// never told where it was of systems not taken.
    fn not_taken_lost(&mut self, from: &str) {
        if from.starts_with(NOT_TAKEN)
            && let Some(run) = &mut self.untaken
        {
            run.told = false;
        }
    }

    /// Counts an ask that failed or was refused for `why`, before
    /// anything else counts it: a notice still to try again that another
    /// ending raised is stale, as for a pause since resumed or a wait for
    /// a hold since held, so it's dropped. A pause's stands while the same
    /// pause does, whatever else its refusal says, and one dropped is
    /// counted as never told, so the pause's next refusal raises it again.
    /// A pause told is forgotten where `why` names another, which shows
    /// it ended; an unreadable held file's, which comes back as the same
    /// pause, where `why` is a refusal for a hold or of a system built
    /// elsewhere too, which the daemon gives only past a pause. An ask
    /// nobody answered, or one refused for being busy, says nothing of
    /// the file, so it forgets nothing.
    pub fn ended(&mut self, why: &str) {
        let now = held::paused_by(why);
        let past_a_pause = why.starts_with(NOT_TAKEN) || why.starts_with(NEEDS_HOLD);
        if self.pause_told.as_ref().is_some_and(|(told, _)| {
            now.as_ref()
                .map_or(*told == held::UNPARSED && past_a_pause, |now| now != told)
        }) {
            self.pause_told = None;
        }
        let Some(retell) = &self.retell else {
            return;
        };
        // Stale only once a system is taken, whatever is refused meanwhile.
        if retell.from.starts_with(NOT_TAKEN) {
            return;
        }
        let pause = held::paused_by(&retell.from);
        if retell.from == why || (pause.is_some() && pause == held::paused_by(why)) {
            return;
        }
        if pause.is_some() {
            self.pause_told = None;
        }
        self.retell = None;
    }

    /// Counts an update that went through, so the next failure is told,
    /// and the next pause told afresh. Only an unreadable held file's
    /// pause comes back the same, by uid 0 at 0, so it's what this tells.
    pub fn went_through(&mut self) {
        self.told = None;
        self.pause_told = None;
        self.retell = None;
        self.untaken = None;
    }

    /// Counts an update another asker made that went through, as a
    /// person's, as `went_through` does, except for a pause: a person's
    /// ask runs through a pause and is no sign it ended, so a pause told
    /// stays told, and a pause's notice still to give stands until the
    /// switch that update made is counted (`switched`).
    pub fn someone_updated(&mut self) {
        self.told = None;
        self.untaken = None;
        let a_pause = |from: &str| held::paused_by(from).is_some();
        if !self.untold.as_ref().is_some_and(|(_, from)| a_pause(from)) {
            self.untold = None;
        }
        if !self
            .retell
            .as_ref()
            .is_some_and(|retell| a_pause(&retell.from))
        {
            self.retell = None;
        }
    }

    /// Counts when the machine last switched, whoever asked for it, as
    /// its system profile says, in seconds since 1970. A time other than
    /// the one counted is another switch, whatever the clock said when it
    /// was made, and drops the notice still to give of a pause someone
    /// asked for, which then counts as never told, so it's raised again
    /// once a day passes with no switch; an unreadable held file's stands.
    pub fn switched(&mut self, at: u64) {
        if self.switched == Some(at) {
            return;
        }
        self.switched = Some(at);
        let asked = |from: &str| held::paused_by(from).is_some_and(|by| by != held::UNPARSED);
        let untold = self.untold.take_if(|(_, from)| asked(from)).is_some();
        let retell = self.retell.take_if(|retell| asked(&retell.from)).is_some();
        if untold || retell {
            self.pause_told = None;
        }
    }

    /// Counts an ask refused for `why` at `now`, in seconds since 1970,
    /// telling a pause once it's a day old on a machine that hasn't
    /// switched for a day, and again each week, and systems built
    /// elsewhere not taken once that has gone on an hour.
    pub fn refused(&mut self, why: &str, now: u64) {
        if why.starts_with(NOT_TAKEN) {
            self.not_taken(why, now);
            return;
        }
        let Some(by) = held::paused_by(why) else {
            return;
        };
        let unparsed = by == held::UNPARSED;
        let old = now.saturating_sub(by.at);
        // A switch the clock says is yet to come says nothing of how long
        // ago it was, and would keep a pause untold until then.
        let switched = self.switched.filter(|at| *at <= now);
        // How long the machine has gone without a switch under the pause.
        let behind = now.saturating_sub(switched.map_or(by.at, |at| at.max(by.at)));
        if !unparsed && behind < PAUSE_TOLD_AFTER {
            return;
        }
        if self.pause_told.as_ref().is_some_and(|(told, at)| {
            // One told in time the clock says is yet to come, as a
            // follower before this one may have kept, holds nothing off.
            *told == by && (*at..at.saturating_add(PAUSE_TOLD_AGAIN)).contains(&now)
        }) {
            return;
        }
        let days = old / PAUSE_TOLD_AFTER;
        let s = |days: u64| if days == 1 { "" } else { "s" };
        let [paused_for, unreadable] = PAUSE_OPENINGS;
        let told = if unparsed {
            format!(
                "{unreadable}, so any commit it held is no longer held; hold any again before \
                 updates are resumed, which lets this machine update itself"
            )
        } else {
            // Counted, since a pause is told a week on too, and "a day"
            // would then read as a machine updated yesterday.
            let last = switched.map_or_else(String::new, |at| {
                let ago = (now - at) / PAUSE_TOLD_AFTER;
                format!(
                    ", and this machine's system last changed {ago} day{} ago",
                    s(ago)
                )
            });
            format!(
                "{paused_for} for {days} day{}, since uid {} asked{last}; it updates itself \
                 again once they're resumed",
                s(days),
                by.uid
            )
        };
        self.raise(told, why.to_owned());
        self.pause_told = Some((by, now));
    }

    /// Counts a system built elsewhere refused for `why` at `now`, which
    /// opens with `NOT_TAKEN`, telling the run once it's an hour old: the
    /// notice keeps `why` as the words that raised it, which `ended` never
    /// takes for stale, so a notice that couldn't be given is tried again
    /// while the run lasts.
    fn not_taken(&mut self, why: &str, now: u64) {
        let run = self.untaken.get_or_insert(Untaken {
            since: now,
            times: 0,
            told: false,
        });
        run.times = run.times.saturating_add(1);
        let minutes = now.saturating_sub(run.since) / 60;
        if run.told || minutes < NOT_TAKEN_TOLD_AFTER / 60 {
            return;
        }
        run.told = true;
        let last = so(why.strip_prefix(NOT_TAKEN).unwrap_or(why)).map_or_else(
            || "The follower's log says why the last was refused".to_owned(),
            |so| format!("The last refusal: {so}"),
        );
        let told = format!(
            "{NOT_TAKEN_OPENING} {minutes} minutes, refused {} times for the system itself, so \
             it hasn't updated itself since; an update asked for at this machine builds main \
             here in its place. {last}",
            run.times
        );
        self.untold = Some((told, why.to_owned()));
    }

    /// Why the machine can't update, once, at `now`, in seconds since
    /// 1970: a new why first, which stands in for one still to try again,
    /// or else one that couldn't be given once its wait is over.
    pub fn take(&mut self, now: u64) -> Option<String> {
        if let Some((why, from)) = self.untold.take() {
            if let Some(dropped) = self.retell.take() {
                self.not_taken_lost(&dropped.from);
            }
            self.taken = Some(from);
            return Some(why);
        }
        let retell = self.retell.as_mut().filter(|retell| now >= retell.due)?;
        retell.due = u64::MAX;
        self.taken = Some(retell.from.clone());
        Some(retell.why.clone())
    }

    /// Counts what `take` gave as told, by a `command` or, with none, by
    /// the log alone, which gives nobody a pause's notice.
    pub fn told(&mut self, command: bool) {
        let a_pause = |from: &String| held::paused_by(from).is_some();
        if self.taken.as_ref().is_some_and(a_pause) {
            self.logged = !command;
        }
        self.retell = None;
    }

    /// Counts `why`, which `take` gave at `now`, as not told, since its
    /// notice couldn't be given: at login, a desktop's notices may not
    /// have started yet. It's tried again a minute on, then twice as long
    /// each time it fails again, up to a day.
    pub fn not_told(&mut self, why: &str, now: u64) {
        let wait = match &self.retell {
            Some(retell) if retell.why == why => retell.wait.saturating_mul(2).min(RETELL_AT_MOST),
            _ => RETELL_FIRST,
        };
        self.retell = Some(Retell {
            why: why.to_owned(),
            from: self.taken.clone().unwrap_or_default(),
            due: now.saturating_add(wait),
            wait,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Given, NOT_TAKEN_OPENING, NOT_TAKEN_TOLD_AFTER, PAUSE_OPENINGS, PAUSE_TOLD_AFTER,
        PAUSE_TOLD_AGAIN, RETELL_AT_MOST, RETELL_FIRST, Told,
    };
    use crate::elsewhere::NIX_SAID;
    use crate::follow::tests::{at, refused};
    use crate::follow::{DROPPED_AGAIN, DROPPED_TRIES, FAILED_AGAIN, Follower, wall};
    use crate::follows::Followed;
    use crate::held::{self, By, Held};
    use crate::line::Line;
    use crate::update::{NEEDS_HOLD, NOT_TAKEN, THEN_DOES};
    use std::time::Instant;

    /// A refusal that waits for a hold, as the daemon words one, with
    /// what whoever asked does next.
    fn waits_for_a_hold() -> String {
        format!(
            "{NEEDS_HOLD} nix-daemon.service{}: once the machine's work is held, make \
             /run/update-to-main/held and ask again{}again with the grant, naming the system \
             again",
            THEN_DOES[0], THEN_DOES[1]
        )
    }

    /// Fails where `told`, a notice of `of`, hands its person what a
    /// daemon told its asker to do next: a file to make, an ask to make
    /// again, a command or a line of Nix's.
    fn no_step(told: &str, of: &str) {
        for step in [
            "make ",
            "/run/update-to-main/held",
            "ask again",
            "ask without",
            "`",
            "systemctl",
            "nix ",
        ] {
            assert!(
                !told.contains(step),
                "a notice of {of} handed its person {step:?}: {told}"
            );
        }
    }

    #[test]
    fn a_wait_for_a_hold_is_told_without_the_file_to_make_or_the_ask_to_make_again() {
        let mut f = Follower::default();
        f.asked(
            at("a"),
            &refused(&waits_for_a_hold()),
            "refused",
            None,
            Instant::now(),
        );
        let told = f.to_tell(0).expect("a wait for a hold went untold");
        no_step(&told, "a wait for a hold");
        assert!(
            told.contains("nix-daemon.service") && told.contains("held"),
            "a wait for a hold was told without what switching would change or what it waits \
             for: {told}"
        );
        // One whose backticks don't match is left to the log.
        let mut f = Follower::default();
        let odd = refused(&format!("{NEEDS_HOLD} a`b.service{}", THEN_DOES[0]));
        f.asked(at("a"), &odd, "refused", None, Instant::now());
        let told = f.to_tell(0).expect("a wait for a hold went untold");
        no_step(&told, "a wait for a hold");
        assert!(
            told.contains("held") && told.contains("log"),
            "a wait for a hold left to the log was told without what it waits for or where \
             its why is: {told}"
        );
    }

    #[test]
    fn systems_not_taken_are_told_with_why_the_last_was_refused_not_how_to_ask() {
        for (so, turns, then) in [
            (
                "/nix/store/system-2 isn't in this machine's store yet",
                THEN_DOES[1],
                "again once it's copied here",
            ),
            (
                "/nix/store/system-2 changes what boots, whose check reads main's flake, so \
                 it's built here",
                THEN_DOES[1],
                "without a system",
            ),
            (
                "checking the built system is signed by a key this machine trusts failed (exit \
                 status: 1)",
                NIX_SAID,
                "Try 'nix --help' for more information.",
            ),
        ] {
            let not_taken = refused(&format!("{NOT_TAKEN}{so}{turns}{then}"));
            let mut f = Follower::default();
            answered_at(&mut f, "a", &not_taken, 1_000);
            let told = answered_at(&mut f, "a", &not_taken, 1_000 + NOT_TAKEN_TOLD_AFTER)
                .expect("systems not taken for an hour went untold");
            no_step(&told, "systems not taken");
            assert!(
                told.contains(so),
                "systems not taken were told without why the last was refused: {told}"
            );
        }
        // A command a refusal names is left out, and a refusal that opens
        // with one is left to the log.
        for (why, says) in [
            (
                "the health check `systemctl is-system-running` ended 1",
                "the health check ended 1",
            ),
            ("`nix store verify` ended 1", "log"),
        ] {
            let not_taken = refused(&format!("{NOT_TAKEN}{why}"));
            let mut f = Follower::default();
            answered_at(&mut f, "a", &not_taken, 1_000);
            let told = answered_at(&mut f, "a", &not_taken, 1_000 + NOT_TAKEN_TOLD_AFTER)
                .expect("systems not taken for an hour went untold");
            no_step(&told, "systems not taken");
            assert!(
                told.contains(says),
                "systems not taken, refused as {why:?}, were told without {says:?}: {told}"
            );
        }
    }

    #[test]
    fn a_failure_whose_why_names_a_command_is_told_without_it() {
        // As the daemon words a health check that failed, with how going
        // back went, which is what a person most needs of it.
        for back in [
            "; the machine went back to what it ran",
            "; going back failed too: switching failed (exit status: 1)",
            "; there was no system to go back to",
        ] {
            let mut f = Follower::default();
            let broke = failed(
                &format!(
                    "the health check `systemctl is-system-running` failed (exit status: 1){back}"
                ),
                "degraded",
            );
            f.asked(at("a"), &broke, "", None, Instant::now());
            let told = f.to_tell(0).expect("a failure went untold");
            no_step(&told, "a failure");
            assert!(
                told.contains("the health check failed (exit status: 1)") && told.contains(back),
                "a health check that failed was told without what failed or how going back \
                 went: {told}"
            );
        }
        // A check that couldn't start names it before a colon.
        let mut f = Follower::default();
        let broke = failed(
            "the health check `/nix/store/x/bin/whole`: No such file or directory (os error 2)",
            "",
        );
        f.asked(at("a"), &broke, "", None, Instant::now());
        assert_eq!(
            f.to_tell(0).as_deref(),
            Some("the health check: No such file or directory (os error 2)"),
            "a check that couldn't start was told with its command or the gap it left"
        );
        // One that opens with a command is left to the log.
        let mut f = Follower::default();
        let broke = failed("`systemctl is-system-running` ended 1", "degraded");
        f.asked(at("a"), &broke, "", None, Instant::now());
        let told = f.to_tell(0).expect("a failure went untold");
        no_step(&told, "a failure");
        assert!(
            told.contains("log"),
            "a failure whose why opens with a command was told without where its why is: {told}"
        );
    }

    #[test]
    fn a_follower_started_again_knows_the_pause_the_last_one_told() {
        let day = PAUSE_TOLD_AFTER;
        let paused = paused_at(1_000);
        let first = 1_000 + day;
        let dir = tempfile::tempdir().unwrap();
        let runs = dir.path().join("follower-runs.json");
        let mut f = Follower::default().keeping_told(Some(&runs));
        f.answered(at("a"), &paused, "", None, Instant::now(), first);
        f.tell(first, |_| Given::ByCommand);
        // A switch someone asked for starts the follower again.
        let mut f = Follower::default().keeping_told(Some(&runs));
        f.saw_switched_at(first + day);
        assert_eq!(
            answered(&mut f, &paused, first + day * 2),
            None,
            "a follower started again told a pause the last one told, a day after the switch \
             that started it"
        );
        assert!(
            answered(&mut f, &paused, first + PAUSE_TOLD_AGAIN).is_some(),
            "a pause went untold a week after the follower before this one told it"
        );
        // An unreadable held file isn't told again at each start.
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let mut f = Follower::default();
        f.answered(at("a"), &unparsed, "", None, Instant::now(), 5_000);
        assert_eq!(
            f.told_kept(),
            None,
            "a pause was kept as told before its notice was tried"
        );
        f.tell(5_000, |_| Given::ByCommand);
        let mut f = Follower::default().having_told(f.told_kept());
        assert_eq!(
            answered(&mut f, &unparsed, 5_060),
            None,
            "an unreadable held file was told again by a follower started again"
        );
        // One the log alone took, with no command to give it, is owed by
        // the next follower, though a command is set by then.
        let logged = dir.path().join("logged/follower-runs.json");
        let mut f = Follower::default().keeping_told(Some(&logged));
        f.answered(at("a"), &paused, "", None, Instant::now(), first);
        f.tell(first, |_| Given::ToLog);
        f.tell(first + 60, |_| Given::ByCommand);
        let mut f = Follower::default().keeping_told(Some(&logged));
        assert!(
            answered(&mut f, &paused, first + 120).is_some(),
            "a pause only the log took was kept as told"
        );
        // One kept as told in time the clock says is yet to come holds nothing off.
        let ahead = Told {
            pause: By {
                uid: 1000,
                at: 1_000,
            },
            at: first + day * 30,
        };
        let mut f = Follower::default().having_told(Some(ahead));
        assert!(
            answered(&mut f, &paused, first).is_some(),
            "a pause went untold by one kept as told in time yet to come"
        );
        // A notice that couldn't be given is still owed by the next one.
        let mut f = Follower::default();
        f.answered(at("a"), &paused, "", None, Instant::now(), first);
        f.tell(first, |_| Given::Not);
        assert_eq!(
            f.told_kept(),
            None,
            "a pause whose notice couldn't be given was kept as told"
        );
        // And a pause since ended isn't kept as told.
        let mut f = Follower::default();
        f.answered(at("a"), &unparsed, "", None, Instant::now(), 5_000);
        f.tell(5_000, |_| Given::ByCommand);
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        f.answered(at("a"), &through, "", None, Instant::now(), 5_060);
        assert_eq!(
            f.told_kept(),
            None,
            "a pause was kept as told after an update the follower asked for went through"
        );
    }

    #[test]
    fn a_pause_told_is_forgotten_once_an_ask_shows_it_ended() {
        let paused = paused_at(1_000);
        let first = 1_000 + PAUSE_TOLD_AFTER;
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let told = || {
            let mut f = Follower::default();
            f.answered(at("a"), &unparsed, "", None, Instant::now(), 5_000);
            f.tell(5_000, |_| Given::ByCommand);
            f
        };
        // An unreadable held file comes back as the same pause, so it's
        // forgotten once an ask is refused for another pause, for a hold
        // or for the system itself, which the daemon judges past a pause:
        // its holds are gone again, which is told at once.
        for between in [paused.clone(), refused(&waits_for_a_hold()), not_taken("a")] {
            let mut f = told();
            f.answered(at("a"), &between, "", None, Instant::now(), 5_120);
            assert_eq!(
                f.told_kept(),
                None,
                "an unreadable held file stayed kept as told past {between:?}"
            );
            f.tell(5_120, |_| Given::ByCommand);
            assert!(
                answered(&mut f, &unparsed, 5_180).is_some(),
                "a held file unreadable again went untold past {between:?}"
            );
        }
        // An ask nobody answered, or one refused for being busy, says
        // nothing of the file, so it's told no sooner.
        for between in [
            refused("/run/update-to-main: connection refused"),
            refused("a call is on"),
        ] {
            let mut f = told();
            assert_eq!(
                answered(&mut f, &between, 5_120),
                None,
                "an ask that judged nothing raised a notice"
            );
            assert_eq!(
                answered(&mut f, &unparsed, 5_180),
                None,
                "an unreadable held file was told again past {between:?}"
            );
        }
        // A pause someone asked for stays told through all but another
        // pause's refusal.
        let mut f = Follower::default();
        f.answered(at("a"), &paused, "", None, Instant::now(), first);
        f.tell(first, |_| Given::ByCommand);
        answered(&mut f, &not_taken("a"), first + 60);
        assert!(
            f.told_kept().is_some(),
            "a pause someone asked for was forgotten at an ask that named no other"
        );
    }

    /// A refusal of a system built elsewhere for the system itself, as the
    /// daemon opens one, naming `system`.
    fn not_taken(system: &str) -> Line {
        refused(&format!(
            "{NOT_TAKEN}checking the built system is signed by a key this machine trusts \
             failed{NIX_SAID}error: path '/nix/store/{system}' is untrusted"
        ))
    }

    /// Asks at `heads`, ending as `line`, `wall` seconds since 1970.
    fn answered_at(f: &mut Follower, heads: &str, line: &Line, wall: u64) -> Option<String> {
        f.answered(at(heads), line, "", None, Instant::now(), wall);
        f.to_tell(wall)
    }

    #[test]
    fn systems_not_taken_for_an_hour_are_told_across_new_heads_and_busy_asks() {
        let busy = refused("a call is on");
        let mut f = Follower::default();
        let start = 1_000;
        let mut told = Vec::new();
        for (minutes, heads, line) in [
            (0, "a", not_taken("a")),
            (20, "b", not_taken("b")),
            (40, "b", busy.clone()),
            (59, "c", not_taken("c")),
            (60, "c", busy.clone()),
            (61, "d", not_taken("d")),
            (70, "d", not_taken("d")),
        ] {
            if let Some(why) = answered_at(&mut f, heads, &line, start + minutes * 60) {
                told.push((minutes, why));
            }
        }
        let [(61, why)] = told.as_slice() else {
            panic!("systems not taken weren't told once, at 61 minutes: {told:?}")
        };
        assert!(
            why.starts_with(&format!("{NOT_TAKEN_OPENING} 61 minutes, refused 4 times"))
                && why.contains("an update asked for at this machine builds main here")
                && why.ends_with(
                    "The last refusal: checking the built system is signed by a key \
                     this machine trusts failed"
                ),
            "systems not taken were told without how long, how often, the way out or why: {why}"
        );
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        answered_at(&mut f, "d", &through, start + 80 * 60);
        let after = start + 80 * 60;
        assert_eq!(
            answered_at(&mut f, "e", &not_taken("e"), after),
            None,
            "a system refused after one went through was told at once"
        );
        assert!(
            answered_at(&mut f, "e", &not_taken("e"), after + NOT_TAKEN_TOLD_AFTER).is_some(),
            "an update that went through didn't start the hour again"
        );
        let mut calls = Follower::default();
        for minutes in [0, 61, 120] {
            assert_eq!(
                answered_at(&mut calls, "a", &busy, start + minutes * 60),
                None,
                "a busy refusal was told at {minutes} minutes"
            );
        }
    }

    #[test]
    fn a_notice_of_systems_not_taken_that_failed_stands_until_one_is() {
        let start = 1_000;
        let at_hour = start + NOT_TAKEN_TOLD_AFTER;
        let mut f = Follower::default();
        answered_at(&mut f, "a", &not_taken("a"), start);
        let why = answered_at(&mut f, "a", &not_taken("a"), at_hour)
            .expect("systems not taken for an hour went untold");
        f.not_told(&why, at_hour);
        // Asked, with nothing taken to tell between, so only the retry
        // can give the notice after.
        for (minutes, heads, line) in [
            (5, "a", not_taken("a")),
            (6, "b", refused("a call is on")),
            (10, "b", not_taken("b")),
        ] {
            let wall = at_hour + minutes * 60;
            f.answered(at(heads), &line, "", None, Instant::now(), wall);
        }
        assert_eq!(
            f.to_tell(at_hour + 11 * 60).as_deref(),
            Some(why.as_str()),
            "a notice of systems not taken that failed was dropped by a later refusal"
        );
        f.not_told(&why, at_hour + RETELL_AT_MOST);
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        answered_at(&mut f, "b", &through, at_hour + RETELL_AT_MOST + 1);
        assert_eq!(
            f.to_tell(at_hour + RETELL_AT_MOST * 4),
            None,
            "a notice of systems not taken was tried again after one was taken"
        );
    }

    #[test]
    fn a_notice_of_systems_not_taken_dropped_for_another_is_raised_again() {
        let start = 1_000;
        let at_hour = start + NOT_TAKEN_TOLD_AFTER;
        let mut f = Follower::default();
        answered_at(&mut f, "a", &not_taken("a"), start);
        let why = answered_at(&mut f, "a", &not_taken("a"), at_hour)
            .expect("systems not taken for an hour went untold");
        f.not_told(&why, at_hour);
        // Main can't be fetched at new heads before the retry is due, and
        // that notice is given in its place.
        let unfetched = Line::Failed {
            commit: None,
            why: "fetching main failed".to_owned(),
            lines: Vec::new(),
        };
        let failure = answered_at(&mut f, "b", &unfetched, at_hour + 30);
        assert_eq!(
            failure.as_deref(),
            Some("fetching main failed"),
            "a failure at new heads wasn't told"
        );
        f.told();
        let again = answered_at(&mut f, "c", &not_taken("c"), at_hour + 10 * 60);
        assert!(
            again.is_some_and(|said| said.starts_with(NOT_TAKEN_OPENING)),
            "a notice of systems not taken that another stood in for was never raised again"
        );
    }

    #[test]
    fn an_update_a_person_asked_for_starts_the_hour_again() {
        let start = 1_000;
        let at_hour = start + NOT_TAKEN_TOLD_AFTER;
        let mut f = seen_running();
        answered_at(&mut f, "a", &not_taken("a"), start);
        assert!(
            answered_at(&mut f, "a", &not_taken("a"), at_hour).is_some(),
            "systems not taken for an hour went untold"
        );
        f.told();
        // The person builds main here, as the notice says.
        a_persons_update(&mut f);
        let after = at_hour + 60;
        assert_eq!(
            answered_at(&mut f, "c", &not_taken("c"), after),
            None,
            "a system refused after a person's update was told at once"
        );
        assert!(
            answered_at(&mut f, "c", &not_taken("c"), after + NOT_TAKEN_TOLD_AFTER).is_some(),
            "a person's update that went through left the run told, so it was never told again"
        );
    }

    /// A follower that has read the machine's last ending, unchanged at
    /// `a`, so the next one it reads is someone else's.
    fn seen_running() -> Follower {
        let mut f = Follower::default();
        let before = Line::Unchanged {
            commit: "a".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        f.saw_ended(&at("a"), &format!("{}\n", before.json()));
        f
    }

    /// Shows `f` an update a person asked for that ended done at `b`.
    fn a_persons_update(f: &mut Follower) {
        let theirs = Line::Done {
            commit: "b".to_owned(),
            applied: crate::line::Applied::Now,
            restart: None,
            restarted: Vec::new(),
            boots: None,
            followed: Followed::new(),
        };
        f.saw_ended(&at("b"), &format!("{}\n", theirs.json()));
    }

    /// A refusal of a pause asked by uid 1000 at `at`, in the daemon's own
    /// words.
    fn paused_at(at: u64) -> Line {
        let mut held = Held::default();
        held::changed(&mut held, "pause", 1000, at);
        refused(&held::said_of(&held))
    }

    /// Asks at heads `a`, ending as `line`, `wall` seconds since 1970.
    fn answered(f: &mut Follower, line: &Line, wall: u64) -> Option<String> {
        f.answered(at("a"), line, "", None, Instant::now(), wall);
        f.to_tell(wall)
    }

    #[test]
    fn a_pause_is_told_once_it_is_a_day_old() {
        let mut f = Follower::default();
        let paused = paused_at(1_000);
        assert_eq!(
            answered(&mut f, &paused, 1_000 + PAUSE_TOLD_AFTER - 1),
            None,
            "a pause under a day old was told"
        );
        let told = answered(&mut f, &paused, 1_000 + PAUSE_TOLD_AFTER)
            .expect("a pause a day old went untold");
        assert!(
            told.contains("for 1 day,") && told.contains("uid 1000"),
            "a pause was told without how long or who: {told}"
        );
        assert!(
            told.contains("once they're resumed"),
            "a pause was told without what ends it: {told}"
        );
        assert!(
            !told.contains("last changed"),
            "a pause was told with a last switch nothing read: {told}"
        );
    }

    #[test]
    fn a_pause_is_told_only_a_day_after_the_machine_last_switched() {
        let day = PAUSE_TOLD_AFTER;
        let paused = paused_at(1_000);
        // A switch someone asked for runs through the pause and starts the
        // follower again, knowing nothing it told.
        let switched = 1_000 + day * 3;
        let mut f = Follower::default();
        f.saw_switched_at(switched);
        for after in [60, day - 1] {
            assert_eq!(
                answered(&mut f, &paused, switched + after),
                None,
                "a pause three days old was told {after} s after the machine switched"
            );
        }
        let told = answered(&mut f, &paused, switched + day)
            .expect("a pause went untold a day after the machine last switched");
        assert!(
            told.contains("for 4 days,") && told.contains("last changed 1 day ago"),
            "a pause was told without how long it stood or how long ago the machine switched: \
             {told}"
        );
        // A switch from before the pause leaves the pause's own age to count.
        let paused = paused_at(day * 5);
        let mut f = Follower::default();
        f.saw_switched_at(day * 3);
        assert_eq!(
            answered(&mut f, &paused, day * 6 - 1),
            None,
            "a pause under a day old was told by the age of a switch before it"
        );
        assert!(
            answered(&mut f, &paused, day * 6)
                .is_some_and(|told| told.contains("last changed 3 days ago")),
            "a pause a day old went untold, or without its switch, after a switch before it"
        );
    }

    #[test]
    fn a_switch_the_clock_says_is_yet_to_come_keeps_no_pause_untold() {
        let day = PAUSE_TOLD_AFTER;
        let paused = paused_at(1_000);
        // A profile stamped while the clock ran ahead.
        let mut f = Follower::default();
        f.saw_switched_at(1_000 + day * 9);
        let told = answered(&mut f, &paused, 1_000 + day)
            .expect("a pause a day old went untold by a switch the clock says is yet to come");
        assert!(
            !told.contains("last changed"),
            "a pause was told with a switch the clock says is yet to come: {told}"
        );
        // The next switch takes its place, though its time is before it.
        let mut f = Follower::default();
        f.saw_switched_at(1_000 + day * 9);
        f.saw_switched_at(1_000 + day * 3);
        assert_eq!(
            answered(&mut f, &paused, 1_000 + day * 3 + 60),
            None,
            "a pause was told a minute after a switch, by one before it stamped ahead of it"
        );
    }

    #[test]
    fn an_unreadable_held_file_is_told_whatever_switched() {
        // Its holds are gone, and nobody asked for it.
        let mut f = Follower::default();
        f.saw_switched_at(1_800_000_000);
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let now = 1_800_000_060;
        let told = answered(&mut f, &unparsed, now)
            .expect("a held file that won't parse went untold a minute after the machine switched");
        // And its notice still to give stands through the next switch.
        f.not_told(&told, now);
        f.saw_switched_at(now + 30);
        assert_eq!(
            f.to_tell(now + RETELL_FIRST),
            Some(told),
            "an unreadable held file's notice still to give was dropped by a switch"
        );
    }

    #[test]
    fn a_follower_started_again_reads_the_last_switch_from_the_profile() {
        let dir = tempfile::tempdir().unwrap();
        let profile = dir.path().join("system");
        let now = wall();
        let paused = paused_at(now - PAUSE_TOLD_AFTER * 3);
        let mut f = Follower::default();
        f.saw_profile(&profile, Instant::now());
        assert!(
            answered(&mut f, &paused, now).is_some(),
            "a pause three days old went untold where no profile says the machine switched"
        );
        std::os::unix::fs::symlink("system-1-link", &profile).unwrap();
        let mut f = Follower::default();
        f.saw_profile(&profile, Instant::now());
        assert_eq!(
            answered(&mut f, &paused, now),
            None,
            "a follower started again told a pause moments after the switch its profile names"
        );
    }

    #[test]
    fn the_followers_own_words_hand_its_person_no_command_to_type() {
        let mut f = Follower::default();
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let pause = answered(&mut f, &paused_at(1_000), 1_000 + PAUSE_TOLD_AFTER);
        let unread = answered(&mut f, &unparsed, 1_800_000_000);
        let mut f = Follower::default();
        answered_at(&mut f, "a", &not_taken("a"), 1_000);
        let untaken = answered_at(&mut f, "a", &not_taken("a"), 1_000 + NOT_TAKEN_TOLD_AFTER);
        for told in [pause, unread, untaken] {
            let told = told.expect("a notice went untold");
            assert!(
                !told.contains('`') && !told.contains("update-to-main "),
                "a notice handed its person a command to type: {told}"
            );
        }
        // A Mac's notice says its own words for each, and names only the
        // follower's log, whose name no space follows.
        let mac = include_str!("../tells-on-a-mac.sh");
        for said in mac.lines().filter(|line| !line.starts_with('#')) {
            assert!(
                !said.contains("update-to-main "),
                "a Mac's notice handed its person a command to type: {said}"
            );
        }
    }

    #[test]
    fn a_pause_that_stands_is_told_again_each_week() {
        let mut f = Follower::default();
        let paused = paused_at(1_000);
        let first = 1_000 + PAUSE_TOLD_AFTER * 2;
        let told = answered(&mut f, &paused, first).expect("a pause two days old went untold");
        assert!(
            told.contains("2 days"),
            "a pause's days were miscounted: {told}"
        );
        assert_eq!(
            answered(&mut f, &paused, first + PAUSE_TOLD_AGAIN - 1),
            None,
            "the same pause was told again within a week of its notice"
        );
        let told = answered(&mut f, &paused, first + PAUSE_TOLD_AGAIN)
            .expect("a pause wasn't told again a week after its notice");
        assert!(
            told.contains("9 days"),
            "a pause's days were miscounted: {told}"
        );
        assert_eq!(
            answered(&mut f, &paused, first + PAUSE_TOLD_AGAIN + 60),
            None,
            "the same pause was told again a minute on"
        );
    }

    #[test]
    fn a_pause_told_stays_told_across_a_persons_update() {
        let mut f = seen_running();
        let paused = paused_at(1_000);
        let first = 1_000 + PAUSE_TOLD_AFTER * 2;
        answered(&mut f, &paused, first).expect("a pause two days old went untold");
        f.told();
        // A person's ask runs through the pause, which stands after it.
        a_persons_update(&mut f);
        f.saw_switched_at(first + 60);
        assert_eq!(
            answered(&mut f, &paused, first + 20 * 60),
            None,
            "a pause told was told again after a person's update ran through it"
        );
        assert_eq!(
            answered(&mut f, &paused, first + 60 + PAUSE_TOLD_AFTER),
            None,
            "a pause told was told again a day after a person's update, inside its week"
        );
        assert!(
            answered(&mut f, &paused, first + PAUSE_TOLD_AGAIN).is_some(),
            "a pause that stood wasn't told again a week after its notice"
        );
    }

    #[test]
    fn a_held_file_that_wont_parse_again_after_an_update_is_told_afresh() {
        let mut f = Follower::default();
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let day = PAUSE_TOLD_AFTER;
        assert!(
            answered(&mut f, &unparsed, 1_800_000_000).is_some(),
            "a held file that won't parse went untold"
        );
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        answered(&mut f, &through, 1_800_000_000 + day);
        assert!(
            answered(&mut f, &unparsed, 1_800_000_000 + day * 2).is_some(),
            "a held file that broke again after an update went through wasn't told"
        );
    }

    #[test]
    fn a_wait_for_a_hold_whose_notice_failed_is_told_again_with_no_ask() {
        let mut f = Follower::default();
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
        let told = f.to_tell(1_000).expect("a wait for a person went untold");
        f.not_told(&told, 1_000);
        assert_eq!(
            f.to_tell(1_000 + RETELL_FIRST - 1),
            None,
            "a notice that couldn't be given was tried again within a minute"
        );
        assert_eq!(
            f.to_tell(1_000 + RETELL_FIRST),
            Some(told),
            "a wait for a hold whose notice failed was never told, since nothing asks again"
        );
    }

    #[test]
    fn a_notice_still_to_give_is_dropped_by_a_persons_update_unless_a_pauses() {
        // Systems not taken: the person built main here, as it says.
        let at_hour = 1_000 + NOT_TAKEN_TOLD_AFTER;
        let mut f = seen_running();
        answered_at(&mut f, "a", &not_taken("a"), 1_000);
        let why = answered_at(&mut f, "a", &not_taken("a"), at_hour)
            .expect("systems not taken for an hour went untold");
        f.not_told(&why, at_hour);
        a_persons_update(&mut f);
        assert_eq!(
            f.to_tell(at_hour + RETELL_AT_MOST),
            None,
            "a notice of systems not taken was tried again after a person's update"
        );
        // A wait for a hold: the person asked with the grant.
        let mut f = seen_running();
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
        let told = f.to_tell(1_000).expect("a wait for a person went untold");
        f.not_told(&told, 1_000);
        a_persons_update(&mut f);
        assert_eq!(
            f.to_tell(1_000 + RETELL_AT_MOST),
            None,
            "a wait for a hold was tried again after a person's update made the switch"
        );
        // A pause still stands after a person's ask ran through it, and
        // the profile read again each time round names no new switch.
        let mut f = seen_running();
        f.saw_switched_at(500);
        let now = 1_000 + PAUSE_TOLD_AFTER;
        let paused = paused_at(1_000);
        let told = answered(&mut f, &paused, now).expect("a pause a day old went untold");
        f.not_told(&told, now);
        a_persons_update(&mut f);
        f.saw_switched_at(500);
        assert_eq!(
            f.to_tell(now + RETELL_FIRST),
            Some(told.clone()),
            "a pause's notice still to give was dropped by a person's update, or by a switch \
             already counted"
        );
        // But the machine falls behind no longer once it switched, by a
        // person's update or a rollback, so the notice waits a day of none.
        f.not_told(&told, now + RETELL_FIRST);
        f.saw_switched_at(now + 90);
        assert_eq!(
            f.to_tell(now + RETELL_AT_MOST),
            None,
            "a pause's notice still to give was given after the machine switched"
        );
        assert_eq!(
            answered(&mut f, &paused, now + 90 + PAUSE_TOLD_AFTER - 1),
            None,
            "a pause was told inside a day of the machine's last switch"
        );
        assert!(
            answered(&mut f, &paused, now + 90 + PAUSE_TOLD_AFTER).is_some(),
            "a pause's notice a switch dropped ungiven was never raised again"
        );
        // One raised and not yet tried goes the same way.
        let mut f = Follower::default();
        f.answered(at("a"), &paused, "", None, Instant::now(), now);
        f.saw_switched_at(now + 30);
        assert_eq!(
            f.to_tell(now + 30),
            None,
            "a pause's notice raised and not yet tried was given after the machine switched"
        );
    }

    #[test]
    fn a_notice_that_keeps_failing_waits_twice_as_long_each_time_up_to_a_day() {
        let mut f = Follower::default();
        let paused = paused_at(1_000);
        let mut now = 1_000 + PAUSE_TOLD_AFTER;
        let why = answered(&mut f, &paused, now).expect("a pause a day old went untold");
        let mut wait = RETELL_FIRST;
        for _ in 0..20 {
            f.not_told(&why, now);
            assert_eq!(
                f.to_tell(now + wait - 1),
                None,
                "a failing notice was tried again before {wait} s"
            );
            assert_eq!(
                f.to_tell(now + wait).as_ref(),
                Some(&why),
                "a failing notice wasn't tried again after {wait} s"
            );
            now += wait;
            wait = (wait * 2).min(RETELL_AT_MOST);
        }
        assert_eq!(wait, RETELL_AT_MOST, "the wait never reached its day");
        f.told();
        assert_eq!(
            f.to_tell(now + RETELL_AT_MOST * 9),
            None,
            "a notice given was tried again"
        );
    }

    #[test]
    fn a_notice_to_try_again_is_dropped_once_it_no_longer_stands() {
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        let busy = refused("a call is on");
        for (after, ending) in [("went through", &through), ("was refused as busy", &busy)] {
            let mut f = Follower::default();
            f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
            let told = f.to_tell(1_000).expect("a wait for a person went untold");
            f.not_told(&told, 1_000);
            f.asked(at("a"), ending, "", None, Instant::now());
            assert_eq!(
                f.to_tell(1_000 + RETELL_AT_MOST),
                None,
                "a wait for a hold was told again after an ask {after}"
            );
        }
        let mut f = Follower::default();
        f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
        let told = f.to_tell(1_000).expect("a wait for a person went untold");
        f.not_told(&told, 1_000);
        f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
        f.to_tell(1_000);
        assert_eq!(
            f.to_tell(1_000 + RETELL_AT_MOST),
            None,
            "the same wait, told afresh, was kept to try again too"
        );
    }

    #[test]
    fn a_pause_notice_that_failed_is_told_while_the_pause_stands() {
        let mut held = Held::default();
        held::changed(&mut held, "pause", 1000, 1_000);
        let paused = refused(&held::said_of(&held));
        held::changed(&mut held, &format!("hold {}", "a".repeat(40)), 1000, 2_000);
        let holding = refused(&held::said_of(&held));
        let now = 1_000 + PAUSE_TOLD_AFTER;
        for (after, ending) in [
            ("the same pause", &paused),
            ("the pause and a hold", &holding),
        ] {
            let mut f = Follower::default();
            let why = answered(&mut f, &paused, now).expect("a pause a day old went untold");
            f.not_told(&why, now);
            assert_eq!(
                answered(&mut f, ending, now + 1),
                None,
                "a pause notice that failed was tried again at once after a refusal of {after}"
            );
            assert_eq!(
                f.to_tell(now + RETELL_FIRST),
                Some(why),
                "a pause notice that failed was dropped by a refusal of {after}"
            );
        }
        let mut f = Follower::default();
        let why = answered(&mut f, &paused, now).expect("a pause a day old went untold");
        f.not_told(&why, now);
        answered(
            &mut f,
            &refused("/run/update-to-main: connection refused"),
            now + 1,
        );
        assert_eq!(
            answered(&mut f, &paused, now + 2),
            Some(why),
            "a pause notice that failed went untold for a week after an ask nobody answered"
        );
    }

    #[test]
    fn what_is_told_is_counted_by_whether_its_notice_was_given() {
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        let mut f = Follower::default();
        f.asked(at("a"), &refused(&why), "refused", None, Instant::now());
        let mut given = Vec::new();
        f.tell(1_000, |told| {
            given.push(told.to_owned());
            Given::Not
        });
        f.tell(1_000 + RETELL_FIRST, |told| {
            given.push(told.to_owned());
            Given::ByCommand
        });
        f.tell(1_000 + RETELL_AT_MOST * 9, |told| {
            given.push(told.to_owned());
            Given::ByCommand
        });
        assert!(
            given.len() == 2 && given[0] == given[1],
            "a notice that failed wasn't tried again, or one given was given again: {given:?}"
        );
    }

    #[test]
    fn every_pause_notice_opens_as_a_macs_notice_knows() {
        let mac = include_str!("../tells-on-a-mac.sh");
        for opening in PAUSE_OPENINGS {
            assert!(
                mac.contains(&format!("\"{opening}\"*")),
                "tells-on-a-mac.sh doesn't match pause notices opening {opening:?}"
            );
        }
        assert!(
            mac.contains(&format!("\"{NOT_TAKEN_OPENING}\"*")),
            "tells-on-a-mac.sh doesn't match notices of systems not taken"
        );
        // The log's refusal of an unreadable held file names only how to
        // resume, the step to do last, so its notice sends nobody there.
        let unreadable = mac.split(PAUSE_OPENINGS[1]).nth(1).unwrap_or_default();
        let unreadable = unreadable.split(";;").next().unwrap_or_default();
        assert!(
            unreadable.contains("body=") && !unreadable.contains(".log"),
            "a Mac's notice of an unreadable held file points at the log: {unreadable}"
        );
        let mut f = Follower::default();
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let told = [
            answered(&mut f, &paused_at(1_000), 1_000 + PAUSE_TOLD_AFTER),
            answered(&mut f, &unparsed, 1_800_000_000),
        ];
        for told in told {
            let told = told.expect("a pause went untold");
            assert!(
                PAUSE_OPENINGS.iter().any(|o| told.starts_with(o)),
                "a pause notice opens as no Mac's notice knows: {told}"
            );
        }
    }

    #[test]
    fn a_held_file_that_wont_parse_is_told_at_once_without_an_age() {
        let mut f = Follower::default();
        let unparsed = refused(&held::said_of(&held::parsed(Some("{"))));
        let told = answered(&mut f, &unparsed, 1_800_000_000)
            .expect("a pause from a held file that won't parse went untold");
        assert!(
            told.contains("couldn't be read") && !told.contains("day") && !told.contains("uid"),
            "a held file that won't parse was told as an old pause: {told}"
        );
        assert!(
            told.contains("no longer held"),
            "no word of the holds it lost: {told}"
        );
        let hold = told.find("hold any again").expect("no word to hold again");
        let resume = told.find("resumed").expect("no word of what ends it");
        assert!(
            hold < resume,
            "resuming was told before holding again, dropping the last guard first: {told}"
        );
        assert_eq!(
            answered(&mut f, &unparsed, 1_800_000_000 + PAUSE_TOLD_AGAIN - 1),
            None,
            "a held file that won't parse was told again within the week"
        );
        assert!(
            answered(&mut f, &unparsed, 1_800_000_000 + PAUSE_TOLD_AGAIN).is_some(),
            "a held file that won't parse wasn't told again a week on"
        );
    }

    #[test]
    fn a_new_pause_is_told_again_and_a_busy_refusal_never() {
        let mut f = Follower::default();
        let day = PAUSE_TOLD_AFTER;
        assert!(
            answered(&mut f, &paused_at(1), day * 2).is_some(),
            "a pause two days old went untold"
        );
        assert!(
            answered(&mut f, &paused_at(day * 3), day * 5).is_some(),
            "a pause newer than the one told went untold"
        );
        assert_eq!(
            answered(&mut f, &refused("a call is on"), day * 9),
            None,
            "a busy refusal was told as a pause"
        );
    }

    fn failed(why: &str, line: &str) -> Line {
        Line::Failed {
            commit: None,
            why: why.to_owned(),
            lines: vec![line.to_owned()],
        }
    }

    #[test]
    fn a_failed_update_is_told_once_until_its_heads_move() {
        let mut f = Follower::default();
        let t = Instant::now();
        let broke = failed("it didn't evaluate", "error: undefined variable");
        f.asked(at("a"), &broke, "", None, t);
        assert_eq!(
            f.to_tell(0),
            Some("it didn't evaluate".to_owned()),
            "a failure went untold"
        );
        assert_eq!(f.to_tell(0), None, "what was told was told again");
        f.asked(at("a"), &broke, "", None, t + FAILED_AGAIN);
        assert_eq!(
            f.to_tell(0),
            None,
            "the same heads failing again were told again"
        );
        f.asked(at("b"), &broke, "", None, t + FAILED_AGAIN);
        assert!(f.to_tell(0).is_some(), "new heads failing went untold");
    }

    #[test]
    fn heads_that_fail_after_an_update_went_through_are_told_again() {
        let mut f = Follower::default();
        let t = Instant::now();
        let broke = failed("it didn't evaluate", "error: undefined variable");
        f.asked(at("a"), &broke, "", None, t);
        f.to_tell(0);
        let through = Line::Unchanged {
            commit: "c".to_owned(),
            followed: Followed::new(),
            boots: None,
        };
        f.not_told("it didn't evaluate", 0);
        f.asked(at("a"), &through, "", None, t + FAILED_AGAIN);
        assert_eq!(f.to_tell(0), None, "an update that went through was told");
        assert_eq!(
            f.to_tell(RETELL_AT_MOST),
            None,
            "a failure whose notice failed was told again after an update went through"
        );
        f.asked(at("a"), &broke, "", None, t + FAILED_AGAIN * 2);
        assert!(
            f.to_tell(0).is_some(),
            "a failure after one that went through went untold"
        );
    }

    #[test]
    fn lost_builders_are_told_only_once_asking_again_soon_gives_up() {
        let mut f = Follower::default();
        let mut t = Instant::now();
        let lost = failed(
            "building the system on the machine's builders failed (exit status: 1)",
            "error: Nix daemon disconnected unexpectedly (maybe it crashed?)",
        );
        for _ in 0..DROPPED_TRIES {
            f.asked(at("a"), &lost, "", None, t);
            assert_eq!(f.to_tell(0), None, "a build asked for again soon was told");
            t += DROPPED_AGAIN;
        }
        f.asked(at("a"), &lost, "", None, t);
        assert!(
            f.to_tell(0).is_some(),
            "builders lost past its tries went untold"
        );
    }

    #[test]
    fn a_busy_machine_is_never_told_and_one_waiting_for_a_person_is() {
        let mut f = Follower::default();
        let t = Instant::now();
        f.asked(at("a"), &refused("a call is on"), "", None, t);
        assert_eq!(
            f.to_tell(0),
            None,
            "a refusal that passes by itself was told"
        );
        let why = format!("{NEEDS_HOLD} nix-daemon.service, which waits for a hold");
        f.asked(at("a"), &refused(&why), "refused", None, t);
        assert!(f.to_tell(0).is_some(), "a wait for a person went untold");
    }
}
