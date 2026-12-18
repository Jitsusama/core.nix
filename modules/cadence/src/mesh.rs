//! The sessions' mesh, as the pi harness keeps it on disk: what each
//! session says of itself (presence), the messages between them, and the
//! markers of parked ones, with each pi host's roster. cadence reads
//! them to know whether the session keeping the cycle fast is there and
//! answering, and writes a question the way the harness's own folder
//! transport does: one JSON file per message, renamed into place whole.
//! Long because its tests write and read a mesh on disk beside the code.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

mod named;
mod person;
mod roles;

/// Where the harness keeps the mesh and its parked sessions.
#[derive(Debug, Clone)]
pub struct Mesh {
    pub root: PathBuf,
}

/// What one listing of the presence folder read, and what it couldn't.
#[derive(Debug, Default)]
pub struct Listed {
    /// Every presence read, living or left behind.
    pub presences: Vec<Presence>,
    /// Each file there that couldn't be read as a presence, by its
    /// stem: the harness names a presence's file for its session, so
    /// this is the session whose presence is there and unread.
    pub torn: BTreeSet<String>,
    /// Why the folder couldn't be listed, or listed whole, where it
    /// couldn't: what was read is then no word on who is absent. A
    /// folder that isn't there is one such, since a state folder moved
    /// or not yet mounted reads the same.
    pub unlisted: Option<String>,
}

/// What a session says of itself.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Presence {
    #[serde(default)]
    pub session: String,
    #[serde(default)]
    pub addresses: Vec<String>,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub at: serde_json::Value,
    pub owner: Option<Owner>,
    #[serde(default, rename = "orchestratedBy")]
    pub orchestrated_by: Option<String>,
    /// The orchestration it says it heads, by its address, as
    /// `orchestrates`; whatever else stands there is read as none
    /// (see `heads`), and never as a presence that can't be read.
    #[serde(default, rename = "orchestrates")]
    pub heads: serde_json::Value,
    #[serde(default)]
    pub quest: Option<String>,
    #[serde(default)]
    pub title: String,
    /// The groups it hears, an orchestrator's among them as
    /// `#orchestration/<its address>`: listed by its harness, or added
    /// as it is read from the roles it states (`roles::heard_by_role`).
    #[serde(default)]
    pub groups: Vec<String>,
    /// What it has spent and when, its last turn under `turns.last`.
    #[serde(default)]
    pub usage: serde_json::Value,
    /// The shared pi host it runs in, when it runs in one rather than in
    /// a pi of its own.
    #[serde(default)]
    pub hosted: Option<Hosted>,
    /// What it says it is doing, its next step under `next`.
    #[serde(default)]
    pub doing: serde_json::Value,
    /// What it waits to be answered on, when it asked; null otherwise.
    #[serde(default)]
    pub wanting: serde_json::Value,
    /// The lines its strip pins above its input, as the standing tool
    /// writes them: what it says it waits on is under `waitingOn`.
    #[serde(default)]
    pub strip: serde_json::Value,
    /// The machine it runs on, when the mesh mirrored it from another: its
    /// pid and boot are that machine's, so only its state says it's there.
    #[serde(default)]
    pub machine: Option<String>,
    /// Whether a person wrote in its log, where it says so with a bool;
    /// whatever else stands there is read as none (see
    /// `Presence::driven`), and never as a presence that can't be read.
    #[serde(default)]
    pub driven: serde_json::Value,
    /// When its person last wrote in it, read the same way (see
    /// `Presence::spoke`).
    #[serde(default)]
    pub spoken_at: serde_json::Value,
    /// The background work it has out, as its harness lists it: each
    /// entry's `job` is the id the harness counts up for a job its pi
    /// starts, the one its running note names it by.
    #[serde(default)]
    pub waits: serde_json::Value,
    /// When its pi began, as its harness says.
    #[serde(default)]
    pub began: serde_json::Value,
}

/// When `strip`, a presence's, last named what its session waits on, in
/// seconds: the moment of its `waitingOn` line, where that line holds
/// words. A session writes the line with the standing tool and clears it
/// once what it names has come, so one with no words, or with no moment
/// that reads, names no wait.
#[must_use]
pub fn named_wait(strip: &serde_json::Value) -> Option<i64> {
    let line = &strip["waitingOn"];
    line["text"]
        .as_str()
        .filter(|text| !text.trim().is_empty())?;
    let at: jiff::Timestamp = line["at"].as_str()?.parse().ok()?;
    Some(at.as_second())
}

/// The pi hosts' rosters, by host: the sessions each holds, or none when
/// its roster can't be read now.
#[derive(Debug, Clone, Default)]
pub struct Rosters(pub BTreeMap<String, Option<BTreeSet<String>>>);

/// How long a roster that can't be read is taken as torn mid-rewrite, in
/// seconds: three of the tick's looks, as long as a session settles.
pub const TORN_AT_MOST: i64 = 15 * 60;

impl Rosters {
    /// The hosts whose readable rosters hold `session`.
    #[must_use]
    pub fn holders(&self, session: &str) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(_, held)| held.as_ref().is_some_and(|h| h.contains(session)))
            .map(|(host, _)| host.as_str())
            .collect()
    }

    /// The hosts whose rosters can't be read now, torn mid-rewrite.
    #[must_use]
    pub fn torn(&self) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(_, held)| held.is_none())
            .map(|(host, _)| host.as_str())
            .collect()
    }

    /// Whether `host`'s roster holds `session`. One torn mid-rewrite, or
    /// a host with none, can't rule it out, so holds: a host's rosters are
    /// written whole, and a host gone for good reads as down by its unit.
    #[must_use]
    pub fn holds(&self, host: &str, session: &str) -> bool {
        self.0
            .get(host)
            .and_then(Option::as_ref)
            .is_none_or(|held| held.contains(session))
    }

    /// Whether `host` resumes `session` when it starts again: its roster
    /// holds it, or is torn mid-rewrite and can't say. A host with no
    /// roster kept resumes nothing: where `holds` is asked beside a live
    /// pid, this is asked of a session with none, so one no roster names
    /// isn't let through.
    #[must_use]
    pub fn resumes(&self, host: &str, session: &str) -> bool {
        self.0
            .get(host)
            .is_some_and(|held| held.as_ref().is_none_or(|held| held.contains(session)))
    }
}

/// What the group an orchestrator's sessions hear is named by, before
/// its address.
pub(crate) const ORCHESTRATION: &str = "#orchestration/";

/// The most letters and digits an address has.
const LONGEST_ADDRESS: usize = 8;

/// The orchestration a session hears among `groups` that isn't its own,
/// `own` being every name it goes by: the one name its orchestration
/// groups give once its own are left out, in the letters the group has
/// it in, and none where they give two, which says nothing of whose it
/// is. A session joins its orchestrator's group though nothing wrote its
/// `orchestratedBy`: on 5 December 1047D864 and 81FBF942, both hearing
/// #orchestration/ikq63g and naming no orchestrator, had their idle lines
/// laid to the hour's orchestrator, which holds neither. A session writes
/// its own groups, and the name goes onto the hour's lines, so only one
/// of letters and digits alone, no longer than an address, is a name: one
/// carrying words is no orchestration's, here for every reader.
#[must_use]
pub fn led_by<'a>(groups: impl IntoIterator<Item = &'a str>, own: &[&str]) -> Option<&'a str> {
    let mut heard = groups
        .into_iter()
        .filter_map(|group| {
            let (kind, name) = group.split_at_checked(ORCHESTRATION.len())?;
            let plain = (1..=LONGEST_ADDRESS).contains(&name.len())
                && name.bytes().all(|b| b.is_ascii_alphanumeric());
            (kind.eq_ignore_ascii_case(ORCHESTRATION) && plain).then_some(name)
        })
        .filter(|name| !own.iter().any(|o| o.eq_ignore_ascii_case(name)));
    let first = heard.next()?;
    heard
        .all(|other| other.eq_ignore_ascii_case(first))
        .then_some(first)
}

