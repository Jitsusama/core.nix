//! What Slack's daemon, slack-unreads, holds and answers over its socket,
//! in the shell's daemon interface (RSCH-20261029-0E8050, "Daemons: One
//! Interface"), version 1. What every daemon answers alike, `hello`,
//! `health`, `list`, `watch`, `unwatch` and `get` of what it holds, is
//! answered by daemon-serve (../daemon-serve), as every daemon's is; what
//! only Slack can say is answered here: `search` for Joel's words,
//! `around`, a message a search found with the few around it,
//! `posted`, whether a channel's notice was one of its posts or a reply
//! in a thread, and `addressed`, what Joel set in Slack of what's told
//! him and which direct messages are a bot's, as the notices daemon
//! asks both (posted.rs, replied.rs, settings.rs, bots.rs), each
//! asked of Slack on a thread of its own, so one waiting on Slack holds
//! up no other ask.
//!
//! It holds six kinds of record, made from what slack-unreads last
//! heard from Slack (`Daemon::say`): each conversation unread, a
//! `slack-unread:<id>`; each he read last, a `slack-recent:<id>`; the
//! read mark of each conversation named so far, a `slack-seen:<id>`, by
//! which Slack's own notices are read once he's read past them (lib's
//! `unreads::seen`); each
//! message wanting him, a `slack-message:<channel>:<ts>`, done once he's
//! read it in Slack, and Slack's read mark for its conversation, a
//! `slack-read:<channel>` (lib's `messages`); and how asking Slack
//! stands, the one `slack-account:slack`, whose `messages` says
//! `whole` once every message wanting him is held. A record carries
//! its thing under a field named for its kind, as Google's daemon's do,
//! since a conversation has a `kind` of its own; and the timestamp it's
//! ordered by rather than its place, so a new message changes its own
//! record and not every one after it. A record's `heard` is when it last
//! changed, so a look at Slack that finds nothing new tells no watch
//! anything: the connection says the daemon is there, and its watchdog
//! restarts one that hangs, so nothing need be said to show it's alive.
//!
//! Handed the launcher's vocabulary (`Daemon::words`), each conversation
//! unread and each read last is also a `row:<place>:<id>` record, the
//! row Slack's Unread or Recent shows for it, and each message wanting
//! him a row of `slack-messages` with its `drawer:` record beside it
//! (rows.rs), so the shell makes no rows of its own; a `list` or `watch`
//! of rows names its `place`, one or a list, to hear only those, and a
//! drawer is watched by its key while it shows. Without a vocabulary, no
//! rows are made.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use daemon_serve::asks::{Domain, error};
use daemon_serve::serve::{self, Own, Shared};
use serde_json::{Map, Value, json};

use crate::bots::Bots;
use crate::messages::People;
use crate::posted;
use crate::replied::Replies;
use crate::rows::{self, Words};
use crate::search::{self, Failed};
use crate::settings;
use crate::unreads::{Conversation, Said, State, lasting};
use crate::{Account, Refused, Rest, Slack};

/// The kinds this daemon answers for. A `slack-message` a search finds
/// is asked of Slack each time and never held; those held are the
/// messages wanting Joel, which Search Slack's watch, kept for how Slack
/// stands (SlackSearch.qml), passes over.
const DOMAIN: Domain = Domain {
    name: "slack",
    kinds: &[
        "slack-unread",
        "slack-recent",
        "slack-seen",
        "slack-account",
        "slack-message",
        "slack-read",
        "row",
        "drawer",
    ],
    sole: &[],
    named_only: &[],
};

/// The asks only Slack answers, each of which waits on Slack.
const ITS_OWN: &[&str] = &["search", "around", "posted", "addressed"];

/// How many of a channel's newest messages `posted` reads: a post told a
/// moment ago is among them however busy the channel.
const NEWEST: &str = "15";

/// How long the groups Joel is in stand before they're read again: they
/// change seldom, and Slack answers with every group's people.
const GROUPS_STAND: Duration = Duration::from_hours(1);

/// How long after the groups couldn't be read, in a way that may pass,
/// they're asked for again.
const GROUPS_RETRY: Duration = Duration::from_mins(1);

