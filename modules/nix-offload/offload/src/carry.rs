//! Root's trust in a lent builder, carried over a switch that changes the
//! startup script every builder runs, for bringing back what it built.
//!
//! `lines` trusts a lent builder only while the cloud says it runs the
//! machine's own startup script (`vet.rs`), so a switch changing that
//! script left every builder running the old one untrusted at once. A
//! builder kept up to finish what it was given could then no longer be
//! logged in to by a fenced run, whose agent signs only for a builder
//! root's lent file names, so what it built never came back: at the 04:27
//! switch on 1 December a lent run lost its build so. Now `lines` notes,
//! as it goes, the script and the builders it trusts ([`TRUSTING`]), and
//! started on another script carries those builders over ([`CARRIED`])
//! on the terms the machine's security owner set on 1 December:
//!
//! - only from the one script the switch replaced, which [`CARRIED`]
//!   names by its store path, so a second switch drops the first's;
//! - only a builder root trusted before the switch, still as the cloud
//!   described it then and vetted against the old script, never lent
//!   anew, and named only while its own way stands (`ways.rs`), so it
//!   brings back what it built and is sent nothing new;
//! - for at most [`CARRIED_FOR`] after the switch;
//! - never over a revoking switch: one that changed any line of the
//!   script but a comment, or the terms a builder is held to beside it
//!   (its images, zones, name and project, and root's hook key). What
//!   reaches root's trust (the signing key, the lender's account, the
//!   daemon's hooks, the metadata a builder reaches, the cache's login or
//!   its mode) is all in lines that run, so this decides it from the two
//!   scripts and their terms alone, never from a word their maker has to
//!   remember to move. A [`MARK`] line counts as one that runs, so moving
//!   it revokes a change of comments too; and from the first heredoc,
//!   quote or line going on to the next on, every line counts as one,
//!   since a `#` there may be what the script writes, not a comment.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The file, in `lines`' state folder, of the script it runs on and the
/// builders it trusts now.
pub const TRUSTING: &str = "trusting.json";

/// The file, in the same folder, of the builders carried over the last
/// switch, with the script they were trusted on.
pub const CARRIED: &str = "carried.json";

/// How long after a switch a builder trusted before it is still named:
/// a lent build seen on 1 December ran 8 minutes, and the longest a
/// builder is lent for is 12 hours.
pub const CARRIED_FOR: Duration = Duration::from_hours(6);

/// What a comment that counts as a line that runs starts with, so a
/// script's maker can have a switch revoke by moving what follows.
pub const MARK: &str = "# nix-offload trust:";

/// A builder root trusted, as `lines` keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub name: String,
    pub zone: String,
    /// The lender's instance file it was lent through.
    pub lender: PathBuf,
    /// What that file and the lender's lines said when it was asked.
    pub named: String,
    pub wanted: Vec<String>,
    /// When it last started, and its fingerprints, when root first
    /// trusted it.
    pub started: String,
    pub marks: String,
    /// Whether its audit log was read again since.
    pub reread: bool,
}

/// The script `lines` runs on, whole, the terms it holds builders to
/// beside it, and the builders it trusts on them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trusting {
    pub script: PathBuf,
    pub text: String,
    pub terms: String,
    pub builders: Vec<Kept>,
}

/// The builders carried over a switch, and when it was, in seconds since
/// 1970, since an instant doesn't outlive its process.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    pub from: Trusting,
    pub switched: u64,
}

impl Carried {
    /// Whether what's carried still stands at `now`.
    pub fn stands_at(&self, now: u64) -> bool {
        now >= self.switched && now - self.switched < CARRIED_FOR.as_secs()
    }

    /// Whether what's carried still stands.
    pub fn stands(&self) -> bool {
        self.stands_at(now())
    }
}

