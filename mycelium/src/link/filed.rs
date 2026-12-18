//! What a link filed of a worker's lines, and who is told of it.
//!
//! A line a worker's link brings from further back than it could
//! bring any is filed in its day's folder and told to nobody
//! ([`super::End::brings_none_so_old`]). Until 8 December 2026 the
//! log of the machine that filed it was the one place that said so,
//! as a count, so the session that said the line learnt nothing: a
//! hold or a question among a day of lines read back lay in its
//! folder, and its sayer waited on an answer nobody owed.
//!
//! So a link keeps, beside the count its log says, what it filed
//! under each name the lines were signed with, and tells that name
//! at its own address: how many, when the oldest and the newest were
//! sent, and the newest by its id. The link judges who holds the
//! name as it tells, not here.
//!
//! A name not yet told while the link stands is told at the link's
//! next keep, so its sayer learns within a minute or two. A reading
//! back brings a day's lines a slice a keep, the oldest first, for
//! up to an hour, so one telling at the first keep covered a name's
//! oldest slice alone (until the change after 8 December 2026 a name
//! was judged once a link). So a name told before is told again of
//! what was filed since, once a keep passes with no more filed under
//! it, or as the link ends: one telling of all that came after the
//! first, not one a slice.
//!
//! A worker says what it likes and each telling is a finding this
//! machine writes, so they are bounded: a link writes
//! [`TELLINGS_MOST`] in all, and what it files after the last is
//! counted in the log alone, which says once that the bound was met.
//! Only a telling written counts toward it: until that change each
//! name noted took a place, told or not, and a day's oldest lines are
//! signed by sessions since gone, which nobody can tell, so they took
//! the places living sayers needed. A name no telling could be
//! addressed to is never noted, a link holds [`OWED_MOST`] names at
//! a time, and a telling quotes an id only where the mesh could have
//! written it.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::group::Group;
use crate::record::Intent;
use crate::wire::Draft;

/// How many tellings a link writes while it stands: as many as it is
/// told stubs of one machine's sessions, since a machine can hold many
/// lanes and a reading back brings each one's.
pub(super) const TELLINGS_MOST: usize = super::stubs::MOST_FROM;

/// How many names a link holds at a time of those it has yet to
/// judge or to tell again: a keep judges each not yet told and lets
/// go of one it can't tell, so this bounds a minute's names, not a
/// link's.
const OWED_MOST: usize = 4 * TELLINGS_MOST;

/// The longest name noted: an address or a session's id is shorter.
const NAME_LONGEST: usize = 64;

/// What a link filed under one name since that name was last told,
/// or since the link began.
pub(super) struct Signed {
    /// The name as the first such line was signed.
    pub(super) name: String,
    /// How many lines.
    count: usize,
    /// When the oldest and the newest say they were sent, in
    /// milliseconds since the epoch.
    sent: (i64, i64),
    /// The newest's id, where a telling quotes it.
    newest: Option<String>,
    /// Whether one was filed under it since the last keep.
    fresh: bool,
    /// Whether the name was told before while this link stands.
    again: bool,
}

/// What a link to a worker filed of that worker's lines.
#[derive(Default)]
pub(super) struct Filed {
    /// How many since the log last said so.
    unsaid: usize,
    /// What was filed under each name and is yet to be told, by the
    /// name in lower case.
    owed: BTreeMap<String, Signed>,
    /// Each name told while this link stands, in lower case.
    told: BTreeSet<String>,
    /// How many tellings this link has written.
    tellings: usize,
}

