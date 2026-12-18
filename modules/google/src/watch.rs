//! The account as it stands: one look reads who's signed in, gets a token,
//! asks for the meetings and the mail that wants Joel, and every few
//! minutes the documents he looked at lately, Drive's own places and how
//! each series of meetings repeats, and says how it all stands; an answer to an
//! invitation, a meeting cancelled or moved, and mail marked read or
//! archived, are asked the same way, and change what's held at once. A
//! Drive folder is listed, and a file downloaded, only when the shell
//! asks.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;

use jiff::{Timestamp, Zoned};
use serde_json::Value;

use crate::account::{self, Missing};
use crate::api::{Google, MAKES_MEETINGS, READS_MEETINGS, Refused};
use crate::calendar::{self, Answer};
use crate::done::{self, Done, Went};
use crate::drive::{self, Document, Kind, Place};
use crate::mail::{self, Mail};
use crate::meet::{self, Call};
use crate::state::{Made, Standing, State};
use crate::token::Keeper;

mod drive_acts;
mod mail_acts;
mod rest;

pub struct Watch {
    pub google: Google,
    pub credentials: PathBuf,
    /// The program that prints the keyring's sign-in, read over the file
    /// at `credentials` while it holds one (account.rs).
    pub keyring: Option<PathBuf>,
    /// The account to ask as, or the file's default.
    pub account: Option<String>,
    /// The sign-in last read, which stands while the keyring can't be
    /// read: nothing says Joel signed out, and one restart beside the
    /// keyring's left the calendar empty twelve minutes (2026-11-14).
    last: RefCell<Option<account::Account>>,
    /// Whether the keyring couldn't be read with no sign-in to stand in.
    unread: Cell<bool>,
    keeper: Keeper,
    state: State,
    /// The calendars Joel may change events on, as last heard.
    writable: Vec<String>,
    /// The mail marked read since it was last looked at, so marking one
    /// unread again brings it back at once, before Gmail lists it again.
    read: Vec<Mail>,
    /// When the documents were last heard, in milliseconds since the
    /// epoch, or none since the account was last gone.
    documented: Option<i64>,
    /// When Drive's places were last asked for, as `documented` is.
    placed: Option<i64>,
    /// When the meetings held and the mail lately were last heard, the
    /// same way.
    recalled: Option<i64>,
    /// How each series of meetings repeats, by its id, as its rule's lines
    /// were last heard, and when.
    rules: HashMap<String, (Vec<String>, i64)>,
    /// The meeting codes of the Meet calls the shell follows, and when it
    /// last said so, in milliseconds since the epoch.
    followed: Vec<String>,
    followed_at: i64,
    /// How many times running Meet couldn't be asked about a call.
    calls_failed: u32,
    /// Mail gone from what wants Joel whose labels Gmail couldn't be asked
    /// for, and when it went, to ask again on the next look (done.rs).
    departed: Vec<(Mail, i64)>,
    /// When the rest of the unread inbox was last said wanted, or none
    /// while it isn't (rest.rs).
    rest_wanted: Option<i64>,
}

/// How long a follow lasts unless the shell says it again: a little over
/// the minute it says it in while it follows any (Following.js's RENEW),
/// so a shell that went away, or restarted, leaves no call asked about all
/// call long.
const FOLLOW_LASTS: i64 = 90_000;

/// How long the documents are kept before Drive is asked again: what Joel
/// looked at lately moves when he opens one, seldom within minutes, and
/// it's three asks each time.
const DOCUMENTS_EVERY: i64 = 5 * 60 * 1000;

/// How long Drive's places are kept before Drive is asked again: as long
/// as the documents, so Drive's Recent moves with Docs', and Starred,
/// Shared with Me and the shared drives, which change only as someone
/// stars or shares, are never staler than it. It's four asks each time,
/// far inside what Drive lets one account ask a minute.
const PLACES_EVERY: i64 = DOCUMENTS_EVERY;

