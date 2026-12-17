//! One round of the Slack reader, whichever ears it hears through: its two
//! searches, each new message judged where it was said, and what follows
//! from a decision (a record, a stop, a reply, a resume).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use pineapple::deaf::{Deafness, Round, Search};
use pineapple::ears::{Ears, Unread};
use pineapple::gate::{Asked, Gate, Sent, gate};
use pineapple::judged::{self, Judged};
use pineapple::phone;
use pineapple::record::{self, Source};
use pineapple::reply::{self, Post};
use pineapple::resume;
use pineapple::slack::{Message, micros};
use pineapple::vocabulary::Words;
use pineapple::{Context, Decision, Heard, Joel, Platform, Target, Verdict, decide};
use slack_people::Account;

use super::{LOOK_BACK, MICROS, MILLIS, SLACK_RESUMES_LIVE, millis, seconds};

/// The safe word, as its search asks for it.
pub(super) const PHRASE: &str = "pineapple";

/// Joel's tag, as its search asks for it.
pub(super) fn tag(me: &str) -> String {
    format!("<@{me}>")
}

/// What the reader acts with: where replies go, the words they say, and
/// whether its stops, replies and resumes are only written down.
pub(super) struct Reader {
    origin: String,
    words: Words,
    shadow: bool,
    /// Why the record of each stop it couldn't keep couldn't be, as
    /// last said, by the stop's key: so each is said again only
    /// where why differs from what was last said of it, and its line
    /// tried once, however many rounds of this run try to keep it
    /// again. One kept since is forgotten, so a stop weighed again
    /// once kept, as one no second ask agreed with is each round,
    /// is said afresh where it can't be kept again.
    unkept: RefCell<HashMap<String, String>>,
}

impl Reader {
    /// A reader replying at `origin` with `words`, only writing down
    /// what it would do where `shadow`.
    pub(super) fn new(origin: String, words: Words, shadow: bool) -> Reader {
        Reader {
            origin,
            words,
            shadow,
            unkept: RefCell::default(),
        }
    }
}

