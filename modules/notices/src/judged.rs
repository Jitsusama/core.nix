//! What's judged of a notice as it arrives: how far it reaches, by the
//! level its sender is kept to (`jitsusama.quickshell.notices.senders`),
//! whether Quiet holds it back, and whether it waits to be seen. The
//! levels are Levels.js's, and the senders that only answer what Joel
//! just did are those Notices.qml never counts as missed, read from
//! senders.json beside this crate. A chat program judged by who Joel is
//! in it (`addressed`) sounds only for what's to him, keeps a reply in
//! a thread he follows as it keeps one to him but without the sound, and
//! counts the rest without a card ([`crate::addressed`]). The machine may
//! keep every sender to a level too (`jitsusama.quickshell.notices.reach`),
//! as it does where no notice is drawn over Joel's windows: what a notice
//! sounds is then what it would have sounded were its card shown, so
//! taking the card away takes no bell with it. Each is judged one of
//! Joel's four kinds too, which For You's menus place it by: what it is,
//! whatever of it was shown or sounded; a meeting's by what its notice
//! says of the meeting, and one telling that the people in it are
//! waiting on him knocks as a message to him does. Long because nearly two thirds
//! of it is its cases, a row for each sender, urgency and standing a
//! notice is judged by, beside the one judging they hold to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;
use serde_json::Value;

use crate::addressed::{self, Addressed, Asked, To};
use crate::notice::{Kind, Notice, Urgency};

/// From the least reach to the most: kept in the history alone, counted
/// as waiting but never shown, shown as a card, or shown as a card that
/// stays until it's answered.
const LEVELS: [&str; 4] = ["history", "count", "card", "urgent"];

/// The entry of the levels home.nix writes that is no sender's: the most
/// any notice reaches, whoever sent it.
const EVERY: &str = "*";

/// How a notice's category ends where it says something failed, as the
/// notification specification's `device.error` and `transfer.error` do.
const FAILED: &str = ".error";

/// The category the safe word's daemon (modules/pineapple) sends its
/// stops, alerts and asks to resume in.
const SAFE_WORD: &str = "pineapple.stop";

/// The hints a meeting's notice says how the meeting stands by, each a
/// yes or a no, as the shell's does of one about to start
/// (modules/google/Starting.qml): whether Joel is in it with others,
/// and whether it has begun.
const WITH_OTHERS: &str = "x-meeting-others";
const BEGUN: &str = "x-meeting-begun";

/// Which of his four kinds a meeting's notice is, where it says how the
/// meeting stands: one he's in with others that has begun needs him,
/// since they're waiting on him; any other told of is important, a
/// reminder before its start, an invitation he hasn't answered and one
/// he holds alone, since nobody is stuck but he asked to be reminded.
/// None where it says neither as a yes or a no, so one whose hints
/// came in another shape is placed as before, never as what needs him.
fn meeting(notice: &Notice) -> Option<Kind> {
    let says = |name: &str| notice.hints.get(name).and_then(Value::as_bool);
    let (others, begun) = (says(WITH_OTHERS), says(BEGUN));
    if others.is_none() && begun.is_none() {
        return None;
    }
    let awaited = others == Some(true) && begun == Some(true);
    Some(if awaited {
        Kind::Needs
    } else {
        Kind::Important
    })
}

/// The level a notice gets: what it asks for, a card or, critical, an
/// urgent one, but never past its sender's level. A sender with no level,
/// or one not known, reaches as far as it asks.
pub fn reached(level: Option<&str>, critical: bool) -> &'static str {
    let asked = if critical { 3 } else { 2 };
    let kept = level.and_then(|level| LEVELS.iter().position(|one| *one == level));
    LEVELS[kept.map_or(asked, |kept| kept.min(asked))]
}

/// A sender's level, kept to no more than `most`; one with no level, or
/// one not known, is kept to `most`.
fn at_most(level: Option<&str>, most: &str) -> &'static str {
    let at = |one: &str| LEVELS.iter().position(|level| *level == one);
    let most = at(most).unwrap_or(0);
    LEVELS[level.and_then(at).map_or(most, |kept| kept.min(most))]
}

/// What a level does: whether the card shows, whether the notice counts
/// as waiting once it's gone unseen, and whether it stays until answered.
#[derive(Debug, PartialEq, Eq)]
pub struct Reach {
    pub shown: bool,
    pub counted: bool,
    pub urgent: bool,
}

impl Reach {
    /// Whether its card shows now: at a level that shows one, and while
    /// Quiet holds notices only one that stays.
    fn shows(&self, quiet: bool) -> bool {
        self.shown && (self.urgent || !quiet)
    }
}

pub fn reach(level: &str) -> Reach {
    let at = LEVELS.iter().position(|one| *one == level);
    Reach {
        shown: at.is_some_and(|at| at >= 2),
        counted: at.is_some_and(|at| at >= 1),
        urgent: level == "urgent",
    }
}

/// The senders' own words: those whose every notice answers what Joel
/// just did, as the recorder's saying where a file went, so none is missed.
#[derive(Debug, Default, Deserialize)]
pub struct Senders {
    #[serde(default)]
    pub answering: BTreeSet<String>,
    /// Those whose critical notice says the machine is about to stop,
    /// as the battery's and the disk guard's do.
    #[serde(default)]
    pub stopping: BTreeSet<String>,
    /// Those whose notices the daemon can't tell the kind of, so it says
    /// none and the shell places them as it did: a call's, which says
    /// neither that it rings nor that it was missed.
    #[serde(default)]
    pub unsaid: BTreeSet<String>,
    /// Those whose notice is a meeting's, judged by what it says of how
    /// the meeting stands and by nothing else, so no other sender
    /// becomes what needs him by saying the same: the calendar's.
    #[serde(default)]
    pub meetings: BTreeSet<String>,
}

/// What every arrival is judged by.
#[derive(Debug, Default)]
pub struct Judge {
    /// Each sender's level, by its name in lower case.
    pub levels: BTreeMap<String, String>,
    /// The most any notice reaches, or none where each reaches as far as
    /// its sender's level lets it.
    pub most: Option<String>,
    pub senders: Senders,
    /// What's to Joel, by the sender's name in lower case, for those the
    /// machine says it of.
    pub addressed: BTreeMap<String, Addressed>,
}