/// The shared pi host a conversation runs in, as its presence names it.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct Hosted {
    pub host: String,
    pub conversation: String,
}

impl Presence {
    /// When its last turn ended, in seconds, by when it began and how long
    /// it took, if it has taken one.
    #[must_use]
    pub fn last_turn_ended(&self) -> Option<i64> {
        let last = &self.usage["turns"]["last"];
        let began: jiff::Timestamp = last["at"].as_str()?.parse().ok()?;
        let took = last["duration_ms"].as_i64().unwrap_or_default();
        Some((began.as_millisecond() + took) / 1000)
    }

    /// Whom it is orchestrated by: the cell its `orchestratedBy` names,
    /// else the one orchestration it hears that isn't its own (see
    /// `led_by`), in capitals, as an address is written. Its own are those
    /// named by an address it keeps or by its quest's short id, which is
    /// its cell's address though a successor goes by another.
    #[must_use]
    pub fn orchestrator(&self) -> Option<String> {
        if let Some(by) = self.orchestrated_by.as_ref().filter(|by| !by.is_empty()) {
            return Some(by.clone());
        }
        led_by(self.groups.iter().map(String::as_str), &self.own()).map(str::to_ascii_uppercase)
    }

    /// Whether it is an orchestrator: it hears an orchestration of its
    /// own, one named as `orchestrator` leaves out. A live orchestrator
    /// names no orchestrator and hears no other's group, so read by
    /// `orchestrator` alone it is no one's, as a session nobody leads is.
    #[must_use]
    pub fn orchestrates(&self) -> bool {
        let own = self.own();
        self.groups.iter().any(|group| {
            group
                .split_at_checked(ORCHESTRATION.len())
                .is_some_and(|(kind, name)| {
                    kind.eq_ignore_ascii_case(ORCHESTRATION)
                        && !name.is_empty()
                        && own.iter().any(|o| o.eq_ignore_ascii_case(name))
                })
        })
    }

    /// The session it may be a helper of: its quest's own cell, by the
    /// quest's short id, in capitals, where that cell's orchestration is
    /// the one it reads as its own, it keeps no address of that name,
    /// hears no orchestration named by an address it does keep, and is
    /// no other orchestrator's (`orchestrator`). From its presence alone
    /// such a session reads as an orchestrator (`orchestrates`), which it
    /// is where the cell is gone and it carries the quest on, as a
    /// successor does. Where a session of that name still runs, it is
    /// that one's helper on its quest: read as an orchestrator there, it
    /// was asked nothing and no one was told of it, however long it sat.
    /// Whether one runs is the caller's to say, which has every presence.
    #[must_use]
    pub fn helps(&self) -> Option<String> {
        let quest = self.quest.as_deref().and_then(|q| q.rsplit('-').next())?;
        let plain = (1..=LONGEST_ADDRESS).contains(&quest.len())
            && quest.bytes().all(|b| b.is_ascii_alphanumeric());
        let kept = |name: &str| self.addresses.iter().any(|a| a.eq_ignore_ascii_case(name));
        let hears_its_own = self.groups.iter().any(|group| {
            group
                .split_at_checked(ORCHESTRATION.len())
                .is_some_and(|(kind, name)| kind.eq_ignore_ascii_case(ORCHESTRATION) && kept(name))
        });
        // An orchestrator that hears none of its addresses' groups hears
        // its quest's, the one other name `orchestrates` takes as its own.
        let by_quest = plain
            && !kept(quest)
            && !hears_its_own
            && self.orchestrates()
            && self.orchestrator().is_none();
        by_quest.then(|| quest.to_ascii_uppercase())
    }

    /// Every name it goes by: each address it keeps and its quest's
    /// short id.
    fn own(&self) -> Vec<&str> {
        let quest = self.quest.as_deref().and_then(|q| q.rsplit('-').next());
        self.addresses
            .iter()
            .map(String::as_str)
            .chain(quest)
            .collect()
    }

    /// The next step it says it has, when it names one.
    #[must_use]
    pub fn next_step(&self) -> Option<&str> {
        self.doing["next"]
            .as_str()
            .map(str::trim)
            .filter(|next| !next.is_empty())
    }

    /// When it last named what it waits on, where its strip names it
    /// (see `named_wait`).
    #[must_use]
    pub fn named_wait(&self) -> Option<i64> {
        named_wait(&self.strip)
    }

    /// Whether its process runs: a pi of its own, or the shared pi host
    /// that holds it as one of its conversations. A hosted presence's
    /// owner is the host, a node rather than a pi, so asking only whether
    /// the owner is a pi judged every moved session dead: on 10 November
    /// cadence started a second pi on a conversation a host held, and
    /// both wrote to its one log.
    #[must_use]
    pub fn runs(&self, is_pi: impl Fn(u32) -> bool, is_host: impl Fn(u32) -> bool) -> bool {
        let Some(pid) = self.owner.as_ref().and_then(|o| o.pid) else {
            return false;
        };
        is_pi(pid) || (self.host().is_some() && is_host(pid))
    }

    /// The shared pi host it says it runs in, only when that host's
    /// conversation is this session: a presence a host wrote for another
    /// conversation says nothing of this one.
    #[must_use]
    pub fn host(&self) -> Option<&str> {
        self.hosted
            .as_ref()
            .filter(|h| h.conversation == self.session)
            .map(|h| h.host.as_str())
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Owner {
    pub pid: Option<u32>,
    /// When its pi started, in milliseconds.
    #[serde(default, rename = "startedAt")]
    pub started_at: Option<i64>,
    /// The boot the pi ran in, as the kernel's boot id names it.
    #[serde(default, rename = "bootId")]
    pub boot_id: Option<String>,
}

/// A message, as far as cadence writes and reads one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    pub v: u32,
    pub id: String,
    pub at: String,
    pub from: String,
    pub to: Vec<String>,
    pub intent: String,
    pub text: String,
    pub pid: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub re: Option<String>,
    /// The message this one replaces, as a hold replaced by another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    /// Whether this answer ends the hold it answers.
    #[serde(
        default,
        rename = "endsHold",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub ends_hold: bool,
}

impl Message {
    /// Each address it went to, without the mesh's `@`.
    pub fn went_to(&self) -> impl Iterator<Item = String> + '_ {
        self.to
            .iter()
            .map(|to| to.strip_prefix('@').unwrap_or(to).to_owned())
    }
}

/// A message as [`Mesh::senders`] finds it: who sent it and what it said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub from: String,
    pub text: String,
}

#[derive(Deserialize)]
struct Marker {
    #[serde(default)]
    session: String,
    #[serde(default)]
    addresses: Vec<String>,
    wake: Option<PathBuf>,
}

impl Mesh {
    fn messages(&self) -> PathBuf {
        self.root.join("mesh-workflow/messages")
    }

    fn presences(&self) -> PathBuf {
        self.root.join("mesh-workflow/presence")
    }

    fn parked(&self) -> PathBuf {
        self.root.join("park-workflow/parked")
    }