/// How long a series' rule is kept before Google is asked again: one
/// seldom changes, and it's an ask for each series.
const RULES_EVERY: i64 = DOCUMENTS_EVERY;

/// How long the meetings held and the mail lately are kept before Google
/// is asked again: a person's Recent moves only as Joel sends, reads or
/// holds something, and today's meetings that end come with the look.
const RECALLED_EVERY: i64 = 3 * DOCUMENTS_EVERY;

impl Watch {
    pub fn new(google: Google, credentials: PathBuf, account: Option<String>) -> Watch {
        Watch {
            google,
            credentials,
            keyring: None,
            account,
            last: RefCell::new(None),
            unread: Cell::new(false),
            keeper: Keeper::default(),
            state: State::default(),
            writable: Vec::new(),
            read: Vec::new(),
            documented: None,
            placed: None,
            recalled: None,
            rules: HashMap::new(),
            followed: Vec::new(),
            followed_at: 0,
            calls_failed: 0,
            departed: Vec::new(),
            rest_wanted: None,
        }
    }

    /// Follows the Meet calls of these codes, as the shell names the ones
    /// open in windows of their own, and says who's in each now.
    pub fn follow(&mut self, codes: Vec<String>, now: &Zoned) -> &State {
        self.followed_at = now.timestamp().as_millisecond();
        // The same calls said again only keep them followed, so a Meet
        // that can't be asked is still asked only as often as it allows.
        if codes == self.followed {
            return &self.state;
        }
        self.followed = codes;
        self.calls(now)
    }

    /// Whether any call is followed at `now`, which wants Meet asked more
    /// often than the calendar is, since people come and go by the minute;
    /// a follow the shell hasn't said again lately is let go.
    pub fn following(&mut self, now: &Zoned) -> bool {
        if now.timestamp().as_millisecond() - self.followed_at > FOLLOW_LASTS {
            self.followed.clear();
            self.state.calls.clear();
        }
        !self.followed.is_empty()
    }

    /// The address of the account signed in, as Google last said it in
    /// the calendar list, never as any record or file names it.
    pub fn signed_in_as(&self) -> Option<&str> {
        self.state.signed_in.as_deref()
    }

    /// How many times running Meet couldn't be asked, so it's asked less
    /// often until it answers, as the calendar is.
    pub fn calls_failed(&self) -> u32 {
        self.calls_failed
    }

    /// Who's in each call followed, as Meet says now. A sign-in without
    /// the scope to read calls isn't asked of Meet at all, and says so; a
    /// call Meet couldn't be asked about keeps what it said last.
    pub fn calls(&mut self, now: &Zoned) -> &State {
        let granted = self
            .signed_in()
            .is_ok_and(|account| account.grants(READS_MEETINGS));
        let held = std::mem::take(&mut self.state.calls);
        let mut calls = Vec::new();
        for code in self.followed.clone() {
            let was = held.iter().find(|call| call.code == code).cloned();
            let call = if granted {
                match self.asking(now, |google, token| in_call(google, token, &code)) {
                    Ok(call) => {
                        self.calls_failed = 0;
                        // Said as the count rises, never every half
                        // minute, and with nothing of the call: whether
                        // Meet ever lists someone so isn't known.
                        if call.unnamed > was.as_ref().map_or(0, |was| was.unnamed) {
                            eprintln!(
                                "<5>Meet lists {} in a call with no name or no time they \
                                 joined at, counted and not named",
                                call.unnamed
                            );
                        }
                        call
                    }
                    Err(Looked::Refused(Refused::Unreachable(why))) => {
                        // Said the first time only, not every half minute.
                        if self.calls_failed == 0 {
                            eprintln!("<4>{why}");
                        }
                        self.calls_failed = self.calls_failed.saturating_add(1);
                        was.unwrap_or(Call {
                            code: code.clone(),
                            granted,
                            ..Call::default()
                        })
                    }
                    Err(looked) => {
                        self.fell(looked, self.state.account);
                        return &self.state;
                    }
                }
            } else {
                Call {
                    code: code.clone(),
                    granted,
                    ..Call::default()
                }
            };
            calls.push(call);
        }
        self.state.calls = calls;
        &self.state
    }