/// The seconds since 1970 now.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The lines of the script `text` that run: each but a blank line or a
/// comment, its trailing space dropped; the first line's `#!`, which
/// names what runs it, and a [`MARK`] line count too. This reads no
/// shell, so from the first line opening a heredoc, holding a quote or
/// going on to the next on, every line counts whole, as what the script
/// writes may hold a `#` or a space that matters. Round -000015's C: a
/// line's quotes that even out, or one escaped, can still leave a string
/// open, so any quote at all counts; that revokes more than it must,
/// which fails closed. Round -000028's C: an expansion or a substitution
/// can go on past its line too, so its opening counts as a quote's does;
/// the line opening what counts keeps its trailing space, which may be a
/// string's or what a backslash escapes; and a carriage return, part of a
/// word to the shell, is kept. Round -000003's A: only a space or a tab is
/// blank to the shell, so only those are dropped before a line; one
/// opening with a carriage return or a form feed runs.
fn running(text: &str) -> Vec<&str> {
    const OPENINGS: [&str; 5] = ["<<", "${", "$(", "((", "`"];
    let mut plain = true;
    let mut kept = Vec::new();
    for (at, line) in text.split('\n').enumerate() {
        if !plain {
            kept.push(line);
            continue;
        }
        let trimmed = line.trim_end_matches([' ', '\t']);
        let said = trimmed.trim_start_matches([' ', '\t']);
        let comment = said.starts_with('#')
            && !said.starts_with(MARK)
            && !(at == 0 && said.starts_with("#!"));
        if said.is_empty() || comment {
            continue;
        }
        plain = !(OPENINGS.iter().any(|opening| said.contains(opening))
            || said.contains(['\'', '"'])
            || said.ends_with('\\'));
        kept.push(if plain { trimmed } else { line });
    }
    kept
}

/// Whether a switch from the script `before` to `after` revokes root's
/// trust in every builder made before it: whether any line that runs
/// changed.
pub fn revokes(before: &str, after: &str) -> bool {
    running(before) != running(after)
}

/// What's carried over to `lines` started now, `now`, on the script
/// `text` at `script`, from what its state folder `state` noted, and
/// what to say of it. A start on the script last noted keeps what the
/// last switch carried, within its hours; a start on another carries
/// what was trusted on the last, unless the switch revokes it.
pub fn at_start(
    state: &Path,
    (script, text, terms): (&Path, &str, &str),
    now: u64,
) -> (Option<Carried>, Option<String>) {
    let carried_file = state.join(CARRIED);
    let before = read(&state.join(TRUSTING)).as_ref().and_then(trusting);
    // With no note of what last ran, a carry can't be known to be the
    // last switch's rather than one from a script before it (round
    // -000020's A), so a start with none carries nothing.
    let noted = before.is_some();
    let Some(before) = before.filter(|before| before.script != script) else {
        let standing = read(&carried_file).as_ref().and_then(carried);
        // Round -000015's F: a carry dropped for want of a note is said, so
        // it isn't taken for the 04:27 loss again.
        let said = (standing.is_some() && !noted).then(|| {
            "no note of the script last run on could be read, so what the last switch \
             carried is dropped"
                .to_owned()
        });
        let kept = standing.filter(|kept| {
            noted
                && kept.from.script != script
                && kept.stands_at(now)
                && !revokes(&kept.from.text, text)
                && kept.from.terms == terms
        });
        if kept.is_none() {
            let _ = fs::remove_file(&carried_file);
        }
        return (kept, said);
    };
    let moved = format!(
        "the builders' startup script moved from {} to {}",
        before.script.display(),
        script.display()
    );
    let changed = if revokes(&before.text, text) {
        Some("a change to more than its comments")
    } else if before.terms != terms {
        Some("with the terms a builder is held to changed")
    } else {
        None
    };
    if let Some(changed) = changed {
        // Gone already is as good as removed: either way nothing carries.
        let _ = fs::remove_file(&carried_file);
        return (
            None,
            Some(format!(
                "{moved}, {changed}, so the switch revokes root's trust in every builder made \
                 before it"
            )),
        );
    }
    let carried = Carried {
        from: before,
        switched: now,
    };
    // The new script is noted at once, trusting none yet, so a start again
    // before any is trusted keeps this carry and its clock rather than
    // carrying the old script's anew.
    let starting = Trusting {
        script: script.to_owned(),
        text: text.to_owned(),
        terms: terms.to_owned(),
        builders: Vec::new(),
    };
    let noted = put(&carried_file, &carried_json(&carried)).and_then(|()| note(state, &starting));
    if let Err(error) = noted {
        // Gone already is as good as removed: either way nothing carries.
        let _ = fs::remove_file(&carried_file);
        // Round -000028's B: the old script's note goes too, or a start
        // again would carry its builders anew on a fresh clock.
        forget(state);
        return (
            None,
            Some(format!(
                "{moved}, but what's carried over couldn't be noted, so none is: {error}"
            )),
        );
    }
    let said = format!(
        "{moved}, so root vouches for the {} builders it trusted on the old one, for bringing \
         back what they built alone, for {} h at most",
        carried.from.builders.len(),
        CARRIED_FOR.as_secs() / 3600
    );
    (Some(carried), Some(said))
}

