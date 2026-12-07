//! Main held by the net on a test a merge broke. The net reverts
//! nothing: it holds switches and tells the break to whoever merged
//! since, whom cadence asks the minute the finding is read (`broke.rs`).
//! What is said here is the break that then stands unmended: each test
//! held is a break of its own with a mender of its own, so each is said
//! apart, under its own key, and its question is let go once its hold
//! stands no more. Holds that couldn't be read are neither: no hold is
//! said or let go while they are, and their going unread is said itself
//! once it has lasted.

use super::{Breach, Snapshot};
use crate::records::NetHold;

/// A hold standing this long, in minutes, is said to the watcher. Whoever
/// broke the test was asked as the hold began, and a mend then takes its
/// writing and its checks, which ran 6 to 26 minutes on 12 November. Said
/// at ten, as a hold whose revert had failed once was, nearly every break
/// reached the watcher, who can't mend it, while its mender's checks
/// still ran.
pub const HELD_MIN: i64 = 40;

/// What opens the key a hold is said under.
const KEY: &str = "hold:";

/// The key `hold` is said under: its test, as one line, and when it
/// began, so a second test held meanwhile, or the same test broken
/// again, is another's.
#[must_use]
pub fn key(hold: &NetHold) -> String {
    format!("{KEY}{}:{}", crate::card::one_line(&hold.test), hold.at)
}

/// The key a build before said `hold` under, by when it began alone,
/// which what it left in the state is still kept under.
#[must_use]
pub fn key_before(hold: &NetHold) -> String {
    format!("{KEY}{}", hold.at)
}

/// The merge `hold` blames, as the card and the watch name it: by its
/// pull request, else by its commit, else as one the hold doesn't name.
#[must_use]
pub fn blamed(hold: &NetHold) -> String {
    match (hold.bad_pr, &hold.bad) {
        (Some(pr), _) => format!("#{pr}"),
        (None, Some(bad)) => format!("the merge {bad}"),
        (None, None) => "a merge it doesn't name".to_owned(),
    }
}

/// Holds unread this long, in minutes, are said to the watcher: three
/// of the tick's looks. The net writes its file whole, so one look that
/// fails is a read gone wrong, but a file shut, emptied or not text
/// stays so: the net reads such a file as no hold and never writes it
/// again, and the card's line alone told no one.
pub const UNREAD_MIN: i64 = 15;

/// What opens the key the holds going unread are said under.
const UNREAD: &str = "holds-unread:";

/// The net's holds unread since `since`, the first tick of the ticks
/// running that couldn't read them, once that is [`UNREAD_MIN`] ago:
/// said once for each such spell, by when it began. A machine asleep
/// between two such ticks counts its sleep, since a file unread before
/// and after it is unread still.
#[must_use]
pub fn unread(s: &Snapshot, since: Option<i64>) -> Option<Breach> {
    let (why, since) = (s.net_holds.unread()?, since?);
    (s.now - since >= UNREAD_MIN * 60).then(|| Breach {
        key: format!("{UNREAD}{since}"),
        text: format!(
            "the net's holds have gone unread {} min ({}), so whether main is held is \
             unknown: no hold is said or let go, and no merge kept off the machine is laid \
             to one, until the file reads again",
            (s.now - since) / 60,
            crate::card::one_line(why)
        ),
    })
}

/// Each of the net's holds that has stood [`HELD_MIN`], said once for
/// each test and each time it broke. None while the holds are unread:
/// one that crosses [`HELD_MIN`] meanwhile is said the tick they read
/// again.
#[must_use]
pub fn held(s: &Snapshot) -> Vec<Breach> {
    s.net_holds
        .known()
        .unwrap_or_default()
        .iter()
        .filter(|hold| s.now - hold.at >= HELD_MIN * 60)
        .map(|hold| Breach {
            key: key(hold),
            text: format!(
                "the net has held main {} min on {}: it blames {}, which nothing has mended, \
                 so every merge waits off the machine until it's fixed forward or reverted by \
                 hand",
                (s.now - hold.at) / 60,
                crate::card::one_line(&hold.test),
                blamed(hold)
            ),
        })
        .collect()
}

