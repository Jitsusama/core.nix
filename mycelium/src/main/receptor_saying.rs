//! How a receptor says it stands, `mycelium receptors say`: what it
//! takes, and the record and items it writes.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use mycelium::place;

use super::asked_wrongly_by;

/// How a receptor says it stands: counts and times, and for GitHub and
/// calls the changes or events it names.
#[derive(clap::Args)]
pub(super) struct ReceptorSaid {
    /// What it senses: slack, mail, calendar, calls, reviews, github or
    /// messages; or changes, or a source its node's table of senses
    /// says, 1 to 16 lowercase letters, which its node serves only
    /// where the table says it.
    #[arg(value_parser = receptor_source)]
    source: String,
    /// How it stands.
    #[arg(long, value_parser = ["reading", "quiet", "failing", "off"])]
    state: String,
    /// Signals it brought in in the last hour.
    #[arg(long, default_value_t = 0)]
    hour: u32,
    /// Signals it brought in today.
    #[arg(long, default_value_t = 0)]
    today: u32,
    /// Of today's, those addressed to its person.
    #[arg(long, default_value_t = 0)]
    addressed: u32,
    /// How often it reads, in seconds.
    #[arg(long)]
    every: u32,
    /// The process that keeps it, which the node marks it off without.
    #[arg(long)]
    pid: u32,
    /// Mycelium's own folder, if not where it goes by default.
    #[arg(long = "state-folder")]
    state_folder: Option<PathBuf>,
    /// An owner whose changes it may name with `--item`, repeated for
    /// each. Named at all, its items are written whole, so none clears
    /// them. Only GitHub's, Slack's and the reviews receptor name
    /// changes; calls' names events.
    #[arg(long = "owner", value_name = "OWNER")]
    owners: Vec<String>,
    /// A change asking the person's review, as `owner/name#N`, repeated
    /// for each; its owner must be named with `--owner`. GitHub's
    /// receptor may say who wrote it, as `owner/name#N@LOGIN`, and
    /// the reviews receptor as `owner/name#N@ADDRESS`.
    #[arg(long = "item", value_name = "CHANGE", requires = "owners")]
    items: Vec<String>,
    /// How the review of one of its changes was asked of the person,
    /// as `owner/name#N=directly` or `owner/name#N=through:ORG/SLUG`,
    /// repeated for each; said by GitHub's receptor alone.
    #[arg(long = "asked", value_name = "CHANGE=WAY", requires = "items")]
    asked: Vec<String>,
    /// A calendar event a call's summary is written for, by its id,
    /// repeated for each. Calls' receptor alone names events, and its
    /// items are written whole each time it says it reads or is quiet,
    /// so one not named again is gone.
    #[arg(long = "event", value_name = "EVENT")]
    events: Vec<String>,
}

/// `said` where a receptor may be of the source it names, as
/// [`mycelium::receptor::Source::of`] judges it.
fn receptor_source(said: &str) -> Result<String, String> {
    mycelium::receptor::Source::of(said)
        .map(|_| said.to_owned())
        .ok_or_else(|| {
            "a receptor is of slack, mail, calendar, calls, reviews, github, messages or \
             changes, or of a source its node's table of senses says, 1 to 16 lowercase \
             letters, and never of sensed, mycelium or node, which no source goes by"
                .to_owned()
        })
}

