//! How the lend stands, for the node's `health`: whether its file is
//! taken and its cuts can be read, as they are when asked, so a file
//! fixed reads answering at once rather than once a machine next asks.

use serde_json::json;

use super::{EVERY, Lender, Source, Whom, Written, cuts, named, text_of};

impl Lender {
    /// How the lend stands, as the daemon interface's `health` names a
    /// source: `refused` with why while its file isn't taken, its cuts
    /// can't be read, every machine is cut off, a machine it lends to
    /// names a budget it doesn't keep, more than one of its lends
    /// names one machine whole or says one prefix, or the file says a
    /// key twice in one object, the first of them that holds, and
    /// `answering` otherwise. What stops every machine is so said
    /// before what stops some, and that before what may stop none: a
    /// lend is read with the last saying of a key, so one said twice
    /// drops what the first said and refuses nobody by itself. It may
    /// be why a budget isn't kept or a lend is said twice, though, the
    /// last saying being all those are judged by: so its place is said
    /// beside either. Read afresh at each ask and put in no log by
    /// it, since health is asked often and the log already has each
    /// lend's why, and a key said twice in a file that reads once, as
    /// the node starts. So `refused` doesn't say nothing is
    /// lent: a file whose only fault is a key said twice lends what
    /// its last sayings hold, and whoever acts on `refused` reads why.
    #[must_use]
    pub fn health(&self) -> serde_json::Value {
        let why = match (self.read_placed(), cuts(&self.folder)) {
            (Err(why), _) => Some(format!("its file isn't taken: {why}")),
            (Ok(_), Err(error)) => Some(format!(
                "its cuts can't be read, so it lends nothing: {error}"
            )),
            (Ok(_), Ok(cut)) if cut.iter().any(|cut| cut == EVERY) => {
                Some("every machine is cut off from it".to_owned())
            }
            (Ok((written, twice)), Ok(_)) => {
                let twice = twice.map(|(line, column)| {
                    format!(
                        "its file says a key twice at line {line}, column {column}, and it is \
                         read with only the last saying of it"
                    )
                });
                match (unkept(&written).or_else(|| written.doubled()), twice) {
                    (Some(why), Some(twice)) => Some(format!("{why}; {twice}")),
                    (why, twice) => why.or(twice),
                }
            }
        };
        // The node asks health only of a lender reading its file; one
        // handed its lend reads none, and names what it holds instead.
        let file = match &self.source {
            Source::File(file, _) => file.display().to_string(),
            Source::Handed(_) => "what it is handed".to_owned(),
        };
        match why {
            Some(why) => json!({"name": "lend", "file": file, "state": "refused", "why": why}),
            None => json!({"name": "lend", "file": file, "state": "answering"}),
        }
    }

    /// Says in the log how the lend stands as the node starts, read
    /// once for it: why it isn't taken, before any machine asks of it,
    /// or where its file says a key twice though it is taken. No ask
    /// says the last: the machines the first saying lent to are only
    /// refused as lent nothing. Health says both afresh.
    pub(super) fn says_how_it_starts(&self) {
        match self.read_placed() {
            Ok((_, Some((line, column)))) => {
                if let Source::File(file, _) = &self.source {
                    said!(
                        "mycelium: this machine's lend, {}, says a key a second time at line \
                         {line}, column {column}, and is read with only the last saying of it",
                        file.display()
                    );
                }
            }
            Ok((_, None)) => {}
            // Said as an ask says it, by the read an ask makes.
            Err(_) => {
                let _ = self.written();
            }
        }
    }

    /// What may be lent as [`Self::read`] says it, beside where the
    /// file's text first says a key twice in one object, for whoever
    /// mends it. One read, held to the file's seal, serves both, so
    /// the place is of the text the lend was read from. Of a lend that
    /// reads it is looked for by health and as the node starts alone:
    /// an ask or a look seeks it only in a file that is no lend, to
    /// place the fault.
    fn read_placed(&self) -> Result<(Written, Option<(usize, usize)>), String> {
        let Source::File(file, declarers) = &self.source else {
            return self.read().map(|written| (written, None));
        };
        let text = text_of(file, declarers)?;
        let (_, written) = Written::of_text(&text)?;
        Ok((written, named::said_twice(&text)))
    }
}