    /// How the account stands at `now`, asking Google if it's signed in.
    /// Unreachable, what was held is kept, with when it was heard. The
    /// mail is asked after the meetings, so Gmail failing alone keeps the
    /// mail held and costs the meetings nothing. Which calendars Joel may
    /// change events on is asked with the meetings, and kept as last heard
    /// when only that can't be.
    pub fn look(&mut self, now: &Zoned) -> &State {
        let (from, to) = calendar::window(now);
        match self.asking(now, |google, token| google.events(token, from, to)) {
            Ok(mut answer) => {
                let listed_as = self.asked_as();
                match self.asking(now, Google::writable) {
                    Ok(calendars) => {
                        self.writable = calendars.writable;
                        // Each ask reads the sign-in afresh, so one pi
                        // changed between them would put one account's
                        // address beside another's meetings: none is kept.
                        self.state.signed_in =
                            calendars.primary.filter(|_| self.asked_as() == listed_as);
                    }
                    // Whose account answered isn't known this look, so
                    // nothing that needs it is said of it.
                    Err(Looked::Refused(Refused::Unreachable(why))) => {
                        eprintln!("<4>{why}");
                        self.state.signed_in = None;
                    }
                    Err(looked) => {
                        self.fell(looked, Standing::Unreachable);
                        return &self.state;
                    }
                }
                answer["writable"] = Value::from(self.writable.clone());
                answer["series"] = self.ruled(&answer, now);
                self.state.account = Standing::Ready;
                self.state.meet.granted = self.makes_meetings();
                self.state.meetings = calendar::meetings(&answer, now.time_zone());
                self.meetings_done(now.timestamp().as_millisecond());
                self.state.heard = Some(now.timestamp().as_millisecond());
            }
            Err(looked) => {
                self.fell(looked, Standing::Unreachable);
                return &self.state;
            }
        }
        let held = std::mem::take(&mut self.state.mail);
        match self.asking(now, |google, token| wanted(google, token, &held)) {
            Ok((found, unread)) => {
                // What left before and couldn't be asked about is asked
                // again, unless it wants Joel again.
                let went = now.timestamp().as_millisecond();
                let left: Vec<(Mail, i64)> = held
                    .into_iter()
                    .map(|mail| (mail, went))
                    .chain(std::mem::take(&mut self.departed))
                    .filter(|(was, _)| !found.iter().any(|mail| mail.id == was.id))
                    .collect();
                self.state.mail = found;
                self.state.unread = unread;
                // What Gmail lists now says what's unread, any marked
                // unread again from elsewhere included.
                self.read.clear();
                if !self.left(left, now) {
                    return &self.state;
                }
            }
            Err(Looked::Refused(Refused::Unreachable(why))) => {
                eprintln!("<4>{why}");
                self.state.mail = held;
            }
            Err(looked) => {
                self.fell(looked, Standing::Unreachable);
                return &self.state;
            }
        }
        let at = now.timestamp().as_millisecond();
        let wanting = &self.state.mail;
        self.state.finished.retain(|mail| {
            mail.done.is_some_and(|done| at - done.at < done::KEPT)
                && !wanting.iter().any(|wants| wants.id == mail.id)
        });
        self.look_for_rest(now);
        if self
            .documented
            .is_none_or(|heard| at - heard >= DOCUMENTS_EVERY)
        {
            match self.asking(now, recently) {
                Ok(found) => {
                    self.state.documents = found;
                    self.documented = Some(at);
                }
                // Drive failing alone keeps the documents held, and costs
                // the meetings and the mail nothing.
                Err(Looked::Refused(Refused::Unreachable(why))) => eprintln!("<4>{why}"),
                Err(looked) => self.fell(looked, Standing::Unreachable),
            }
        }
        if self.state.account == Standing::Ready
            && self.placed.is_none_or(|heard| at - heard >= PLACES_EVERY)
        {
            self.place(now);
        }
        if self.state.account == Standing::Ready
            && self
                .recalled
                .is_none_or(|heard| at - heard >= RECALLED_EVERY)
        {
            self.recall(now);
        }
        &self.state
    }