/// Every record what Slack last said makes, in its order: what's unread,
/// those wanting Joel first, then what he read last, then each message
/// wanting him, newest first, then their conversations' read marks, then
/// the account.
/// Only while Slack answered are any conversations said, so an old count
/// is never held as a current one; the messages wanting him are said
/// through Slack refusing or out of reach too, since one unread stays
/// unread until Slack says it was read, and what holds its notice would
/// take one gone for read. With no sign-in, `said` is none, nothing but
/// the account is said, and the account says so. Each is without its `heard`, which the daemon
/// adds as it learns when one changed.
pub fn records(said: Option<&Said>) -> Vec<(String, Value)> {
    fn record(kind: &str, id: &str, thing: Value) -> (String, Value) {
        let key = format!("{kind}:{id}");
        let mut fields = Map::new();
        fields.insert("key".into(), json!(key));
        fields.insert("kind".into(), json!(kind));
        fields.insert(kind.into(), thing);
        (key, Value::Object(fields))
    }
    let shown = |one: &Conversation| {
        json!({
            "id": one.id,
            "name": one.name,
            "kind": one.kind,
            "link": one.link,
        })
    };
    let mut made = Vec::new();
    let standing = match said {
        None => json!("none"),
        Some(said) => json!(said.state),
    };
    if let Some(said) = said.filter(|said| said.state == State::Ok) {
        for one in &said.conversations {
            let mut thing = shown(one);
            thing["count"] = json!(one.count);
            thing["latest"] = json!(one.at);
            made.push(record("slack-unread", &one.id, thing));
        }
        for one in &said.recent {
            let mut thing = shown(one);
            thing["read"] = json!(one.at);
            made.push(record("slack-recent", &one.id, thing));
        }
        for one in &said.seen {
            made.push(record("slack-seen", &one.id, json!(one)));
        }
    }
    if let Some(said) = said {
        for one in &said.messages {
            let id = one.key.strip_prefix("slack-message:").unwrap_or(&one.key);
            made.push(record("slack-message", id, json!(one)));
        }
        for mark in &said.marks {
            made.push(record("slack-read", &mark.channel, json!(mark)));
        }
    }
    // Once every message wanting him is held, the account says so, and
    // only then is one missing from them known read, as after a restart.
    let mut account = json!({"standing": standing});
    if said.is_some_and(|said| said.whole) {
        account["messages"] = json!(WHOLE);
    }
    made.push(record("slack-account", "slack", account));
    made
}

/// What the account's `messages` says once every message wanting Joel is
/// held.
pub const WHOLE: &str = "whole";

/// How asking Slack stands, as the source's word says it.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Stands {
    /// slack-unreads hasn't looked yet.
    #[default]
    Starting,
    /// Nobody is signed in, or Slack refused the sign-in.
    SignedOut,
    Unreachable,
    Answering,
}

impl Stands {
    /// How what Slack last said, or none with no sign-in, stands.
    fn of(said: Option<&Said>) -> Stands {
        match said.map(|said| said.state) {
            None | Some(State::SignedOut) => Stands::SignedOut,
            Some(State::Unreachable) => Stands::Unreachable,
            Some(State::Ok) => Stands::Answering,
        }
    }

    /// The source's word for it and why, as the people daemon says its
    /// sources'.
    fn word(self) -> (&'static str, &'static str) {
        match self {
            Stands::Starting => ("starting", ""),
            Stands::SignedOut => ("signed-out", ""),
            Stands::Unreachable => ("refused", "Slack couldn't be reached"),
            Stands::Answering => ("answering", ""),
        }
    }

    /// Its one source, as daemon-serve is given them: health says its
    /// reason, and every other line its word alone.
    fn sources(self) -> Value {
        let (state, reason) = self.word();
        json!({"slack": {"state": state, "reason": reason}})
    }
}

#[derive(Default)]
struct Held {
    /// Every record as last said, by key, with its `heard`.
    records: BTreeMap<String, Value>,
    /// The words rows are said in, none to make no rows.
    words: Option<Words>,
    /// Each place's rows as last made, so each keeps its order where it
    /// can and a conversation coming first is one row changed, not every
    /// one below it.
    told: rows::Told,
}