    /// Each pi host's roster, by the host's name, its file's stem: what
    /// the host resumes when it starts again, whatever a presence it left
    /// behind still says. One that can't be read is torn only while it was
    /// written in the last `TORN_AT_MOST` seconds before `now`: a host
    /// writes its roster whole, so one unreadable longer is broken, and
    /// kept as torn it would keep every standalone session from reviving.
    #[must_use]
    pub fn rostered(&self, now: i64) -> Rosters {
        #[derive(Deserialize)]
        struct Roster {
            #[serde(default)]
            sessions: Vec<serde_json::Value>,
        }
        let Ok(entries) = fs::read_dir(self.root.join("host-rosters")) else {
            return Rosters::default();
        };
        let read = |path: &Path| {
            let roster: Roster = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
            let held = roster
                .sessions
                .iter()
                .filter_map(|e| e["sessionId"].as_str());
            Some(held.map(str::to_owned).collect())
        };
        let torn_now = |path: &Path| {
            fs::metadata(path)
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                .and_then(|at| i64::try_from(at.as_secs()).ok())
                .is_some_and(|at| (0..TORN_AT_MOST).contains(&(now - at)))
        };
        Rosters(
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|e| e == "json"))
                .filter_map(|path| {
                    let host = path.file_stem()?.to_str()?.to_owned();
                    match read(&path) {
                        Some(held) => Some((host, Some(held))),
                        None => torn_now(&path).then_some((host, None)),
                    }
                })
                .collect(),
        )
    }

    /// The newest presence going by `address`, if any session does.
    #[must_use]
    pub fn presence(&self, address: &str) -> Option<Presence> {
        self.all()
            .into_iter()
            .filter(|p| p.addresses.iter().any(|a| a == address))
            .max_by_key(|p| p.at.to_string())
    }

    /// Every presence, living or left behind.
    #[must_use]
    pub fn all(&self) -> Vec<Presence> {
        self.listed().presences
    }

    /// Every presence, with what one listing of their folder couldn't
    /// read (see `Listed`), for a reader that keeps something of a
    /// session by whether a presence of it is read. Each hears the
    /// orchestrations its roles put it in, listed by its harness or not
    /// (`roles::heard_by_role`).
    #[must_use]
    pub fn listed(&self) -> Listed {
        let mut listed = Listed::default();
        let entries = match fs::read_dir(self.presences()) {
            Ok(entries) => entries,
            Err(err) => {
                listed.unlisted = Some(err.to_string());
                return listed;
            }
        };
        for entry in entries {
            let path = match entry {
                Ok(entry) => entry.path(),
                Err(err) => {
                    listed.unlisted = Some(err.to_string());
                    continue;
                }
            };
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            match read_json::<Presence>(&path) {
                Some(presence) => listed.presences.push(presence),
                None => listed.torn.extend(
                    path.file_stem()
                        .and_then(|stem| stem.to_str())
                        .map(str::to_owned),
                ),
            }
        }
        roles::heard_by_role(&mut listed.presences);
        listed
    }

    /// How many sessions on the mesh are there now, one each however many
    /// addresses it goes by: each parked, or `running` as its caller judges
    /// it. These are the cells a need's realm holds, as pain-points and the
    /// harness count them (#6774's round, F6). `running` is the boot-aware
    /// judge, since a presence left from another boot may carry a pid some
    /// other process holds now (j176, F4).
    #[must_use]
    pub fn living(&self, running: impl Fn(&Presence) -> bool) -> usize {
        self.all()
            .iter()
            .filter(|p| p.state == "parked" || running(p))
            .count()
    }

    /// Every address a session on the mesh goes by, living or left
    /// behind, upper case, as a unit named for one carries it.
    #[must_use]
    pub fn known(&self) -> std::collections::BTreeSet<String> {
        self.all()
            .into_iter()
            .flat_map(|p| p.addresses)
            .map(|a| a.to_ascii_uppercase())
            .collect()
    }

    /// Whether `session` is parked, its holder waiting to start it again.
    #[must_use]
    pub fn is_parked(&self, session: &str) -> bool {
        !session.is_empty() && self.parked().join(format!("{session}.json")).exists()
    }

    /// Writes `message` into the messages folder whole, then asks the holder
    /// of any parked session going by an address it is sent to to start it
    /// again, as a sender in the harness does for a question.
    ///
    /// # Errors
    ///
    /// When the message can't be written.
    pub fn send(&self, message: &Message) -> io::Result<()> {
        let folder = self.messages();
        let staged = folder.join(format!(".{}.json.tmp", message.id));
        let laid = fs::write(&staged, serde_json::to_vec(message)?)
            .and_then(|()| fs::rename(&staged, folder.join(format!("{}.json", message.id))));
        if let Err(unlaid) = laid {
            // A sender that tries again would else leave a staged file
            // at every try; one that can't be taken away stays, and the
            // send fails for what stopped it either way.
            let _ = fs::remove_file(&staged);
            return Err(unlaid);
        }
        for marker in json_files(&self.parked()).filter_map(|p| read_json::<Marker>(&p)) {
            let reached = marker
                .addresses
                .iter()
                .any(|a| message.to.contains(&format!("@{a}")));
            if let (true, Some(wake)) = (reached, marker.wake) {
                let record = serde_json::json!({
                    "session": marker.session,
                    "messageId": message.id,
                    "at": message.at,
                });
                // Unwoken, it reads the message at its next start all the same.
                let _ = fs::write(wake, format!("{record}\n"));
            }
        }
        Ok(())
    }

    /// Every message `address` sent, oldest first by id. The harness files
    /// older messages into a folder for each day, so those are read too:
    /// a card filed away would otherwise look never sent.
    #[must_use]
    pub fn sent_by(&self, address: &str) -> Vec<Message> {
        let mark = format!("-{address}-");
        let mut sent: Vec<Message> = self
            .message_files(|_| true)
            .into_iter()
            .filter(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().contains(&mark))
            })
            .filter_map(|p| read_json::<Message>(&p))
            .filter(|m| m.from == address)
            .collect();
        sent.sort_by(|a, b| a.id.cmp(&b.id));
        sent
    }

    /// Every message sent at `from_ms` or later, by its id's stamp, so only
    /// those are opened. A day's folder from before the day before is
    /// never listed: they hold tens of thousands, and a folder's day may be
    /// named on either side of midnight here.
    #[must_use]
    pub fn sent_since(&self, from_ms: i64) -> Vec<Message> {
        self.files_since(from_ms)
            .iter()
            .filter_map(|p| read_json::<Message>(p))
            .collect()
    }

    /// Every message sent at `from_ms` or later that `keep` keeps, each
    /// let go as soon as it's read otherwise, so a day of them isn't held.
    #[must_use]
    pub fn sent_since_kept(&self, from_ms: i64, keep: impl Fn(&Message) -> bool) -> Vec<Message> {
        self.files_since(from_ms)
            .iter()
            .filter_map(|p| read_json::<Message>(p))
            .filter(|m| keep(m))
            .collect()
    }

    /// Who sent each message sent at `from_ms` or later whose short id,
    /// the last part of its id, is among `ids`, and what it said, by that
    /// short id. A file's name is its message's id, `<ms>-<from>-<pid>-<short
    /// id>`, so only those messages are opened. One whose body names another
    /// id or sender than its name says is no one's, and so is a short id two
    /// different messages share. A message among `ids` that can't be read is said why.
    pub fn senders(
        &self,
        from_ms: i64,
        ids: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Sent>, String> {
        let mut found: BTreeMap<String, Option<Sent>> = BTreeMap::new();
        for path in self.files_since(from_ms) {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let parts: Vec<&str> = stem.split('-').collect();
            let [_, named, _, short] = parts.as_slice() else {
                continue;
            };
            if !ids.contains(*short) {
                continue;
            }
            let message = read_json::<Message>(&path)
                .ok_or_else(|| format!("the message {short} cited can't be read"))?;
            let sent = (message.id == stem && message.from == *named).then_some(Sent {
                from: message.from,
                text: message.text,
            });
            found
                .entry((*short).to_owned())
                .and_modify(|was| {
                    if *was != sent {
                        *was = None;
                    }
                })
                .or_insert(sent);
        }
        Ok(found
            .into_iter()
            .filter_map(|(id, sent)| Some((id, sent?)))
            .collect())
    }

    /// Every message sent at `from_ms` or later by one of `senders`, by the
    /// sender its file's name says, `<ms>-<from>-<pid>-<short id>`, so only
    /// theirs are opened. One whose body names another id or sender than
    /// its name says is no one's, and left out.
    #[must_use]
    pub fn sent_since_by(&self, from_ms: i64, senders: &BTreeSet<String>) -> Vec<Message> {
        self.files_since(from_ms)
            .iter()
            .filter_map(|path| {
                let stem = path.file_stem()?.to_str()?;
                let named = stem.split('-').nth(1)?;
                senders.contains(named).then_some(())?;
                read_json::<Message>(path).filter(|m| m.id == stem && m.from == named)
            })
            .collect()
    }

    /// The messages `asker` sent at `from_ms` or later that `asks` keeps,
    /// and each reply to one of them, by the id its `re` names whole, from
    /// those `may` names for them, so only the asker's files and theirs
    /// are opened. The hour hears its questions' replies so, and the day
    /// its lines'.
    #[must_use]
    pub fn asked_and_answered(
        &self,
        from_ms: i64,
        asker: &str,
        asks: impl Fn(&Message) -> bool,
        may: impl FnOnce(&[Message]) -> BTreeSet<String>,
    ) -> (Vec<Message>, Vec<Message>) {
        let put: Vec<Message> = self
            .sent_since_by(from_ms, &BTreeSet::from([asker.to_owned()]))
            .into_iter()
            .filter(|ask| asks(ask))
            .collect();
        let ids: BTreeSet<&str> = put.iter().map(|ask| ask.id.as_str()).collect();
        let replies = self
            .sent_since_by(from_ms, &may(&put))
            .into_iter()
            .filter(|reply| reply.re.as_deref().is_some_and(|re| ids.contains(re)))
            .collect();
        (put, replies)
    }

    /// Every message's file whose id is stamped at `from_ms` or later, as
    /// [`Mesh::sent_since`] reads them.
    fn files_since(&self, from_ms: i64) -> Vec<PathBuf> {
        let earliest = jiff::Timestamp::from_millisecond(from_ms - 24 * 3600 * 1000)
            .map(|at| at.strftime("%Y-%m-%d").to_string())
            .unwrap_or_default();
        let dated = |name: &str| name.len() == 10 && name.as_bytes()[4] == b'-';
        self.message_files(|day| !dated(day) || day >= earliest.as_str())
            .into_iter()
            .filter(|p| {
                p.file_name()
                    .and_then(|n| stamped_at(&n.to_string_lossy()))
                    .is_some_and(|at| at >= from_ms)
            })
            .collect()
    }

    /// Every message's file, those the harness filed into a folder for
    /// each day `keep_day` keeps, by the folder's name, included.
    fn message_files(&self, keep_day: impl Fn(&str) -> bool) -> Vec<PathBuf> {
        let folder = self.messages();
        let days: Vec<PathBuf> = fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter(|entry| keep_day(&entry.file_name().to_string_lossy()))
            .map(|entry| entry.path())
            .collect();
        json_files(&folder)
            .chain(days.iter().flat_map(|day| json_files(day)))
            .collect()
    }
}