impl Filed {
    /// Notes a line filed: `id`, signed `from`, which says it was
    /// sent at `sent`, and quoted in a telling where `quoted`. One
    /// that names no sender a telling could go to, or says no time,
    /// is counted for the log alone, as each is once the link has
    /// written every telling it may, and as a name is that comes
    /// while the link holds as many as it holds at a time.
    pub(super) fn note(&mut self, id: &str, from: Option<&str>, sent: Option<i64>, quoted: bool) {
        self.unsaid += 1;
        let (Some(from), Some(sent)) = (from.filter(|from| addressed(from)), sent) else {
            return;
        };
        let name = from.to_ascii_lowercase();
        let room = self.owed.len() < OWED_MOST || self.owed.contains_key(&name);
        if self.spent() || !room {
            return;
        }
        let again = self.told.contains(&name);
        let signed = self.owed.entry(name).or_insert_with(|| Signed {
            name: from.to_owned(),
            count: 0,
            sent: (sent, sent),
            newest: None,
            fresh: true,
            again,
        });
        signed.count += 1;
        signed.fresh = true;
        signed.sent.0 = signed.sent.0.min(sent);
        if signed.count == 1 || sent >= signed.sent.1 {
            signed.sent.1 = sent;
            signed.newest = quoted.then(|| id.to_owned());
        }
    }

    /// How many were filed since this was last asked.
    pub(super) fn unsaid(&mut self) -> usize {
        std::mem::take(&mut self.unsaid)
    }

    /// Whether any name waits to be told.
    pub(super) fn owes(&self) -> bool {
        !self.owed.is_empty()
    }

    /// Whether this link has written every telling it may.
    pub(super) fn spent(&self) -> bool {
        self.tellings >= TELLINGS_MOST
    }

    /// What was filed under each name due a telling now, at a keep
    /// or, where `leaving`, as the link ends: each name not told
    /// while the link stood; and each told before, once a keep found
    /// no more filed under it since the keep before, or as the link
    /// ends. A name due is let go of, told or not, so one nobody can
    /// be told for now is noted afresh by its next line. The names
    /// left wait, read at the next keep as having had none since.
    pub(super) fn due(&mut self, leaving: bool) -> Vec<Signed> {
        let owed = std::mem::take(&mut self.owed);
        let mut due = Vec::new();
        for (name, mut signed) in owed {
            if leaving || !signed.again || !signed.fresh {
                due.push(signed);
            } else {
                signed.fresh = false;
                self.owed.insert(name, signed);
            }
        }
        due
    }

    /// Counts a telling written to `name`, and says whether it was
    /// the last this link writes: what waited then waits no more.
    pub(super) fn told(&mut self, name: &str) -> bool {
        self.told.insert(name.to_ascii_lowercase());
        self.tellings += 1;
        if self.spent() {
            self.owed.clear();
        }
        self.spent()
    }
}

/// Whether a telling could be addressed to `name`: one token of a
/// group's name, no longer than [`NAME_LONGEST`].
fn addressed(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !name.is_empty() && name.len() <= NAME_LONGEST && name.bytes().all(plain)
}

/// When `sent`, milliseconds since the epoch, is, as the mesh says a
/// time: in UTC to the millisecond.
fn at(sent: i64) -> String {
    jiff::Timestamp::from_millisecond(sent).map_or_else(
        |_| "no time it could say".to_owned(),
        |at| format!("{at:.3}"),
    )
}

/// The finding `here`'s node tells the name `signed` was filed
/// under, of the lines `other`, a worker, sent it so signed, each
/// over `minutes` before its link's reach, saying they are more
/// where the name was told before; none where the name is no
/// peer's.
pub(super) fn telling(here: &str, other: &str, signed: &Signed, minutes: i64) -> Option<Draft> {
    let name = &signed.name;
    let group = Group::new(format!("peer.{}", name.to_ascii_lowercase())).ok()?;
    let newest = (signed.newest.as_ref()).map_or_else(String::new, |id| format!(", as {id}"));
    let more = if signed.again { " more" } else { "" };
    Some(Draft {
        from: format!("mycelium@{}", here.replace('-', "_")),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "{here} filed {}{more} of the lines {other} sent it signed {name}, and told nobody \
             of them: each was sent over {minutes} minutes before its link's reach, further \
             back than a worker's link brings any. The oldest was sent at {} and the newest \
             at {}{newest}. If one still matters, say it again. Each more so old that this \
             link brings signed {name} is filed too: you are told of them once they stop \
             coming, or as the link ends, while it has tellings left of the \
             {TELLINGS_MOST} a link writes.",
            signed.count,
            at(signed.sent.0),
            at(signed.sent.1),
        ),
        re: None,
        realm: None,
        proposes: false,
    })
}