impl Held {
    /// Every record what Slack said at `now` makes, in its order, each
    /// with when it last changed, which is kept for the next.
    fn heard(&mut self, said: Option<&Said>, now: u64) -> Vec<Value> {
        let mut made = records(said);
        if let (Some(words), Some(said)) = (self.words.as_ref(), said) {
            made.extend(self.told.records(said, words));
        }
        let mut kept = BTreeMap::new();
        let mut each = Vec::with_capacity(made.len());
        for (key, mut record) in made {
            let heard = match self.records.get(&key) {
                Some(was) if same(was, &record) => was["heard"].as_u64().unwrap_or(now),
                _ => now,
            };
            record["heard"] = json!(heard);
            each.push(record.clone());
            kept.insert(key, record);
        }
        self.records = kept;
        each
    }
}

/// What slack-unreads holds, as the interface serves it.
#[derive(Clone)]
pub struct Daemon {
    shared: Arc<Shared>,
    held: Arc<Mutex<Held>>,
    /// Who each person is, which its rounds fill and its searches read.
    people: People,
}

/// What Slack's own asks are asked with.
#[derive(Default)]
struct Asking {
    credentials: PathBuf,
    origin: String,
    people: People,
    bots: Bots,
    /// What's held, by which a channel is found by its name.
    held: Arc<Mutex<Held>>,
    /// What's kept of the sign-in between asks.
    kept: Mutex<Kept>,
    /// The wait Slack asked of `posted`: a notice comes for each reply
    /// in a thread he follows, so without it a busy thread would ask on
    /// through a wait, a line in the journal each time.
    rest: Rest,
    /// Slack as it's asked for a reply's thread, apart from `rest`.
    replies: Replies,
    /// The wait Slack asked of `addressed` and of reading his groups,
    /// apart from `posted`'s: Slack keeps each method's limit apart,
    /// so reading what he set never costs a notice its answer.
    setting: Rest,
    /// Why what he set couldn't be read, as the journal last said it,
    /// so it says each reason once and not at each ask while it lasts.
    unread: Mutex<Option<String>>,
}

/// What's kept of one sign-in between asks, each dropped where the
/// sign-in is of another person or workspace.
#[derive(Default)]
struct Kept {
    /// The workspace and the person these were read as, by their ids.
    whose: (String, String),
    /// What each channel he set something for is called, by its id,
    /// asked once: none for one Slack won't name to this sign-in.
    named: BTreeMap<String, Option<String>>,
    /// The groups he's in.
    groups: Groups,
    /// What he set, as last read: none until then.
    every: Option<settings::Every>,
    /// What the journal last said of how each channel is set, by its
    /// id, and of them all by none.
    said: BTreeMap<String, String>,
}

impl Kept {
    /// `line` where the journal didn't last say it of `what`, so each
    /// is said once, and again only as what he set changes.
    fn news(&mut self, what: &str, line: String) -> Option<String> {
        let news = self.said.get(what) != Some(&line);
        news.then(|| {
            self.said.insert(what.to_owned(), line.clone());
            line
        })
    }
}

/// The groups Joel is in, by which a post that mentions one is told.
#[derive(Default)]
struct Groups {
    /// Their ids, as last read: none until then.
    ids: Vec<String>,
    /// When they were read, or Slack refused to list them to this
    /// sign-in, which asking again within the hour won't change.
    read: Option<Instant>,
    /// When they were last asked for.
    tried: Option<Instant>,
    /// Why they couldn't be read, as the journal last said it.
    why: Option<String>,
}

impl Groups {
    /// Whether they're to be asked for at `now`: an hour after they
    /// were read, and a minute after any try.
    fn due(&self, now: Instant) -> bool {
        let past = |when: Option<Instant>, stand| {
            when.is_none_or(|when| now.saturating_duration_since(when) >= stand)
        };
        past(self.read, GROUPS_STAND) && past(self.tried, GROUPS_RETRY)
    }