/// Notes in `state` the script `lines` runs on and the builders it
/// trusts on it.
pub fn note(state: &Path, trusting: &Trusting) -> std::io::Result<()> {
    put(&state.join(TRUSTING), &trusting_json(trusting))
}

/// Forgets the note in `state` of what `lines` trusts, once a newer one
/// couldn't be written, so a switch carries none of it rather than the
/// note before (round -000015's B).
pub fn forget(state: &Path) {
    // Gone already is as good as removed: either way nothing carries.
    let _ = fs::remove_file(state.join(TRUSTING));
}

/// Notes in `state` what's still carried, once a builder carried is
/// refused for good, so a start again doesn't bring it back.
pub fn keep(state: &Path, carried: &Carried) -> std::io::Result<()> {
    put(&state.join(CARRIED), &carried_json(carried))
}

/// Writes `value` to `path` whole, through a file beside it, so a stop
/// part way never leaves half a note.
fn put(path: &Path, value: &Value) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let draft = path.with_extension("draft");
    // Round -000028's D: whatever stands at the draft, a link or a pipe
    // among them, is removed and the draft made anew, never written
    // through or waited on; a folder there can't be, so the note fails.
    if let Err(error) = fs::remove_file(&draft)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(&draft)?;
    file.write_all(value.to_string().as_bytes())?;
    drop(file);
    fs::rename(draft, path)
}

/// What `path` holds as JSON, if it can be read as that.
fn read(path: &Path) -> Option<Value> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
    // None there is the first start, which carries nothing; one unread or
    // spoiled carries nothing too, which fails closed: root then trusts
    // only what runs this machine's script. Round -000015's A: read
    // without following a link or waiting on a pipe, and only a plain
    // file this account owns, as `lines` would otherwise stall at start.
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC)
        .open(path)
        .ok()?;
    // SAFETY: geteuid has no preconditions and can't fail.
    let me = unsafe { libc::geteuid() };
    let held = file.metadata().ok()?;
    if !held.is_file() || held.uid() != me {
        return None;
    }
    let mut said = String::new();
    file.take(NOTE_BYTES).read_to_string(&mut said).ok()?;
    serde_json::from_str(&said).ok()
}

/// The most of a note read, far past any script's and its builders'.
const NOTE_BYTES: u64 = 16 * 1024 * 1024;

fn trusting_json(trusting: &Trusting) -> Value {
    let builders: Vec<Value> = trusting
        .builders
        .iter()
        .map(|kept| {
            json!({
                "name": kept.name,
                "zone": kept.zone,
                "lender": kept.lender.display().to_string(),
                "named": kept.named,
                "wanted": kept.wanted,
                "started": kept.started,
                "marks": kept.marks,
                "reread": kept.reread,
            })
        })
        .collect();
    json!({
        "script": trusting.script.display().to_string(),
        "text": trusting.text,
        "terms": trusting.terms,
        "builders": builders,
    })
}

fn carried_json(carried: &Carried) -> Value {
    json!({"switched": carried.switched, "from": trusting_json(&carried.from)})
}