impl Judge {
    /// The levels as home.nix writes them, `{ "<sender>": "<level>" }`,
    /// with the most any reaches under `*` where the machine sets one,
    /// and the senders as senders.json says them. A most that names no
    /// level holds nothing back, as a sender's does: taken for the
    /// lowest, one mistyped word would silence every notice.
    pub fn read(levels: &str, senders: &str) -> Result<Judge, serde_json::Error> {
        let mut levels: BTreeMap<String, String> = serde_json::from_str(levels)?;
        let most = levels
            .remove(EVERY)
            .filter(|level| LEVELS.contains(&level.as_str()));
        Ok(Judge {
            levels,
            most,
            senders: serde_json::from_str(senders)?,
            addressed: BTreeMap::new(),
        })
    }

    /// The same, naming the senders judged by who Joel is in them as
    /// home.nix writes them, `{ "<sender>": { posted } }`.
    pub fn addressing(self, addressed: &str) -> Result<Judge, serde_json::Error> {
        Ok(Judge {
            addressed: serde_json::from_str(addressed)?,
            ..self
        })
    }

    /// Judges a notice arriving: its level, whether it stays, whether it's
    /// held back, kept from the screen by its level or by Quiet, which an
    /// urgent one passes, and whether it waits to be seen. One sent at low
    /// urgency, or saying it answers with the `x-answers` hint, never does.
    /// From a chat program judged by who Joel is in it, one of the many is
    /// counted at most, and one to him that's shown `chimes`, so the shell
    /// sounds it. A reply in a thread he follows reaches as far as one to
    /// him and is `followed` where that one would chime, so it lies for
    /// him the same way, and never chimes: nobody is stuck until he reads
    /// it. The calendar's telling that a meeting he's in with others has
    /// begun `chimes` where shown too, since the people in it are
    /// waiting on him. A critical one saying the machine is about to
    /// stop `chimes` where shown as well ([`Judge::stopping`]). One the
    /// safe word sends, critical, `alarms`, so
    /// the shell sounds it even while notices are held or a call is on.
    /// Where the machine keeps every sender to a level, the notice is
    /// held and counted by that level, and sounds as it would have
    /// without it. One saying it failed (a category ending `.error`)
    /// waits to be seen even from a sender that only answers, since
    /// that's no answer he expects.
    pub fn judge(&self, notice: &mut Notice, quiet: bool) {
        let to = self.to(notice);
        self.judge_as(notice, quiet, to);
    }

    /// How a notice stands to Joel by its words, where its sender is a
    /// chat program judged by who he is in it.
    fn to(&self, notice: &Notice) -> Option<To> {
        self.addressed
            .get(&notice.app.to_lowercase())
            .map(|addressed| addressed.to(&notice.summary, &notice.body))
    }

    /// Which of his four kinds a notice is by what it says now, for one
    /// said again in place, whose judging otherwise stays: a battery
    /// running low that turns critical is then what needs him.
    pub fn kind(&self, notice: &Notice) -> Option<Kind> {
        self.kind_as(notice, self.to(notice))
    }

    /// Which of his four kinds a notice is, as it stands `to` Joel where
    /// its sender is a chat program judged so: one to him needs
    /// him, a reply in a thread he follows is important, and one of the
    /// many might interest him, whether or not Quiet or a level kept it
    /// from the screen. Any other program's needs him only where it's
    /// critical and says the machine is about to stop, as the battery's
    /// and the disk guard's do, or is the safe word's stop, the one
    /// sound Quiet lets through; any other critical one, and one saying
    /// it failed, is important, since a program that said critical must
    /// never lie in History; the rest only happened. Mail's own notice
    /// comes signed by the browser, so it's one of the rest here, and
    /// mail's kind is the Google daemon's to say of its own rows. None
    /// is said for those the shell places itself: its own that For You
    /// lists as what they ask, and a sender's the daemon can't tell the
    /// kind of (`unsaid`). A meeting's is the kind its own hints make it
    /// ([`meeting`]), and none where it says none.
    fn kind_as(&self, notice: &Notice, to: Option<To>) -> Option<Kind> {
        let name = notice.app.to_lowercase();
        if notice.listed() || self.senders.unsaid.contains(&name) {
            return None;
        }
        if self.senders.meetings.contains(&name) {
            return meeting(notice);
        }
        let critical = notice.urgency == Urgency::Critical;
        let stops = self.senders.stopping.contains(&name) || notice.category == SAFE_WORD;
        let failed = notice.category.ends_with(FAILED);
        Some(match to {
            Some(To::Him) => Kind::Needs,
            Some(To::Followed) => Kind::Important,
            Some(To::Batched) => Kind::Interest,
            None if critical && stops => Kind::Needs,
            None if critical || failed => Kind::Important,
            None => Kind::NoReaction,
        })
    }

    /// How one asked of stands to Joel now its sender's daemon said
    /// whether it was a post, `post`, or couldn't say, where that isn't
    /// how it was judged as it came ([`Addressed::told`]); none where it
    /// is, so nothing of it moves.
    pub fn told(&self, notice: &Notice, post: Option<bool>) -> Option<To> {
        let addressed = self.addressed.get(&notice.app.to_lowercase())?;
        let was = addressed.to(&notice.summary, &notice.body);
        let now = addressed.told(&notice.summary, &notice.body, post);
        (now != was).then_some(now)
    }

    /// How one asked of stands to Joel now its sender's daemon said it
    /// was a post that names him in the program's own markup: to him,
    /// or none where its words said so already, so nothing of it moves.
    pub fn named(&self, notice: &Notice) -> Option<To> {
        let was = self.to(notice)?;
        (was != To::Him).then_some(To::Him)
    }

    /// Judges again one asked of, as it stands `to` Joel by its sender's
    /// daemon's answer.
    pub fn again(&self, notice: &mut Notice, quiet: bool, to: To) {
        self.judge_as(notice, quiet, Some(to));
    }