/// Writes how the receptor `said` stands for `realm`, saying where, and
/// what it keeps: the changes of a receptor that names them, GitHub's,
/// Slack's or the reviews one, when it names its owners, and calls'
/// events whenever it says it reads or is quiet. A calls
/// receptor failing or off leaves its events as they stood, since what
/// it couldn't read says nothing of which calls stand, and wiping them
/// would feed each claiming cell again once it reads.
///
/// Each item, and the record, is judged before anything is written, so
/// one refused leaves both files as they were. Where this process
/// reaches its node through the `worker` socket alone, the node writes
/// the record instead ([`said_through`]).
pub(super) fn receptor_said(
    said: ReceptorSaid,
    realm: String,
    worker: Option<&Path>,
) -> io::Result<()> {
    use mycelium::receptor::{self, Counts, Record, Source, State};
    if let Some(worker) = worker {
        return said_through(&said, worker);
    }
    let word = |what: &str, value: &str| {
        serde_json::from_value(serde_json::Value::from(value))
            .map_err(|_| asked_wrongly_by(format!("{value:?} is no receptor's {what}")))
    };
    let source = Source::of(&said.source)
        .ok_or_else(|| asked_wrongly_by(format!("{:?} is no receptor's source", said.source)))?;
    let state: State = word("state", &said.state)?;
    let keeps_none = |what: &str| {
        asked_wrongly_by(match source {
            // `changes` is one of these, and "keeps no changes" of it
            // would read as its reading none.
            Source::Said(_) => format!(
                "a receptor of {} names no {what}: it feeds no cell an item",
                source.name()
            ),
            _ => format!("the {} receptor keeps no {what}", source.name()),
        })
    };
    let names_changes = matches!(source, Source::Github | Source::Slack | Source::Reviews);
    if !names_changes && !said.owners.is_empty() {
        return Err(keeps_none("changes"));
    }
    if source != Source::Calls && !said.events.is_empty() {
        return Err(keeps_none("events"));
    }
    // Every event is judged, whatever the state, so a title passed as one
    // is refused on any say; only a reading or quiet one writes them,
    // since a failing or off receptor can't say which calls stand.
    let events = said
        .events
        .iter()
        .map(|event| {
            mycelium::feed::event_of(event)
                .map(|named| (named, mycelium::feed::Reason::SummaryWritten, None))
                .map_err(|error| asked_wrongly_by(error.to_string()))
        })
        .collect::<io::Result<Vec<_>>>()?;
    let items = match source {
        _ if names_changes && !said.owners.is_empty() => Some(
            said.items
                .iter()
                .map(|item| {
                    mycelium::feed::change_by(item, &said.owners)
                        .map(|(named, login)| (named, mycelium::feed::Reason::ReviewAsked, login))
                        .map_err(|error| asked_wrongly_by(error.to_string()))
                })
                .collect::<io::Result<Vec<_>>>()?,
        ),
        Source::Calls if matches!(state, State::Reading | State::Quiet) => Some(events),
        _ => None,
    };
    let asked = mycelium::feed::asked_by(source, &said.asked, items.as_deref().unwrap_or(&[]))
        .map_err(|error| asked_wrongly_by(error.to_string()))?;
    let now = jiff::Timestamp::now();
    let record = Record {
        source,
        realm,
        state,
        since: now,
        read_at: now,
        every: said.every,
        pid: said.pid,
        started: receptor::started_at(said.pid),
        counts: Counts {
            hour: said.hour,
            today: said.today,
            addressed: said.addressed,
        },
    };
    let folder = receptor::folder(&said.state_folder.unwrap_or_else(place::state));
    let realm = record.realm.clone();
    // The round and counts are the words' own, so bounds they break are
    // asked wrongly; whether the process lives is judged after, by admits.
    receptor::sound(&record).map_err(|error| asked_wrongly_by(error.to_string()))?;
    receptor::admits(&record, &realm, &receptor::Here)?;
    // The items go first, so the node, woken by the record, reads the
    // items it was written beside rather than those before them. Who
    // wrote a change is the writer's alone to judge, and what it
    // refuses of that was asked wrongly.
    let kept = items
        .map(|items| mycelium::feed::write_asked(&folder, source, &realm, &items, &asked, now))
        .transpose()
        .map_err(|error| {
            if mycelium::feed::is_missaid(&error) {
                asked_wrongly_by(error.to_string())
            } else {
                error
            }
        })?;
    let written = receptor::write(&folder, &realm, record, &receptor::Here)?;
    writeln!(io::stdout().lock(), "{}", written.display())?;
    if let Some(kept) = kept {
        writeln!(io::stdout().lock(), "{}", kept.display())?;
    }
    Ok(())
}

/// How long a say through the worker socket waits to be written, and
/// again to be answered.
const SAID_WITHIN: Duration = Duration::from_secs(10);

/// Says how the receptor `said` stands to the node serving the worker
/// socket at `worker`, which writes the record into its own folder,
/// since one this account writes in its own is read by nobody. Only
/// how it stands goes: a change or an event it names is its own
/// person's node's to keep, so one named is refused before anything
/// is asked.
fn said_through(said: &ReceptorSaid, worker: &Path) -> io::Result<()> {
    if !said.owners.is_empty() || !said.events.is_empty() {
        return Err(asked_wrongly_by(
            "through a worker socket a receptor says only how it stands, and names no change \
             or event, which only a receptor beside its own person's node keeps",
        ));
    }
    let says = serde_json::json!({
        "source": said.source,
        "state": said.state,
        "every": said.every,
        "pid": said.pid,
        "hour": said.hour,
        "today": said.today,
        "addressed": said.addressed,
    });
    mycelium::sense::said_on_worker(worker, &says, SAID_WITHIN)?;
    writeln!(
        io::stdout().lock(),
        "said to the node at {}",
        worker.display()
    )
}