    /// Asks Drive what each of its places holds. Each is asked on its own,
    /// so one Drive won't answer keeps what was held of it until the next
    /// time, five minutes on, and costs the rest nothing.
    fn place(&mut self, now: &Zoned) {
        self.placed = Some(now.timestamp().as_millisecond());
        for place in Place::ALL {
            match self.asking(now, |google, token| google.place(token, place)) {
                Ok(answer) => self.state.drive.places.hold(place, &answer),
                Err(Looked::Refused(Refused::Unreachable(why))) => eprintln!("<4>{why}"),
                Err(looked) => {
                    self.fell(looked, Standing::Unreachable);
                    return;
                }
            }
        }
        match self.asking(now, Google::drives) {
            Ok(answer) => self.state.drive.places.drives = drive::shared_drives(&answer),
            Err(Looked::Refused(Refused::Unreachable(why))) => eprintln!("<4>{why}"),
            Err(looked) => self.fell(looked, Standing::Unreachable),
        }
    }

    /// Asks for the meetings held in the month before today and the mail
    /// sent or read lately, for a person's Recent. Either failing alone
    /// keeps what was held of it, and costs the rest nothing.
    fn recall(&mut self, now: &Zoned) {
        let (from, to) = calendar::held_window(now);
        let mut heard = true;
        match self.asking(now, |google, token| google.events(token, from, to)) {
            Ok(answer) => self.state.held = calendar::meetings(&answer, now.time_zone()),
            Err(Looked::Refused(Refused::Unreachable(why))) => {
                eprintln!("<4>{why}");
                heard = false;
            }
            Err(looked) => {
                self.fell(looked, Standing::Unreachable);
                return;
            }
        }
        let held = std::mem::take(&mut self.state.lately);
        match self.asking(now, |google, token| lately(google, token, &held)) {
            Ok(found) => self.state.lately = found,
            Err(Looked::Refused(Refused::Unreachable(why))) => {
                eprintln!("<4>{why}");
                self.state.lately = held;
                heard = false;
            }
            Err(looked) => {
                self.fell(looked, Standing::Unreachable);
                return;
            }
        }
        if heard {
            self.recalled = Some(now.timestamp().as_millisecond());
        }
    }

    /// The rule each series in the calendar's answer repeats by, by its
    /// id, asking Google only of one not heard in `RULES_EVERY`. One that
    /// can't be heard now keeps what was heard of it, and one heard of
    /// never says nothing, for now; neither costs the meetings anything.
    fn ruled(&mut self, answer: &Value, now: &Zoned) -> Value {
        let at = now.timestamp().as_millisecond();
        let series = calendar::repeating(answer);
        self.rules.retain(|id, _| series.contains(id));
        for id in series {
            if self
                .rules
                .get(&id)
                .is_some_and(|(_, heard)| at - heard < RULES_EVERY)
            {
                continue;
            }
            match self.asking(now, |google, token| google.recurrence(token, &id)) {
                Ok(lines) => {
                    self.rules.insert(id, (lines, at));
                }
                Err(Looked::Refused(Refused::Unreachable(why))) => eprintln!("<4>{why}"),
                // Signed out since the meetings were heard: the next look
                // says so.
                Err(_) => break,
            }
        }
        self.rules
            .iter()
            .map(|(id, (lines, _))| (id.clone(), Value::from(lines.clone())))
            .collect::<serde_json::Map<_, _>>()
            .into()
    }