/// Whether the session a presence describes is there: running, or parked
/// with its holder waiting to start it again.
#[must_use]
pub fn alive(presence: Option<&Presence>, process_exists: impl Fn(u32) -> bool) -> bool {
    presence.is_some_and(|p| {
        p.state == "parked"
            || p.owner
                .as_ref()
                .and_then(|o| o.pid)
                .is_some_and(process_exists)
    })
}

/// Whether the session a presence describes can take a turn now: its pi's
/// process is there in this `boot`, since a pid from another boot may name
/// some other process now, and a hosted one is still on its host's roster,
/// since a host that dropped the conversation lives on under the same pid.
#[must_use]
pub fn running(
    presence: &Presence,
    boot: &str,
    rosters: &Rosters,
    process_exists: impl Fn(u32) -> bool,
) -> bool {
    let owner = presence.owner.as_ref();
    let this_boot = owner
        .and_then(|o| o.boot_id.as_deref())
        .is_some_and(|b| b == boot);
    let held = presence
        .hosted
        .as_ref()
        .is_none_or(|h| rosters.holds(&h.host, &presence.session));
    this_boot && held && owner.and_then(|o| o.pid).is_some_and(process_exists)
}

/// The stamp a message's id starts with, in milliseconds, as the harness
/// stamps them: `<ms>-<from>-<pid>-<hex>`.
#[must_use]
pub fn stamped_at(id: &str) -> Option<i64> {
    id.split('-').next()?.parse().ok()
}

/// When each session's log under `logs` was last written, in seconds, by
/// session id. pi keeps one log a session, in a folder for its working
/// directory, named `<started>_<session>.jsonl`, and writes to it at
/// every turn.
#[must_use]
pub fn logs_written(logs: &Path) -> BTreeMap<String, i64> {
    let mut written = BTreeMap::new();
    for (session, _, at) in session_logs(logs) {
        let newest = written.entry(session).or_insert(at);
        *newest = (*newest).max(at);
    }
    written
}

/// What the session logs under a folder hold, in seconds, by session id.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// When each last worked: its newest reply or tool result.
    pub worked: BTreeMap<String, i64>,
    /// When each last said anything, a reply cut short among them: a
    /// model call its presence counts as a turn leaves one, whether or
    /// not it was work.
    pub said: BTreeMap<String, i64>,
}

/// What each session's log under `logs` holds, of those written at
/// `since` or later. A host writes a log as it resumes a session, with no
/// turn taken (idle.rs, 18 November), and a restart or midnight clears a
/// presence's last turn, so when a log was written says nothing of work;
/// what it holds does, read from its end back.
#[must_use]
pub fn logs_held(logs: &Path, since: i64) -> Held {
    held_where(logs, since, |_| true)
}

/// What the logs of `sessions` alone hold, as [`logs_held`] reads every
/// session's, for a reader asked each minute while he looks: a log's end
/// is up to a megabyte, and he asks of a few seats, not of every session
/// that wrote in half a day.
#[must_use]
pub fn logs_held_of(logs: &Path, since: i64, sessions: &BTreeSet<&str>) -> Held {
    held_where(logs, since, |session| sessions.contains(session))
}

/// What each session's log under `logs` holds, of those `wanted` that
/// were written at `since` or later.
fn held_where(logs: &Path, since: i64, wanted: impl Fn(&str) -> bool) -> Held {
    let mut held = Held::default();
    let newest = |of: &mut BTreeMap<String, i64>, session: &str, at: i64| {
        let kept = of.entry(session.to_owned()).or_insert(at);
        *kept = (*kept).max(at);
    };
    for (session, log, written) in session_logs(logs) {
        if written < since || !wanted(&session) {
            continue;
        }
        let Some((said, worked)) = last_said(&log) else {
            continue;
        };
        newest(&mut held.said, &session, said);
        if let Some(at) = worked {
            newest(&mut held.worked, &session, at);
        }
    }
    held
}