/// One search of each kind, and each new message judged and written down;
/// what it came to, a refused sign-in before a Slack that couldn't be asked.
/// `me` is Joel's Slack id, and his sign-in, where a reply could be said
/// with it.
///
/// A search whose answer can't be read is never read as far as it reaches,
/// and the round says which search is deaf; the other's messages are
/// judged. The two answers are weighed together first, by ears that may
/// then leave both unread. What it gave is judged as its ears say it may
/// be: messages a second ask agreed with in full, any other only for a
/// stop, which may come from anyone, never for a resume a writer could
/// type. One search
/// unasked leaves the round read in part, counted neither way, though the
/// other's messages are judged, unless it waits on a later page while the
/// other's answer can't be read, which is said as that search deaf; only
/// both unasked, neither waiting, is a round unasked. Either way the next
/// round asks both again, with no rest a poster could stretch.
pub(super) fn round(
    ears: &mut dyn Ears,
    reader: &Reader,
    me: (&str, Option<&Account>),
    state: &Path,
    judged: &mut Judged,
) -> Round {
    let (me, account) = me;
    let joel = Joel {
        slack_ids: vec![me.to_owned()],
        logins: Vec::new(),
        emails: Vec::new(),
    };
    // Checked each round, as a clock set back while it runs leaves a
    // since that would pass over everything said until it caught up.
    if judged.look_back_to(seconds().saturating_sub(LOOK_BACK)) {
        eprintln!(
            "<4>how far Slack was read starts later than ten minutes ago, as a clock set back \
             leaves it, so it reads from ten minutes back"
        );
    }
    let tag = tag(me);
    // A sign-in refused or missing for the first isn't asked for again; an
    // answer that couldn't be read is, so the other may still be heard.
    let now = seconds();
    let (mut phrase, mut tagged) = match ears.search(PHRASE, &judged.back_to(PHRASE, now)) {
        Err(deaf @ Round::Deaf(Deafness::Refused | Deafness::NoSignIn)) => return deaf,
        phrase => (phrase, ears.search(&tag, &judged.back_to(&tag, now))),
    };
    // Before either is judged: what one can't show of how its ears word
    // a text, the two may, and both are then left unread.
    ears.together([(PHRASE, &mut phrase), (tag.as_str(), &mut tagged)]);
    let unread = Round::Deaf(Deafness::Unreadable);
    let answers = [(PHRASE, &phrase), (tag.as_str(), &tagged)];
    let partly = in_part(ears, reader, state, &joel, judged, answers);
    // One search unasked says nothing new of the other, so the round is
    // read in part and counts neither way, but the other's stops are
    // heard as it read them, as is what the first read in part, and it has
    // read as far as they reach; when Slack was read whole stays as it was.
    // The round names the search left unasked unless it waits on a later
    // page, which its ears count.
    let alone = match (&phrase, &tagged) {
        (Ok(read), Err(Round::Unasked)) => Some((PHRASE, read, Search::Tag, tag.as_str())),
        (Err(Round::Unasked), Ok(read)) => Some((tag.as_str(), read, Search::Phrase, PHRASE)),
        _ => None,
    };
    if let Some((query, read, unasked, its)) = alone {
        let heard = read.iter().chain(&partly);
        judge_each(ears, reader, account, state, &joel, judged, heard);
        judged.reached(query, read.last());
        if let Err(error) = judged::write(state, judged, judged::read_at(state)) {
            eprintln!("<3>couldn't keep how far it has read: {error}");
        }
        return Round::Partly((!ears.waiting(its)).then_some(unasked));
    }
    let (phrase, tagged, deaf) = match (phrase, tagged) {
        (Ok(phrase), Ok(tagged)) => (phrase, tagged, None),
        (Ok(phrase), Err(tagged)) if tagged == unread => (phrase, Vec::new(), Some(Search::Tag)),
        (Err(phrase), Ok(tagged)) if phrase == unread => (Vec::new(), tagged, Some(Search::Phrase)),
        // One waiting on a later page, as it may for rounds on end,
        // mustn't hold back Joel's row on the other, which can't be read;
        // it's counted as heard for that row, its first pages read. One
        // whose first page blinked says nothing, so it falls through.
        (Err(phrase), Err(Round::Unasked)) if phrase == unread && ears.waiting(&tag) => {
            (Vec::new(), Vec::new(), Some(Search::Phrase))
        }
        (Err(Round::Unasked), Err(tagged)) if tagged == unread && ears.waiting(PHRASE) => {
            (Vec::new(), Vec::new(), Some(Search::Tag))
        }
        (phrase, tagged) => {
            let failed = [phrase.err(), tagged.err()];
            // What was judged of an answer it couldn't read is kept, and
            // how far each was read and when Slack was read whole aren't.
            if !partly.is_empty() {
                judge_each(ears, reader, account, state, &joel, judged, partly.iter());
                if let Err(error) = judged::write(state, judged, judged::read_at(state)) {
                    eprintln!("<3>couldn't keep what it judged: {error}");
                }
            }
            // A refusal is said first, then a sign-in none could give.
            // One unasked beside the other unreadable, waiting on no later
            // page, heard nothing either, so the round is deaf of both;
            // each search is counted on its own, so one blink doesn't
            // widen a row, and one failing every round is told. Of the
            // rest, only both unasked, neither waiting, is a round no
            // search was answered in, which a gateway's reader counts; one
            // unasked beside one waiting read neither whole, so it's told
            // apart from a round read in part.
            let unasked = Some(Round::Unasked);
            let unreadable = failed.contains(&Some(unread));
            let left = |search: Search, query: &str, answer: Option<Round>| {
                (answer == unasked && !ears.waiting(query)).then_some(search)
            };
            let blinked = match (
                left(Search::Phrase, PHRASE, failed[0]),
                left(Search::Tag, &tag, failed[1]),
            ) {
                (Some(_), Some(_)) => Round::Unasked,
                (Some(search), None) | (None, Some(search)) => Round::Waiting(search),
                (None, None) => Round::Partly(None),
            };
            return [
                Round::Deaf(Deafness::Refused),
                Round::Deaf(Deafness::NoSignIn),
            ]
            .into_iter()
            .find(|round| failed.contains(&Some(*round)))
            .or_else(|| (failed.contains(&unasked) && !unreadable).then_some(blinked))
            .unwrap_or(unread);
        }
    };
    let heard = phrase.iter().chain(&tagged).chain(&partly);
    judge_each(ears, reader, account, state, &joel, judged, heard);
    // Only a search whose messages were all weighed has read as far as
    // they reach; one deaf gave none, so stays where it was.
    judged.reached(PHRASE, phrase.last());
    judged.reached(&tag, tagged.last());
    // judged.json's read_at says when Slack was last read whole, so a
    // round with one search deaf leaves it as it was. Only a gateway's
    // answers are ever half read, and in shadow the gateway reader keeps
    // its own judged.json, apart from the one `heard` reads today. What it judged is
    // kept by key, so the other search's messages are judged once it reads.
    let read_at = match deaf {
        None => Some(millis()),
        Some(_) => judged::read_at(state),
    };
    if let Err(error) = judged::write(state, judged, read_at) {
        eprintln!("<3>couldn't keep how far it has read: {error}");
    }
    deaf.map_or(Round::Heard, |search| Round::Deaf(Deafness::Unread(search)))
}