    /// Takes what Slack said of them when asked at `now`, and gives
    /// why they couldn't be read where the journal hasn't just said
    /// so. A failure that may pass leaves those last read standing, to
    /// be tried again a minute on; where Slack refuses to list them to
    /// this sign-in they stand the hour too, none at first.
    fn heard(&mut self, now: Instant, read: Result<Vec<String>, Refused>) -> Option<String> {
        self.tried = Some(now);
        let why = match read {
            Ok(ids) => {
                self.ids = ids;
                self.read = Some(now);
                None
            }
            Err(why) => {
                if lasting(&why).is_some() {
                    self.read = Some(now);
                }
                Some(format!("{why:?}"))
            }
        };
        let news = why.clone().filter(|why| self.why.as_ref() != Some(why));
        self.why = why;
        news
    }
}

/// What the channel `id` is called, without the `#`, or none for a
/// group's direct message and for one Slack won't name to this sign-in,
/// which the journal says by its id and Slack's word for why.
fn channel_called(slack: &Slack, account: &Account, id: &str) -> Result<Option<String>, Refused> {
    let why = match slack.called(account, id) {
        Ok(called) => {
            let name = called.name.strip_prefix('#');
            let name = name.filter(|name| !name.is_empty());
            return Ok(name.map(str::to_owned));
        }
        Err(why) => why,
    };
    if let Some(word) = lasting(&why) {
        eprintln!(
            "<4>Slack won't name the channel {id} that Joel set something for, so it's left \
             out: {word}"
        );
        return Ok(None);
    }
    Err(match why {
        Refused::Unreachable(why) => {
            Refused::Unreachable(format!("{why}, naming the channel {id}"))
        }
        Refused::SignedOut => Refused::SignedOut,
    })
}

/// Listens on `socket`, on threads of its own, for as long as the
/// program runs, or says why it can't and serves nothing. `bots` are
/// those `addressed` says, which the rounds learn.
pub fn listen(socket: &Path, credentials: PathBuf, origin: String, bots: Bots) -> Daemon {
    let daemon = Daemon::new(credentials, origin, bots);
    match serve::listen(socket) {
        Ok(listener) => serve::accept(Arc::clone(&daemon.shared), listener),
        Err(why) => eprintln!("<3>couldn't listen on {}: {why}", socket.display()),
    }
    daemon
}

impl Daemon {
    fn new(credentials: PathBuf, origin: String, bots: Bots) -> Daemon {
        let people = People::default();
        let held = Arc::new(Mutex::new(Held::default()));
        let asking = Asking {
            credentials,
            origin,
            people: people.clone(),
            bots,
            held: Arc::clone(&held),
            ..Asking::default()
        };
        let own: Own = Box::new(move |said| asking.answer(said));
        let shared = Shared::new(DOMAIN, own);
        shared.slow(ITS_OWN);
        // Said as starting until Slack is first asked, as a shell starting
        // the daemon by its socket hears.
        shared.change(Vec::new(), Stands::Starting.sources());
        Daemon {
            shared,
            held,
            people,
        }
    }

    /// Who each person is, for the rounds to name people in and fill, so
    /// a search asks Slack only for those no round has named.
    #[must_use]
    pub fn people(&self) -> People {
        self.people.clone()
    }

    /// Makes ready rows from Slack's next answer on, said in these words.
    pub fn words(&self, words: Words) {
        self.lock().words = Some(words);
    }

    fn lock(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes what Slack said, or none with no sign-in, at `now` in
    /// milliseconds since the epoch: each record that changed is said to
    /// each watch that sees it, each that went as gone, and how Slack
    /// stands whenever that changes. It's said while what's held is still
    /// locked, so two sayings are never told in the other order.
    pub fn say(&self, said: Option<&Said>, now: u64) {
        let mut held = self.lock();
        let records = held.heard(said, now);
        self.shared.change(records, Stands::of(said).sources());
    }
}

impl Asking {
    /// One of Slack's own asks, answered without its id, or none for an
    /// ask that isn't.
    fn answer(&self, said: &Value) -> Option<Value> {
        match said.get("ask").and_then(Value::as_str)? {
            "search" => Some(self.search(said)),
            "around" => Some(self.around(said)),
            "posted" => Some(self.posted(said)),
            "addressed" => Some(self.addressed()),
            _ => None,
        }
    }

