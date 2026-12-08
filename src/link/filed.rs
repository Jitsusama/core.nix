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
//! under each name the lines were signed with, and at its next keep,
//! or as it ends, tells that name at its own address: how many, when
//! the oldest and the newest were sent, and the newest by its id.
//! The link judges who holds the name as it tells, not here.
//!
//! A worker says what it likes and each telling is a finding this
//! machine writes, so they are bounded. A link heeds [`NAMES_MOST`]
//! names in all, each once: a name told, or judged and not told, is
//! heeded no more while the link stands, and what the link files of
//! it after is counted in the log alone, which the telling says. A
//! name no telling could be addressed to is never heeded, and a
//! telling quotes an id only where the mesh could have written it.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::group::Group;
use crate::record::Intent;
use crate::wire::Draft;

/// How many names a link heeds of those its filed lines were signed
/// with: as many as it is told stubs of one machine's sessions, since
/// a room can hold many lanes and a reading back brings each one's.
pub(super) const NAMES_MOST: usize = super::stubs::MOST_FROM;

/// The longest name heeded: an address or a session's id is shorter.
const NAME_MOST: usize = 64;

/// What a link filed under one name since that name was last judged.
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
}

/// What a link to a worker filed of that worker's lines.
#[derive(Default)]
pub(super) struct Filed {
    /// How many since the log last said so.
    unsaid: usize,
    /// What was filed under each name not yet judged, by the name in
    /// lower case.
    owed: BTreeMap<String, Signed>,
    /// Each name judged while this link stands, in lower case.
    judged: BTreeSet<String>,
}

impl Filed {
    /// Notes a line filed: `id`, signed `from`, which says it was
    /// sent at `sent`, and quoted in a telling where `quoted`. One
    /// that names no sender a telling could go to, or says no time,
    /// is counted for the log alone.
    pub(super) fn note(&mut self, id: &str, from: Option<&str>, sent: Option<i64>, quoted: bool) {
        self.unsaid += 1;
        let (Some(from), Some(sent)) = (from.filter(|from| addressed(from)), sent) else {
            return;
        };
        let name = from.to_ascii_lowercase();
        let heeded = self.owed.len() + self.judged.len();
        if self.judged.contains(&name) || (heeded >= NAMES_MOST && !self.owed.contains_key(&name)) {
            return;
        }
        let signed = self.owed.entry(name).or_insert_with(|| Signed {
            name: from.to_owned(),
            count: 0,
            sent: (sent, sent),
            newest: None,
        });
        signed.count += 1;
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

    /// Whether any name waits to be judged.
    pub(super) fn owes(&self) -> bool {
        !self.owed.is_empty()
    }

    /// What was filed under each name that waited, each judged now
    /// and heeded no more while the link stands.
    pub(super) fn judged(&mut self) -> Vec<Signed> {
        let owed = std::mem::take(&mut self.owed);
        self.judged.extend(owed.keys().cloned());
        owed.into_values().collect()
    }
}

/// Whether a telling could be addressed to `name`: one token of a
/// group's name, no longer than [`NAME_MOST`].
fn addressed(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(plain)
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
/// over `minutes` before its link's reach; none where the name is no
/// peer's.
pub(super) fn telling(here: &str, other: &str, signed: &Signed, minutes: i64) -> Option<Draft> {
    let name = &signed.name;
    let group = Group::new(format!("peer.{}", name.to_ascii_lowercase())).ok()?;
    let newest = (signed.newest.as_ref()).map_or_else(String::new, |id| format!(", as {id}"));
    Some(Draft {
        from: format!("mycelium@{}", here.replace('-', "_")),
        groups: vec![group],
        intent: Some(Intent::Finding),
        text: format!(
            "{here} filed {} of the lines {other} sent it signed {name}, and told nobody of \
             them: each was sent over {minutes} minutes before its link's reach, further back \
             than a worker's link brings any. The oldest was sent at {} and the newest at \
             {}{newest}. If one still matters, say it again. Each more so old that this link \
             brings signed {name} is filed too, and you are told of none while it stands.",
            signed.count,
            at(signed.sent.0),
            at(signed.sent.1),
        ),
        re: None,
        realm: None,
        proposes: false,
    })
}