/// What a deaf search gave, one whose later page went unanswered, or a
/// page a search read on past, by each search's query and its `answers`:
/// only a stop is taken from what no second ask agreed with, judged now
/// and again once read; what one agreed with in a search read in part is
/// given back to judge with the rest, in the order it was said.
fn in_part(
    ears: &mut dyn Ears,
    reader: &Reader,
    state: &Path,
    joel: &Joel,
    judged: &Judged,
    answers: [(&str, &Result<Vec<Message>, Round>); 2],
) -> Vec<Message> {
    let unread = Round::Deaf(Deafness::Unreadable);
    let mut partly = Vec::new();
    for (query, answer) in answers {
        let part = matches!(answer, Err(Round::Unasked)) || answer.as_ref().err() == Some(&unread);
        if part || answer.is_ok() {
            let Unread { agreed, unagreed } = ears.unread(query);
            for message in &unagreed {
                if judged.is_new(message) && !alert(joel, message) {
                    judge(ears, reader, state, joel, message);
                }
            }
            if part {
                partly.extend(agreed);
            }
        }
    }
    partly
}

/// Each new message `heard` judged once, in the order they were said, and
/// kept as judged, but for a stop whose record couldn't be kept, as
/// where the stops' folder can't be written or what is in the
/// record's place can't be read: nothing is known to hold for it, so
/// it is left to weigh and keep again each round a search still gives
/// it, however long after it was said. Its line is written once in
/// a run, in the first of those rounds, where the log can be written then,
/// and again, with its reply where the rules still let one through,
/// in the round that keeps it or finds it kept, which is when one
/// kept so late is heard. Each is weighed, and the stop it says kept, before
/// anything is written down or answered of any of them: a reply is a
/// post that waits on Slack, for as long as ten seconds, and a stop
/// that waited behind its own reply, or behind the reply to a message
/// said before it, would hold nothing meanwhile. A stop still waits on
/// what weighing it and each message before it asks of Slack: the
/// first message of its thread, which says what it reaches. What is
/// written down and answered of a message waits in turn on each
/// message said after it being weighed, and on the stops' syncs. And
/// a stop said at the very instant of a resume of Joel's is ended by
/// it whichever Slack listed first, as his resume ends each stop said
/// at or before it.
fn judge_each<'a>(
    ears: &mut dyn Ears,
    reader: &Reader,
    account: Option<&Account>,
    state: &Path,
    joel: &Joel,
    judged: &mut Judged,
    heard: impl Iterator<Item = &'a Message>,
) {
    let mut seen = HashSet::new();
    let mut heard: Vec<&Message> = heard
        .filter(|message| judged.is_new(message) && seen.insert(message.key()))
        .collect();
    heard.sort_by_key(|message| micros(&message.ts));
    let weighed: Vec<Option<(Weighed<'_>, Kept)>> = heard
        .iter()
        .map(|message| {
            (!alert(joel, message)).then(|| {
                let weighed = weigh(ears, joel, message, true);
                let kept = keep(reader, state, &weighed);
                (weighed, kept)
            })
        })
        .collect();
    for (message, weighed) in heard.into_iter().zip(weighed) {
        let kept = weighed.map_or(Kept::Yes, |(weighed, kept)| {
            if kept != Kept::StillNot {
                follow(reader, account, state, &weighed);
            }
            kept
        });
        if kept == Kept::Yes {
            judged.judged(message);
        }
    }
}

/// Whether a message's stop is kept.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    /// Its record is in place, as this weighing or one before left
    /// it, or it says no stop.
    Yes,
    /// Its record couldn't be kept, for the first time in this run or
    /// since it was last kept.
    Not,
    /// Nor could it in a round before.
    StillNot,
}