    /// What Joel set in Slack, for the notices daemon to judge Slack's
    /// notices by, so no machine types it: the `names` a mention of him
    /// reads as and, by their names without the `#`, the channels he set
    /// to tell him every message, `everyMessage`. Where a channel he set
    /// nothing for tells him every message too, `everyUnset`, those he
    /// set otherwise are `notEvery`. It's read from Slack at each ask,
    /// so what he changes there holds from the next; only a channel's
    /// name is asked once and kept. With it, `bots`: those whose direct
    /// messages are a bot's, by the names Slack's notices give them, as
    /// the rounds have learned them so far (`learning`, bots.rs). The groups he's in are read with
    /// it, an hour apart, for `posted` to tell a post that mentions one
    /// by.
    fn addressed(&self) -> Value {
        let Some(account) = Account::read(&self.credentials) else {
            return error(&Value::Null, "signed-out", "nobody is signed in to Slack");
        };
        let Some(slack) = self.rested(&self.setting) else {
            return error(&Value::Null, "refused", "Slack asked to be left alone");
        };
        let set = self.set(&slack, &account);
        let why = match &set {
            Ok(_) => None,
            Err(Refused::SignedOut) => Some("Slack refused the sign-in".to_owned()),
            Err(Refused::Unreachable(why)) => Some(why.clone()),
        };
        let mut said = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(why) = why.as_ref().filter(|why| said.as_ref() != Some(*why)) {
            eprintln!("<4>couldn't read what Joel set in Slack: {why}");
        }
        *said = why;
        match set {
            Ok(set) => set,
            Err(Refused::SignedOut) => {
                error(&Value::Null, "signed-out", "Slack refused the sign-in")
            }
            Err(Refused::Unreachable(_)) => {
                error(&Value::Null, "refused", "Slack couldn't be reached")
            }
        }
    }