    /// Answers the invitation to the meeting `id` as `with`, and holds the
    /// meeting as answered so the shell hears it at once, before the next
    /// look says it again. An answer Google didn't take changes nothing
    /// held, and Google still answering the looks is still ready.
    pub fn answer(&mut self, id: &str, with: Answer, now: &Zoned) -> &State {
        self.given(id, None);
        match self.asking(now, |google, token| google.answer(token, id, with)) {
            // One he declined goes at once, as it will from the next look.
            Ok(()) if with == Answer::No => self.state.meetings.retain(|meeting| meeting.id != id),
            Ok(()) => {
                for meeting in &mut self.state.meetings {
                    if meeting.id == id {
                        meeting.answer = Some(with);
                    }
                }
            }
            Err(looked) => self.fell(looked, self.state.account),
        }
        &self.state
    }

    /// Holds `with` as the answer Joel gave the meeting `id` while Google
    /// is asked, so the shell notes it his at once, as it did itself, and
    /// says how Google has him till it takes it (`answer`).
    pub fn answering(&mut self, id: &str, with: Answer) -> &State {
        self.given(id, Some(with));
        &self.state
    }

    fn given(&mut self, id: &str, with: Option<Answer>) {
        for meeting in &mut self.state.meetings {
            if meeting.id == id {
                meeting.given = with;
            }
        }
    }

    /// Cancels the meeting `id` and lets it go from what's held, so the
    /// shell hears it at once. Only a meeting held as Joel's is cancelled:
    /// deleting one he's only asked to would take it off his calendar alone
    /// and tell nobody, which isn't cancelling it. One Google didn't take
    /// changes nothing held.
    pub fn cancel(&mut self, id: &str, now: &Zoned) -> &State {
        let his = self
            .state
            .meetings
            .iter()
            .any(|meeting| meeting.id == id && meeting.holds);
        if !his {
            eprintln!("<4>a meeting asked to be cancelled isn't one Joel holds");
            return &self.state;
        }
        match self.asking(now, |google, token| google.cancel(token, id)) {
            Ok(()) => self.state.meetings.retain(|meeting| meeting.id != id),
            Err(looked) => self.fell(looked, self.state.account),
        }
        &self.state
    }

    /// Moves the meeting `id` to run from `start` to `end`, through the
    /// calendar Google lets Joel change it on, and holds it moved so the
    /// shell hears it at once. Only a meeting held as one he may change is
    /// moved, and never one lasting all day, whose times are days. One
    /// Google didn't take changes nothing held.
    pub fn reschedule(&mut self, id: &str, start: i64, end: i64, now: &Zoned) -> &State {
        let through = self
            .state
            .meetings
            .iter()
            .find(|meeting| meeting.id == id && !meeting.all_day)
            .and_then(|meeting| meeting.through.clone());
        let (Some(through), Ok(from), Ok(to)) = (
            through,
            Timestamp::from_millisecond(start),
            Timestamp::from_millisecond(end),
        ) else {
            eprintln!("<4>a meeting asked to be moved isn't one Joel may change");
            return &self.state;
        };
        let moved = self.asking(now, |google, token| {
            google.reschedule(token, &through, id, from, to)
        });
        match moved {
            Ok(()) => {
                for meeting in &mut self.state.meetings {
                    if meeting.id == id {
                        meeting.start = start;
                        meeting.end = end;
                    }
                }
                self.state
                    .meetings
                    .sort_by_key(|meeting| (meeting.start, meeting.end));
            }
            Err(looked) => self.fell(looked, self.state.account),
        }
        &self.state
    }

    /// Says of each meeting held whether it's done: ended, at its end.
    fn meetings_done(&mut self, at: i64) {
        for meeting in &mut self.state.meetings {
            meeting.done = (meeting.end <= at).then_some(Done {
                how: Went::Ended,
                at: meeting.end,
            });
        }
    }

    /// Whether Joel's sign-in lets this program make a Meet meeting, read
    /// afresh, since signing in again from pi widens it.
    fn makes_meetings(&self) -> bool {
        self.signed_in()
            .is_ok_and(|account| account.grants(MAKES_MEETINGS))
    }

