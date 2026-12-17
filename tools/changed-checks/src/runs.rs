//! What each run took, kept as a line of JSON in `changed-checks/runs.jsonl`
//! under XDG's state folder, so the time from a change to its proof is
//! measured run after run rather than remembered: each side's evaluation
//! chunk by chunk, the record of each check's reads it judged from and how
//! far main and the tree had moved from it, how old the tree's last commit
//! was when the run began, how long it waited for a base's record another
//! machine kept, what the comparison named, and
//! the build: where it ran,
//! and, on a lent builder, what it sent up, so a build sent there is seen
//! to cost the upload nothing bulky.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

/// One run, filled in as it goes.
pub struct Run {
    began: Instant,
    at: u64,
    base: String,
    system: String,
    evaluations: Vec<Value>,
    phases: Vec<(&'static str, Duration)>,
    recorded: Option<Value>,
    named: Option<usize>,
    left: Vec<String>,
    built: Option<Value>,
    unbegun: Option<Value>,
    beside: Option<u64>,
    waited: Duration,
    aged: Option<u64>,
    awaited: Option<(Duration, bool)>,
}

/// When the tree's last commit was made, in seconds since 1970, or none,
/// with why said, where git can't say. Git is asked for no signature's
/// words: where `log.showSignature` is set it puts gpg's lines before
/// the time of a signed commit, which is every commit here.
pub fn committed(root: &str) -> Option<u64> {
    let asked = [
        "-C",
        root,
        "log",
        "-1",
        "--no-show-signature",
        "--format=%ct",
    ];
    match crate::run("git", &asked) {
        Ok(said) => {
            let at = said.parse().ok();
            if at.is_none() {
                eprintln!("changed-checks: git gave the last commit no time, but {said:?}");
            }
            at
        }
        Err(why) => {
            eprintln!("changed-checks: couldn't ask when the last commit was made: {why}");
            None
        }
    }
}

/// One side's evaluation, chunk by chunk, as it goes.
pub struct Evaluation {
    of: &'static str,
    began: Instant,
    chunks: Vec<Value>,
    waited: Duration,
}

impl Evaluation {
    /// Note that a chunk of this many checks took this long.
    pub fn chunk(&mut self, checks: usize, took: Duration) {
        self.chunks
            .push(json!({ "checks": checks, "seconds": seconds(took) }));
    }

    /// What `on_the_other` gives, the time it takes noted as this side's
    /// wait for the other side, in which it evaluates nothing: a tree's
    /// for a base got beside it that took longer than the tree's ordinary
    /// checks.
    pub fn waiting<T>(&mut self, on_the_other: impl FnOnce() -> T) -> T {
        let began = Instant::now();
        let got = on_the_other();
        self.waited += began.elapsed();
        got
    }
}

impl Run {
    pub fn new(base: &str, system: &str) -> Self {
        Self {
            began: Instant::now(),
            at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs()),
            base: base.to_owned(),
            system: system.to_owned(),
            evaluations: Vec::new(),
            phases: Vec::new(),
            recorded: None,
            named: None,
            left: Vec::new(),
            built: None,
            unbegun: None,
            beside: None,
            waited: Duration::ZERO,
            aged: None,
            awaited: None,
        }
    }

    /// Note that the run waited this long for the base's record, which
    /// another machine kept (`shared.rs`), and whether it `came`. The
    /// wait is in the base's phase, as a wait for another run's
    /// evaluation here is, and said apart, so a base that cost the wait
    /// alone isn't read as one evaluated.
    pub fn awaited(&mut self, waited: Duration, came: bool) {
        self.awaited = Some((waited, came));
    }

    /// Note when the tree's last commit was made, where git said, so the
    /// line and the log say how old it was when the run began: on 10
    /// December no seat kept a count of the stretch from a head's last
    /// commit to its gate's start. The run begins once it has its turn,
    /// so a wait for another run's is in the age and not in what the run
    /// took. A figure to read: nothing decides by it, as it is what the
    /// commit's maker and two clocks say.
    pub fn aged(&mut self, committed: Option<u64>) {
        self.aged = committed.map(|at| self.at.saturating_sub(at));
    }