/// How much of a log's end is read first for its last work: a megabyte,
/// which holds most turns' ends.
const TAIL: u64 = 1 << 20;

/// When the log at `log` last said anything, and when it last held
/// work, in seconds, as `said_at` reads a line; none when it says
/// nothing. Its last `TAIL` bytes are read first, and eight times
/// as far back each time they hold none, to the whole log: one tool
/// result, an image's say, or a run of what a session was only given
/// can outrun any tail, and a log read as holding no work says its
/// session did none. A read begun mid-line opens with a line's end,
/// which is no entry and is passed over.
fn last_said(log: &Path) -> Option<(i64, Option<i64>)> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(log).ok()?;
    let size = file.metadata().ok()?.len();
    let mut span = TAIL;
    loop {
        let from = size.saturating_sub(span);
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut tail = Vec::new();
        file.read_to_end(&mut tail).ok()?;
        let text = String::from_utf8_lossy(&tail);
        let mut said = text.lines().rev().filter_map(said_at);
        let newest = said.next();
        let worked = newest
            .into_iter()
            .chain(said)
            .find_map(|(at, work)| work.then_some(at));
        if worked.is_some() || from == 0 {
            return newest.map(|(at, _)| (at, worked));
        }
        span = span.saturating_mul(8);
    }
}

/// When `line` of a log says its session said something, in seconds: a
/// reply or a tool's result; and whether that was work. A reply pi marks
/// as cut short, by an error or by being stopped, isn't work: it writes
/// one when a request fails or is called off (200 of them in one
/// session's log on 4 December 2026), so a session stuck asking again
/// would read as at work by them.
fn said_at(line: &str) -> Option<(i64, bool)> {
    let entry: serde_json::Value = serde_json::from_str(line).ok()?;
    let message = &entry["message"];
    let role = message["role"].as_str();
    if entry["type"] != "message" || !matches!(role, Some("assistant" | "toolResult")) {
        return None;
    }
    let cut = matches!(message["stopReason"].as_str(), Some("error" | "aborted"));
    let at = entry["timestamp"]
        .as_str()?
        .parse::<jiff::Timestamp>()
        .ok()?;
    Some((at.as_second(), !cut))
}