    /// Which sign-in Google was last asked as, by its app and refresh
    /// token, which differ between accounts and stay put while only its
    /// access token is refreshed.
    fn asked_as(&self) -> Option<(String, String)> {
        self.last
            .borrow()
            .as_ref()
            .map(|account| (account.client_id.clone(), account.refresh_token.clone()))
    }

    /// The account to ask as, read afresh, since pi rewrites its sign-in
    /// with each token it refreshes and with each sign-in.
    fn signed_in(&self) -> Result<account::Account, Missing> {
        let read = account::read(
            self.keyring.as_deref(),
            &self.credentials,
            self.account.as_deref(),
        );
        self.unread.set(false);
        match read {
            Ok(account) => {
                self.last.replace(Some(account.clone()));
                Ok(account)
            }
            Err(Missing::Unreadable) => {
                let last = self.last.borrow().clone();
                self.unread.set(last.is_none());
                last.ok_or(Missing::Unreadable)
            }
            Err(missing) => {
                self.last.replace(None);
                Err(missing)
            }
        }
    }

    /// Whether the last look waited on a keyring that couldn't be read,
    /// which is looked at again each minute rather than less often, as
    /// Google is while it can't be reached.
    pub fn waits_on_keyring(&self) -> bool {
        self.unread.get()
    }

    /// What's held, as the last look or answer left it.
    pub fn held(&self) -> &State {
        &self.state
    }

    /// Says a new Meet meeting is being made, which `make` then does, so
    /// the shell can say so while Google answers.
    pub fn making(&mut self, now: &Zoned) -> &State {
        self.state.meet.made = Some(Made {
            asked: now.timestamp().as_millisecond(),
            link: None,
            failed: false,
        });
        &self.state
    }

    /// Makes the meeting `making` asked for: its link once Google makes
    /// it, or that it couldn't be. A sign-in without Meet's scope isn't
    /// asked of Google at all. Signed out while asking, nothing is held,
    /// and nothing made.
    pub fn make(&mut self, now: &Zoned) -> &State {
        if self.state.meet.made.is_none() {
            return &self.state;
        }
        self.state.meet.granted = self.makes_meetings();
        let link = if self.state.meet.granted {
            match self.asking(now, Google::space) {
                Ok(link) => Some(link),
                Err(looked) => {
                    self.fell(looked, self.state.account);
                    None
                }
            }
        } else {
            None
        };
        if let Some(made) = &mut self.state.meet.made {
            made.failed = link.is_none();
            made.link = link;
        }
        &self.state
    }

    /// What's held once Google didn't answer: nothing, for an account gone
    /// or signed out, since it may not be Joel's to see any more; what was
    /// held, standing as `unreachable` says, when Google couldn't be
    /// reached.
    fn fell(&mut self, looked: Looked, unreachable: Standing) {
        // What Joel saved stays told, being his own files rather than the
        // account's, so the shell can say why one didn't go up.
        let uploads = std::mem::take(&mut self.state.drive.uploads);
        match looked {
            // What was held may not be Joel's to see once the account is
            // back, maybe as another, so mail waiting to be asked about
            // goes too, since its ids would read as gone.
            Looked::Missing => {
                self.state = State::without(Standing::None);
                self.departed.clear();
                self.documented = None;
                self.placed = None;
                self.recalled = None;
            }
            Looked::Refused(Refused::SignedOut) => {
                self.state = State::without(Standing::SignedOut);
                self.departed.clear();
                self.documented = None;
                self.placed = None;
                self.recalled = None;
            }
            Looked::Refused(Refused::Unreachable(why)) => {
                eprintln!("<4>{why}");
                self.state.account = unreachable;
            }
        }
        self.state.drive.uploads = uploads;
    }