    /// Keeps one judged before, as those open when the daemon starts were,
    /// to the most any reaches now, so a card from before the machine was
    /// set to draw none isn't one it still shows. One the machine lets
    /// reach as far stays as it was judged.
    pub fn keeps(&self, notice: &mut Notice) {
        let Some(most) = &self.most else {
            return;
        };
        let level = at_most(Some(&notice.level), most);
        if level != notice.level {
            let reach = reach(level);
            level.clone_into(&mut notice.level);
            notice.urgent = reach.urgent;
            notice.held = notice.held || !reach.shown;
        }
    }

    /// Whether a notice is of a conversation, which knocks once while
    /// it lies unread (daemon.rs's `one_knock`): a chat program's, in a
    /// shape the machine knows.
    pub fn of_a_conversation(&self, notice: &Notice) -> bool {
        let chat = self.addressed.contains_key(&notice.app.to_lowercase());
        chat && addressed::conversation(&notice.summary)
    }

    /// Whether a notice is a chat program's in a shape the machine
    /// doesn't know, which is taken as to him and said in the journal,
    /// so the next kind its program sends is found there.
    pub fn of_no_shape_known(&self, notice: &Notice) -> bool {
        let chat = self.addressed.contains_key(&notice.app.to_lowercase());
        chat && addressed::unknown(&notice.summary)
    }

    /// Whether a notice is a direct message from a bot, which its
    /// sender's notices are counted for with no sound.
    pub fn from_a_bot(&self, notice: &Notice) -> bool {
        let addressed = self.addressed.get(&notice.app.to_lowercase());
        addressed.is_some_and(|addressed| addressed.from_a_bot(&notice.summary))
    }

    /// What to ask its sender's daemon of a notice just judged, where it's
    /// a channel's that only the channel's history can tell of.
    pub fn asks(&self, notice: &Notice) -> Option<Asked> {
        let addressed = self.addressed.get(&notice.app.to_lowercase())?;
        addressed.asks(&notice.summary, &notice.body)
    }

    /// Whether a meeting's notice tells that the people in it are
    /// waiting on him: the calendar's, of one he's in with others that
    /// has begun, which is the one telling of a meeting that needs him.
    fn awaited(&self, notice: &Notice) -> bool {
        self.of_meetings(notice) && meeting(notice) == Some(Kind::Needs)
    }

    /// Whether its sender is one whose notices tell of meetings, as
    /// senders.json says them.
    pub fn of_meetings(&self, notice: &Notice) -> bool {
        self.senders.meetings.contains(&notice.app.to_lowercase())
    }

    /// Whether its sender is one whose critical notice says the machine
    /// is about to stop, as senders.json says them.
    pub fn of_stopping(&self, notice: &Notice) -> bool {
        self.senders.stopping.contains(&notice.app.to_lowercase())
    }

    /// Whether a notice says the machine is about to stop: a critical
    /// one from the battery or the disk guard. Joel was told another
    /// program sounds only then, and it was built as his kind needs with
    /// no sound, so his battery ran out in silence (E6N55C, 2026-12-17).
    /// It knocks as a message to him does, under the same holds.
    pub fn stopping(&self, notice: &Notice) -> bool {
        notice.urgency == Urgency::Critical && self.of_stopping(notice)
    }

    /// Whether a notice said again in place knocks as it's raised, for
    /// the two senders whose telling changes in place. A meeting's does
    /// where it now tells that the people in it are waiting on him and
    /// its card would show, so a reminder still open knocks at the
    /// meeting's start and the next meeting's reminder said over it
    /// doesn't; that a start knocks once is the daemon's to hold
    /// (daemon.rs's `once`). One from a sender that says the machine is
    /// about to stop does where it's now critical and its card would
    /// show, and no more once it isn't, as a battery charging again:
    /// the battery says it's low and then, in place, that it's critical.
    /// None for any other sender's, whose judging stays as it was.
    pub fn knocks(&self, notice: &Notice, quiet: bool) -> Option<bool> {
        if !self.of_meetings(notice) && !self.of_stopping(notice) {
            return None;
        }
        let asked = self.asked(notice, None);
        let knocks = self.awaited(notice) || self.stopping(notice);
        Some(knocks && reach(asked).shows(quiet))
    }

    /// The level a notice asks for and its sender is let reach, as it
    /// stands `to` Joel, before what the machine keeps every sender to.
    fn asked(&self, notice: &Notice, to: Option<To>) -> &'static str {
        let name = notice.app.to_lowercase();
        let kept = self.levels.get(&name).map(String::as_str);
        let kept = if to == Some(To::Batched) {
            Some(at_most(kept, "count"))
        } else {
            kept
        };
        reached(kept, notice.urgency == Urgency::Critical)
    }

    fn judge_as(&self, notice: &mut Notice, quiet: bool, to: Option<To>) {
        let name = notice.app.to_lowercase();
        let asked = self.asked(notice, to);
        // Whether its card shows where the machine keeps no sender back:
        // what it sounds follows this, so a machine that draws no card
        // rings as one that does.
        let shown = reach(asked).shows(quiet);
        let level = match &self.most {
            Some(most) => at_most(Some(asked), most),
            None => asked,
        };
        let reach = reach(level);
        level.clone_into(&mut notice.level);
        notice.urgent = reach.urgent;
        notice.held = !reach.shows(quiet);
        // A meeting he's in with others knocks as it starts, as a
        // message to him does: the people in it are waiting on him. So
        // does one saying the machine is about to stop.
        let knocks = to == Some(To::Him) || self.awaited(notice) || self.stopping(notice);
        notice.chimes = knocks && shown;
        notice.followed = to == Some(To::Followed) && shown;
        notice.notice_kind = self.kind_as(notice, to);
        // Someone stopping Joel's agents with his safe word is heard
        // through Quiet and a call, since someone is unhappy with what
        // they did (2026-11-14); one its sender's level keeps from the
        // screen stays as quiet as he set it.
        notice.alarms =
            notice.category == SAFE_WORD && notice.urgency == Urgency::Critical && shown;
        let answers = self.senders.answering.contains(&name) && !notice.category.ends_with(FAILED);
        notice.missed = reach.counted
            && notice.urgency != Urgency::Low
            && !answers
            && !notice.hints.contains_key("x-answers");
        // One asked to pass unkept that only the machine keeps from the
        // screen has no card to pass on. Where it needs him now, sounds
        // or is a reply in a thread he follows, it's kept after all, so
        // it's counted and has a row; any other passes unseen, as under
        // Quiet.
        let pressing = notice.urgency == Urgency::Critical
            || notice.chimes
            || notice.followed
            || notice.alarms;
        if shown && notice.held && pressing {
            notice.transient = false;
        }
    }
}