/// Whether `message` is the reader's own alert, which quotes others as
/// Joel, so is no saying.
fn alert(joel: &Joel, message: &Message) -> bool {
    joel.slack_ids.contains(&message.author) && phone::is_alert(&message.text)
}

/// One message no second ask agreed with, judged where it was said: it
/// could be typed, so only a stop it says is kept, with nothing
/// written down, answered or resumed. Its writer is taken as
/// it says, so Joel's own stop isn't waved for want of his tag, as a stop
/// may come from anyone, yet its record never says Joel said it and calls
/// its writer unconfirmed; it links nowhere, as its link could point
/// anywhere, and was said no later than it was heard, so Joel's resume
/// ends it whatever time it types. It's kept under a key of its own
/// ([`unconfirmed`]), so a typed copy of a stop's channel and time never
/// takes the stop's record; once read agreed, the stop is kept whole under
/// its own key and its unconfirmed copy is taken away. Nor is
/// the thread it names read, as that could be any, each round it's deaf:
/// with no thread, a stop reaches what its words name, else its channel's
/// lanes, else everything.
fn judge(ears: &mut dyn Ears, reader: &Reader, state: &Path, joel: &Joel, message: &Message) {
    let weighed = weigh(ears, joel, message, false);
    keep(reader, state, &weighed);
}

/// One message weighed where it was said: what it comes to, and what
/// its stop's record is written from, and where a second ask agreed
/// with it its decision's line and its reply.
struct Weighed<'a> {
    message: &'a Message,
    /// Whether a second ask agreed with it.
    agreed: bool,
    decision: Decision,
    /// The key it is kept under: its own, or [`unconfirmed`]'s.
    key: String,
    thread: String,
    /// When it was said, as its record writes it.
    said_at: String,
    /// When it was weighed, in milliseconds: the record it keeps for
    /// a stop says the stop was heard then, and a stop's reply is aged
    /// by it, though its line takes the time of a record already in
    /// place; what else it says is heard as its line is written.
    now: u64,
}

impl Weighed<'_> {
    /// Where it was said and by whom, linking nowhere unless agreed.
    fn source(&self) -> Source<'_> {
        Source {
            key: &self.key,
            thread: &self.thread,
            link: if self.agreed { &self.message.link } else { "" },
            author: &self.message.author,
            text: &self.message.text,
            said_at: &self.said_at,
        }
    }
}

/// Weighs `message`, taken where it isn't `agreed` as [`judge`] says,
/// asking Slack for its thread's first message where it is and is in
/// a thread.
fn weigh<'a>(ears: &mut dyn Ears, joel: &Joel, message: &'a Message, agreed: bool) -> Weighed<'a> {
    let context = message
        .thread
        .as_deref()
        .filter(|_| agreed)
        .and_then(|thread| ears.root(&message.channel, thread))
        .map(|root| Context::of_thread(&root))
        .unwrap_or_default();
    let now = millis();
    let heard_at = format!("{}.000000", now / MILLIS);
    let earlier = micros(&message.ts).is_some_and(|said| Some(said) < micros(&heard_at));
    let said_at = if agreed || earlier {
        message.ts.clone()
    } else {
        heard_at
    };
    let decision = decide(
        &Heard {
            platform: Platform::Slack,
            author: message.author.clone(),
            by_bot: message.by_bot,
            // Slack says no standing to weigh; a shared channel's guests
            // are judged as anyone there is.
            outsider: false,
            text: message.text.clone(),
            context,
        },
        joel,
    );
    let key = if agreed {
        message.key()
    } else {
        unconfirmed(message)
    };
    Weighed {
        message,
        agreed,
        decision,
        key,
        thread: message.thread_key(),
        said_at,
        now,
    }
}

/// Keeps the stop `weighed` says, where it says one, and whether it
/// is kept.
fn keep(reader: &Reader, state: &Path, weighed: &Weighed<'_>) -> Kept {
    if !weighed.decision.stops() {
        return Kept::Yes;
    }
    let source = weighed.source();
    let mut stop = record::stop(&source, &weighed.decision, weighed.now, reader.shadow);
    let said = reader.unkept.borrow().get(&weighed.key).cloned();
    let stops = state.join("stops");
    let why = keep_stop(&stops, &mut stop, weighed, reader.shadow, said.as_deref());
    let mut unkept = reader.unkept.borrow_mut();
    let Some(why) = why else {
        unkept.remove(&weighed.key);
        return Kept::Yes;
    };
    unkept.insert(weighed.key.clone(), why);
    if said.is_some() {
        Kept::StillNot
    } else {
        Kept::Not
    }
}