    /// Asks Google as the account, with a token it'll take.
    fn asking<T>(
        &mut self,
        now: &Zoned,
        ask: impl Fn(&Google, &str) -> Result<T, Refused>,
    ) -> Result<T, Looked> {
        let account = self.signed_in().map_err(|missing| match missing {
            // Held as when Google can't be reached, since it's back once
            // the keyring is.
            Missing::Unreadable => Looked::Refused(Refused::Unreachable(
                "the sign-in waits on the keyring, which couldn't be read".to_owned(),
            )),
            Missing::NoFile | Missing::NotSignedIn => Looked::Missing,
        })?;
        let at = now.timestamp().as_millisecond();
        let google = &self.google;
        let token = self
            .keeper
            .token(&account, at, |account| google.refresh(account))?;
        match ask(google, &token) {
            // A token that looked fresh but wasn't, as one revoked is:
            // once more, with a new one.
            Err(Refused::SignedOut) => {
                self.keeper.spurn(&token);
                let token = self
                    .keeper
                    .token(&account, at, |account| google.refresh(account))?;
                let again = ask(google, &token);
                // Refused with a token just made, the sign-in itself is no
                // good for the calendar: it waits for a new one.
                if matches!(again, Err(Refused::SignedOut)) {
                    self.keeper.refuse(&account);
                }
                Ok(again?)
            }
            answer => Ok(answer?),
        }
    }
}

/// The call of the meeting `code` as Meet says it: when its conference
/// began and everyone in it, or nobody while none is under way.
fn in_call(google: &Google, token: &str, code: &str) -> Result<Call, Refused> {
    let mut call = Call {
        code: code.to_owned(),
        granted: true,
        ..Call::default()
    };
    if let Some((record, started)) = meet::under_way(&google.conferences(token, code)?) {
        call.known = true;
        call.started = started;
        call.holds(&google.participants(token, &record)?);
    }
    Ok(call)
}

/// The documents of every kind Joel looked at lately, each kind's last
/// first.
fn recently(google: &Google, token: &str) -> Result<Vec<Document>, Refused> {
    let mut found = Vec::new();
    for kind in Kind::ALL {
        found.extend(drive::documents(&google.documents(token, kind)?, kind));
    }
    Ok(found)
}

/// The mail Joel sent or read lately, newest first, each asked for once,
/// as `wanted` asks: what's held isn't asked for again.
fn lately(google: &Google, token: &str, held: &[Mail]) -> Result<Vec<Mail>, Refused> {
    asked(google, token, &google.lately(token)?, held)
}

/// The mail that wants Joel, newest first, and how many in the inbox are
/// unread.
fn wanted(
    google: &Google,
    token: &str,
    held: &[Mail],
) -> Result<(Vec<Mail>, Option<u64>), Refused> {
    let found = asked(google, token, &google.wanting(token)?, held)?;
    Ok((found, mail::unread(&google.inbox(token)?)))
}

/// The mail a search of Gmail's listed, newest first. Mail already held
/// isn't asked for again, since what Gmail lists of it never changes.
fn asked(
    google: &Google,
    token: &str,
    listed: &Value,
    held: &[Mail],
) -> Result<Vec<Mail>, Refused> {
    let mut found = Vec::new();
    for id in mail::listed(listed) {
        if let Some(kept) = held.iter().find(|kept| kept.id == id) {
            found.push(kept.clone());
            continue;
        }
        match google.mail(token, &id) {
            Ok(answer) => found.extend(mail::read(&answer)),
            // Gone between the list and the ask, as mail archived
            // elsewhere is; the next look lists it again if it's not.
            Err(Refused::Unreachable(_)) => {}
            Err(refused) => return Err(refused),
        }
    }
    found.sort_by_key(|mail| std::cmp::Reverse(mail.at));
    Ok(found)
}

enum Looked {
    Missing,
    Refused(Refused),
}

impl From<Refused> for Looked {
    fn from(refused: Refused) -> Looked {
        Looked::Refused(refused)
    }
}