    /// A run of the same base and system, for a side evaluated on a
    /// thread of its own to note its evaluations in (`beside.rs`).
    pub fn aside(&self) -> Self {
        Self::new(&self.base, &self.system)
    }

    /// Note that the base was got beside the tree's other checks: what
    /// its side evaluated, noted `aside`, goes before the tree's, as
    /// where the base goes first, and the two sides' evaluations held
    /// `held` bytes at their most.
    pub fn beside(&mut self, aside: Self, held: u64) {
        self.awaited = aside.awaited.or(self.awaited);
        self.evaluations.splice(0..0, aside.evaluations);
        self.beside = Some(held);
    }

    /// Begin evaluating a side, "base" or "tree".
    pub fn evaluating(of: &'static str) -> Evaluation {
        Evaluation {
            of,
            began: Instant::now(),
            chunks: Vec::new(),
            waited: Duration::ZERO,
        }
    }

    /// Note a side's evaluation, once it's done: what it took is its own
    /// evaluating, without what it waited for the other side, which a
    /// reader takes for no part of it and the line says apart.
    pub fn evaluated(&mut self, evaluation: Evaluation) {
        self.waited += evaluation.waited;
        let took = evaluation.began.elapsed().saturating_sub(evaluation.waited);
        self.evaluations.push(json!({
            "of": evaluation.of,
            "seconds": seconds(took),
            "chunks": Value::Array(evaluation.chunks),
        }));
    }

    /// Note the head of main whose record of each check's reads the run
    /// judged from, and how many files moved from it to the base, `main`,
    /// and to the tree, each when git could say: the further they moved,
    /// the more checks a change reaches.
    pub fn recorded(&mut self, head: &str, main: Option<usize>, tree: Option<usize>) {
        self.recorded = Some(json!({ "head": head, "main": main, "tree": tree }));
    }

    /// Note that getting a side's derivations, "base" or "tree", took this
    /// long however they came: kept, evaluated, or waited for while
    /// another run evaluated them, which no evaluation of this run counts.
    pub fn phase(&mut self, of: &'static str, took: Duration) {
        self.phases.push((of, took));
    }

    /// What each phase of the run took, as its line says it in the gate's
    /// words, so a wait is seen where it was paid: on 28 November a train's
    /// run spent 508 of its 1222 s outside every evaluation it counted.
    pub fn said(&self) -> String {
        let mut phases: Vec<String> = self
            .phases
            .iter()
            .map(|(of, took)| format!("the {of} {:.1} s", seconds(*took)))
            .collect();
        let built = self.built.as_ref().and_then(|built| built.get("seconds"));
        if let Some(built) = built.and_then(Value::as_f64) {
            phases.push(format!("the build {built:.1} s"));
        }
        let unbegun = self.unbegun.as_ref().and_then(|build| build.get("seconds"));
        if let Some(waited) = unbegun.and_then(Value::as_f64) {
            phases.push(format!("a build that never began {waited:.1} s"));
        }
        let took = seconds(self.began.elapsed());
        let beside = self.beside.map_or_else(String::new, |held| {
            format!(
                "; the base went beside the tree, the tree waiting {:.1} s for it, their \
                 evaluations holding {} GiB at their most",
                seconds(self.waited),
                crate::checks::gib(held)
            )
        });
        let aged = self.aged.map_or_else(String::new, |aged| {
            format!("; the tree's last commit was {aged} s old when the run began")
        });
        let awaited = self.awaited.map_or_else(String::new, |(waited, came)| {
            let waited = seconds(waited);
            if came {
                format!("; the base's record came from another machine after {waited:.1} s")
            } else {
                format!("; the base's record was waited for {waited:.1} s and didn't come")
            }
        });
        if phases.is_empty() {
            return format!("the run took {took:.1} s{beside}{awaited}{aged}");
        }
        format!(
            "the run took {took:.1} s: {}{beside}{awaited}{aged}",
            phases.join(", ")
        )
    }

    /// Note how many checks the comparison named.
    pub fn named(&mut self, checks: usize) {
        self.named = Some(checks);
    }