/// What follows from `weighed`, which a second ask agreed with, once
/// its stop is kept: its decision written down, its reply said where
/// the rules let one through, and Joel's own resume. The rules are
/// asked here, of what was sent before, so a reply said to a message
/// before this one in the round counts against this one's; and a stop
/// resumed since it was kept, as by Joel's press while the rest of
/// the round was weighed and answered, has its reply held, since his
/// agents are no longer stopped for it. So has one with no record of
/// its own in place to read, since nothing is known to be stopped as
/// its reply would say.
fn follow(reader: &Reader, account: Option<&Account>, state: &Path, weighed: &Weighed<'_>) {
    let (message, decision) = (weighed.message, &weighed.decision);
    let at = named(message, &weighed.key, weighed.agreed);
    // The stop this says, as its record in place has it: as this
    // weighing kept it, or as an earlier one did where the round is
    // weighed again, a reader having stopped before it was kept as
    // judged.
    // One that can't be read is none here, and is written down as
    // heard when it was weighed.
    let stood = decision
        .stops()
        .then(|| record::in_place(&state.join("stops"), &weighed.key))
        .and_then(|read| {
            read.unwrap_or_else(|error| {
                eprintln!(
                    "<3>couldn't read a stop's record, which lets no reply to it through: \
                     {at}: {error}"
                );
                None
            })
        });
    // A stop's line says it was heard when its record in place does,
    // which the daemon counts the stops heard since it against. Any
    // other is heard as its line is written: the daemon takes a line
    // heard after Joel's last press on its row for one he hasn't
    // seen, and one stamped before the rest of the round was weighed
    // and answered could land after that press unseen. The rules and
    // the reply's own line go by this reader's clock all the same: a
    // stop weighed again long after its record says it was heard is
    // as old as it is now, and too old to answer.
    let (heard, now) = if decision.stops() {
        let kept = stood.as_ref().and_then(|stop| stop["heard_at"].as_u64());
        (kept.unwrap_or(weighed.now), weighed.now)
    } else {
        let now = millis();
        (now, now)
    };
    let source = weighed.source();
    let read_at = now / MILLIS;
    let said_at =
        micros(source.said_at).map_or(0, |at| u64::try_from(at / MICROS).unwrap_or(u64::MAX));
    let went_out = state.join("replies.jsonl");
    // A stop Joel resumed no longer holds its thread's reply back,
    // nor does a reply a reader in shadow only would have sent hold
    // back one of a reader let go live: it went nowhere.
    let mut sent = record::ledger(&resume::cleared(
        &record::held(&went_out),
        &state.join("stops"),
    ));
    sent.retain(|one| reader.shadow || !one.shadow);
    let asked = Asked {
        reply: decision.reply,
        thread: &weighed.thread,
        by_joel: decision.by_joel,
        by_bot: message.by_bot,
        edited: message.edited,
        age: read_at.saturating_sub(said_at),
    };
    let mute = account.is_none() && !reader.shadow;
    // The reply says his agents have stopped, so it goes only where
    // the stop's own record in place says they have and still are: a
    // thread told so of a stop nothing holds would stop watching what
    // runs on.
    let gated = match reply_gate(&asked, &sent, (read_at, state), mute) {
        Gate::Through(_) if decision.stops() && stood.is_none() => Gate::Held(UNKEPT),
        Gate::Through(_) if stood.as_ref().is_some_and(resume::ended) => Gate::Held(RESUMED),
        gated => gated,
    };
    let entry = record::line(&source, decision, gated, heard, reader.shadow);
    if let Err(error) = record::append(&state.join("decisions.jsonl"), &entry) {
        eprintln!("<3>couldn't write a decision down: {error}");
    }
    if gated.goes() {
        let named: Vec<String> = decision.reaches.iter().map(ToString::to_string).collect();
        let post = reply::post(message, decision.reply, &named, &reader.words);
        if answer(reader, account, at, post.as_ref()) {
            let one = record::sent(
                &source,
                decision.reply,
                read_at,
                reader.shadow,
                &reply::kept(post.as_ref()),
            );
            if let Err(error) = record::append(&went_out, &one) {
                eprintln!("<3>couldn't keep a reply's line: {error}");
            }
        }
    }
    if decision.verdict == Verdict::Resume && decision.by_joel {
        let said = micros(&message.ts).unwrap_or(0);
        resume_as_joel(
            &state.join("stops"),
            &decision.reaches,
            (now, said),
            at,
            reader.shadow,
        );
    }
}