/// Whether Joel holds notices now, as Quiet.qml writes it to the runtime
/// folder's `quiet`: "<since> <until>", until 0 for until he ends it, or
/// nothing while he doesn't. Quiet held while sharing the screen is the
/// shell's to say, since it's the shell that sees the share.
pub fn kept_quiet(file: &Path, now: i64) -> bool {
    let Ok(text) = std::fs::read_to_string(file) else {
        return false;
    };
    let mut said = text.split_whitespace();
    let (Some(_since), Some(until)) = (said.next(), said.next()) else {
        return false;
    };
    // The shell writes whole milliseconds, Date.now()'s; one it can't read
    // is taken as held until ended, as holding too long loses nothing.
    let until = until.parse::<i64>().unwrap_or(0);
    until == 0 || until > now
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A notice's hints holding only `name`, as one saying it answers.
    fn hinted(name: &str) -> serde_json::Map<String, Value> {
        let mut hints = serde_json::Map::new();
        hints.insert(name.into(), Value::String(String::new()));
        hints
    }

    fn judge() -> Judge {
        // The senders are the ones shipped, so a name or a key misspelt
        // there, which would read as none given, fails a case here.
        Judge::read(
            r#"{"chatty": "history", "counter": "count", "loud": "card"}"#,
            include_str!("../senders.json"),
        )
        .expect("they read")
    }

    /// The kind a notice from a chat program is judged, said as Slack
    /// says one, while notices are held or not.
    fn kind_said(summary: &str, body: &str, quiet: bool) -> Option<Kind> {
        let chat = r#"{"names": ["ada"], "bots": ["Deploys"], "everyMessage": ["busy"]}"#;
        let mut one = said(summary, body);
        set_as(chat).judge(&mut one, quiet);
        one.notice_kind
    }

    #[test]
    fn a_chat_programs_notice_is_the_kind_its_standing_to_him_says_held_or_not() {
        for quiet in [false, true] {
            let kind = |summary, body| kind_said(summary, body, quiet);
            let direct = kind("[work] from Grace", "lunch?");
            assert_eq!(direct, Some(Kind::Needs), "a person's message");
            let named = kind("[work] in #busy", "Grace: @ada lunch?");
            assert_eq!(named, Some(Kind::Needs), "a mention");
            let unknown = kind("Slack", "You have a new message");
            assert_eq!(unknown, Some(Kind::Needs), "a shape not known");
            let reply = kind("[work] in #quiet", "Grace: done");
            assert_eq!(reply, Some(Kind::Important), "a thread's reply");
            let many = kind("[work] in #busy", "Grace: lunch?");
            assert_eq!(many, Some(Kind::Interest), "one of the many");
            let bot = kind("[work] from Deploys", "shipped");
            assert_eq!(bot, Some(Kind::Interest), "a bot's message");
        }
    }

    #[test]
    fn one_its_daemon_answered_for_is_the_kind_the_answer_makes_it() {
        let judge = addressing();
        for quiet in [false, true] {
            let mut busy = said("[work] in #busy", "Grace: on it");
            judge.judge(&mut busy, quiet);
            judge.again(&mut busy, quiet, To::Followed);
            assert_eq!(busy.notice_kind, Some(Kind::Important), "a reply");
            let mut post = said("[work] in #quiet", "Grace: the deploy is out");
            judge.judge(&mut post, quiet);
            judge.again(&mut post, quiet, To::Him);
            assert_eq!(post.notice_kind, Some(Kind::Needs), "a post");
        }
    }

    /// The kind another program's notice is judged: from `app`, at
    /// `urgency`, in `category`.
    fn kind_of(app: &str, urgency: Urgency, category: &str) -> Option<Kind> {
        let mut one = Notice {
            category: category.into(),
            ..from(app, urgency)
        };
        addressing().judge(&mut one, false);
        one.notice_kind
    }

    #[test]
    fn another_programs_notice_needs_him_only_where_the_machine_is_about_to_stop() {
        use Urgency::{Critical, Low, Normal};
        let needs = Some(Kind::Needs);
        assert_eq!(kind_of("Battery", Critical, ""), needs);
        assert_eq!(kind_of("Disk guard", Critical, ""), needs);
        // The safe word's stop is the one sound Quiet lets through.
        assert_eq!(kind_of("pineapple", Critical, "pineapple.stop"), needs);
        let passes = Some(Kind::NoReaction);
        assert_eq!(kind_of("Battery", Normal, ""), passes, "only low");
        assert_eq!(kind_of("pineapple", Normal, "pineapple.stop"), passes);
        assert_eq!(kind_of("mail", Normal, ""), passes, "an ordinary one");
        assert_eq!(kind_of("mail", Low, ""), passes, "a low one");
    }

    #[test]
    fn a_failure_or_any_other_critical_one_is_important() {
        use Urgency::{Critical, Low, Normal};
        let important = Some(Kind::Important);
        assert_eq!(kind_of("mail", Critical, ""), important);
        assert_eq!(kind_of("recorder", Normal, "device.error"), important);
        assert_eq!(kind_of("mail", Low, "transfer.error"), important);
    }

    #[test]
    fn one_the_shell_places_itself_says_no_kind() {
        // The shell's own that For You lists as what they ask.
        assert_eq!(kind_of("pi", Urgency::Critical, ""), None);
        assert_eq!(kind_of("waiting", Urgency::Normal, ""), None);
        // A meeting's notice that says neither who's in it nor that it began.
        assert_eq!(kind_of("Calendar", Urgency::Normal, ""), None);
        assert_eq!(kind_of("Calendar", Urgency::Critical, ""), None);
        // A call's, ringing or missed, which says neither which it is.
        assert_eq!(kind_of("Tuple", Urgency::Normal, ""), None);
    }

    /// A notice from `app` that says of a meeting whether Joel is in it
    /// with `others` and whether it has `begun`, where it says each, by
    /// the names the shell's piece says them.
    fn saying(app: &str, others: Option<Value>, begun: Option<Value>) -> Notice {
        let mut one = from(app, Urgency::Normal);
        for (name, said) in [("x-meeting-others", others), ("x-meeting-begun", begun)] {
            one.hints.extend(said.map(|said| (name.to_owned(), said)));
        }
        one
    }

    /// The kind such a notice is judged.
    fn kind_saying(app: &str, others: Option<Value>, begun: Option<Value>) -> Option<Kind> {
        let mut one = saying(app, others, begun);
        addressing().judge(&mut one, false);
        one.notice_kind
    }

    /// The kind the calendar's notice is judged, saying each as a yes or
    /// a no where it says it.
    fn kind_of_meeting(others: Option<bool>, begun: Option<bool>) -> Option<Kind> {
        kind_saying("Calendar", others.map(Value::Bool), begun.map(Value::Bool))
    }

    #[test]
    fn a_meeting_needs_him_only_where_hes_in_it_with_others_and_it_began() {
        let (yes, no) = (Some(true), Some(false));
        assert_eq!(kind_of_meeting(yes, yes), Some(Kind::Needs));
        let important = Some(Kind::Important);
        assert_eq!(kind_of_meeting(yes, no), important, "a reminder");
        assert_eq!(kind_of_meeting(no, yes), important, "none waits in it");
        assert_eq!(kind_of_meeting(no, no), important, "one he was asked to");
        assert_eq!(kind_of_meeting(None, yes), important, "who's in it unsaid");
        assert_eq!(kind_of_meeting(None, None), None, "how it stands unsaid");
        // Said in any other shape, neither is a yes: it's placed as before.
        let word = || Some(Value::String("true".into()));
        assert_eq!(kind_saying("Calendar", word(), word()), None, "as words");
        // No other sender becomes what needs him by saying the same.
        let says = || Some(Value::Bool(true));
        let passes = Some(Kind::NoReaction);
        assert_eq!(kind_saying("mail", says(), says()), passes, "any other's");
        assert_eq!(kind_saying("Tuple", says(), says()), None, "a call's");
    }

    #[test]
    fn a_meeting_knocks_only_as_it_starts_with_others_and_its_card_would_show() {
        let yes = || Some(Value::Bool(true));
        let no = || Some(Value::Bool(false));
        let chimes = |judge: &Judge, mut one: Notice, quiet: bool| {
            let knocks = judge.knocks(&one, quiet);
            judge.judge(&mut one, quiet);
            (one.chimes, knocks)
        };
        let judge = addressing();
        let begun = || saying("Calendar", yes(), yes());
        assert_eq!(chimes(&judge, begun(), false), (true, Some(true)));
        // A reminder, and one nobody waits in, knock for nothing.
        let reminder = saying("Calendar", yes(), no());
        assert_eq!(chimes(&judge, reminder, false), (false, Some(false)));
        let alone = saying("Calendar", no(), yes());
        assert_eq!(chimes(&judge, alone, false), (false, Some(false)));
        // Held by Quiet, or by the level its sender is kept to, it's silent.
        assert_eq!(chimes(&judge, begun(), true), (false, Some(false)));
        let mut counted = addressing();
        counted.levels.insert("calendar".into(), "count".into());
        assert_eq!(chimes(&counted, begun(), false), (false, Some(false)));
        // Where the machine draws no card, it knocks as one that does.
        let mut cardless = addressing();
        cardless.most = Some("count".into());
        assert_eq!(chimes(&cardless, begun(), false), (true, Some(true)));
        // No other sender knocks by saying the same, nor is judged again.
        let other = saying("mail", yes(), yes());
        assert_eq!(chimes(&judge, other, false), (false, None));
    }

    #[test]
    fn one_saying_the_machine_is_about_to_stop_knocks_where_its_card_would_show() {
        let chimes = |judge: &Judge, app: &str, urgency: Urgency, quiet: bool| {
            let mut one = from(app, urgency);
            let knocks = judge.knocks(&one, quiet);
            judge.judge(&mut one, quiet);
            (one.chimes, knocks, one.alarms)
        };
        let judge = addressing();
        let knocks = (true, Some(true), false);
        assert_eq!(chimes(&judge, "Battery", Urgency::Critical, false), knocks);
        assert_eq!(
            chimes(&judge, "Disk guard", Urgency::Critical, false),
            knocks
        );
        // A critical one's card shows through Quiet, so it's said to
        // knock there too, and the shell holds the knock as it holds any.
        assert_eq!(chimes(&judge, "Battery", Urgency::Critical, true), knocks);
        // Only low, it knocks for nothing, and is said so in place.
        let silent = (false, Some(false), false);
        assert_eq!(chimes(&judge, "Battery", Urgency::Normal, false), silent);
        // Kept to a count by its sender's level, it's silent.
        let mut counted = addressing();
        counted.levels.insert("battery".into(), "count".into());
        assert_eq!(
            chimes(&counted, "Battery", Urgency::Critical, false),
            silent
        );
        // Where the machine draws no card, it knocks as one that does.
        let mut cardless = addressing();
        cardless.most = Some("count".into());
        assert_eq!(
            chimes(&cardless, "Battery", Urgency::Critical, false),
            knocks
        );
        // No other program knocks by being critical.
        let other = (false, None, false);
        assert_eq!(chimes(&judge, "mail", Urgency::Critical, false), other);
    }

    #[test]
    fn one_said_again_is_the_kind_its_new_words_say() {
        let mut low = from("Battery", Urgency::Normal);
        let judge = addressing();
        judge.judge(&mut low, false);
        assert_eq!(judge.kind(&low), Some(Kind::NoReaction));
        low.urgency = Urgency::Critical;
        assert_eq!(judge.kind(&low), Some(Kind::Needs), "it turned critical");
        let named = said("[work] in #busy", "Grace: @ada lunch?");
        assert_eq!(judge.kind(&named), Some(Kind::Needs), "a mention");
    }

    fn from(app: &str, urgency: Urgency) -> Notice {
        Notice {
            app: app.into(),
            urgency,
            ..Notice::default()
        }
    }

    #[test]
    fn a_notice_reaches_as_far_as_it_asks_but_never_past_its_senders_level() {
        assert_eq!(reached(None, false), "card");
        assert_eq!(reached(None, true), "urgent");
        assert_eq!(reached(Some("count"), true), "count");
        assert_eq!(reached(Some("urgent"), false), "card");
        assert_eq!(reached(Some("nonsense"), true), "urgent");
    }

    #[test]
    fn each_level_shows_counts_and_stays_as_levels_js_says() {
        let at = |level| reach(level);
        assert_eq!(
            at("history"),
            Reach {
                shown: false,
                counted: false,
                urgent: false
            }
        );
        assert_eq!(
            at("count"),
            Reach {
                shown: false,
                counted: true,
                urgent: false
            }
        );
        assert_eq!(
            at("card"),
            Reach {
                shown: true,
                counted: true,
                urgent: false
            }
        );
        assert_eq!(
            at("urgent"),
            Reach {
                shown: true,
                counted: true,
                urgent: true
            }
        );
    }

    /// A chat program's notice, said as Slack says one.
    fn said(summary: &str, body: &str) -> Notice {
        Notice {
            summary: summary.into(),
            body: body.into(),
            ..from("Slack", Urgency::Normal)
        }
    }

    /// A judge whose Slack is judged by who Joel is in it, its daemon
    /// having said this of what he set there.
    fn set_as(set: &str) -> Judge {
        let mut judge = judge().addressing(r#"{"slack": {}}"#).expect("it reads");
        let slack = judge.addressed.get_mut("slack").expect("it's named");
        slack.set = serde_json::from_str(set).expect("it reads");
        judge
    }

    fn addressing() -> Judge {
        set_as(r#"{"names": ["ada"], "everyMessage": ["busy"]}"#)
    }

    #[test]
    fn one_to_him_chimes_and_one_from_a_busy_channel_is_only_counted() {
        let mut direct = said("[work] from Grace", "lunch?");
        let mut busy = said("[work] in #busy", "Grace: lunch?");
        addressing().judge(&mut direct, false);
        addressing().judge(&mut busy, false);
        assert_eq!(stands(&direct), ("card", false, true, true, false));
        assert_eq!(stands(&busy), ("count", true, true, false, false));
    }

    #[test]
    fn quiet_or_a_lower_level_keeps_one_to_him_from_chiming() {
        let mut quiet = said("[work] from Grace", "lunch?");
        addressing().judge(&mut quiet, true);
        assert!(!quiet.chimes, "one held by quiet chimed");
        let mut kept = said("[work] from Grace", "lunch?");
        let mut levels = addressing();
        levels.levels.insert("slack".into(), "history".into());
        levels.judge(&mut kept, false);
        assert_eq!((kept.level.as_str(), kept.chimes), ("history", false));
    }

    /// What's judged of one that bears on what sounds and what lies for
    /// him: its level, then whether it's held, missed, chimes and is a
    /// reply in a thread he follows.
    fn stands(one: &Notice) -> (&str, bool, bool, bool, bool) {
        let Notice {
            level,
            held,
            missed,
            chimes,
            followed,
            ..
        } = one;
        (level.as_str(), *held, *missed, *chimes, *followed)
    }

    /// How a notice said as Slack says one stands, judged with notices
    /// not held.
    fn heard(summary: &str, body: &str) -> (String, bool, bool, bool, bool) {
        let mut one = said(summary, body);
        addressing().judge(&mut one, false);
        let (level, held, missed, chimes, followed) = stands(&one);
        (level.to_owned(), held, missed, chimes, followed)
    }

    #[test]
    fn a_reply_in_a_thread_he_follows_makes_no_sound_and_is_kept_and_counted() {
        let reply = heard("[work] in #quiet", "Grace: done");
        assert_eq!(reply, ("card".into(), false, true, false, true));
    }

    #[test]
    fn a_mention_and_a_shape_not_known_each_sound() {
        let sounds = ("card".into(), false, true, true, false);
        let named = heard("[work] in #quiet", "Grace: @ada done?");
        assert_eq!(named, sounds, "a mention by name");
        let here = heard("[work] in #quiet", "Grace: @here done");
        assert_eq!(here, sounds, "everyone here named");
        let everyone = heard("[work] in #quiet", "Grace: @everyone done");
        assert_eq!(everyone, sounds, "everyone named");
        let group = heard("[work] in Grace Hopper, Alan Kay", "Grace: look?");
        assert_eq!(group, sounds, "a group's direct message");
        let unknown = heard("Slack", "You have a new message");
        assert_eq!(unknown, sounds, "a shape not known");
    }

    #[test]
    fn quiet_or_a_lower_level_keeps_a_reply_from_standing_as_one() {
        let mut quiet = said("[work] in #quiet", "Grace: done");
        addressing().judge(&mut quiet, true);
        assert_eq!(stands(&quiet), ("card", true, true, false, false));
        let mut kept = said("[work] in #quiet", "Grace: done");
        let mut levels = addressing();
        levels.levels.insert("slack".into(), "history".into());
        levels.judge(&mut kept, false);
        assert_eq!(stands(&kept), ("history", true, false, false, false));
    }

    #[test]
    fn one_from_a_busy_channel_its_daemon_said_was_a_reply_is_one_and_makes_no_sound() {
        let mut busy = said("[work] in #busy", "Grace: on it");
        let judge = addressing();
        judge.judge(&mut busy, false);
        assert_eq!(judge.told(&busy, Some(true)), None, "a post moved");
        for unsaid in [Some(false), None] {
            assert_eq!(judge.told(&busy, unsaid), Some(To::Followed));
        }
        judge.again(&mut busy, false, To::Followed);
        let judged = stands(&busy);
        assert_eq!(judged, ("card", false, true, false, true), "no reply's");
        let mut quiet = said("[work] in #busy", "Grace: on it");
        judge.again(&mut quiet, true, To::Followed);
        assert_eq!(stands(&quiet), ("card", true, true, false, false));
    }

    #[test]
    fn one_from_a_quiet_channel_its_daemon_said_was_a_post_is_to_him_and_chimes() {
        let mut post = said("[work] in #quiet", "Grace: the deploy is out");
        let judge = addressing();
        judge.judge(&mut post, false);
        assert_eq!(stands(&post), ("card", false, true, false, true));
        for unsaid in [Some(false), None] {
            assert_eq!(judge.told(&post, unsaid), None, "a reply moved");
        }
        assert_eq!(judge.told(&post, Some(true)), Some(To::Him), "a post");
        judge.again(&mut post, false, To::Him);
        assert_eq!(stands(&post), ("card", false, true, true, false));
    }

    #[test]
    fn with_only_a_name_that_holds_nothing_a_busy_channels_reply_is_to_him_and_chimes() {
        // A reading with none of his names is refused (posted.rs), so
        // the one that knows no name is one whose names hold nothing.
        let nameless = set_as(r#"{"names": ["@"], "everyMessage": ["busy"]}"#);
        let mut busy = said("[work] in #busy", "Grace: @ada on it?");
        nameless.judge(&mut busy, false);
        assert_eq!(stands(&busy), ("count", true, true, false, false));
        assert_eq!(nameless.told(&busy, Some(false)), Some(To::Him));
        nameless.again(&mut busy, false, To::Him);
        assert_eq!(stands(&busy), ("card", false, true, true, false));
    }

    #[test]
    fn a_safe_word_stop_sounds_even_while_quiet_and_nothing_else_does() {
        let stop = |urgency| Notice {
            category: "pineapple.stop".into(),
            ..from("pineapple", urgency)
        };
        let mut quiet = stop(Urgency::Critical);
        judge().judge(&mut quiet, true);
        let judged = (quiet.held, quiet.alarms);
        assert_eq!(judged, (false, true), "a stop under Quiet didn't sound");
        let mut plain = stop(Urgency::Normal);
        judge().judge(&mut plain, false);
        assert!(!plain.alarms, "a stop not sent critical sounded as one");
        let mut other = from("mail", Urgency::Critical);
        judge().judge(&mut other, true);
        assert!(!other.alarms, "another critical notice sounded as a stop");
        let mut kept = stop(Urgency::Critical);
        let mut levels = judge();
        levels.levels.insert("pineapple".into(), "history".into());
        levels.judge(&mut kept, false);
        assert!(!kept.alarms, "a stop its level keeps back sounded");
    }

    #[test]
    fn a_sender_not_addressed_never_chimes() {
        let mut mail = from("mail", Urgency::Normal);
        addressing().judge(&mut mail, false);
        assert_eq!((mail.level.as_str(), mail.chimes), ("card", false));
    }

    #[test]
    fn a_level_is_kept_to_no_more_than_its_most() {
        assert_eq!(at_most(None, "count"), "count");
        assert_eq!(at_most(Some("card"), "count"), "count");
        assert_eq!(at_most(Some("history"), "count"), "history");
        assert_eq!(at_most(Some("nonsense"), "count"), "count");
    }

    /// The same judge on a machine that draws no card: every sender kept
    /// to a count.
    fn cardless() -> Judge {
        let mut judge = addressing();
        judge.most = Some("count".into());
        judge
    }

    #[test]
    fn the_most_any_reaches_is_read_from_the_levels_and_is_no_senders() {
        let judge = Judge::read(r#"{"*": "count", "loud": "card"}"#, "{}").expect("they read");
        assert_eq!(judge.most.as_deref(), Some("count"));
        assert_eq!(judge.levels.keys().collect::<Vec<_>>(), ["loud"]);
        let none = Judge::read(r#"{"loud": "card"}"#, "{}").expect("they read");
        assert_eq!(none.most, None);
        let unknown = Judge::read(r#"{"*": "cuont"}"#, "{}").expect("they read");
        assert_eq!(
            unknown.most, None,
            "a most naming no level held notices back"
        );
    }

    #[test]
    fn kept_to_a_count_none_is_shown_and_each_is_counted_as_its_level_says() {
        let mut normal = from("mail", Urgency::Normal);
        let mut critical = from("mail", Urgency::Critical);
        let mut chatty = from("Chatty", Urgency::Critical);
        for notice in [&mut normal, &mut critical, &mut chatty] {
            cardless().judge(notice, false);
        }
        // Level, held, missed and urgent, for each.
        let judged = |one: &Notice| (one.level.clone(), one.held, one.missed, one.urgent);
        assert_eq!(judged(&normal), ("count".into(), true, true, false));
        assert_eq!(judged(&critical), ("count".into(), true, true, false));
        assert_eq!(judged(&chatty), ("history".into(), true, false, false));
    }

    #[test]
    fn kept_to_a_count_each_sounds_as_it_would_were_its_card_shown() {
        let stop = || Notice {
            category: "pineapple.stop".into(),
            ..from("pineapple", Urgency::Critical)
        };
        // Whether it chimes and whether it alarms, not quiet and then quiet.
        let sounds = |notice: &dyn Fn() -> Notice| {
            [false, true].map(|quiet| {
                let mut one = notice();
                cardless().judge(&mut one, quiet);
                assert!(one.held, "{} was shown", one.app);
                (one.chimes, one.alarms)
            })
        };
        let direct = || said("[work] from Grace", "lunch?");
        let busy = || said("[work] in #busy", "Grace: lunch?");
        let reply = || said("[work] in #quiet", "Grace: done");
        assert_eq!(sounds(&direct), [(true, false), (false, false)]);
        assert_eq!(sounds(&busy), [(false, false), (false, false)]);
        assert_eq!(sounds(&reply), [(false, false), (false, false)]);
        assert_eq!(sounds(&stop), [(false, true), (false, true)]);
        // And as a judge that keeps no sender back sounds it, each way,
        // a reply standing as one wherever it would with its card.
        for notice in [&direct as &dyn Fn() -> Notice, &busy, &reply, &stop] {
            for quiet in [false, true] {
                let (mut capped, mut free) = (notice(), notice());
                cardless().judge(&mut capped, quiet);
                addressing().judge(&mut free, quiet);
                assert_eq!(
                    (capped.chimes, capped.alarms, capped.followed),
                    (free.chimes, free.alarms, free.followed),
                    "{} sounds another way with no card, quiet {quiet}",
                    capped.app
                );
            }
        }
        let mut lying = reply();
        cardless().judge(&mut lying, false);
        assert_eq!(stands(&lying), ("count", true, true, false, true));
        let mut kept = stop();
        let mut levels = cardless();
        levels.levels.insert("pineapple".into(), "history".into());
        levels.judge(&mut kept, false);
        assert!(!kept.alarms, "a stop its sender's level keeps back sounded");
    }

    #[test]
    fn kept_to_a_count_one_asked_to_pass_is_kept_where_it_presses_or_sounds() {
        let passing = |urgency| Notice {
            transient: true,
            ..from("mail", urgency)
        };
        let judged = |judge: &Judge, mut notice: Notice, quiet| {
            judge.judge(&mut notice, quiet);
            notice.transient
        };
        assert!(
            judged(&cardless(), passing(Urgency::Normal), false),
            "one neither critical nor sounding was kept though asked to pass"
        );
        assert!(
            !judged(&cardless(), passing(Urgency::Critical), false),
            "a critical one asked to pass wasn't kept"
        );
        let direct = Notice {
            transient: true,
            ..said("[work] from Grace", "lunch?")
        };
        assert!(
            !judged(&cardless(), direct, false),
            "one that knocks, asked to pass, wasn't kept"
        );
        let reply = Notice {
            transient: true,
            ..said("[work] in #quiet", "Grace: done")
        };
        assert!(
            !judged(&cardless(), reply, false),
            "a reply in a thread he follows, asked to pass, wasn't kept"
        );
        // With cards, and under a sender's own level, it passes as asked.
        assert!(
            judged(&addressing(), passing(Urgency::Critical), false),
            "a critical one was kept though its card would show"
        );
        let mut own = cardless();
        own.levels.insert("mail".into(), "count".into());
        assert!(
            judged(&own, passing(Urgency::Critical), false),
            "a critical one its sender's own level keeps back was kept"
        );
    }

    #[test]
    fn one_judged_before_is_kept_to_the_most_any_reaches_now() {
        let mut shown = from("mail", Urgency::Critical);
        judge().judge(&mut shown, false);
        assert_eq!((shown.level.as_str(), shown.held), ("urgent", false));
        judge().keeps(&mut shown);
        assert_eq!(shown.level, "urgent", "a judge with no most moved it");
        cardless().keeps(&mut shown);
        assert_eq!(
            (shown.level.as_str(), shown.held, shown.urgent),
            ("count", true, false)
        );
        let mut history = from("chatty", Urgency::Normal);
        judge().judge(&mut history, false);
        cardless().keeps(&mut history);
        assert_eq!(history.level, "history");
    }

    #[test]
    fn a_card_is_shown_and_missed_until_seen() {
        let mut notice = from("mail", Urgency::Normal);
        judge().judge(&mut notice, false);
        assert_eq!(notice.level, "card");
        // Held, missed and urgent.
        assert_eq!(
            (notice.held, notice.missed, notice.urgent),
            (false, true, false)
        );
    }

    #[test]
    fn quiet_holds_back_all_but_an_urgent_one() {
        let mut normal = from("mail", Urgency::Normal);
        let mut critical = from("mail", Urgency::Critical);
        judge().judge(&mut normal, true);
        judge().judge(&mut critical, true);
        // Held and missed, then held and urgent.
        assert_eq!((normal.held, normal.missed), (true, true));
        assert_eq!((critical.held, critical.urgent), (false, true));
    }

    #[test]
    fn a_sender_kept_to_its_level_is_held_and_counted_as_it_says() {
        let mut chatty = from("Chatty", Urgency::Critical);
        let mut counter = from("counter", Urgency::Normal);
        judge().judge(&mut chatty, false);
        judge().judge(&mut counter, false);
        // Held, missed and urgent, then held and missed.
        assert_eq!(
            (chatty.held, chatty.missed, chatty.urgent),
            (true, false, false)
        );
        assert_eq!((counter.held, counter.missed), (true, true));
    }

    #[test]
    fn one_low_answering_or_hinted_as_answering_is_never_missed() {
        let mut low = from("mail", Urgency::Low);
        let mut recorder = from("Recorder", Urgency::Normal);
        let mut hinted = Notice {
            hints: hinted("x-answers"),
            ..from("google drive", Urgency::Normal)
        };
        for notice in [&mut low, &mut recorder, &mut hinted] {
            judge().judge(notice, false);
            assert!(!notice.missed, "{} was missed", notice.app);
        }
        let mut failed = Notice {
            category: "device.error".into(),
            ..from("Recorder", Urgency::Normal)
        };
        judge().judge(&mut failed, false);
        assert!(failed.missed, "one saying it failed wasn't missed");
    }

    #[test]
    fn quiet_is_kept_while_its_file_says_so_and_its_time_isnt_up() {
        let folder =
            std::env::temp_dir().join(format!("notices-judged-quiet-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let file = folder.join("quiet");
        assert!(!kept_quiet(&file, 5_000), "no file, no quiet");
        std::fs::write(&file, "").expect("written");
        assert!(!kept_quiet(&file, 5_000), "an empty file, no quiet");
        std::fs::write(&file, "1000 0\n").expect("written");
        assert!(kept_quiet(&file, 5_000), "until it's ended");
        std::fs::write(&file, "1000 9000\n").expect("written");
        assert!(kept_quiet(&file, 5_000), "before its time is up");
        assert!(!kept_quiet(&file, 9_000), "once its time is up");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