/// The [`Trusting`] `value` holds, when it holds one whole.
fn trusting(value: &Value) -> Option<Trusting> {
    let text = |value: &Value, name: &str| value[name].as_str().map(str::to_owned);
    let builders = value["builders"]
        .as_array()?
        .iter()
        .map(|kept| {
            Some(Kept {
                name: text(kept, "name")?,
                zone: text(kept, "zone")?,
                lender: PathBuf::from(text(kept, "lender")?),
                named: text(kept, "named")?,
                wanted: kept["wanted"]
                    .as_array()?
                    .iter()
                    .map(|key| key.as_str().map(str::to_owned))
                    .collect::<Option<_>>()?,
                started: text(kept, "started")?,
                marks: text(kept, "marks")?,
                reread: kept["reread"].as_bool()?,
            })
        })
        .collect::<Option<_>>()?;
    Some(Trusting {
        script: PathBuf::from(text(value, "script")?),
        text: text(value, "text")?,
        terms: text(value, "terms")?,
        builders,
    })
}

/// The [`Carried`] `value` holds, when it holds one whole.
fn carried(value: &Value) -> Option<Carried> {
    Some(Carried {
        from: trusting(&value["from"])?,
        switched: value["switched"].as_u64()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "#!/bin/bash\n# The builder.\necho the builder\n";
    const NEW: &str = "#!/bin/bash\n# The builder, said again.\n\necho the builder  \n";
    const AT: u64 = 1_796_117_000;
    /// The store paths of the script before a switch and after it.
    const A: &str = "/nix/store/a-startup-script";
    const B: &str = "/nix/store/b-startup-script";
    /// The terms a builder is held to beside the script.
    const TERMS: &str = "images debian zones us-east1-b";

    fn kept(name: &str) -> Kept {
        Kept {
            name: name.to_owned(),
            zone: "us-east1-b".to_owned(),
            lender: PathBuf::from("/run/nix-offload/instance"),
            named: format!("{name} us-east1-b\n"),
            wanted: vec!["SG9zdA==".to_owned()],
            started: "2026-11-10T05:14:27.724-08:00".to_owned(),
            marks: "Kk2h MQpH".to_owned(),
            reread: true,
        }
    }

    /// Notes in `state` that `lines` ran on `script`, holding `text`,
    /// trusting `builders`.
    fn ran_on(state: &Path, script: &str, text: &str, builders: &[&str]) {
        let trusting = Trusting {
            script: PathBuf::from(script),
            text: text.to_owned(),
            terms: TERMS.to_owned(),
            builders: builders.iter().map(|name| kept(name)).collect(),
        };
        note(state, &trusting).expect("the note");
    }

    fn names(carried: Option<&Carried>) -> Vec<String> {
        carried
            .map(|carried| carried.from.builders.iter().map(|kept| kept.name.clone()))
            .into_iter()
            .flatten()
            .collect()
    }

    #[test]
    fn a_switch_carries_what_was_trusted_on_the_script_it_replaced() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let (carried, said) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        assert_eq!(
            names(carried.as_ref()),
            ["offload-1a2b"],
            "nothing was carried"
        );
        let carried = carried.expect("what's carried");
        assert_eq!(
            (
                carried.from.script.as_path(),
                carried.from.text.as_str(),
                carried.switched
            ),
            (Path::new("/nix/store/a-startup-script"), OLD, AT),
            "what's carried doesn't name the script it was trusted on, or when the switch was"
        );
        assert!(
            said.is_some_and(|said| said.contains("/nix/store/a-startup-script")),
            "the carry over wasn't said with the script it came from"
        );
    }

    #[test]
    fn a_start_on_the_same_script_keeps_what_the_last_switch_carried_within_its_hours() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let new = Path::new(B);
        at_start(state.path(), (new, NEW, TERMS), AT);
        ran_on(state.path(), B, NEW, &["offload-5e6f"]);
        let (again, said) = at_start(state.path(), (new, NEW, TERMS), AT + 60);
        assert_eq!(
            (names(again.as_ref()), said),
            (vec!["offload-1a2b".to_owned()], None),
            "a start again on the same script lost what the switch carried"
        );
        let hours = CARRIED_FOR.as_secs();
        let (late, _) = at_start(state.path(), (new, NEW, TERMS), AT + hours);
        assert!(late.is_none(), "what was carried outlived its hours");
        assert!(
            !state.path().join(CARRIED).exists(),
            "what outlived its hours was still noted"
        );
    }

    #[test]
    fn a_second_switch_drops_what_the_first_carried() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        ran_on(state.path(), B, NEW, &["offload-5e6f"]);
        let third = "#!/bin/bash\n# The builder, said a third time.\necho the builder\n";
        let c = Path::new("/nix/store/c-startup-script");
        let (carried, _) = at_start(state.path(), (c, third, TERMS), AT + 60);
        assert_eq!(
            names(carried.as_ref()),
            ["offload-5e6f"],
            "a second switch carried a builder from the script before the last"
        );
    }

    #[test]
    fn a_switch_changing_more_than_comments_carries_nothing() {
        let marked =
            |mark: &str| format!("#!/bin/bash\n# nix-offload trust: {mark}\necho the builder\n");
        let (one, two) = (marked("one"), marked("two"));
        let ran = "#!/bin/bash\n# The builder.\necho the new builder\n";
        let run_by = "#!/bin/sh\n# The builder.\necho the builder\n";
        let indented = "#!/bin/bash\n# The builder.\n  echo the builder\n";
        let written = |line: &str| format!("#!/bin/bash\ncat > x <<EOF\n{line}\nEOF\n");
        let (heredoc, heredoc_moved) = (written("# a: 1"), written("# a: 2"));
        let (spaced, spaced_moved) = (written("a"), written("a  "));
        let quoted = |line: &str| format!("#!/bin/bash\necho 'one\n{line}\ntwo'\n");
        let (string, string_moved) = (quoted("# a: 1"), quoted("# a: 2"));
        // Round -000015's C: quotes that even out on a line, an escaped
        // one, and a line going on to the next can each leave a `#` that
        // isn't a comment.
        let evened = |line: &str| format!("#!/bin/bash\necho 'a\"b' \"c\n{line}\nd\"\n");
        let (even, even_moved) = (evened("# a: 1"), evened("# a: 2"));
        let escaped = |line: &str| format!("#!/bin/bash\necho \\\" \"x\n{line}\n\"\n");
        let (escape, escape_moved) = (escaped("# a: 1"), escaped("# a: 2"));
        let going = |line: &str| format!("#!/bin/bash\necho a\\\n{line}\n");
        let (on, on_moved) = (going("# a: 1"), going("# a: 2"));
        // Round -000028's C: an expansion or a substitution going on past
        // its line, a backslash's or an opening quote's trailing space, and
        // a carriage return each change what runs.
        let expanded = |line: &str| format!("#!/bin/bash\nx=${{y:-\n{line}\n}}\n");
        let (expand, expand_moved) = (expanded("# a: 1"), expanded("# a: 2"));
        let summed = |line: &str| format!("#!/bin/bash\nx=$((1 +\n{line}\n2))\n");
        let (sum, sum_moved) = (summed("# a: 1"), summed("# a: 2"));
        let escaping = "#!/bin/bash\necho a \\\necho b\n";
        let escaping_space = "#!/bin/bash\necho a \\ \necho b\n";
        let opening = "#!/bin/bash\necho 'a\nb'\n";
        let opening_spaced = "#!/bin/bash\necho 'a \nb'\n";
        let returned = "#!/bin/bash\necho the builder\r\n";
        // Round -000003's A: a line opening with a carriage return, or a
        // form feed, isn't blank or a comment to the shell.
        let led = |line: &str| format!("#!/bin/bash\n{line}\necho b\n");
        let (led_return, led_return_moved) = (led("\r# a"), led("\r# z"));
        let (blank, lone_return) = (led(""), led("\r"));
        let (led_feed, led_feed_moved) = (led("\u{c}# a"), led("\u{c}# z"));
        for (before, after, what) in [
            (OLD, ran, "a line that runs"),
            (OLD, run_by, "what runs it"),
            (OLD, indented, "a line's indent"),
            (OLD, one.as_str(), "a mark added"),
            (one.as_str(), two.as_str(), "a mark moved"),
            (heredoc.as_str(), heredoc_moved.as_str(), "a heredoc's line"),
            (
                spaced.as_str(),
                spaced_moved.as_str(),
                "a heredoc's trailing space",
            ),
            (
                string.as_str(),
                string_moved.as_str(),
                "a quoted string's line",
            ),
            (even.as_str(), even_moved.as_str(), "quotes evened out"),
            (escape.as_str(), escape_moved.as_str(), "an escaped quote"),
            (on.as_str(), on_moved.as_str(), "a line gone on to"),
            (
                expand.as_str(),
                expand_moved.as_str(),
                "an expansion's line",
            ),
            (sum.as_str(), sum_moved.as_str(), "a sum's line"),
            (escaping, escaping_space, "a backslash's trailing space"),
            (opening, opening_spaced, "an opening quote's trailing space"),
            (
                "#!/bin/bash\necho the builder\n",
                returned,
                "a carriage return",
            ),
            (
                led_return.as_str(),
                led_return_moved.as_str(),
                "a line led by a carriage return",
            ),
            (
                blank.as_str(),
                lone_return.as_str(),
                "a lone carriage return",
            ),
            (
                led_feed.as_str(),
                led_feed_moved.as_str(),
                "a line led by a form feed",
            ),
        ] {
            let state = tempfile::tempdir().expect("a folder");
            ran_on(state.path(), A, before, &["offload-1a2b"]);
            let (carried, said) = at_start(state.path(), (Path::new(B), after, TERMS), AT);
            assert!(carried.is_none(), "a switch to {what} carried a builder");
            assert!(
                said.is_some_and(|said| said.contains("revokes")),
                "a switch to {what} wasn't said to revoke"
            );
            assert!(
                !state.path().join(CARRIED).exists(),
                "a switch to {what} noted a carry"
            );
        }
    }

    #[test]
    fn a_first_start_or_an_unreadable_note_carries_nothing() {
        let state = tempfile::tempdir().expect("a folder");
        let script = Path::new(B);
        assert_eq!(
            at_start(state.path(), (script, NEW, TERMS), AT),
            (None, None),
            "a first start carried"
        );
        fs::write(state.path().join(TRUSTING), "{\"script\": 1}").expect("a broken note");
        assert_eq!(
            at_start(state.path(), (script, NEW, TERMS), AT),
            (None, None),
            "a note that isn't one carried"
        );
        // A carry from a switch before is dropped, not kept, once the note
        // of what last ran can't be read.
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        at_start(state.path(), (script, NEW, TERMS), AT);
        fs::write(state.path().join(TRUSTING), "{\"script\": 1}").expect("a broken note");
        let c = Path::new("/nix/store/c-startup-script");
        let (carried, said) = at_start(state.path(), (c, NEW, TERMS), AT + 60);
        assert!(
            carried.is_none(),
            "a carry from a switch before stood with no note of what last ran"
        );
        assert!(
            said.is_some_and(|said| said.contains("is dropped")),
            "a carry dropped for want of a note wasn't said"
        );
        assert!(
            !state.path().join(CARRIED).exists(),
            "a carry with no note of what last ran was still noted"
        );
    }

    // Round -000015's A: a note behind a link, or a pipe in its place, is
    // read as none, and a pipe holds no start up.
    #[test]
    fn a_note_behind_a_link_or_a_pipe_carries_nothing() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let note = state.path().join(TRUSTING);
        let elsewhere = state.path().join("elsewhere.json");
        fs::rename(&note, &elsewhere).expect("the note moved");
        std::os::unix::fs::symlink(&elsewhere, &note).expect("a link");
        let (carried, _) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        assert!(carried.is_none(), "a note behind a link carried");

        fs::remove_file(&note).expect("the link gone");
        let path = std::ffi::CString::new(note.as_os_str().as_encoded_bytes()).expect("a path");
        // SAFETY: the path is a valid C string, and mkfifo only makes a file.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0, "a pipe");
        let (carried, _) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        assert!(carried.is_none(), "a pipe for a note carried");
    }

    /// Makes a pipe at `path`.
    fn pipe(path: &Path) {
        let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("a path");
        // SAFETY: the path is a valid C string, and mkfifo only makes a file.
        assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0, "a pipe");
    }

    // Round -000028's D: a draft behind a link or a pipe is made anew, so
    // nothing is written through the link, and no pipe holds a start up.
    #[test]
    fn a_draft_behind_a_link_or_a_pipe_is_made_anew() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let elsewhere = state.path().join("elsewhere");
        fs::write(&elsewhere, "kept").expect("a file elsewhere");
        let draft = state.path().join(CARRIED).with_extension("draft");
        std::os::unix::fs::symlink(&elsewhere, &draft).expect("a link");
        pipe(&state.path().join(TRUSTING).with_extension("draft"));
        let (carried, _) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        assert_eq!(
            names(carried.as_ref()),
            ["offload-1a2b"],
            "a draft in the way stopped the carry"
        );
        assert_eq!(
            fs::read_to_string(&elsewhere).expect("the file elsewhere"),
            "kept",
            "a draft's link was written through"
        );
    }

    // Round -000028's B: a switch whose new note can't be written forgets
    // the old script's, so a start again doesn't carry its builders anew.
    #[test]
    fn a_switch_whose_note_cant_be_written_carries_nothing_on_a_start_again() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let draft = state.path().join(TRUSTING).with_extension("draft");
        fs::create_dir(&draft).expect("a folder in the draft's way");
        let (carried, said) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        assert!(carried.is_none(), "a carry that couldn't be noted stood");
        assert!(
            said.is_some_and(|said| said.contains("couldn't be noted")),
            "a carry that couldn't be noted wasn't said"
        );
        fs::remove_dir(&draft).expect("the folder gone");
        let (again, _) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT + 60);
        assert!(
            again.is_none(),
            "a start again carried the old script's builders anew"
        );
    }

    #[test]
    fn a_switch_changing_the_terms_a_builder_is_held_to_carries_nothing() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        let narrowed = "images debian-12 zones us-east1-b";
        let (carried, said) = at_start(state.path(), (Path::new(B), NEW, narrowed), AT);
        assert!(
            carried.is_none(),
            "a switch narrowing the terms carried a builder"
        );
        assert!(
            said.is_some_and(|said| said.contains("terms") && said.contains("revokes")),
            "a switch narrowing the terms wasn't said to revoke"
        );
        // Nor does a start again on the new script, within the hours, with
        // the carry from an earlier switch on other terms.
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        let (again, _) = at_start(state.path(), (Path::new(B), NEW, narrowed), AT + 60);
        assert!(again.is_none(), "a start on narrowed terms kept the carry");
    }

    // A start again before the new script trusts any builder keeps the
    // first carry's clock, so restarts never stretch its hours, and a
    // second switch then carries nothing of the first's.
    #[test]
    fn a_start_again_before_anything_is_trusted_keeps_the_carrys_clock() {
        let state = tempfile::tempdir().expect("a folder");
        ran_on(state.path(), A, OLD, &["offload-1a2b"]);
        at_start(state.path(), (Path::new(B), NEW, TERMS), AT);
        let (again, said) = at_start(state.path(), (Path::new(B), NEW, TERMS), AT + 60);
        assert_eq!(
            (again.map(|again| again.switched), said),
            (Some(AT), None),
            "a start again before anything was trusted carried anew"
        );
        let third = "#!/bin/bash\n# The builder, said a third time.\necho the builder\n";
        let c = Path::new("/nix/store/c-startup-script");
        let (carried, _) = at_start(state.path(), (c, third, TERMS), AT + 120);
        assert_eq!(
            names(carried.as_ref()),
            Vec::<String>::new(),
            "a second switch before anything was trusted carried the first's"
        );
    }
}