/// Keeps a stop's record, `stop`, under `weighed`'s key in `records`,
/// and says so. No second ask having agreed with it, it never says
/// Joel said it and calls its writer unconfirmed; agreed, its
/// unconfirmed copies are taken away, whatever words each held. Answers
/// why the record couldn't be kept, where it couldn't, which is said
/// unless that is what was `said` of it in a round before.
fn keep_stop(
    records: &Path,
    stop: &mut serde_json::Value,
    weighed: &Weighed<'_>,
    shadow: bool,
    said: Option<&str>,
) -> Option<String> {
    let (message, key, agreed) = (weighed.message, weighed.key.as_str(), weighed.agreed);
    let by = format!("{} (unconfirmed)", message.author);
    if !agreed {
        stop["by_joel"] = false.into();
        stop["said_by"] = by.as_str().into();
    }
    // Joel's own, read agreed and never edited, said just before a resume
    // of his naming it and heard only after, is kept as he left it,
    // resumed (src/resume.rs). An edited one's time is when it was first
    // said, not when its words were, so it stands.
    if agreed && !message.edited {
        *stop = resume::as_left(records, std::mem::take(stop));
    }
    // Its unconfirmed copies, kept by its writer's name while its answer
    // couldn't be read, may have stood for days and been resumed: that
    // resume was of this stop, which mustn't stand again once it's read,
    // nor when a copy of other words is kept, as the round a wording is
    // read again keeps one (src/record.rs).
    let copies = record::copies(records, &message.key(), &by).unwrap_or_else(|error| {
        eprintln!("<3>couldn't look for a stop's unconfirmed copies: {error}");
        Vec::new()
    });
    if !resume::ended(stop)
        && let Some(resumed) = record::resumed_in(&copies)
    {
        stop["resumed"] = resumed.clone();
    }
    let shadow = if shadow { ", in shadow" } else { "" };
    // One no second ask agreed with, or one whose wording hides texts.
    let unagreed = if agreed {
        ""
    } else {
        ", in an answer that couldn't be read"
    };
    let kept = record::keep(records, key, stop);
    let why = kept.as_ref().err().map(ToString::to_string);
    let at = named(message, key, agreed);
    match &kept {
        Ok(true) if resume::ended(stop) => {
            eprintln!("<5>a stop{shadow}, said before Joel resumed it, kept as resumed: {at}");
        }
        Ok(true) => eprintln!("<5>a stop{shadow}{unagreed}: {at}"),
        // Named as one kept is, so the stop whose reply is held for
        // want of a record can be told from the journal. It is tried
        // again each round a search still gives it, and said again
        // only where why differs from what was last said of it, so
        // one that outlasts what was mended says why it still does.
        Err(error) if why.as_deref() != said => {
            eprintln!("<3>couldn't keep a stop's record: {at}: {error}");
        }
        // A record already there, left as it stands, or one that
        // couldn't be kept in a round before for the reason said then.
        Ok(false) | Err(_) => {}
    }
    if agreed
        && kept.is_ok()
        && let Err(error) = record::forget(records, &unconfirmed(message))
    {
        eprintln!("<3>couldn't take away a stop's unconfirmed copy: {error}");
    }
    // A copy of other words goes too, unless it stands and the record in
    // place may not, as where one already there was resumed: a stop
    // standing is never taken away for one that isn't.
    let stands = matches!(kept, Ok(true)) && !resume::ended(stop);
    for (name, copy) in copies.iter().filter(|_| agreed && kept.is_ok()) {
        if (stands || resume::ended(copy))
            && let Err(error) = record::forget(records, name)
        {
            eprintln!("<3>couldn't take away a stop's unconfirmed copy: {error}");
        }
    }
    why
}

/// What the journal names a message by, a stop, an ask or Joel's own
/// resume: where it was said, if a second ask agreed with it and Slack
/// says where, else its key, which a stop is kept under. An unagreed
/// message's link could point anywhere; of what may be typed its key
/// holds only a conversation's id, letters and digits, and a stamp,
/// digits and points, a gateway result's stamp being read no further
/// than them (src/gateway.rs).
fn named<'a>(message: &'a Message, key: &'a str, agreed: bool) -> &'a str {
    if agreed && !message.link.is_empty() {
        &message.link
    } else {
        key
    }
}