    /// What's kept of `account`'s sign-in: nothing yet, where the last
    /// ask was signed in as another person or to another workspace,
    /// whose channels and groups these aren't.
    fn kept(&self, account: &Account) -> MutexGuard<'_, Kept> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.whose.0 != account.team || kept.whose.1 != account.user {
            *kept = Kept {
                whose: (account.team.clone(), account.user.clone()),
                ..Kept::default()
            };
        }
        kept
    }

    /// Reads the groups he's in where they're due. Where they can't be
    /// read a post is told by his own id alone, and the journal says
    /// why once, and again only as the reason changes.
    fn keep_groups(&self, slack: &Slack, account: &Account) {
        let now = Instant::now();
        if !self.kept(account).groups.due(now) {
            return;
        }
        let said = slack.ask(account, "usergroups.list", &[("include_users", "true")]);
        let read = said.and_then(|said| settings::groups(&said, &account.user));
        if let Some(why) = self.kept(account).groups.heard(now, read) {
            eprintln!("<4>couldn't read the groups Joel is in: {why}");
        }
    }

    /// Whether any of the posts a notice may be names him in Slack's
    /// own markup: by his id, or by a group he's in. The groups are
    /// read here too where they're due and a post mentions any group,
    /// since this daemon may have started again since the notices
    /// daemon last asked what he set, and only then, so no other
    /// notice's answer waits on it.
    fn names(&self, account: &Account, posts: &[&Value]) -> bool {
        let named = |groups: &[String]| {
            let names = |post: &&Value| posted::names(post, &account.user, groups);
            posts.iter().any(names)
        };
        if named(&[]) {
            return true;
        }
        if !posts.iter().any(|post| posted::mentions_a_group(post)) {
            return false;
        }
        if let Some(slack) = self.rested(&self.setting) {
            self.keep_groups(&slack, account);
        }
        named(&self.kept(account).groups.ids)
    }

    /// Slack as one of the notices daemon's asks reaches it, or none
    /// while Slack asked that ask for a wait, `rest`, which was said in
    /// the journal as it began.
    fn rested(&self, rest: &Rest) -> Option<Slack> {
        let slack = Slack::new(self.origin.clone()).resting(rest);
        slack.quiet().is_none().then_some(slack)
    }

    fn set(&self, slack: &Slack, account: &Account) -> Result<Value, Refused> {
        if account.user.is_empty() {
            let nobody = "the sign-in's file says nobody's id";
            return Err(Refused::Unreachable(nobody.into()));
        }
        let every = settings::every(&slack.ask(account, "users.prefs.get", &[])?)?;
        // Kept and said as soon as it's read, whatever of the rest
        // fails, so a channel is never said by settings gone stale.
        {
            let mut kept = self.kept(account);
            if let Some(line) = kept.news("", every.summed()) {
                eprintln!("<5>{line}");
            }
            kept.every = Some(every.clone());
        }
        let me = [("user", account.user.as_str())];
        let names = settings::names(&slack.ask(account, "users.info", &me)?)?;
        let told = self.named(slack, account, every.channels(true))?;
        let untold = if every.unset {
            self.named(slack, account, every.channels(false))?
        } else {
            Vec::new()
        };
        // Last, so groups that can't be read cost nothing of the rest.
        self.keep_groups(slack, account);
        Ok(json!({
            "names": names, "everyMessage": told, "everyUnset": every.unset, "notEvery": untold,
            "bots": self.bots.of(&account.team), "notBots": self.bots.not_bots(&account.team),
            "learning": self.bots.learning(&account.team),
        }))
    }

    /// What the channels of `ids` are called, without the `#`. A group's
    /// direct message is left out, since whatever he set for it, it's
    /// to him. One Slack refuses to name to this sign-in, as one since
    /// deleted, is left out for good, by its id in the journal: asking
    /// again won't name it, and it would fail every read. Any other it
    /// can't name now fails them all, said with its id, since a list
    /// short of a channel he reads every message of would sound its
    /// every post. Nothing is held locked while Slack is asked, so
    /// `posted` never waits on a name.
    fn named<'a>(
        &self,
        slack: &Slack,
        account: &Account,
        ids: impl Iterator<Item = &'a str>,
    ) -> Result<Vec<String>, Refused> {
        let mut names = Vec::new();
        for id in ids {
            let known = self.kept(account).named.get(id).cloned();
            let name = if let Some(name) = known {
                name
            } else {
                let name = channel_called(slack, account, id)?;
                let mut kept = self.kept(account);
                kept.named.insert(id.to_owned(), name.clone());
                name
            };
            names.extend(name);
        }
        Ok(names)
    }

    /// Whether the notice asked of, by its `channel`'s name, its `words`
    /// and `at`, when it came in milliseconds since the epoch, was one of
    /// the channel's posts, as `{"post": true}`, read from its newest
    /// messages, and whether that post names him in Slack's own markup,
    /// `named`, which its words may not show. One that was no post is
    /// looked for among the replies in its threads, and `named` says
    /// the same of the reply found. Nobody signed in is said
    /// first, since no round names a
    /// channel then and the notices daemon asks again of one said
    /// unknown, a channel no round has named yet, as it doesn't of any
    /// other error.
    fn posted(&self, said: &Value) -> Value {
        let text = |field: &str| said.get(field).and_then(Value::as_str).unwrap_or_default();
        let name = text("channel").trim_start_matches('#');
        let Some(account) = Account::read(&self.credentials) else {
            return error(&Value::Null, "signed-out", "nobody is signed in to Slack");
        };
        let named = {
            let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
            channel_named(&held.records, name)
        };
        let Some(id) = named else {
            return error(&Value::Null, "unknown", "no channel by that name yet");
        };
        let Some(slack) = self.rested(&self.rest) else {
            return error(&Value::Null, "refused", "Slack asked to be left alone");
        };
        let at = said.get("at").and_then(Value::as_f64).unwrap_or_default() / 1000.0;
        let query = [("channel", id.as_str()), ("limit", NEWEST)];
        match slack.ask(&account, "conversations.history", &query) {
            Ok(history) => {
                let words = text("words");
                let posts: Vec<_> = posted::posts(&history, words, at).collect();
                if !posts.is_empty() {
                    let named = self.names(&account, &posts);
                    // One that mentions a group may name him by one
                    // that couldn't be read, so isn't said to name nobody.
                    let grouped = posts.iter().any(|post| posted::mentions_a_group(post));
                    if !named && !grouped {
                        self.say_set(&account, &id);
                    }
                    return json!({"post": true, "named": named});
                }
                let origin = self.origin.as_str();
                let replies = &self.replies;
                let reply = replies.found(origin, &account, &id, &history, words, at);
                let named = reply.is_some_and(|reply| self.names(&account, &[&reply]));
                json!({"post": false, "named": named})
            }
            Err(why) => {
                // By its id: a channel's name is a word of Slack's, which
                // the journal holds none of.
                eprintln!("<4>couldn't read the history of the channel {id}: {why:?}");
                error(&Value::Null, "refused", "Slack couldn't be reached")
            }
        }
    }

    /// Says in the journal how Slack has the channel `id` set, where it
    /// told him of a post there that names nobody, as it does of a
    /// channel that tells him every message: what `addressed` read as
    /// no such channel is then seen against what Slack holds for it.
    /// Nothing is said until what he set was read once.
    fn say_set(&self, account: &Account, id: &str) {
        let mut kept = self.kept(account);
        let told = kept.every.as_ref().map(|every| every.told(id));
        if let Some(line) = told.and_then(|told| kept.news(id, told)) {
            eprintln!("<5>{line}");
        }
    }

    /// Slack searched for Joel's words.
    fn search(&self, said: &Value) -> Value {
        let words = said
            .get("words")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let Some(account) = Account::read(&self.credentials) else {
            return error(&Value::Null, "signed-out", "nobody is signed in to Slack");
        };
        if words.is_empty() {
            return json!({"records": []});
        }
        match Slack::new(self.origin.clone()).search(&account, words, &self.people) {
            Ok(found) => json!({"records": found}),
            Err(failed) => refused(&failed),
        }
    }

    /// Each message asked for by its key, found by a search or held, with
    /// the few around it, asked of Slack, in the order asked.
    fn around(&self, said: &Value) -> Value {
        let keys = strings(said, "keys").unwrap_or_default();
        let named: Vec<(&String, (&str, &str))> = keys
            .iter()
            .filter_map(|key| Some((key, search::named(key)?)))
            .collect();
        if named.is_empty() {
            return json!({"records": []});
        }
        let Some(account) = Account::read(&self.credentials) else {
            return error(&Value::Null, "signed-out", "nobody is signed in to Slack");
        };
        let slack = Slack::new(self.origin.clone());
        let mut records = Vec::new();
        for (key, (channel, ts)) in named {
            match slack.around(&account, channel, ts) {
                Ok(near) => records.push(json!({
                    "key": key, "kind": "slack-message", "around": near,
                })),
                Err(failed) => return refused(&failed),
            }
        }
        json!({"records": records})
    }
}