    /// Note the checks the run left unbuilt to the change's writers'
    /// gate (`left.rs`), so its line in the log says what its pass
    /// doesn't speak for.
    pub fn left(&mut self, checks: Vec<String>) {
        self.left = checks;
    }

    /// Note a build of this many checks, how long it took and how it ended.
    pub fn built(&mut self, checks: usize, took: Duration, passed: bool) {
        self.built = Some(json!({
            "checks": checks,
            "seconds": seconds(took),
            "passed": passed,
        }));
    }

    /// Note that a build of this many checks waited this long and never
    /// began (`building/nix.rs`). It is kept apart from a build's own
    /// note, which says how checks that ran came out, and from what a
    /// build took, which a reader of the log sums as time spent building.
    pub fn unbegun(&mut self, checks: usize, waited: Duration) {
        self.unbegun = Some(json!({ "checks": checks, "seconds": seconds(waited) }));
    }

    /// Note that the build ran on the lent builder, sending it this many
    /// bytes, where ssh said.
    pub fn lent(&mut self, sent: Option<u64>) {
        if let Some(Value::Object(built)) = &mut self.built {
            built.insert("lent".to_owned(), Value::Bool(true));
            built.insert("sent".to_owned(), json!(sent));
        }
    }

    /// The run as its line, with how long it took so far.
    pub fn line(&self) -> Value {
        json!({
            "at": self.at,
            "base": self.base,
            "system": self.system,
            "seconds": seconds(self.began.elapsed()),
            "aged": self.aged,
            "awaited": self
                .awaited
                .map(|(waited, came)| json!({ "seconds": seconds(waited), "came": came })),
            "evaluated": self.evaluations,
            "phases": self
                .phases
                .iter()
                .map(|(of, took)| json!({ "of": of, "seconds": seconds(*took) }))
                .collect::<Vec<_>>(),
            "recorded": self.recorded,
            "named": self.named,
            "left": self.left,
            "built": self.built,
            "unbegun": self.unbegun,
            "beside": self
                .beside
                .map(|held| json!({ "peak": held, "waited": seconds(self.waited) })),
        })
    }