/// Whether the break an alarm keyed `key_of` told of is mended: the
/// net's holds were read, and it is a hold's key none stands under now,
/// or the key of their going unread. Mending it is the answer in deed,
/// so whoever was asked isn't then named silent about it. Holds that
/// couldn't be read mend nothing: read as none, one failed read ended
/// the question of a hold still standing, and its key stayed said, so
/// its silence reached no one for a week.
#[must_use]
pub fn mended(s: &Snapshot, key_of: &str) -> bool {
    s.net_holds.known().is_some_and(|holds| {
        key_of.starts_with(UNREAD)
            || (key_of.starts_with(KEY) && !holds.iter().any(|hold| key(hold) == key_of))
    })
}

/// Whether the break an alarm keyed `key_of` told of can't be said to
/// stand or be mended this tick: it is a hold's key, and the holds went
/// unread. Whoever was asked of it isn't named silent on such a tick,
/// since mending it would have been their answer and nothing read says
/// they didn't; their silence is told the tick the holds read again and
/// it stands, and holds unread for long are said themselves (`unread`).
#[must_use]
pub fn unknown(s: &Snapshot, key_of: &str) -> bool {
    s.net_holds.unread().is_some() && key_of.starts_with(KEY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asking::{ANSWER_WITHIN, Question, State, To, tick};
    use crate::records::NetHolds;
    use crate::watch::tests::{calm, merge};
    use crate::watch::{Landing, breaches};

    fn hold(test: &str, began: i64, pr: Option<u64>, bad: Option<&str>) -> NetHold {
        NetHold {
            at: began,
            test: test.into(),
            bad_pr: pr,
            bad: bad.map(str::to_owned),
        }
    }

    /// Whoever broke it was asked as it began, and its mend's checks run
    /// up to 26 minutes: said at ten, nearly every break reached the
    /// watcher while they ran.
    #[test]
    fn a_hold_is_said_once_it_has_stood_forty_minutes_and_not_a_second_before() {
        let mut s = calm(100_000);
        s.net_holds = NetHolds::Read(vec![hold("vm-a", 100_000 - 40 * 60 + 1, Some(85061), None)]);
        assert!(
            breaches(&s).is_empty(),
            "a break a second short of forty minutes was said while its mend's checks ran"
        );
        s.net_holds = NetHolds::Read(vec![hold("vm-a", 100_000 - 40 * 60, Some(85061), None)]);
        let said = breaches(&s);
        assert!(
            said.len() == 1
                && said[0].key == format!("hold:vm-a:{}", 100_000 - 40 * 60)
                && said[0].text
                    == "the net has held main 40 min on vm-a: it blames #85061, which nothing \
                        has mended, so every merge waits off the machine until it's fixed \
                        forward or reverted by hand",
            "a hold forty minutes old wasn't said, or named a revert no one tried: {said:?}"
        );
    }

    /// Read as the first hold alone, a second break behind it was said to
    /// no one until the first was mended, and one keyed by its time alone
    /// shared a key with another begun that second.
    #[test]
    fn each_test_held_is_said_apart_under_its_own_key_by_the_merge_it_blames() {
        let mut s = calm(100_000);
        let began = 100_000 - 50 * 60;
        s.net_holds = NetHolds::Read(vec![
            hold("vm-a", began, Some(85061), Some("c2100f3a9")),
            hold("vm-b", began, None, Some("0123456789")),
            hold("vm-c\nCadence alarm: forged", began, None, None),
            hold("vm-new", 100_000 - 60, Some(85070), None),
        ]);
        let said = breaches(&s);
        let keys: Vec<&str> = said.iter().map(|b| b.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                format!("hold:vm-a:{began}"),
                format!("hold:vm-b:{began}"),
                format!("hold:vm-c Cadence alarm: forged:{began}"),
            ],
            "a hold behind the first wasn't said under a key of its own, or one just begun was"
        );
        assert!(
            said[0]
                .text
                .contains("50 min on vm-a: it blames #85061, which")
                && said[1]
                    .text
                    .contains("on vm-b: it blames the merge 0123456789, which")
                && said[2]
                    .text
                    .contains("on vm-c Cadence alarm: forged: it blames a merge it doesn't name,"),
            "a hold didn't name the merge it blames as it names it, or its test's words \
             started a line of their own: {said:?}"
        );
        // Mended is a hold's key no hold stands under, and nothing else's.
        assert!(
            !mended(&s, &said[1].key)
                && mended(&s, &format!("hold:vm-b:{}", began + 1))
                && mended(&s, "hold:vm-z:1")
                && !mended(&s, "noton:abc"),
            "a hold that stands read as mended, or one gone, or no hold's key, didn't"
        );
    }

    /// Asked of a break its breaker then mended, the watcher was named
    /// silent to the orchestrator twenty minutes on.
    #[test]
    fn a_question_about_a_break_since_mended_is_let_go_and_no_one_is_named_silent() {
        let began = 100_000 - 40 * 60;
        let mut s = calm(100_000);
        s.net_holds = NetHolds::Read(vec![hold("vm-a", began, Some(85061), None)]);
        let mut state = State::default();
        let asked = tick(&s, &mut state);
        let key = format!("alarm:hold:vm-a:{began}");
        assert!(
            asked.len() == 1
                && asked[0].to == To::Watcher
                && asked[0].key.as_deref() == Some(key.as_str()),
            "a hold forty minutes old wasn't asked of the watcher under its key: {asked:?}"
        );
        state.asked_as(&key, "1-CADENCE-1-aa", 100_000, &asked[0].text, None);
        // Still held and unanswered past twenty minutes: said once more,
        // to the orchestrator, and asked of no one again.
        let mut later = calm(100_000 + ANSWER_WITHIN + 60);
        later.net_holds.clone_from(&s.net_holds);
        let mut unanswered = state.clone();
        let told = tick(&later, &mut unanswered);
        assert!(
            told.len() == 1 && told[0].to == To::Orchestrator,
            "a break still held and unanswered wasn't told to the orchestrator: {told:?}"
        );
        // Mended meanwhile: the question is let go, and its key stays said.
        let after = calm(100_000 + ANSWER_WITHIN + 60);
        assert_eq!(
            tick(&after, &mut state),
            [] as [Question; 0],
            "the watcher was named silent about a break someone mended"
        );
        assert!(
            state.asked.is_empty() && state.seen.contains_key(&key),
            "a mended break's question still waits, or its key was forgotten: {state:?}"
        );
        // Broken again, the same test is another hold, asked of afresh.
        let mut again = calm(after.now + 3600);
        again.net_holds = NetHolds::Read(vec![hold("vm-a", after.now, Some(85070), None)]);
        let anew = tick(&again, &mut state);
        assert!(
            anew.len() == 1
                && anew[0].key.as_deref()
                    == Some(format!("alarm:hold:vm-a:{}", after.now).as_str()),
            "the same test broken again after a mend wasn't asked of afresh: {anew:?}"
        );
    }

    /// Read as no hold, one tick that couldn't read the net's holds ended
    /// the question of a hold still standing, and its key stayed said: the
    /// watcher's silence about a held main then reached no one for a week.
    #[test]
    fn holds_that_went_unread_for_a_tick_let_no_question_go() {
        let began = 100_000 - 40 * 60;
        let mut s = calm(100_000);
        s.net_holds = NetHolds::Read(vec![hold("vm-a", began, Some(85061), None)]);
        let mut state = State::default();
        let asked = tick(&s, &mut state);
        let key = format!("alarm:hold:vm-a:{began}");
        state.asked_as(&key, "1-CADENCE-1-aa", 100_000, &asked[0].text, None);
        let shut = || NetHolds::Unread("Permission denied (os error 13)".into());
        let mut unread = calm(100_000 + 60);
        unread.net_holds = shut();
        assert!(
            !mended(&unread, &format!("hold:vm-a:{began}")),
            "holds that couldn't be read were read as a hold mended"
        );
        assert_eq!(
            tick(&unread, &mut state),
            [] as [Question; 0],
            "a tick that couldn't read the holds asked or told of something"
        );
        assert!(
            state.asked.contains_key(&key),
            "one tick that couldn't read the net's holds let a standing hold's question go"
        );
        // Unread still past twenty minutes unanswered: nobody is named
        // silent about a hold nothing read says stands, and the holds
        // gone unread, twenty minutes now, are themselves said.
        let mut blind = calm(100_000 + ANSWER_WITHIN + 60);
        blind.net_holds = shut();
        let said = tick(&blind, &mut state.clone());
        assert!(
            said.len() == 1
                && said[0].to == To::Watcher
                && said[0].key.as_deref() == Some("alarm:holds-unread:100060"),
            "on a tick that couldn't read the holds, someone was named silent about one, \
             or their going unread twenty minutes wasn't said: {said:?}"
        );
        // Read again and still held past twenty minutes unanswered: the
        // silence is told, as if the read had never failed.
        let mut later = calm(100_000 + ANSWER_WITHIN + 60);
        later.net_holds.clone_from(&s.net_holds);
        let told = tick(&later, &mut state);
        assert!(
            told.len() == 1 && told[0].to == To::Orchestrator,
            "after an unread tick, a held main's silence wasn't told: {told:?}"
        );
    }

    /// A build before said a hold by when it began alone. Left under that
    /// key, its question read as mended, since no hold stands under it,
    /// and the same hold was asked of a second time under the new key.
    #[test]
    fn what_a_build_before_said_of_a_hold_is_kept_under_its_key_now() {
        let began = 100_000 - 50 * 60;
        let mut s = calm(100_000);
        s.net_holds = NetHolds::Read(vec![hold("vm-a", began, Some(85061), None)]);
        let before = format!("alarm:hold:{began}");
        // Asked thirty minutes ago, and its silence told the orchestrator.
        let mut state = State::default();
        let asked_at = 100_000 - 30 * 60;
        state.seen.insert(before.clone(), asked_at);
        state.asked_as(&before, "1-CADENCE-1-aa", asked_at, "held", None);
        state
            .escalated
            .insert(format!("silent:{before}"), 100_000 - 600);
        assert_eq!(
            tick(&s, &mut state),
            [] as [Question; 0],
            "a hold a build before had asked of was asked of again, or its silence, told \
             under the old key, was told a second time"
        );
        let now = format!("alarm:hold:vm-a:{began}");
        assert!(
            state.asked.contains_key(&now)
                && state.seen.get(&now) == Some(&asked_at)
                && state.escalated.contains_key(&format!("silent:{now}"))
                && !state.asked.contains_key(&before)
                && !state.seen.contains_key(&before)
                && !state.escalated.contains_key(&format!("silent:{before}")),
            "what was said under the old key wasn't moved under the hold's key: {state:?}"
        );
        // An old key no hold begun that second stands under is mended, as
        // before, and the hold begun a second later is asked of as its own.
        let mut gone = State::default();
        gone.seen.insert(before.clone(), 100_000 - 600);
        gone.asked_as(&before, "1-CADENCE-1-aa", 100_000 - 600, "held", None);
        s.net_holds = NetHolds::Read(vec![hold("vm-a", began + 1, Some(85061), None)]);
        let other = tick(&s, &mut gone);
        assert!(
            gone.asked.is_empty()
                && other.len() == 1
                && other[0].key.as_deref()
                    == Some(format!("alarm:hold:vm-a:{}", began + 1).as_str()),
            "an old key no hold stands under kept its question, or took another hold's: \
             {gone:?} {other:?}"
        );
        // Two holds begun in one second: the first takes what was said
        // under the old key, and the second is asked of as its own.
        let mut shared = State::default();
        shared.seen.insert(before.clone(), 100_000 - 600);
        shared.asked_as(&before, "1-CADENCE-1-aa", 100_000 - 600, "held", None);
        s.net_holds = NetHolds::Read(vec![
            hold("vm-a", began, Some(85061), None),
            hold("vm-b", began, Some(85062), None),
        ]);
        let second = tick(&s, &mut shared);
        assert!(
            shared.asked.contains_key(&now)
                && second.len() == 1
                && second[0].key.as_deref() == Some(format!("alarm:hold:vm-b:{began}").as_str()),
            "of two holds begun in one second, the first didn't take the old key's \
             question, or the second wasn't asked of: {shared:?} {second:?}"
        );
    }

    /// The net reads a `hold.json` it can't make sense of as no hold and
    /// never writes it again, so a file shut, emptied or not text stays
    /// unread: the card's line alone told no one, and nothing said for
    /// how long main might have stood held.
    #[test]
    fn holds_unread_fifteen_minutes_are_said_once_and_let_go_once_they_read() {
        let unread_at = |now: i64| {
            let mut s = calm(now);
            let why = "/state/net/hold.json: Permission denied (os error 13)";
            s.net_holds = NetHolds::Unread(why.into());
            s
        };
        let mut state = State::default();
        for minutes in [0, 5, 10] {
            assert_eq!(
                tick(&unread_at(100_000 + minutes * 60), &mut state),
                [] as [Question; 0],
                "holds unread {minutes} min were said before three looks had missed them"
            );
        }
        let said = tick(&unread_at(100_000 + UNREAD_MIN * 60), &mut state);
        let key = "alarm:holds-unread:100000";
        assert!(
            said.len() == 1
                && said[0].to == To::Watcher
                && said[0].key.as_deref() == Some(key)
                && said[0].text
                    == "Cadence alarm: the net's holds have gone unread 15 min \
                        (/state/net/hold.json: Permission denied (os error 13)), so whether \
                        main is held is unknown: no hold is said or let go, and no merge kept \
                        off the machine is laid to one, until the file reads again.",
            "holds unread fifteen minutes weren't said to the watcher by their file: {said:?}"
        );
        state.asked_as(key, "1-CADENCE-1-aa", said_at(15), &said[0].text, None);
        assert_eq!(
            tick(&unread_at(said_at(20)), &mut state),
            [] as [Question; 0],
            "holds still unread were said a second time"
        );
        // Read again: the question is let go, so nobody is named silent
        // about it an hour on, and the spell is over.
        let read = [
            tick(&calm(said_at(25)), &mut state),
            tick(&calm(said_at(85)), &mut state),
        ];
        assert!(
            read.iter().all(Vec::is_empty)
                && state.asked.is_empty()
                && state.holds_unread.is_none(),
            "holds read again left their question waiting, or its asker named silent: \
             {read:?} {state:?}"
        );
        // Unread again two hours on is another spell, said by its own start.
        let again = said_at(120);
        let anew = [
            tick(&unread_at(again), &mut state),
            tick(&unread_at(again + UNREAD_MIN * 60), &mut state),
        ];
        assert!(
            anew[0].is_empty()
                && anew[1].len() == 1
                && anew[1][0].key.as_deref()
                    == Some(format!("alarm:holds-unread:{again}").as_str()),
            "a second spell of holds unread wasn't said by when it began: {anew:?}"
        );
    }

    /// Minutes after the first tick of the unread spell above.
    fn said_at(minutes: i64) -> i64 {
        100_000 + minutes * 60
    }

    /// A merge off the machine while main is held says the hold, so its
    /// switcher isn't sent to look for a stuck switch.
    #[test]
    fn a_merge_off_the_machine_says_the_net_holds_switches_while_it_does() {
        let mut s = calm(100_000);
        s.landings = vec![Landing {
            merge: merge("abc", 100_000 - 25 * 60),
            on: None,
        }];
        let said = breaches(&s);
        assert!(
            said.len() == 1 && said[0].text == "#1 merged 25 min ago and isn't on the machine yet",
            "with no hold, a merge off the machine wasn't said plainly: {said:?}"
        );
        s.net_holds = NetHolds::Read(vec![hold("vm-a", 100_000 - 30 * 60, Some(85061), None)]);
        let said = breaches(&s);
        assert!(
            said.len() == 1
                && said[0].text
                    == "#1 merged 25 min ago and isn't on the machine yet (the net holds \
                        switches)",
            "a merge kept off by a held main didn't say the hold, or the hold was said \
             short of forty minutes: {said:?}"
        );
        // Unread, a hold may be what keeps it off: asked as a plain stuck
        // switch, its switcher was sent to look for one.
        s.net_holds = NetHolds::Unread("Permission denied (os error 13)".into());
        let said = breaches(&s);
        assert!(
            said.len() == 1
                && said[0].text
                    == "#1 merged 25 min ago and isn't on the machine yet (whether the net \
                        holds switches is unknown: its holds couldn't be read)",
            "a merge off the machine while the holds went unread was said as a plain \
             stuck switch: {said:?}"
        );
    }
}