/// The key a stop from an answer no second ask agreed with is kept under:
/// its message's own, which could be typed, beside a hash of the writer it
/// names and its words. A typed copy saying other words of the same
/// channel and time is kept beside it rather than in its place, and the
/// same words read again are the same stop. Each naming the stop's own
/// writer is taken for a copy of it once it's read whole (src/record.rs).
fn unconfirmed(message: &Message) -> String {
    let said = format!("{}\0{}", message.author, message.text)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{}{}{said:016x}", message.key(), record::UNCONFIRMED)
}

/// Ends the stops Joel's own "pineapple resume" names (src/resume.rs):
/// what it reaches, or every stop when it reaches everything. In shadow,
/// and until Slack resumes are let go live, only the stops written in
/// shadow. `at` is when it's heard, in milliseconds, and when it was
/// said, in microseconds; `named` is what the journal names it by.
/// The journal is told what each reach came to, one that ended no
/// stop too, as each is weighed, and those past a few that ended none
/// together on one line (`resume::told_each`).
fn resume_as_joel(stops: &Path, reaches: &[Target], at: (u64, u128), named: &str, shadow: bool) {
    let shadow = shadow || !SLACK_RESUMES_LIVE;
    resume::told_each(stops, reaches, at, shadow, named, |line| {
        eprintln!("{line}");
    });
}

/// Say a reply the rules let through, and whether it counts as said: in
/// shadow each does, said or not, so the rules are tried as they will be;
/// out of it, only one Slack took. With no sign-in of Slack's own, as a
/// reader over a gateway has, none is said, since the gateway sends to
/// Joel alone. `at` is what the journal names the message by.
fn answer(reader: &Reader, account: Option<&Account>, at: &str, post: Option<&Post>) -> bool {
    if reader.shadow {
        eprintln!("<5>a reply, in shadow: {at}");
        return true;
    }
    let Some(account) = account else {
        eprintln!("<5>a reply isn't said, as the gateway sends to Joel alone: {at}");
        return false;
    };
    let Some(post) = post else {
        eprintln!("<4>a reply has no words Joel said yes to, so none was said: {at}");
        return false;
    };
    match reply::send(&reader.origin, account, post) {
        Ok(()) => {
            eprintln!("<5>a reply, said: {at}");
            true
        }
        Err(why) => {
            eprintln!("<3>Slack didn't take a reply: {at}: {why}");
            false
        }
    }
}

/// The rule that holds the reply to a stop resumed since it was kept.
const RESUMED: &str = "resumed-since";

/// The rule that holds the reply to a stop with no record of its own
/// in place to read, whether it couldn't be kept or can't be read: its
/// thread isn't told his agents have stopped where nothing is known
/// to hold them as the reply would name. An unconfirmed copy left
/// standing for it, its own record not kept, lets no reply through
/// either: it holds what an answer no second ask agreed with said,
/// which needn't be what this one names. One whose record couldn't
/// be kept, what is in its place being unreadable among the reasons,
/// is weighed again each round a search still gives it, and
/// answered, where the rules still let a reply through, in the
/// round that keeps it or finds it kept. What is there and reads as
/// no record is written over, so that stop is kept.
const UNKEPT: &str = "not-kept";

/// The rule held to tell no thread anything, live over a gateway, which
/// sends to Joel alone, as the GitHub reader holds its replies.
const NO_REPLIES: &str = "no-replies-here";

/// The rule `asked`'s reply is held by at `read_at`, with `state` saying
/// whether replies are switched off, as [`gate`] says; one it lets
/// through is held by [`NO_REPLIES`] when the reader is `mute`, as none
/// can be said, so what's written down never says a reply went.
fn reply_gate(asked: &Asked<'_>, sent: &[Sent], read: (u64, &Path), mute: bool) -> Gate {
    let (read_at, state) = read;
    match gate(asked, sent, read_at, replies_off(state)) {
        Gate::Through(_) if mute => Gate::Held(NO_REPLIES),
        gated => gated,
    }
}

/// Whether replies-switch says `off`, read afresh each time so a switch
/// acts on the next message.
fn replies_off(state: &Path) -> bool {
    std::fs::read_to_string(state.join("replies-switch"))
        .is_ok_and(|said| said.lines().any(|line| line.trim() == "off"))
}