/// Why the lend refuses some machine every ask, where one it lends to
/// names a budget, as its own or beside it, that the file doesn't keep:
/// each of that machine's asks through it is refused, so a lend that
/// read answering would hide it until a machine asked.
fn unkept(written: &Written) -> Option<String> {
    written.vms.iter().find_map(|vm| {
        let mut named = std::iter::once(&vm.budget).chain(&vm.also);
        named
            .find(|budget| !written.budgets.contains_key(*budget))
            .map(|budget| match &vm.whom {
                Whom::Prefix(prefix) => {
                    format!(
                        "the machines {prefix}* name the budget {budget}, which it doesn't keep"
                    )
                }
                Whom::Name(name) => {
                    format!("the machine {name} names the budget {budget}, which it doesn't keep")
                }
            })
    })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    use serde_json::json;

    use super::super::{Cut, Lender, Unhanded, cut};

    /// Longer than reading a lend should take, so a test fails rather
    /// than hangs.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// A lend that may be taken, lending nothing anyone asks yet.
    fn taken() -> serde_json::Value {
        json!({
            "vms": [{"prefix": "agents-", "budget": "models", "requests_a_day": 3}],
            "budgets": {"models": {
                "upstream": "relay/agents.sock",
                "host": "models.example",
                "paths": ["/v1/messages"],
                "auth_header": "authorization",
                "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
            }},
        })
    }

    fn state(lender: &Lender) -> String {
        let health = lender.health();
        assert_eq!(health["name"], "lend", "{health}");
        health["state"].as_str().expect("its state").to_owned()
    }

    #[test]
    fn a_lend_says_why_it_isnt_taken_for_as_long_as_it_isnt() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            folder.path().join("state"),
            Some(folder.path().to_owned()),
        );
        assert_eq!(state(&lender), "refused", "a lend file that isn't there");

        // Serde's own error would quote this string, which may be a key
        // pasted in the wrong place.
        fs::write(&file, "{\"vms\": \"sk-pasted-key\", \"budgets\": {}}")
            .expect("a broken lend is written");
        let health = lender.health();
        assert_eq!(health["state"], "refused", "{health}");
        let why = health["why"].as_str().expect("why");
        assert!(why.contains("isn't taken"), "{why}");
        assert!(
            !why.contains("sk-pasted"),
            "it never says the words found: {why}"
        );

        fs::write(&file, taken().to_string()).expect("the lend is fixed");
        assert_eq!(
            state(&lender),
            "answering",
            "fixed, it answers with nothing asked"
        );

        fs::remove_file(&file).expect("the lend is taken away");
        let made = std::process::Command::new("mkfifo")
            .arg(&file)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        // Read apart, so a pipe read by mistake fails the test rather than
        // hanging it.
        let (said, heard) = mpsc::channel();
        thread::spawn(move || said.send(state(&lender)));
        let stood = heard.recv_timeout(PATIENCE).expect("a pipe is never read");
        assert_eq!(stood, "refused", "a pipe is refused, not read");
    }

    #[test]
    fn a_lend_naming_a_budget_it_doesnt_keep_says_which() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            folder.path().join("state"),
            Some(folder.path().to_owned()),
        );
        let mut lend = taken();
        lend["vms"][0]["also"] = json!(["forge"]);
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let health = lender.health();
        assert_eq!(health["state"], "refused", "{health}");
        let why = health["why"].as_str().expect("why");
        assert!(
            why.contains("agents-*") && why.contains("forge"),
            "it names the machines and the budget: {why}"
        );

        lend["vms"][0]["also"] = json!([]);
        lend["vms"][0]["budget"] = json!("elsewhere");
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let health = lender.health();
        let why = health["why"].as_str().expect("why");
        assert!(why.contains("elsewhere"), "its own budget too: {why}");

        let entry = lend["vms"][0].as_object_mut().expect("an entry");
        entry.remove("prefix");
        entry.insert("name".to_owned(), json!("agents-b1"));
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let health = lender.health();
        assert_eq!(
            health["why"],
            "the machine agents-b1 names the budget elsewhere, which it doesn't keep",
            "a lend naming one machine whole says that machine"
        );

        fs::write(&file, taken().to_string()).expect("the lend is fixed");
        assert_eq!(state(&lender), "answering", "every budget named is kept");
    }

    #[test]
    fn a_lend_two_of_whose_lends_say_one_thing_says_which_with_nothing_asked() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            folder.path().join("state"),
            Some(folder.path().to_owned()),
        );
        let entry = |whom: &str, said: &str| {
            let mut entry = taken()["vms"][0].clone();
            let keys = entry.as_object_mut().expect("an entry");
            keys.remove("prefix");
            keys.insert(whom.to_owned(), json!(said));
            entry
        };
        let why = |vms: serde_json::Value| {
            let mut lend = taken();
            lend["vms"] = vms;
            fs::write(&file, lend.to_string()).expect("the lend is written");
            let health = lender.health();
            (health["state"].clone(), health["why"].clone())
        };
        assert_eq!(
            why(json!([
                entry("name", "agents-b1"),
                entry("prefix", "agents-"),
                entry("name", "agents-b1"),
            ])),
            (
                json!("refused"),
                json!("2 lends here name \"agents-b1\" whole, so it is lent by none")
            ),
            "a machine named whole twice is refused every ask, so it is said unasked"
        );
        assert_eq!(
            why(json!([
                entry("prefix", "agents-"),
                entry("name", "agents-b1"),
                entry("prefix", "agents-"),
                entry("prefix", "agents-"),
            ])),
            (
                json!("refused"),
                json!(
                    "3 lends here say the prefix \"agents-\", so a machine it is the longest \
                     for is lent by none"
                )
            ),
            "as is a prefix said more than once"
        );
        assert_eq!(
            why(json!([
                entry("prefix", "agents-"),
                entry("name", "agents-"),
                entry("prefix", "agents-b"),
                entry("name", "agents-b"),
            ])),
            (json!("answering"), serde_json::Value::Null),
            "a name and a prefix spelt alike are two things said, each once"
        );
    }

    // A lend said twice was said before cuts that stop every machine,
    // so whoever was paged mended the file while every borrower
    // stayed refused.
    #[test]
    fn cuts_that_stop_every_machine_are_said_before_a_lend_said_twice() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let mut lend = taken();
        let entry = lend["vms"][0].clone();
        lend["vms"] = json!([entry.clone(), entry]);
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file,
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts.clone(),
            Some(folder.path().to_owned()),
        );
        let why = || {
            let health = lender.health();
            assert_eq!(health["state"], "refused");
            health["why"].as_str().expect("why").to_owned()
        };
        assert!(
            why().starts_with("2 lends here say the prefix "),
            "with no machine cut, what is said twice is said"
        );
        cut(&cuts, &Cut::All).expect("all are cut");
        assert_eq!(why(), "every machine is cut off from it");
        fs::write(cuts.join("cuts.json"), "\"sk-pasted-key\"").expect("the cuts are broken");
        assert!(
            why().starts_with("its cuts can't be read, so it lends nothing: "),
            "cuts that can't be read stop every machine, so they are said first"
        );
    }

    // The order was held by one test, of a lend said twice alone: a
    // budget not kept said ahead of the cuts again would have passed
    // it, as would cuts that can't be read said ahead of a file not
    // taken.
    #[test]
    fn cuts_come_after_a_file_not_taken_and_before_a_budget_not_kept() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let mut lend = taken();
        lend["vms"][0]["also"] = json!(["forge"]);
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts.clone(),
            Some(folder.path().to_owned()),
        );
        let why = || {
            let health = lender.health();
            assert_eq!(health["state"], "refused");
            health["why"].as_str().expect("why").to_owned()
        };
        assert_eq!(
            why(),
            "the machines agents-* name the budget forge, which it doesn't keep",
            "with no machine cut, the budget not kept is said"
        );
        cut(&cuts, &Cut::All).expect("all are cut");
        assert_eq!(
            why(),
            "every machine is cut off from it",
            "a cut of every machine is said before a budget some machines name"
        );
        fs::write(cuts.join("cuts.json"), "\"sk-pasted-key\"").expect("the cuts are broken");
        assert!(
            why().starts_with("its cuts can't be read, so it lends nothing: "),
            "as are cuts that can't be read"
        );
        fs::write(&file, "{").expect("the lend is broken");
        assert!(
            why().starts_with("its file isn't taken: "),
            "and a file not taken is said before them, as it was"
        );
    }

    // The order's last step had no test: a file that names a budget it
    // doesn't keep and says a lend twice was written by none.
    #[test]
    fn a_budget_not_kept_is_said_before_a_lend_said_twice() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let mut lend = taken();
        let mut entry = lend["vms"][0].clone();
        lend["vms"] = json!([entry.clone(), entry.clone()]);
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts,
            Some(folder.path().to_owned()),
        );
        let why = || lender.health()["why"].as_str().expect("why").to_owned();
        assert!(
            why().starts_with("2 lends here say the prefix "),
            "with every budget kept, what is said twice is said"
        );
        entry["also"] = json!(["forge"]);
        lend["vms"] = json!([entry.clone(), entry]);
        fs::write(&file, lend.to_string()).expect("the lend is written");
        assert_eq!(
            why(),
            "the machines agents-* name the budget forge, which it doesn't keep",
            "a budget not kept is said before a lend said twice"
        );
    }

    // A lend that reads is read with the last of a key said twice, and
    // nothing said the first was dropped: a second `vms` pasted under
    // the first read answering, and showed only as machines refused.
    #[test]
    fn a_lend_that_reads_with_a_key_said_twice_says_where() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lend = taken();
        let (vms, budgets) = (&lend["vms"], &lend["budgets"]);
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts,
            Some(folder.path().to_owned()),
        );
        fs::write(
            &file,
            format!("{{\n  \"vms\": [],\n  \"vms\"\n  : {vms},\n  \"budgets\": {budgets}\n}}"),
        )
        .expect("the lend is written");
        let health = lender.health();
        assert_eq!(
            (health["state"].as_str(), health["why"].as_str()),
            (
                Some("refused"),
                Some(
                    "its file says a key twice at line 3, column 7, and it is read with only \
                     the last saying of it"
                )
            ),
            "the second saying's own place, though its colon stands on the line below"
        );
        let entry = vms[0].clone();
        fs::write(
            &file,
            format!(
                "{{\"vms\": [], \"vms\": {}, \"budgets\": {budgets}}}",
                json!([entry.clone(), entry])
            ),
        )
        .expect("the lend is written");
        let why = lender.health()["why"].as_str().expect("why").to_owned();
        assert!(
            why.starts_with("2 lends here say the prefix "),
            "a lend said twice stops a machine, so it is said before a key said twice: {why}"
        );
        assert!(
            why.ends_with(
                "; its file says a key twice at line 1, column 17, and it is read with only \
                 the last saying of it"
            ),
            "and the key's place is said after it: {why}"
        );
        fs::write(&file, lend.to_string()).expect("the lend is written");
        assert_eq!(state(&lender), "answering", "each key said once");
    }

    // A second `budgets` pasted under the first drops the first's, so
    // a machine names a budget the file is read as not keeping while
    // whoever opens it sees that budget there: only the key's place
    // says why.
    #[test]
    fn a_budget_dropped_by_a_key_said_twice_is_said_with_the_keys_place() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lend = taken();
        let (vms, budgets) = (&lend["vms"], &lend["budgets"]);
        let mut forge = budgets.clone();
        forge["forge"] = forge["models"].take();
        forge.as_object_mut().expect("the budgets").remove("models");
        fs::write(
            &file,
            format!("{{\n\"vms\": {vms},\n\"budgets\": {budgets},\n\"budgets\": {forge}\n}}"),
        )
        .expect("the lend is written");
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file,
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts,
            Some(folder.path().to_owned()),
        );
        let health = lender.health();
        assert_eq!(
            (health["state"].as_str(), health["why"].as_str()),
            (
                Some("refused"),
                Some(
                    "the machines agents-* name the budget models, which it doesn't keep; its \
                     file says a key twice at line 4, column 9, and it is read with only the \
                     last saying of it"
                )
            ),
            "the budget the last saying dropped, and the key that dropped it"
        );
    }

    #[test]
    fn a_lend_cut_off_from_every_machine_says_so() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        fs::write(&file, taken().to_string()).expect("the lend is written");
        let cuts = folder.path().join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file,
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts.clone(),
            Some(folder.path().to_owned()),
        );
        cut(&cuts, &Cut::Machine("agents-one".to_owned())).expect("one is cut");
        assert_eq!(
            state(&lender),
            "answering",
            "one machine cut leaves the rest"
        );
        cut(&cuts, &Cut::All).expect("all are cut");
        assert_eq!(state(&lender), "refused");
        fs::write(cuts.join("cuts.json"), "\"sk-pasted-key\"").expect("the cuts are broken");
        let health = lender.health();
        assert_eq!(
            health["state"], "refused",
            "cuts that can't be read lend nothing"
        );
        let why = health["why"].as_str().expect("why");
        assert!(
            !why.contains("sk-pasted"),
            "it never says the words found: {why}"
        );
    }

    /// A lender over `lend.json` in `folder`, its cuts in `state`
    /// there: the file, the cuts' folder and the lender.
    fn lender_in(folder: &Path) -> (PathBuf, PathBuf, Lender) {
        let file = folder.join("lend.json");
        let cuts = folder.join("state");
        fs::create_dir(&cuts).expect("the cuts' folder");
        let lender = Lender::new(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
            cuts.clone(),
            Some(folder.to_owned()),
        );
        (file, cuts, lender)
    }

    // The key's place is joined after a budget not kept or a lend said
    // twice alone, and the tests held it on that side only: said ahead
    // of the cuts, or joined after them, it would have passed each.
    #[test]
    fn a_key_said_twice_is_said_neither_before_nor_beside_the_cuts() {
        let folder = tempfile::tempdir().expect("a folder");
        let (file, cuts, lender) = lender_in(folder.path());
        let lend = taken();
        fs::write(
            &file,
            format!(
                "{{\"vms\": [], \"vms\": {}, \"budgets\": {}}}",
                lend["vms"], lend["budgets"]
            ),
        )
        .expect("the lend is written");
        let why = || {
            let health = lender.health();
            assert_eq!(health["state"], "refused");
            health["why"].as_str().expect("why").to_owned()
        };
        assert!(
            why().starts_with("its file says a key twice at line 1, column 17, "),
            "with no machine cut, the key said twice is said"
        );
        cut(&cuts, &Cut::All).expect("all are cut");
        assert_eq!(
            why(),
            "every machine is cut off from it",
            "what stops every machine is said alone"
        );
        fs::write(cuts.join("cuts.json"), "\"sk-pasted-key\"").expect("the cuts are broken");
        let unread = why();
        assert!(
            unread.starts_with("its cuts can't be read, so it lends nothing: ")
                && !unread.contains("a key twice"),
            "cuts that can't be read are said alone too: {unread}"
        );
    }

    // Health reads each lend that reads once more, every key said once
    // only, and takes any fault of that reading for a key said twice:
    // so that reading must take whatever JSON a lend may hold, and the
    // lends written here held strings, whole numbers, lists and
    // objects alone. A price is a fraction, which a whole number
    // below nought is read as too: so one is written, though no lend
    // means it.
    #[test]
    fn a_lend_of_every_kind_of_json_it_may_hold_reads_answering() {
        let folder = tempfile::tempdir().expect("a folder");
        let (file, _, lender) = lender_in(folder.path());
        fs::write(
            &file,
            r#"{
  "vms": [{"prefix": "agents-", "budget": "models", "also": [],
           "requests_a_day": 3, "usd_a_day": 12.5, "hands": null}],
  "budgets": {"models": {
    "upstream": "relay/agents.sock", "host": "models.ex\u0061mple",
    "paths": ["/v1/messages"], "auth_header": "authorization",
    "key": ["/bin/sh", "-c", "printf 'Bearer lent-key\\n'"],
    "prices": {"a-model": {"input": 3e0, "output": 1.5E+1, "cache_write": null,
                           "cache_read": -1, "most_output": 1000}},
    "spend_watch": "proxy"
  }}
}"#,
        )
        .expect("the lend is written");
        let health = lender.health();
        assert_eq!(health["state"], "answering", "{health}");
    }

    // The read the node makes as it starts is what puts a lend not
    // taken in the log before any machine asks of it: that it does
    // had no test.
    #[test]
    fn a_lend_not_taken_is_in_the_log_as_the_node_starts() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        fs::write(&file, "{\"vms\": 3}").expect("the lend is written");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
            .expect("the lend is its owner's to write, whatever the umask");
        let _ = Lender::from_file(
            file.clone(),
            vec![0, 65534, rustix::process::getuid().as_raw()],
        );
        let opens = format!(
            "mycelium: this machine's lend, {}, isn't taken: it isn't a lend at line 1, column ",
            file.display()
        );
        let said = crate::lines::said();
        assert_eq!(
            said.iter().filter(|line| line.starts_with(&opens)).count(),
            1,
            "said once, as the node starts: {said:?}"
        );
    }

    // Health reads the file's text itself, where it went by the read
    // an ask makes: that it holds the file to its seal as an ask does
    // had no test.
    #[test]
    fn a_lend_others_may_write_is_refused_by_health_as_by_an_ask() {
        let folder = tempfile::tempdir().expect("a folder");
        let (file, _, lender) = lender_in(folder.path());
        fs::write(&file, taken().to_string()).expect("the lend is written");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644))
            .expect("the lend is its owner's to write, whatever the umask");
        assert_eq!(state(&lender), "answering", "sealed, it is taken");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o666))
            .expect("the lend is opened to others");
        let health = lender.health();
        let why = health["why"].as_str().expect("why");
        assert!(
            health["state"] == "refused"
                && why.starts_with("its file isn't taken: ")
                && why.ends_with("may be written by others than its owner"),
            "a file others may write is not read: {health}"
        );
        assert!(
            matches!(
                lender.looks_at("agents-1").hand(),
                Err(Unhanded::Unread(why))
                    if why.ends_with("may be written by others than its owner")
            ),
            "nor is it at a look, which reads it as an ask does"
        );
    }

    // A second `vms` pasted under the first drops the first's machines,
    // each refused after as lent nothing, and health alone said where:
    // a node nobody asks health of had it in no log.
    #[test]
    fn a_lend_that_reads_with_a_key_said_twice_is_in_the_log_as_the_node_starts() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("lend.json");
        let lend = taken();
        fs::write(
            &file,
            format!(
                "{{\n  \"vms\": [],\n  \"vms\": {},\n  \"budgets\": {}\n}}",
                lend["vms"], lend["budgets"]
            ),
        )
        .expect("the lend is written");
        let says = format!(
            "mycelium: this machine's lend, {}, says a key a second time at line 3, column 7, \
             and is read with only the last saying of it",
            file.display()
        );
        let said = || {
            crate::lines::said()
                .iter()
                .filter(|line| **line == says)
                .count()
        };
        let declarers = || vec![0, 65534, rustix::process::getuid().as_raw()];
        let _ = Lender::from_file(file.clone(), declarers());
        assert_eq!(said(), 1, "said once, as the node starts");
        fs::write(&file, lend.to_string()).expect("the lend is written");
        let _ = Lender::from_file(file, declarers());
        assert_eq!(said(), 1, "and not of a lend that says each key once");
    }
}