/// The id of the channel held by this name, as Slack's notices name
/// it, among those unread, read last and read past, which hold a
/// channel's with its `#`. A person's direct message is held by their
/// name with none, so one whose name is a channel's never answers for it.
fn channel_named(records: &BTreeMap<String, Value>, name: &str) -> Option<String> {
    records.values().find_map(|record| {
        let kind = record.get("kind").and_then(Value::as_str)?;
        let thing = record.get(kind)?;
        let held = thing.get("name").and_then(Value::as_str)?;
        if held.strip_prefix('#') != Some(name) {
            return None;
        }
        thing.get("id").and_then(Value::as_str).map(str::to_owned)
    })
}

/// Whether two records hold the same, whenever each was heard.
fn same(was: &Value, now: &Value) -> bool {
    let mut was = was.clone();
    if let Some(fields) = was.as_object_mut() {
        fields.remove("heard");
    }
    was == *now
}

/// An ask's list of words, as `keys` is.
fn strings(said: &Value, field: &str) -> Option<Vec<String>> {
    said.get(field).and_then(Value::as_array).map(|each| {
        each.iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    })
}

/// Why Slack said nothing, by the interface's codes: too busy is
/// too-many, which the shell says as "Slack is busy".
fn refused(failed: &Failed) -> Value {
    let id = Value::Null;
    match failed {
        Failed::SignedOut => error(&id, "signed-out", "Slack refused the sign-in"),
        Failed::Busy => error(&id, "too-many", "Slack is busy"),
        Failed::Unreachable(why) => {
            eprintln!("<4>{why}");
            error(&id, "refused", "Slack couldn't be reached")
        }
    }
}

#[cfg(test)]
mod tests;
