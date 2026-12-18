//! Work for a quest goes in a slice of its own, weighted by the quest.
//!
//! pi's commands, and the subagents it starts, carry `PI_QUEST`, the id of
//! the quest they work for, and every pi session keeps a file that maps
//! each open quest's id to a cgroup weight by its priority. Under a slice
//! named by `--by-quest`, a piece whose root names a quest the file lists
//! gets its scope in that quest's slice beside the others,
//! jobs-work-qest20261024abc123.slice for QEST-20261024-ABC123 under
//! jobs-work.slice, the id folded to letters and digits since systemd
//! reads a dash in a slice's name as nesting. The slice takes the quest's
//! weight for CPU and disk alike. A weight is a share, never a cap: a
//! quest alone still has all of what its parent slice gets, and only
//! shares it by weight when other quests want the same at once.
//!
//! The disk's share acts only where the disk is shared by io.cost or the
//! BFQ scheduler. A disk run on io.latency targets with no scheduler, such
//! as an NVMe drive, orders whole slices by latency but not one quest over
//! another, so there the weight waits for io.cost. Under BFQ, systemd
//! scales a weight above 100 down first, so a quest at 400 gets about 127
//! against one at 100, and priority orders quests above 100 far less than
//! io.cost would. A weight at or below 100 passes as it stands, so a quest
//! at 25 keeps its quarter against one at 100 under both.
//!
//! Work naming no quest, or one the file doesn't list, stays where it
//! went before. The file is read again whenever it changes, and a quest
//! whose weight changed is weighed again.
//!
//! Given tiers (src/tiers.rs), a quest's slice sits inside its tier's,
//! jobs-work-builds-qest20261024abc123.slice, so its weight ranks it only
//! among the quests of its tier.

use crate::tiers::{self, Tiers};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::SystemTime;

/// The environment variable that names a piece of work's quest.
const QUEST_ENV: &[u8] = b"PI_QUEST=";

/// The weights cgroup v2 accepts.
const WEIGHTS: std::ops::RangeInclusive<u64> = 1..=10_000;

/// Reads the weights file: one flat JSON object of quest ids to whole
/// numbers, as the harness writes it. Anything else is no file at all,
/// so a half-understood one never weighs work wrongly.
pub fn parse(text: &str) -> Option<HashMap<String, u64>> {
    let mut rest = text.trim_start().strip_prefix('{')?.trim_start();
    let mut weights = HashMap::new();
    if let Some(after) = rest.strip_prefix('}') {
        return after.trim().is_empty().then_some(weights);
    }
    loop {
        let (key, after) = rest.strip_prefix('"')?.split_once('"')?;
        if key.contains('\\') {
            return None;
        }
        let after = after.trim_start().strip_prefix(':')?.trim_start();
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let weight: u64 = after[..digits].parse().ok()?;
        weights.insert(key.to_string(), weight);
        let after = after[digits..].trim_start();
        if let Some(end) = after.strip_prefix('}') {
            return end.trim().is_empty().then_some(weights);
        }
        rest = after.strip_prefix(',')?.trim_start();
    }
}

/// The quest a process's environment, as /proc/<pid>/environ holds it,
/// names.
pub fn quest_in(environ: &[u8]) -> Option<&str> {
    environ
        .split(|byte| *byte == 0)
        .find_map(|pair| pair.strip_prefix(QUEST_ENV))
        .and_then(|quest| std::str::from_utf8(quest).ok())
        .filter(|quest| !quest.is_empty())
}

/// The slice a quest's work goes in under `base`, or `None` for an id
/// that wouldn't make a slice name of its own.
pub fn slice_for(base: &str, quest: &str) -> Option<String> {
    let base = base.strip_suffix(".slice")?;
    if !quest.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let folded: String = quest
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    (!folded.is_empty()).then(|| format!("{base}-{folded}.slice"))
}

