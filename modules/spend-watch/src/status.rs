//! What the shell draws, written to the runtime directory: `status.json`,
//! small, for the overview's row and the margin, with a heartbeat so the
//! shell knows the watch still runs; `collection.json` (the collection
//! module), larger, for the launcher, written only when it changes; and
//! `budgets.json`, how each budget stands as `budgets --json` says it, for
//! pi's footer, which reads it rather than running a pass of its own in
//! every session. Every string is ready to draw, each with a quiet form for
//! while the screen is shared, so the shell does no arithmetic and formats
//! no money.

use crate::collection::Collection;
use crate::findings::{Finding, Severity};
use crate::money::{dollars, maybe_about, whole};
use crate::picture::{Figure, Picture};
use crate::series::Source;
use crate::standing::Standing;
use serde::Serialize;
use std::path::Path;

pub const VERSION: u32 = 1;

/// What the margin's header shows beside its name, and its footer beside
/// one hint, in the theme's face across the margin's 440 points: past them
/// a line ends in an ellipsis.
pub const HEADER: usize = 23;
pub const FOOTER: usize = 28;

/// Today's figure and how it stands, or the figure alone where both
/// wouldn't fit the margin's header.
fn value(today: &str, word: &str) -> String {
    let both = format!("{today} today · {word}");
    if word.is_empty() || both.chars().count() > HEADER {
        format!("{today} today")
    } else {
        both
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Said {
    pub value: String,
    pub badge: String,
    pub hint: String,
    /// The margin's footer: one short phrase, so it never runs out of room.
    pub context: String,
    /// The key of the row the spend collection lists for what it says,
    /// so the launcher's AI Spend piece opens that row's drawer rather
    /// than having none (X0G8U9, 2026-11-09).
    pub row: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellAction {
    /// What kind of thing it does, for its glyph: go, ask, sign-in,
    /// report, mark.
    pub kind: String,
    /// What the shell names it by in an act over the socket, which runs
    /// only an action the last pass offered under it (src/acts.rs).
    pub key: String,
    pub name: String,
    pub run: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub v: u32,
    pub heartbeat: f64,
    pub active: bool,
    pub role: String,
    pub wants: bool,
    pub title: String,
    /// As it's said, and as it's said while the screen is shared.
    pub open: Said,
    pub quiet: Said,
    pub actions: Vec<ShellAction>,
    /// When the tokens run out, while that's near; the shell raises it as
    /// its own notice and row (tokens.rs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<crate::tokens::Tokens>,
    /// When the last read of pi's logs that passed over none began, as
    /// an RFC 3339 instant; left out until one has. Said here and not
    /// in the collection, since the status is written every pass and
    /// the collection only when its text differs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs_read_at: Option<String>,
    /// How many logs the last read passed over, with the folders its
    /// walk couldn't list; left out where no read has ended, or the
    /// last couldn't list this machine's own sessions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logs_unread: Option<u64>,
}

fn figure_text(figure: &Figure) -> String {
    maybe_about(dollars(figure.dollars), figure.estimated)
}

/// The findings that ask for the person: unmarked, past a note.
fn asking(findings: &[Finding]) -> Vec<&Finding> {
    findings
        .iter()
        .filter(|finding| !finding.marked && finding.severity > Severity::Note)
        .collect()
}

/// Words fit to show while the screen is shared: none that hold an amount.
pub(crate) fn unpriced(text: &str) -> Option<String> {
    (!text.contains('$')).then(|| text.to_owned())
}

pub(crate) fn action_kind(action: &crate::findings::Action) -> &'static str {
    match crate::acts::gone_to(&action.run) {
        Some(_) => "go",
        None if action.name.to_lowercase().contains("sign in") => "sign-in",
        _ => "ask",
    }
}

pub fn status(picture: &Picture, findings: &[Finding]) -> Status {
    let asking = asking(findings);
    let top = asking.first().copied();
    let word = &picture.standing.word;
    let today = figure_text(&picture.today);
    let value = value(&today, word);
    let quiet_value = if word.is_empty() {
        "amounts hidden while sharing".to_owned()
    } else {
        format!("today · {word}")
    };
    // What the margin says under its actions: why the finding holds, else
    // that a feed's bill has stopped coming so the figures are only list
    // prices, else where today is headed. Without a feed, list prices are
    // all there is, so saying so would say nothing. Everything else has
    // its home in the collection.
    let degraded = match crate::series::weakest(picture.pieces_today()) {
        Some(Source::List) if picture.fed => "at list prices: no bill read lately",
        _ => "",
    };
    let (context, quiet_context) = match top {
        Some(finding) => (
            finding.note.clone(),
            unpriced(&finding.note).unwrap_or_default(),
        ),
        None if !degraded.is_empty() => (degraded.to_owned(), degraded.to_owned()),
        None => match picture.today_ahead() {
            Some((low, mid, high)) => (
                format!(
                    "today should end near {} ({} to {})",
                    whole(mid),
                    whole(low),
                    whole(high)
                ),
                degraded.to_owned(),
            ),
            None => (degraded.to_owned(), degraded.to_owned()),
        },
    };
    let hint = top.map_or_else(|| value.clone(), |finding| capitalized(&finding.title));
    let quiet_hint = match top {
        Some(finding) => unpriced(&finding.title).map_or_else(
            || "AI spend wants a look".into(),
            |title| capitalized(&title),
        ),
        None => quiet_value.clone(),
    };
    let actions = actions(picture, top);
    let (role, wants) = match top.map(|finding| finding.severity) {
        Some(Severity::Alert) => ("alert", true),
        Some(Severity::Warning) => ("warning", false),
        _ => ("text", false),
    };
    Status {
        v: VERSION,
        heartbeat: picture.now,
        active: top.is_some(),
        role: role.into(),
        wants,
        title: "AI spend".into(),
        open: Said {
            value,
            badge: top.map_or_else(String::new, |finding| finding.badge.clone()),
            hint,
            context,
            row: top.map_or_else(
                || "period:today".to_owned(),
                |finding| format!("finding:{}", finding.key),
            ),
        },
        quiet: Said {
            value: quiet_value,
            // A badge that's a percentage or a clock says no amount.
            badge: top
                .map(|finding| finding.badge.clone())
                .filter(|badge| !badge.contains('$'))
                .unwrap_or_default(),
            hint: quiet_hint,
            context: quiet_context,
            row: top.map_or_else(
                || "quiet:today".to_owned(),
                |finding| format!("quiet:finding:{}", finding.key),
            ),
        },
        actions,
        tokens: None,
        logs_read_at: None,
        logs_unread: None,
    }
}

/// What the margin offers: the finding's own action and its mark, a
/// sign-in for each source signed out, and the week's report. A finding's
/// are keyed by the finding too, so an act asked of one the next pass put
/// down does nothing rather than act on another.
fn actions(picture: &Picture, top: Option<&Finding>) -> Vec<ShellAction> {
    let mut actions: Vec<ShellAction> = Vec::new();
    if let Some(finding) = top
        && let Some(action) = &finding.action
    {
        actions.push(ShellAction {
            kind: action_kind(action).into(),
            key: format!("status:finding:{}", finding.key),
            name: action.name.clone(),
            run: action.run.clone(),
        });
    }
    if let Some(top) = top {
        actions.push(ShellAction {
            kind: "mark".into(),
            key: format!("status:mark:{}", top.key),
            name: "It's expected".into(),
            run: vec![
                "spend-watch".into(),
                "findings".into(),
                top.key.clone(),
                "expect".into(),
            ],
        });
    }
    for source in &picture.sources {
        if source.state == "signed-out"
            && let Some(id) = &source.sign_in
            && let Some(action) = picture
                .actions
                .iter()
                .find(|a| &a.id == id && a.feed == source.feed)
            && !actions.iter().any(|a| a.run == action.run)
        {
            actions.push(ShellAction {
                kind: "sign-in".into(),
                key: format!("status:sign-in:{}", source.feed),
                name: action.name.clone(),
                run: action.run.clone(),
            });
        }
    }
    actions.push(ShellAction {
        kind: "report".into(),
        key: "status:report".into(),
        name: "Read this week's report".into(),
        run: ["kitty", "--hold", "spend-watch", "report"]
            .map(str::to_owned)
            .to_vec(),
    });
    actions
}

/// What the shell shows while a newer spend-watch keeps the history and
/// this one leaves it be: nothing is watched, so it wants a look, but
/// there's nothing to sign in to or mark, only the newer one to run.
pub fn held(now: f64) -> Status {
    let said = Said {
        value: "on hold".into(),
        badge: String::new(),
        hint: "A newer spend-watch keeps the history".into(),
        context: "run the newer spend-watch".into(),
        row: "held".into(),
    };
    Status {
        v: VERSION,
        heartbeat: now,
        active: true,
        role: "warning".into(),
        wants: false,
        title: "AI spend".into(),
        open: said.clone(),
        quiet: said,
        actions: Vec::new(),
        tokens: None,
        logs_read_at: None,
        logs_unread: None,
    }
}

pub(crate) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Writes a file whole or not at all: to a temporary name in a `.writing`
/// folder beside it, then renamed over it, so the shell never reads half
/// of one. The shell watches the folder, so a file made and written there
/// woke it for each step; made aside, only the rename is heard.
pub fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("a status file needs a directory")?;
    let writing = dir.join(".writing");
    std::fs::create_dir_all(&writing)
        .map_err(|error| format!("making {}: {error}", writing.display()))?;
    let temporary = writing.join(format!(
        "{}.new",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("status")
    ));
    std::fs::write(&temporary, text)
        .map_err(|error| format!("writing {}: {error}", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .map_err(|error| format!("writing {}: {error}", path.display()))
}

/// Writes what changed: the status always (its heartbeat moves), the
/// collection and the budgets only when they differ from what was last
/// written.
pub struct Writer {
    last_collection: String,
    last_budgets: String,
    /// The level the tokens' warning was last at, which it keeps until
    /// the time left is well past it.
    pub tokens: Option<crate::tokens::Level>,
}

impl Writer {
    pub fn new() -> Writer {
        Writer {
            last_collection: String::new(),
            last_budgets: String::new(),
            tokens: None,
        }
    }

    /// The collection first and the status last, and readers lean on
    /// that order: cadence's hour reads the status and then the
    /// collection, so that a heartbeat it trusts never stands over a
    /// collection older than the pass that beat. Written status first, a
    /// new run's heartbeat would vouch for the last run's collection.
    pub fn write(
        &mut self,
        runtime: &Path,
        status: &Status,
        collection: &Collection,
        budgets: Option<&Standing>,
    ) -> Result<(), String> {
        let text = serde_json::to_string(collection).map_err(|error| error.to_string())?;
        if text != self.last_collection {
            write_atomic(&runtime.join("collection.json"), &text)?;
            self.last_collection = text;
        }
        // A held watch knows no budgets, so what it last wrote is taken
        // away rather than left to be read as current.
        let path = runtime.join("budgets.json");
        if let Some(budgets) = budgets {
            let text = serde_json::to_string(budgets).map_err(|error| error.to_string())?;
            if text != self.last_budgets {
                write_atomic(&path, &text)?;
                self.last_budgets = text;
            }
        } else {
            self.last_budgets.clear();
            if let Err(error) = std::fs::remove_file(&path)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                return Err(format!("removing {}: {error}", path.display()));
            }
        }
        write_atomic(
            &runtime.join("status.json"),
            &serde_json::to_string(status).map_err(|error| error.to_string())?,
        )
    }
}

impl Default for Writer {
    fn default() -> Writer {
        Writer::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::History;

    fn config() -> crate::config::Config {
        serde_json::from_value(serde_json::json!({
            "sessions": "/none", "runs": "/none", "registry": "/none", "quests": "/none",
            "state": "/none", "zone": "UTC",
        }))
        .unwrap()
    }

    // A status file is written aside and renamed in, so its folder only
    // ever holds it and the folder it's written in, and that's left empty.
    #[test]
    fn a_status_file_is_written_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("status.json");
        write_atomic(&path, "{}").unwrap();
        write_atomic(&path, "{\"a\":1}").unwrap();
        let mut names: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, [".writing", "status.json"]);
        assert_eq!(
            std::fs::read_dir(dir.path().join(".writing"))
                .unwrap()
                .count(),
            0
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"a\":1}");
    }

    // A pass writes how the budgets stand as `budgets --json` says it, for
    // pi's footer to read, and a held watch takes it away, knowing none.
    #[test]
    fn the_budgets_are_written_beside_the_collection() {
        let dir = tempfile::tempdir().unwrap();
        let now = crate::time::parse("2026-10-14T12:00:00Z").unwrap();
        let config = config();
        let picture = Picture::read(&History::memory(), &config, now).unwrap();
        let standing = crate::standing::standing(&picture, &config, None);
        let collection = crate::collection::collection(&picture, &[], &config);
        let mut writer = Writer::new();
        let shown = status(&picture, &[]);
        writer
            .write(dir.path(), &shown, &collection, Some(&standing))
            .unwrap();
        let path = dir.path().join("budgets.json");
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written, serde_json::to_value(&standing).unwrap());
        writer
            .write(
                dir.path(),
                &held(now),
                &crate::collection::held(9, None),
                None,
            )
            .unwrap();
        assert!(
            !path.exists(),
            "a held watch left {} in place",
            path.display()
        );
    }

    // The collection is in place before the status is written, as
    // cadence's hour needs: a pass whose status can't be written has
    // still written its collection, where one that wrote the status
    // first would have a reader trust a new heartbeat over an old
    // collection. A folder holding a file, where the status goes, can't
    // be written over, whoever runs the test.
    #[test]
    fn the_collection_is_written_before_the_status() {
        let dir = tempfile::tempdir().unwrap();
        let now = crate::time::parse("2026-10-14T12:00:00Z").unwrap();
        let config = config();
        let picture = Picture::read(&History::memory(), &config, now).unwrap();
        let collection = crate::collection::collection(&picture, &[], &config);
        let barred = dir.path().join("status.json");
        std::fs::create_dir(&barred).unwrap();
        std::fs::write(barred.join("held"), "x").unwrap();
        let written = Writer::new().write(dir.path(), &status(&picture, &[]), &collection, None);
        assert!(
            written.is_err(),
            "a status written over a folder holding a file was said written"
        );
        assert!(
            dir.path().join("collection.json").is_file(),
            "the status was tried before the collection was in place"
        );
    }

    // The margin's header says how today stands beside a five-figure day,
    // and keeps the figure whole beside an estimated one.
    #[test]
    fn the_margin_s_header_holds_how_today_stands() {
        for word in crate::picture::WORDS {
            assert_eq!(value("$12,345", word), format!("$12,345 today · {word}"));
            let header = value("about $12,345", word);
            assert!(
                header.chars().count() <= HEADER,
                "{header:?} runs past the header's {HEADER} characters"
            );
        }
        assert_eq!(value("about $12,345", "usual"), "about $12,345 today");
        assert_eq!(value("about $32", "usual"), "about $32 today \u{b7} usual");
    }

    // Over a cap and refused: the open status says how much, and the quiet
    // one, drawn while the screen is shared, says nothing of it. The
    // margin's footer is one short phrase either way.
    #[test]
    fn a_shared_screen_shows_no_amount() {
        let history = History::memory();
        let now = crate::time::parse("2026-10-14T12:00:00Z").unwrap();
        let line = serde_json::json!({
            "v": 1, "kind": "cap", "name": "weekly", "label": "Week",
            "allowance": 4000, "windowHours": 168, "spent": 4100, "warn": 0.9,
            "state": "refused", "at": "2026-10-14T11:55:00Z",
        });
        let record = crate::feed::parse(&line.to_string()).unwrap();
        crate::feed::store(&history, "proxy", &record, now).unwrap();
        let config = config();
        let picture = Picture::read(&history, &config, now).unwrap();
        let mut found = crate::detect::all(&picture, &history, &config).unwrap();
        crate::findings::sort(&mut found);
        let status = status(&picture, &found);
        assert!(status.wants, "{status:?}");
        assert_eq!(status.role, "alert");
        assert_eq!(status.open.context, "$4,100 of $4,000");
        let quiet = &status.quiet;
        for said in [&quiet.value, &quiet.badge, &quiet.hint, &quiet.context] {
            assert!(!said.contains('$'), "{said}");
        }
        assert_ne!(quiet.hint, "");
        // Each action is keyed for an act over the socket, a finding's by
        // the finding.
        let keys: Vec<&str> = status
            .actions
            .iter()
            .map(|action| action.key.as_str())
            .collect();
        let marked = format!("status:mark:{}", found[0].key);
        assert!(keys.contains(&marked.as_str()), "{keys:?}");
        assert_eq!(keys.last(), Some(&"status:report"));
    }

    // The margin's AI Spend piece had no drawer, though the collection's
    // rows each draw one, so the status names the row it speaks for: its
    // top finding's, else today's, and while the screen is shared, the
    // quiet list's of the same.
    #[test]
    fn the_status_names_the_collection_row_it_speaks_for() {
        let history = History::memory();
        let now = crate::time::parse("2026-10-14T12:00:00Z").unwrap();
        let config = config();
        let lists = |lines: &[crate::collection::Line], row: &str| {
            let keys: Vec<&str> = lines.iter().map(|line| line.key.as_str()).collect();
            assert!(keys.contains(&row), "{row} in {keys:?}");
        };
        let picture = Picture::read(&history, &config, now).unwrap();
        let calm = status(&picture, &[]);
        let listed = crate::collection::collection(&picture, &[], &config);
        assert_eq!(calm.open.row, "period:today");
        lists(&listed.now, &calm.open.row);
        lists(&listed.quiet, &calm.quiet.row);

        let line = serde_json::json!({
            "v": 1, "kind": "cap", "name": "weekly", "label": "Week",
            "allowance": 4000, "windowHours": 168, "spent": 4100, "warn": 0.9,
            "state": "refused", "at": "2026-10-14T11:55:00Z",
        });
        let record = crate::feed::parse(&line.to_string()).unwrap();
        crate::feed::store(&history, "proxy", &record, now).unwrap();
        let picture = Picture::read(&history, &config, now).unwrap();
        let mut found = crate::detect::all(&picture, &history, &config).unwrap();
        crate::findings::sort(&mut found);
        let pressed = status(&picture, &found);
        let listed = crate::collection::collection(&picture, &found, &config);
        assert!(
            pressed.open.row.starts_with("finding:"),
            "a refused cap left the status speaking for {}",
            pressed.open.row
        );
        lists(&listed.findings, &pressed.open.row);
        lists(&listed.quiet, &pressed.quiet.row);
    }

    // Held, nothing is watched: the margin shows it as it shows a cap
    // near, and its footer says what mends it.
    #[test]
    fn a_held_watch_wants_a_look_and_beats() {
        let held = held(1_791_988_200.0);
        assert!(held.active && !held.wants, "{held:?}");
        assert_eq!(
            (held.role.as_str(), held.heartbeat),
            ("warning", 1_791_988_200.0)
        );
        assert_eq!(held.open, held.quiet);
        // Beside the margin's one hint, its footer holds about 28.
        assert!(held.open.context.len() <= 28, "{}", held.open.context);
        assert_eq!(held.actions, [] as [crate::status::ShellAction; 0]);
    }

    // A cap a feed read this very hour, as the meter's premium day is on
    // every reading, is drawn with nothing billed after it.
    #[test]
    fn a_cap_read_this_hour_is_drawn() {
        let history = History::memory();
        let now = crate::time::parse("2026-10-14T12:30:00Z").unwrap();
        let line = serde_json::json!({
            "v": 1, "kind": "cap", "name": "premium", "label": "Premium Day",
            "allowance": 1000, "windowHours": 24, "spent": 600, "warn": 0.5,
            "state": "notified", "at": "2026-10-14T12:29:00Z",
        });
        let record = crate::feed::parse(&line.to_string()).unwrap();
        crate::feed::store(&history, "proxy", &record, now).unwrap();
        let picture = Picture::read(&history, &config(), now).unwrap();
        assert_eq!(picture.caps.len(), 1);
        assert_eq!(picture.caps[0].spent, 600.0);
    }

    fn premium_day(spent: f64, at: &str, resets: &str) -> History {
        let history = History::memory();
        let line = serde_json::json!({
            "v": 1, "kind": "cap", "name": "premium", "label": "Premium Day",
            "allowance": 1000, "windowHours": 24, "spent": spent, "warn": 0.5,
            "state": "refused", "resets": resets, "at": at,
        });
        let record = crate::feed::parse(&line.to_string()).unwrap();
        crate::feed::store(&history, "proxy", &record, 0.0).unwrap();
        history
    }

    // Over a day's cap, it's back when the day resets, not when spend
    // rolls out of the last 24 hours.
    #[test]
    fn a_day_s_cap_is_back_when_the_day_resets() {
        let now = crate::time::parse("2026-10-14T12:30:00Z").unwrap();
        let history = premium_day(1100.0, "2026-10-14T12:29:00Z", "2026-10-15T04:00:00Z");
        let config = config();
        let picture = Picture::read(&history, &config, now).unwrap();
        let found = crate::detect::caps(&picture);
        let over = found.iter().find(|f| f.key.ends_with(":over")).unwrap();
        assert_eq!(
            over.detail,
            "$1,100 of $1,000, resetting at 04:00 tomorrow, by the 12:29 count."
        );
        assert_eq!(over.badge, "back 04:00 tomorrow");
    }

    // Read in a day that's since reset: none of it counts, and the next
    // reset is the one after.
    #[test]
    fn a_day_s_cap_read_yesterday_has_reset() {
        let now = crate::time::parse("2026-10-14T12:30:00Z").unwrap();
        let history = premium_day(1100.0, "2026-10-13T12:00:00Z", "2026-10-14T04:00:00Z");
        let picture = Picture::read(&history, &config(), now).unwrap();
        assert_eq!(picture.caps[0].spent, 0.0);
        assert_eq!(
            picture.caps[0].resets,
            crate::time::parse("2026-10-15T04:00:00Z")
        );
    }
}