    /// Add the run's line to the log at the path, making its folder. The
    /// line goes in one write, which an appending file keeps whole beside
    /// another run's; `writeln!` writes it in pieces, which interleave.
    pub fn record(&self, log: &Path) -> Result<(), String> {
        let failed = |error: std::io::Error| format!("{}: {error}", log.display());
        if let Some(folder) = log.parent() {
            std::fs::create_dir_all(folder).map_err(failed)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .map_err(failed)?;
        file.write_all(format!("{}\n", self.line()).as_bytes())
            .map_err(failed)
    }
}

/// A duration in seconds, to the tenth, as the log keeps it.
fn seconds(took: Duration) -> f64 {
    (took.as_secs_f64() * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::Scratch;

    #[test]
    fn runs_logged_at_once_keep_their_lines_whole() {
        // On 12 November two gates on the lent builder logged at once, and
        // their lines came out mixed byte by byte, so neither could be read.
        let scratch = Scratch::new("runs-at-once");
        let log = scratch.join("runs.jsonl");
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    let mut run = Run::new(&"0".repeat(40), "x86_64-linux");
                    let mut evaluation = Run::evaluating("tree");
                    for _ in 0..20 {
                        evaluation.chunk(40, Duration::from_millis(1500));
                    }
                    run.evaluated(evaluation);
                    for _ in 0..50 {
                        run.record(&log).expect("logged");
                    }
                });
            }
        });
        let text = std::fs::read_to_string(&log).expect("the log");
        let broken = text
            .lines()
            .filter(|line| serde_json::from_str::<Value>(line).is_err())
            .count();
        let lines = text.lines().count();
        assert_eq!(broken, 0, "of {lines} lines, some were mixed");
    }

    #[test]
    fn a_run_says_and_logs_what_each_phase_took() {
        let mut run = Run::new("abc", "x86_64-linux");
        run.phase("base", Duration::from_millis(517_740));
        run.phase("tree", Duration::from_millis(714_400));
        run.built(27, Duration::from_secs(133), true);
        let said = run.said();
        assert!(
            said.ends_with(": the base 517.7 s, the tree 714.4 s, the build 133.0 s"),
            "{said}"
        );
        assert_eq!(
            run.line()["phases"],
            json!([{ "of": "base", "seconds": 517.7 }, { "of": "tree", "seconds": 714.4 }])
        );
    }

    #[test]
    fn a_build_that_never_began_is_logged_apart_from_one_that_ran() {
        let mut run = Run::new("abc", "x86_64-linux");
        run.phase("tree", Duration::from_millis(714_400));
        run.unbegun(85, Duration::from_millis(3_600_200));
        let said = run.said();
        assert!(
            said.ends_with(": the tree 714.4 s, a build that never began 3600.2 s"),
            "{said}"
        );
        let line = run.line();
        assert_eq!(line["unbegun"], json!({ "checks": 85, "seconds": 3600.2 }));
        assert_eq!(
            line["built"],
            Value::Null,
            "no build's end is logged: {line}"
        );
    }

    #[test]
    fn a_run_says_and_logs_how_old_its_trees_last_commit_was() {
        let mut run = Run::new("abc", "x86_64-linux");
        run.at = 1_796_900_000;
        run.aged(Some(1_796_898_866));
        let said = run.said();
        assert!(
            said.ends_with("; the tree's last commit was 1134 s old when the run began"),
            "{said}"
        );
        assert_eq!(run.line()["aged"], json!(1134));
        // The line every gate says has its phases, and what two sides held.
        run.phase("tree", Duration::from_secs(586));
        let aside = run.aside();
        run.beside(aside, 61 << 30);
        let said = run.said();
        assert!(
            said.contains(": the tree 586.0 s; the base went beside the tree, ")
                && said.ends_with(
                    " GiB at their most; the tree's last commit was 1134 s old when the run began"
                ),
            "{said}"
        );
        // A commit dated after the run began, by a clock set back, is no
        // age below nothing.
        run.aged(Some(1_796_900_060));
        assert_eq!(run.line()["aged"], json!(0));
        run.aged(None);
        let said = run.said();
        assert!(!said.contains("last commit"), "{said}");
        assert_eq!(run.line()["aged"], Value::Null);
    }

    #[test]
    fn a_base_got_beside_its_tree_is_noted_first_and_says_what_the_two_held() {
        let mut run = Run::new("abc", "x86_64-linux");
        // A tree that began 100 s ago and waited 40 of them for its base.
        let mut tree = Run::evaluating("tree");
        tree.began = Instant::now()
            .checked_sub(Duration::from_secs(100))
            .expect("a machine up for two minutes");
        tree.waited = Duration::from_secs(40);
        run.evaluated(tree);
        let mut aside = run.aside();
        aside.evaluated(Run::evaluating("base"));
        run.phase("base", Duration::from_secs(135));
        run.beside(aside, 61 << 30);
        run.phase("tree", Duration::from_secs(586));
        let said = run.said();
        assert!(
            said.ends_with(
                ": the base 135.0 s, the tree 586.0 s; the base went beside the tree, the tree \
                 waiting 40.0 s for it, their evaluations holding 61.0 GiB at their most"
            ),
            "{said}"
        );
        let line = run.line();
        let own = line["evaluated"][1]["seconds"].as_f64().unwrap_or(0.0);
        assert!(
            (60.0..61.0).contains(&own),
            "a tree's evaluation wasn't logged without its 40 s wait for its base: {line}"
        );
        let sides: Vec<&Value> = line["evaluated"]
            .as_array()
            .expect("its evaluations")
            .iter()
            .map(|evaluation| &evaluation["of"])
            .collect();
        assert_eq!(
            sides,
            ["base", "tree"],
            "the base's side wasn't noted first"
        );
        assert_eq!(
            line["beside"],
            json!({ "peak": 61_u64 << 30, "waited": 40.0 })
        );
        assert_eq!(
            Run::new("abc", "x86_64-linux").line()["beside"],
            Value::Null,
            "a run whose base went first logged that it went beside"
        );
    }

    #[test]
    fn a_run_with_no_phase_says_only_what_it_took() {
        let said = Run::new("abc", "x86_64-linux").said();
        assert!(said.starts_with("the run took "), "{said}");
        assert!(!said.contains(':'), "{said}");
    }
}