/// What busctl is given to weigh `slice` at `weight` for CPU and disk, as
/// a runtime property, so it holds while the slice comes and goes until
/// the next boot.
pub fn weigh_call(slice: &str, weight: u64) -> Vec<String> {
    let weight = weight.to_string();
    [
        "--user",
        "--quiet",
        "call",
        "org.freedesktop.systemd1",
        "/org/freedesktop/systemd1",
        "org.freedesktop.systemd1.Manager",
        "SetUnitProperties",
        "sba(sv)",
        slice,
        "true",
        "2",
        "CPUWeight",
        "t",
        &weight,
        "IOWeight",
        "t",
        &weight,
    ]
    .iter()
    .map(|arg| (*arg).to_string())
    .collect()
}

/// The weights file as last read, and what has been weighed from it.
pub struct Weights {
    path: PathBuf,
    modified: Option<SystemTime>,
    by_quest: HashMap<String, u64>,
    /// Each quest slice's weight as last set.
    weighed: HashMap<String, u64>,
    /// Whether a failure to weigh has been said, apart from the sorter's
    /// other failures, so neither kind hides the other.
    failed: bool,
    /// The tiers each quest's slice sits in, when the machine has them.
    tiers: Option<Tiers>,
    /// Whether the last look found nothing left to weigh, and no file
    /// and no slice's weight has changed since.
    settled: bool,
}

/// What a look at the weights found to do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Look {
    /// Each quest that changed tier, as [`Weights::moves`] says them.
    pub moves: Vec<(String, String, String)>,
    /// Each quest slice to weigh, with the weight to set.
    pub unweighed: Vec<(String, u64)>,
}