/// Each session log under `logs`: its session, its path and when it was
/// last written, in seconds. Only a file counts, as pi writes one: a
/// pipe or a link by a log's name would hang its reader or read another
/// file as that session's.
fn session_logs(logs: &Path) -> Vec<(String, PathBuf, i64)> {
    let mut found = Vec::new();
    for folder in fs::read_dir(logs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
    {
        for log in fs::read_dir(folder.path())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
        {
            let name = log.file_name();
            let Some(session) = name
                .to_str()
                .and_then(|name| name.strip_suffix(".jsonl"))
                .and_then(|name| name.rsplit_once('_'))
                .map(|(_, session)| session.to_owned())
            else {
                continue;
            };
            let Some(at) = log
                .metadata()
                .ok()
                .filter(fs::Metadata::is_file)
                .and_then(|meta| meta.modified().ok())
                .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                .and_then(|at| i64::try_from(at.as_secs()).ok())
            else {
                continue;
            };
            found.push((session, log.path(), at));
        }
    }
    found
}

fn json_files(folder: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_s_log_says_when_it_was_last_written() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("--home-joel-src--");
        fs::create_dir_all(&folder).unwrap();
        let log = folder.join("2026-11-09T03-32-08-305Z_01a1be5c-fff0.jsonl");
        fs::write(&log, "{}\n").unwrap();
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_794_197_847);
        fs::File::options()
            .write(true)
            .open(&log)
            .unwrap()
            .set_modified(at)
            .unwrap();
        fs::write(folder.join("notes.txt"), "").unwrap();
        let written = logs_written(dir.path());
        assert_eq!(
            written.into_iter().collect::<Vec<_>>(),
            [("01a1be5c-fff0".to_owned(), 1_794_197_847)]
        );
        assert!(logs_written(&dir.path().join("none")).is_empty());
    }

    /// A log's last work is its newest reply or tool result, not what a
    /// host wrote resuming it after, nor a mesh message it was given, and
    /// the newest of a session's logs says it; one written before
    /// `since`, to the second, or holding no work, says none.
    #[test]
    fn a_session_s_log_says_when_it_last_worked_not_when_it_was_resumed() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("--home-joel-src--");
        fs::create_dir_all(&folder).unwrap();
        let entry = |kind: &str, role: Option<&str>, at: &str| {
            let mut entry = serde_json::json!({"type": kind, "timestamp": at});
            if let Some(role) = role {
                entry["message"] = serde_json::json!({"role": role});
            }
            entry.to_string()
        };
        let resumed = [
            entry("message", Some("user"), "2026-11-18T07:19:00Z"),
            entry("message", Some("assistant"), "2026-11-18T07:19:30Z"),
            entry("message", Some("toolResult"), "2026-11-18T07:20:00Z"),
            entry("session_info", None, "2026-11-18T10:18:00Z"),
            entry("custom_message", None, "2026-11-18T10:19:00Z"),
            entry("message", Some("user"), "2026-11-18T10:20:00Z"),
            "not an entry".to_owned(),
        ]
        .join("\n");
        fs::write(
            folder.join("2026-11-09T03-32-08-305Z_s-resumed.jsonl"),
            resumed,
        )
        .unwrap();
        fs::write(
            folder.join("2026-11-08T03-32-08-305Z_s-resumed.jsonl"),
            entry("message", Some("assistant"), "2026-11-17T07:00:00Z"),
        )
        .unwrap();
        fs::write(
            folder.join("2026-11-09T03-32-08-305Z_s-idle.jsonl"),
            entry("session", None, "2026-11-18T10:18:00Z"),
        )
        .unwrap();
        let worked: Vec<(String, i64)> = logs_held(dir.path(), 0).worked.into_iter().collect();
        let written = logs_written(dir.path())["s-resumed"];
        let since = [written, written + 1].map(|since| logs_held(dir.path(), since).worked.len());
        assert_eq!(
            (worked, since),
            (
                vec![(
                    "s-resumed".to_owned(),
                    "2026-11-18T07:20:00Z"
                        .parse::<jiff::Timestamp>()
                        .unwrap()
                        .as_second(),
                )],
                [1, 0],
            ),
            "a log's resume, a message it was given, an older log or one with no work \
             read as its last work, or since was read a second out"
        );
    }

    /// A log's last work is found however far back from its end it lies,
    /// past one long entry or a long run of what it was only given; a
    /// reply cut short by an error or a stop isn't work, though it is
    /// said, alone in a log or after its work; and only a file pi wrote
    /// is read, never a link by a log's name.
    #[test]
    fn a_log_s_last_work_is_found_far_back_and_a_cut_reply_isnt_work() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("--home-joel-src--");
        fs::create_dir_all(&folder).unwrap();
        let filler = "x".repeat(usize::try_from(TAIL).unwrap() + 1);
        let entry = |kind: &str, role: &str, stop: &str, pad: &str, at: &str| {
            serde_json::json!({
                "type": kind,
                "timestamp": at,
                "message": {"role": role, "stopReason": stop, "content": pad},
            })
            .to_string()
        };
        let first = "2026-11-18T07:00:00Z";
        let then = "2026-11-18T08:00:00Z";
        let cases = [
            // Its last entry a tool result longer than the tail.
            (
                "s-long",
                vec![
                    entry("message", "assistant", "toolUse", "", first),
                    entry("message", "toolResult", "", &filler, then),
                ],
            ),
            // Work, then more than a tail of what it was only given.
            (
                "s-buried",
                vec![
                    entry("message", "assistant", "stop", "", first),
                    entry("custom_message", "", "", &filler, then),
                ],
            ),
            // A read begun inside a long line, its work after it.
            (
                "s-far",
                vec![
                    filler.clone(),
                    entry("message", "assistant", "stop", "", first),
                ],
            ),
            // A reply that failed and one called off, after its work.
            (
                "s-cut",
                vec![
                    entry("message", "toolResult", "", "", first),
                    entry("message", "assistant", "error", "", then),
                    entry("message", "assistant", "aborted", "", then),
                ],
            ),
            // Nothing but a reply that failed.
            (
                "s-failed",
                vec![entry("message", "assistant", "error", "", then)],
            ),
        ];
        for (session, lines) in &cases {
            let path = folder.join(format!("2026-11-09T03-32-08-305Z_{session}.jsonl"));
            fs::write(path, lines.join("\n")).unwrap();
        }
        std::os::unix::fs::symlink(
            folder.join("2026-11-09T03-32-08-305Z_s-cut.jsonl"),
            folder.join("2026-11-09T03-32-08-305Z_s-link.jsonl"),
        )
        .unwrap();
        let at = |at: &str| at.parse::<jiff::Timestamp>().unwrap().as_second();
        let held = logs_held(dir.path(), 0);
        let of = |sessions: &[(&str, &str)]| -> BTreeMap<String, i64> {
            sessions
                .iter()
                .map(|(session, when)| ((*session).to_owned(), at(when)))
                .collect()
        };
        let worked = [
            ("s-buried", first),
            ("s-cut", first),
            ("s-far", first),
            ("s-long", then),
        ];
        let said = [
            ("s-buried", first),
            ("s-cut", then),
            ("s-failed", then),
            ("s-far", first),
            ("s-long", then),
        ];
        assert_eq!(
            held,
            Held {
                worked: of(&worked),
                said: of(&said),
            },
            "work past a long entry or a long run was missed, a cut reply read as \
             work or not as said, or a link by a log's name was read"
        );
    }

    /// Asked of some sessions' logs alone, no other session's is read.
    #[test]
    fn asked_of_some_sessions_only_their_logs_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("--home-joel-src--");
        fs::create_dir_all(&folder).unwrap();
        let at = "2026-11-18T07:00:00Z";
        let line = serde_json::json!({
            "type": "message",
            "timestamp": at,
            "message": {"role": "assistant", "stopReason": "stop", "content": ""},
        })
        .to_string();
        for session in ["s-asked", "s-other"] {
            let path = folder.join(format!("2026-11-09T03-32-08-305Z_{session}.jsonl"));
            fs::write(path, &line).unwrap();
        }
        let at = at.parse::<jiff::Timestamp>().unwrap().as_second();
        let one = BTreeMap::from([("s-asked".to_owned(), at)]);
        assert_eq!(
            logs_held_of(dir.path(), 0, &BTreeSet::from(["s-asked", "s-none"])),
            Held {
                worked: one.clone(),
                said: one,
            },
            "asked of one session's log, another's was read or its own wasn't"
        );
    }

    fn mesh() -> (tempfile::TempDir, Mesh) {
        let dir = tempfile::tempdir().unwrap();
        for folder in [
            "mesh-workflow/messages",
            "mesh-workflow/presence",
            "park-workflow/parked",
        ] {
            fs::create_dir_all(dir.path().join(folder)).unwrap();
        }
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        (dir, mesh)
    }

    fn question(id: &str, to: &str) -> Message {
        Message {
            v: 1,
            id: id.into(),
            at: "2026-11-07T02:00:00.000Z".into(),
            from: "CADENCE".into(),
            to: vec![format!("@{to}")],
            intent: "question".into(),
            text: "a target slipped".into(),
            pid: 1,
            re: None,
            supersedes: None,
            ends_hold: false,
        }
    }

    #[test]
    fn a_sent_message_lands_whole_under_its_id() {
        let (_dir, mesh) = mesh();
        mesh.send(&question("1-CADENCE-1-aa", "WATCHER")).unwrap();
        let landed = mesh.root.join("mesh-workflow/messages/1-CADENCE-1-aa.json");
        let read: Message = serde_json::from_slice(&fs::read(landed).unwrap()).unwrap();
        assert_eq!(read, question("1-CADENCE-1-aa", "WATCHER"));
    }

    /// A message that can't be moved into place, as one whose place a
    /// folder holds can't, leaves no staged file: a sender that tries
    /// again would else lay one at every try.
    #[test]
    fn a_message_that_cant_be_laid_leaves_no_staged_file() {
        let (_dir, mesh) = mesh();
        let folder = mesh.root.join("mesh-workflow/messages");
        let held = "7-CADENCE-7-bb.json";
        fs::create_dir_all(folder.join(held)).expect("a folder in the message's place");
        let unlaid = mesh.send(&question("7-CADENCE-7-bb", "WATCHER"));
        let left: Vec<String> = fs::read_dir(&folder)
            .expect("the folder lists")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            unlaid.is_err() && left == [held],
            "a message that couldn't be laid was sent, or left its staged file: {unlaid:?} {left:?}"
        );
    }

    #[test]
    fn a_question_to_a_parked_session_wakes_it() {
        let (dir, mesh) = mesh();
        let wake = dir.path().join("wake");
        let marker = serde_json::json!({"session": "s1", "addresses": ["WATCHER"], "wake": wake});
        fs::write(
            mesh.root.join("park-workflow/parked/s1.json"),
            marker.to_string(),
        )
        .unwrap();
        mesh.send(&question("1-CADENCE-1-aa", "WATCHER")).unwrap();
        assert!(fs::read_to_string(wake).unwrap().contains("1-CADENCE-1-aa"));
    }

    #[test]
    fn the_newest_presence_by_an_address_is_found() {
        let (_dir, mesh) = mesh();
        let folder = mesh.root.join("mesh-workflow/presence");
        let one =
            r#"{"session":"old","addresses":["WATCHER"],"state":"listening","at":"2026-11-06"}"#;
        let two =
            r#"{"session":"new","addresses":["WATCHER","AB12"],"state":"busy","at":"2026-11-07"}"#;
        fs::write(folder.join("a.json"), one).unwrap();
        fs::write(folder.join("b.json"), two).unwrap();
        assert_eq!(mesh.presence("WATCHER").unwrap().session, "new");
        assert!(mesh.presence("NOBODY").is_none());
    }

    #[test]
    fn a_listing_says_whether_it_listed_and_which_presences_it_couldnt_read() {
        let dir = tempfile::tempdir().unwrap();
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        let absent = mesh.listed();
        assert!(
            absent.unlisted.is_some() && absent.presences.is_empty() && absent.torn.is_empty(),
            "a presence folder that isn't there read as one listed, holding none: {absent:?}"
        );
        fs::create_dir_all(mesh.presences()).unwrap();
        let empty = mesh.listed();
        assert!(
            empty.unlisted.is_none() && empty.presences.is_empty() && empty.torn.is_empty(),
            "a presence folder holding none read as one that couldn't be listed: {empty:?}"
        );
        // One whole, one written by half, one a folder where a file
        // belongs, and one staged beside them, which is no presence yet.
        let at = |name: &str| mesh.presences().join(name);
        fs::write(at("whole.json"), r#"{"session": "whole"}"#).unwrap();
        fs::write(at("half.json"), r#"{"session": "ha"#).unwrap();
        fs::write(at("staged.json.new"), "{").unwrap();
        fs::create_dir(at("barred.json")).unwrap();
        let listed = mesh.listed();
        let read: Vec<&str> = listed
            .presences
            .iter()
            .map(|p| p.session.as_str())
            .collect();
        assert_eq!(
            (read, listed.torn, listed.unlisted),
            (
                vec!["whole"],
                BTreeSet::from(["barred".to_owned(), "half".to_owned()]),
                None
            ),
            "a listing didn't name, by its file, each presence there and unread"
        );
        assert_eq!(
            mesh.all().len(),
            1,
            "every presence isn't each one the listing read"
        );
    }

    #[test]
    fn the_living_are_counted_once_each_and_the_gone_not_at_all() {
        let dir = tempfile::tempdir().unwrap();
        let mesh = Mesh {
            root: dir.path().to_owned(),
        };
        fs::create_dir_all(mesh.presences()).unwrap();
        // The old one's pid is alive, but in another boot, so some other
        // process holds it now.
        for (name, pid, boot) in [
            ("two", 7, "this"),
            ("gone", 8, "this"),
            ("old", 9, "before"),
            ("one", 9, "this"),
        ] {
            let presence = serde_json::json!({
                "session": name, "addresses": [format!("{name}-A"), format!("{name}-B")],
                "state": "listening", "owner": {"pid": pid, "bootId": boot}});
            fs::write(
                mesh.presences().join(format!("{name}.json")),
                presence.to_string(),
            )
            .unwrap();
        }
        let rosters = mesh.rostered(0);
        assert_eq!(
            mesh.living(|p| running(p, "this", &rosters, |pid| pid != 8)),
            2,
            "a session of two addresses counted twice, or a gone or old one counted"
        );
    }

    #[test]
    fn a_parked_session_is_alive_and_a_gone_process_isnt() {
        let parked = Presence {
            session: "s".into(),
            addresses: vec![],
            state: "parked".into(),
            at: serde_json::Value::Null,
            owner: None,
            orchestrated_by: None,
            heads: serde_json::Value::Null,
            quest: None,
            title: String::new(),
            groups: vec![],
            usage: serde_json::Value::Null,
            hosted: None,
            doing: serde_json::Value::Null,
            wanting: serde_json::Value::Null,
            strip: serde_json::Value::Null,
            machine: None,
            driven: serde_json::Value::Null,
            spoken_at: serde_json::Value::Null,
            waits: serde_json::Value::Null,
            began: serde_json::Value::Null,
        };
        assert!(alive(Some(&parked), |_| false));
        let gone = Presence {
            state: "listening".into(),
            owner: Some(Owner {
                pid: Some(7),
                started_at: None,
                boot_id: None,
            }),
            ..parked
        };
        assert!(!alive(Some(&gone), |_| false));
        assert!(alive(Some(&gone), |pid| pid == 7));
        assert!(!alive(None, |_| true));
    }

    /// A strip's wait is the moment of its `waitingOn` line where that
    /// line holds words: 100,000 s is 1970-01-02T03:46:40Z.
    #[test]
    fn a_strip_names_a_wait_only_in_words_with_a_moment_that_reads() {
        let at = "1970-01-02T03:46:40Z";
        let line = |line: serde_json::Value| serde_json::json!({ "waitingOn": line });
        for (strip, named, why) in [
            (
                line(serde_json::json!({"text": "a laptop update", "at": at})),
                Some(100_000),
                "a wait in words with its moment",
            ),
            (
                line(serde_json::json!({"text": "an update", "at": "1970-01-02T03:46:40.750Z"})),
                Some(100_000),
                "a moment with a part of a second",
            ),
            (
                line(serde_json::json!({"text": " \n", "at": at})),
                None,
                "a line of blanks",
            ),
            (
                line(serde_json::json!({"text": "", "at": at})),
                None,
                "a line cleared",
            ),
            (
                line(serde_json::json!({"at": at})),
                None,
                "a line with no words at all",
            ),
            (
                line(serde_json::json!({"text": "a laptop update"})),
                None,
                "words with no moment",
            ),
            (
                line(serde_json::json!({"text": "a laptop update", "at": "soon"})),
                None,
                "a moment that doesn't read",
            ),
            (
                line(serde_json::json!({"text": "a laptop update", "at": 100_000})),
                None,
                "a moment written as a number",
            ),
            (
                line(serde_json::json!("a laptop update")),
                None,
                "a line of bare words",
            ),
            (
                serde_json::json!({"now": {"text": "resting", "at": at}}),
                None,
                "another line of the strip",
            ),
            (serde_json::Value::Null, None, "a null strip"),
        ] {
            let presence: Presence =
                serde_json::from_value(serde_json::json!({"session": "s", "strip": strip}))
                    .expect("a presence");
            assert_eq!(presence.named_wait(), named, "{why}");
        }
        let bare: Presence =
            serde_json::from_value(serde_json::json!({"session": "s"})).expect("a presence");
        assert_eq!(
            bare.named_wait(),
            None,
            "a presence that writes no strip named a wait"
        );
    }

    #[test]
    fn a_conversation_a_live_host_holds_runs_and_one_it_left_does_not() {
        // As 1H56ZJ's presence read once the background host held it.
        let presence = |hosted: serde_json::Value| -> Presence {
            serde_json::from_value(serde_json::json!({
                "session": "01a1be5c",
                "addresses": ["1H56ZJ"],
                "state": "listening",
                "owner": {"pid": 1_784_702, "host": "work-background"},
                "hosted": hosted,
            }))
            .unwrap()
        };
        let host = |pid| pid == 1_784_702;
        let no_pi = |_| false;
        let held = presence(serde_json::json!({
            "host": "work-background",
            "conversation": "01a1be5c",
        }));
        assert!(held.runs(no_pi, host), "its host runs, so it does");
        assert!(!held.runs(no_pi, |_| false), "its host is gone, so it is");
        let unhosted = presence(serde_json::Value::Null);
        assert!(
            !unhosted.runs(no_pi, host),
            "a host owning it unsaid is a reused pid, not its host"
        );
        let another = presence(serde_json::json!({
            "host": "work-background",
            "conversation": "someone-else",
        }));
        assert!(
            !another.runs(no_pi, host),
            "the host holds another conversation"
        );
        assert!(
            unhosted.runs(|pid| pid == 1_784_702, |_| false),
            "a pi of its own runs"
        );
        assert_eq!(held.host(), Some("work-background"));
        assert_eq!(unhosted.host(), None, "it says no host");
        assert_eq!(another.host(), None, "its host holds another conversation");
    }

    #[test]
    fn each_hosts_roster_is_read_by_its_name_and_a_torn_one_rules_nothing_out() {
        let (dir, mesh) = mesh();
        let rosters = dir.path().join("host-rosters");
        fs::create_dir_all(&rosters).unwrap();
        fs::write(
            rosters.join("work-background.json"),
            r#"{"v":1,"sessions":[{"sessionId":"a","cwd":"/w"},{"cwd":"/x"}]}"#,
        )
        .unwrap();
        fs::write(rosters.join("work-attended.json"), "{\"sessi").unwrap();
        fs::write(rosters.join("work-background.json.lock"), "pid 5").unwrap();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_secs()).unwrap())
            .unwrap();
        assert!(
            mesh.rostered(now + TORN_AT_MOST).torn().is_empty(),
            "a roster unreadable this long is broken, and rules nothing out"
        );
        let rostered = mesh.rostered(now);
        assert_eq!(rostered.holders("a"), ["work-background"]);
        assert!(
            rostered.holders("b").is_empty(),
            "no readable roster holds it"
        );
        assert_eq!(rostered.torn(), ["work-attended"], "a lock is no roster");
        assert!(
            rostered.holds("work-background", "a"),
            "a roster that lists it holds it"
        );
        assert!(
            !rostered.holds("work-background", "b"),
            "a roster that reads and doesn't list it doesn't hold it"
        );
        assert!(
            rostered.holds("work-attended", "b"),
            "a torn roster, mid-rewrite, can't rule it out"
        );
        assert!(
            rostered.holds("gone-host", "b"),
            "nor can a host with no roster, whose unit says whether it's down"
        );
        fs::write(
            rosters.join("work-background.json"),
            r#"{"sessions":[{"sessionId":7},{"sessionId":"a"}]}"#,
        )
        .unwrap();
        assert!(
            mesh.rostered(now).holds("work-background", "a")
                && !mesh.rostered(now).holds("work-background", "7"),
            "one badly typed entry doesn't drop the rest"
        );
    }

    #[test]
    fn what_an_address_sent_is_read_back_in_order() {
        let (_dir, mesh) = mesh();
        let mut answer = question("2-WATCHER-9-bb", "CADENCE");
        answer.from = "WATCHER".into();
        answer.re = Some("1-CADENCE-1-aa".into());
        mesh.send(&answer).unwrap();
        mesh.send(&question("1-CADENCE-1-aa", "WATCHER")).unwrap();
        let sent = mesh.sent_by("WATCHER");
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].re.as_deref(), Some("1-CADENCE-1-aa"));
        assert_eq!(stamped_at(&sent[0].id), Some(2));
    }

    #[test]
    fn what_an_address_sent_is_read_from_the_day_folders_too() {
        let (_dir, mesh) = mesh();
        let mut card = question("1-WATCHER-9-aa", "CADENCE");
        card.from = "WATCHER".into();
        mesh.send(&card).unwrap();
        let day = mesh.messages().join("2026-11-11");
        fs::create_dir_all(&day).unwrap();
        fs::rename(
            mesh.messages().join("1-WATCHER-9-aa.json"),
            day.join("1-WATCHER-9-aa.json"),
        )
        .unwrap();
        card.id = "2-WATCHER-9-bb".into();
        mesh.send(&card).unwrap();
        let ids: Vec<String> = mesh.sent_by("WATCHER").into_iter().map(|m| m.id).collect();
        assert_eq!(
            ids,
            ["1-WATCHER-9-aa", "2-WATCHER-9-bb"],
            "a message filed into its day's folder is still read, in order"
        );
    }

    #[test]
    fn what_was_sent_since_a_moment_is_read_from_its_stamp_and_recent_days() {
        let (_dir, mesh) = mesh();
        // 2026-11-18 05:00 UTC, midnight in Toronto, and an hour either side.
        let midnight = 1_794_978_000_000_i64;
        for (id, day) in [
            (format!("{}-A-1-aa", midnight - 3_600_000), "2026-11-18"),
            (format!("{}-A-1-bb", midnight + 3_600_000), "2026-11-18"),
            (format!("{}-A-1-cc", midnight + 3_600_000), "2026-11-16"),
            (format!("{}-A-1-dd", midnight + 7_200_000), ""),
        ] {
            mesh.send(&question(&id, "B")).unwrap();
            if !day.is_empty() {
                let folder = mesh.messages().join(day);
                fs::create_dir_all(&folder).unwrap();
                fs::rename(
                    mesh.messages().join(format!("{id}.json")),
                    folder.join(format!("{id}.json")),
                )
                .unwrap();
            }
        }
        let mut ids: Vec<String> = mesh
            .sent_since(midnight)
            .into_iter()
            .map(|m| m.id)
            .collect();
        ids.sort();
        assert_eq!(
            ids,
            [
                format!("{}-A-1-bb", midnight + 3_600_000),
                format!("{}-A-1-dd", midnight + 7_200_000)
            ],
            "one sent before the moment read, one since missed, or a day long past listed"
        );
    }

    #[test]
    fn an_askers_asks_are_read_with_the_replies_of_those_who_may_answer_them() {
        let (_dir, mesh) = mesh();
        let reply = |id: &str, from: &str, re: Option<&str>| Message {
            from: from.to_owned(),
            re: re.map(str::to_owned),
            ..question(id, "CADENCE")
        };
        let sent = [
            question("5-CADENCE-1-aa", "OWNER"),
            question("10-CADENCE-1-bb", "OWNER"),
            question("11-CADENCE-1-cc", "OTHER"),
            reply("6-OWNER-1-dd", "OWNER", Some("5-CADENCE-1-aa")),
            reply("12-OWNER-1-ee", "OWNER", Some("10-CADENCE-1-bb")),
            reply("13-STRANGER-1-ff", "STRANGER", Some("10-CADENCE-1-bb")),
            reply("14-OWNER-1-gg", "OWNER", Some("11-CADENCE-1-cc")),
            reply("15-OWNER-1-hh", "OWNER", None),
            reply("16-OWNER-1-ii", "OWNER", Some("bb")),
        ];
        for message in &sent {
            mesh.send(message).unwrap();
        }
        let (asked, answered) = mesh.asked_and_answered(
            10,
            "CADENCE",
            |ask| ask.to == ["@OWNER"],
            |asks| asks.iter().flat_map(Message::went_to).collect(),
        );
        let ids = |messages: &[Message]| -> Vec<String> {
            let mut ids: Vec<String> = messages.iter().map(|m| m.id.clone()).collect();
            ids.sort();
            ids
        };
        assert_eq!(
            (ids(&asked), ids(&answered)),
            (
                vec!["10-CADENCE-1-bb".to_owned()],
                vec!["12-OWNER-1-ee".to_owned()]
            ),
            "an ask from before the moment or one not kept was read, or a reply to either, \
             one from a sender who may not answer, or one naming no ask by its whole id"
        );
    }

    #[test]
    fn a_session_runs_in_this_boot_and_on_its_hosts_roster() {
        let presence = |boot: &str, host: Option<&str>| -> Presence {
            serde_json::from_value(serde_json::json!({
                "session": "s1",
                "owner": {"pid": 7, "bootId": boot},
                "hosted": host.map(|h| serde_json::json!({"host": h, "conversation": "s1"})),
            }))
            .expect("a presence is read from its record")
        };
        let rosters = Rosters(
            [
                ("holding".to_owned(), Some(["s1".to_owned()].into())),
                ("dropped".to_owned(), Some(BTreeSet::new())),
            ]
            .into(),
        );
        let runs = |p: &Presence| running(p, "b1", &rosters, |pid| pid == 7);
        assert_eq!(
            [
                runs(&presence("b1", None)),
                runs(&presence("b0", None)),
                runs(&presence("b1", Some("holding"))),
                runs(&presence("b1", Some("dropped"))),
                running(&presence("b1", None), "b1", &rosters, |_| false),
            ],
            [true, false, true, false, false],
            "a session ran from another boot, off its host's roster or with no process"
        );
    }
}