impl Weights {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            modified: None,
            by_quest: HashMap::new(),
            weighed: HashMap::new(),
            failed: false,
            tiers: None,
            settled: false,
        }
    }

    /// Puts each quest's slice inside its tier's.
    pub fn rank_by(&mut self, tiers: Tiers) {
        self.tiers = Some(tiers);
        self.settled = false;
    }

    /// What there is to say and to weigh under each of the `bases`, the
    /// files read again first where they changed: or none where the last
    /// look found nothing left to weigh and no file and no slice's weight
    /// has changed since. Every quest is ranked and its slice named to
    /// find them, a thousand of each on the laptop on 18 December, for
    /// weights that change a few times an hour, so a look that nothing
    /// reached costs the files' dates alone. A slice that couldn't be
    /// weighed is found again at the next look.
    pub fn look(&mut self, bases: &[String]) -> Option<Look> {
        self.refresh_all();
        if self.settled {
            return None;
        }
        let moves = self.moves();
        let unweighed: Vec<(String, u64)> = bases
            .iter()
            .flat_map(|base| self.unweighed(&self.current(base)))
            .collect();
        self.settled = unweighed.is_empty();
        Some(Look { moves, unweighed })
    }

    /// The tier `quest` is in, when ranking by tiers.
    pub fn tier_of(&self, quest: &str) -> Option<&str> {
        self.tiers.as_ref().map(|ranks| ranks.tier_of(quest))
    }

    /// Where work for no weighed quest goes under `base`: the unranked
    /// tier's slice when ranking by tiers, so it never weighs as much as a
    /// whole tier beside them; otherwise nowhere but `base`.
    pub fn unlisted(&self, base: &str) -> Option<String> {
        self.tiers
            .as_ref()
            .and(tiers::slice_for(base, tiers::UNRANKED))
    }

    /// The slice a quest's work goes in under `base`: inside its tier's,
    /// when ranking by tiers.
    fn quest_slice(&self, base: &str, quest: &str) -> Option<String> {
        match &self.tiers {
            Some(ranks) => slice_for(&tiers::slice_for(base, ranks.tier_of(quest))?, quest),
            None => slice_for(base, quest),
        }
    }

    /// Each listed quest whose tier changed since it was last looked at,
    /// with the tier it was in and the one it is in now, each said once.
    pub fn moves(&mut self) -> Vec<(String, String, String)> {
        let Some(ranks) = self.tiers.as_mut() else {
            return Vec::new();
        };
        let mut quests: Vec<&String> = self.by_quest.keys().collect();
        quests.sort();
        quests
            .into_iter()
            .filter_map(|quest| {
                let now = ranks.tier_of(quest).to_string();
                let before = ranks.moved(quest, &now)?;
                Some((quest.clone(), before, now))
            })
            .collect()
    }

    /// Takes a weights file's text as the current weights.
    /// One it can't wholly read leaves the weights as they were: it is
    /// most likely mid-write, and the next change brings the whole one.
    pub fn take(&mut self, text: &str) {
        if let Some(by_quest) = parse(text) {
            self.by_quest = by_quest;
        }
        self.settled = false;
    }

    /// Reads the file again if it changed since it was last read.
    pub fn refresh(&mut self) {
        let modified = std::fs::metadata(&self.path)
            .and_then(|meta| meta.modified())
            .ok();
        if modified.is_none() || modified == self.modified {
            return;
        }
        if let Ok(text) = std::fs::read_to_string(&self.path) {
            self.modified = modified;
            self.take(&text);
        }
    }

    /// Reads the weights and the tiers' files again, each if it changed.
    pub fn refresh_all(&mut self) {
        self.refresh();
        if self.tiers.as_mut().is_some_and(Tiers::refresh) {
            self.settled = false;
        }
    }

    /// Where a piece of work in `base` goes and at what weight, from its
    /// root's environment, or `None` to leave it where it would have gone.
    pub fn place(&self, base: &str, environ: &[u8]) -> Option<(String, u64)> {
        let quest = quest_in(environ)?;
        let weight = *self.by_quest.get(quest)?;
        let slice = self.quest_slice(base, quest)?;
        Some((slice, weight.clamp(*WEIGHTS.start(), *WEIGHTS.end())))
    }

    /// Each quest slice this has weighed, with its weight by the file now.
    pub fn current(&self, base: &str) -> Vec<(String, u64)> {
        self.by_quest
            .iter()
            .filter_map(|(quest, weight)| {
                let slice = self.quest_slice(base, quest)?;
                self.weighed
                    .contains_key(&slice)
                    .then(|| (slice, (*weight).clamp(*WEIGHTS.start(), *WEIGHTS.end())))
            })
            .collect()
    }

    /// The slices whose weight differs from what was last set, each with
    /// the weight to set, for a quest slice that has work.
    pub fn unweighed(&self, slices: &[(String, u64)]) -> Vec<(String, u64)> {
        slices
            .iter()
            .filter(|(slice, weight)| self.weighed.get(slice) != Some(weight))
            .cloned()
            .collect()
    }

    /// Notes a slice as weighed at `weight`.
    pub fn weighed(&mut self, slice: &str, weight: u64) {
        if self.weighed.insert(slice.to_string(), weight) != Some(weight) {
            self.settled = false;
        }
    }

    /// Whether this is the first failure to weigh, and so worth saying.
    pub fn first_failure(&mut self) -> bool {
        !std::mem::replace(&mut self.failed, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "{\n\t\"QEST-20261023-R82FBP\": 200,\n\t\"QEST-20261024-ABC123\": 400\n}\n";

    /// Weights ranked by tiers: ABC123 heads builds, and R82FBP is under
    /// a quest no tier claims.
    fn ranked() -> Weights {
        let mut weights = Weights::new(PathBuf::new());
        weights.take(FILE);
        let mut ranks = Tiers::new(PathBuf::new(), PathBuf::new());
        ranks.take_heads(r#"{"QEST-20261024-ABC123": "builds"}"#);
        ranks.take_parents(r#"{"QEST-20261023-R82FBP": "QEST-20261001-OTHER0"}"#);
        weights.rank_by(ranks);
        weights
    }

    #[test]
    fn a_quests_slice_sits_inside_its_tiers() {
        let weights = ranked();
        assert_eq!(
            weights.place("jobs-work.slice", b"PI_QUEST=QEST-20261024-ABC123\0"),
            Some(("jobs-work-builds-qest20261024abc123.slice".into(), 400))
        );
        assert_eq!(
            weights.place("jobs-work.slice", b"PI_QUEST=QEST-20261023-R82FBP\0"),
            Some(("jobs-work-unranked-qest20261023r82fbp.slice".into(), 200))
        );
    }

    #[test]
    fn work_for_no_weighed_quest_goes_unranked_only_when_ranking() {
        assert_eq!(
            ranked().unlisted("jobs-work.slice"),
            Some("jobs-work-unranked.slice".into())
        );
        assert_eq!(
            Weights::new(PathBuf::new()).unlisted("jobs-work.slice"),
            None
        );
    }

    #[test]
    fn a_ranked_quests_slice_is_weighed_where_its_work_went() {
        let mut weights = ranked();
        weights.weighed("jobs-work-builds-qest20261024abc123.slice", 400);
        assert_eq!(
            weights.current("jobs-work.slice"),
            vec![("jobs-work-builds-qest20261024abc123.slice".to_string(), 400)]
        );
    }

    #[test]
    fn a_quest_moving_tier_is_said_once_with_both_tiers() {
        let mut weights = ranked();
        assert_eq!(weights.moves(), Vec::<(String, String, String)>::new());
        // The zone's map now names the other quest reviews' head, and no
        // longer names ABC123.
        weights
            .tiers
            .as_mut()
            .unwrap()
            .take_heads(r#"{"QEST-20261001-OTHER0": "reviews"}"#);
        assert_eq!(
            weights.moves(),
            vec![
                (
                    "QEST-20261023-R82FBP".into(),
                    "unranked".into(),
                    "reviews".into()
                ),
                (
                    "QEST-20261024-ABC123".into(),
                    "builds".into(),
                    "unranked".into()
                ),
            ]
        );
        assert_eq!(weights.moves(), Vec::<(String, String, String)>::new());
    }

    #[test]
    fn without_tiers_a_quests_slice_sits_under_the_base() {
        let mut weights = Weights::new(PathBuf::new());
        weights.take(FILE);
        assert_eq!(weights.moves(), Vec::<(String, String, String)>::new());
        assert_eq!(
            weights
                .place("jobs-work.slice", b"PI_QUEST=QEST-20261024-ABC123\0")
                .map(|(slice, _)| slice),
            Some("jobs-work-qest20261024abc123.slice".into())
        );
    }

    #[test]
    fn a_weighing_failure_is_said_once_whatever_else_failed() {
        let mut weights = Weights::new(PathBuf::from("/nonexistent"));
        assert!(weights.first_failure());
        assert!(!weights.first_failure());
    }

    #[test]
    fn the_harness_file_is_read() {
        let weights = parse(FILE).unwrap();
        assert_eq!(weights.len(), 2);
        assert_eq!(weights["QEST-20261023-R82FBP"], 200);
        assert_eq!(weights["QEST-20261024-ABC123"], 400);
        assert_eq!(parse("{}").unwrap().len(), 0);
    }

    #[test]
    fn a_file_it_cannot_wholly_read_is_no_file() {
        for text in [
            "",
            "[]",
            "{\"QEST-1\": \"200\"}",
            "{\"QEST-1\": 2.5}",
            "{\"QEST-1\": -4}",
            "{\"QEST-1\": 200,}",
            "{\"QEST-1\": 200} trailing",
            "{\"QE\\\"ST\": 200}",
            "{\"QEST-1\": 200",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }

    #[test]
    fn the_quest_is_found_among_the_environment() {
        let environ = b"PATH=/bin\0PI_QUEST=QEST-20261024-ABC123\0TMPDIR=/tmp/x\0";
        assert_eq!(quest_in(environ), Some("QEST-20261024-ABC123"));
        assert_eq!(quest_in(b"PATH=/bin\0NOT_PI_QUEST=QEST-1\0"), None);
        assert_eq!(quest_in(b"PI_QUEST=\0"), None);
        assert_eq!(quest_in(b""), None);
    }

    #[test]
    fn a_quest_slice_sits_under_its_base_with_the_id_folded() {
        assert_eq!(
            slice_for("jobs-work.slice", "QEST-20261024-ABC123").as_deref(),
            Some("jobs-work-qest20261024abc123.slice")
        );
        // Anything but letters, digits and dashes would make another name.
        assert_eq!(slice_for("jobs-work.slice", "QEST-1/../x"), None);
        assert_eq!(slice_for("jobs-work.slice", "QEST-1.slice"), None);
        assert_eq!(slice_for("jobs-work.slice", "---"), None);
        assert_eq!(slice_for("jobs-work", "QEST-1"), None);
    }

    #[test]
    fn a_slice_is_weighed_for_cpu_and_disk_until_boot() {
        let args = weigh_call("jobs-work-qest1.slice", 400);
        let tail: Vec<&str> = args[6..].iter().map(String::as_str).collect();
        assert_eq!(
            tail,
            vec![
                "SetUnitProperties",
                "sba(sv)",
                "jobs-work-qest1.slice",
                "true",
                "2",
                "CPUWeight",
                "t",
                "400",
                "IOWeight",
                "t",
                "400",
            ]
        );
        assert_eq!(&args[..3], ["--user", "--quiet", "call"]);
    }

    #[test]
    fn work_for_a_listed_quest_goes_in_its_slice_at_its_weight() {
        let mut weights = Weights::new(PathBuf::new());
        weights.take(FILE);
        assert_eq!(
            weights.place("jobs-work.slice", b"PI_QUEST=QEST-20261024-ABC123\0"),
            Some(("jobs-work-qest20261024abc123.slice".into(), 400))
        );
    }

    #[test]
    fn work_for_no_quest_or_an_unlisted_one_stays_put() {
        let mut weights = Weights::new(PathBuf::new());
        weights.take(FILE);
        assert_eq!(weights.place("jobs-work.slice", b"PATH=/bin\0"), None);
        assert_eq!(
            weights.place("jobs-work.slice", b"PI_QUEST=QEST-20260101-GONE00\0"),
            None
        );
    }

    #[test]
    fn a_weight_past_what_the_kernel_takes_is_held_to_it() {
        let mut weights = Weights::new(PathBuf::new());
        weights.take("{\"QEST-A\": 0, \"QEST-B\": 99999}");
        assert_eq!(
            weights
                .place("jobs-work.slice", b"PI_QUEST=QEST-A\0")
                .map(|(_, w)| w),
            Some(1)
        );
        assert_eq!(
            weights
                .place("jobs-work.slice", b"PI_QUEST=QEST-B\0")
                .map(|(_, w)| w),
            Some(10_000)
        );
    }

    #[test]
    fn a_file_it_cannot_read_keeps_the_weights_it_had() {
        // A half-written file would otherwise put every quest's work back
        // in the shared slice for a look.
        let mut weights = Weights::new(PathBuf::new());
        weights.take(FILE);
        weights.take("{\"QEST-20261024-ABC1");
        assert!(
            weights
                .place("jobs-work.slice", b"PI_QUEST=QEST-20261024-ABC123\0")
                .is_some()
        );
    }

    #[test]
    fn a_slice_is_weighed_once_and_again_when_its_weight_changes() {
        let mut weights = Weights::new(PathBuf::new());
        let slices = vec![("jobs-work-qesta.slice".to_string(), 200)];
        assert_eq!(weights.unweighed(&slices), slices);
        weights.weighed("jobs-work-qesta.slice", 200);
        assert_eq!(
            weights.unweighed(&slices),
            [] as [(std::string::String, u64); 0]
        );
        let raised = vec![("jobs-work-qesta.slice".to_string(), 400)];
        assert_eq!(weights.unweighed(&raised), raised);
    }

    /// Writes `text` at `path`, dated `ahead` seconds past now, so it
    /// reads as changed whatever the clock's grain.
    fn write(path: &std::path::Path, text: &str, ahead: u64) {
        std::fs::write(path, text).unwrap();
        let dated = SystemTime::now() + std::time::Duration::from_secs(ahead);
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(dated).unwrap();
    }

    #[test]
    fn a_look_that_found_nothing_left_finds_nothing_until_a_weight_or_the_file_changes() {
        let dir = crate::tests::own_dir("jobs-sorter-quests-look");
        let path = dir.0.join("quests.json");
        write(&path, FILE, 0);
        let mut weights = Weights::new(path.clone());
        let bases = ["jobs-work.slice".to_owned()];
        assert_eq!(weights.look(&bases), Some(Look::default()));
        assert_eq!(weights.look(&bases), None);
        // A slice weighed as work was placed in it is looked at once.
        let (slice, weight) = weights
            .place("jobs-work.slice", b"PI_QUEST=QEST-20261023-R82FBP\0")
            .unwrap();
        weights.weighed(&slice, weight);
        assert_eq!(weights.look(&bases), Some(Look::default()));
        assert_eq!(weights.look(&bases), None);
        weights.weighed(&slice, weight);
        assert_eq!(weights.look(&bases), None);
        // Its quest's weight changed in the file: it is found at every
        // look until it is weighed, as when a weigh fails.
        write(&path, &FILE.replace("200", "300"), 5);
        let changed = Look {
            moves: Vec::new(),
            unweighed: vec![(slice.clone(), 300)],
        };
        assert_eq!(weights.look(&bases), Some(changed.clone()));
        assert_eq!(weights.look(&bases), Some(changed));
        weights.weighed(&slice, 300);
        assert_eq!(weights.look(&bases), Some(Look::default()));
        assert_eq!(weights.look(&bases), None);
    }

    #[test]
    fn a_look_says_a_quest_that_moved_tier_once_a_tiers_file_changes() {
        let dir = crate::tests::own_dir("jobs-sorter-quests-look-tiers");
        let (quests, heads, parents) = (
            dir.0.join("quests.json"),
            dir.0.join("tiers.json"),
            dir.0.join("parents.json"),
        );
        write(&quests, FILE, 0);
        write(&heads, r#"{"QEST-20261024-ABC123": "builds"}"#, 0);
        write(&parents, "{}", 0);
        let mut weights = Weights::new(quests);
        weights.rank_by(Tiers::new(heads.clone(), parents.clone()));
        let bases = ["jobs-work.slice".to_owned()];
        assert_eq!(weights.look(&bases), Some(Look::default()));
        assert_eq!(weights.look(&bases), None);
        write(&heads, r#"{"QEST-20261024-ABC123": "reviews"}"#, 5);
        let moved = |quest: &str, before: &str, now: &str| Look {
            moves: vec![(quest.to_owned(), before.to_owned(), now.to_owned())],
            unweighed: Vec::new(),
        };
        assert_eq!(
            weights.look(&bases),
            Some(moved("QEST-20261024-ABC123", "builds", "reviews"))
        );
        assert_eq!(weights.look(&bases), None);
        write(
            &parents,
            r#"{"QEST-20261023-R82FBP": "QEST-20261024-ABC123"}"#,
            5,
        );
        assert_eq!(
            weights.look(&bases),
            Some(moved("QEST-20261023-R82FBP", "unranked", "reviews"))
        );
        assert_eq!(weights.look(&bases), None);
    }
}
