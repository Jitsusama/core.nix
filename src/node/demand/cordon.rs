//! The cordon file `--cordon` names: the one machine a packer would
//! empty, which new work goes to only where no other machine takes it.
//! It is the packer's own file and never the person's taints file
//! (`taints.rs`), which it doesn't read, write or change.

use std::path::PathBuf;

use crate::facts;

/// How long ago a cordon file may say it was written and still stand.
pub const STANDS_FOR: jiff::SignedDuration = jiff::SignedDuration::from_mins(5);

/// How far past now a cordon file may say it was written and still
/// stand.
pub const AHEAD_BY_MOST: jiff::SignedDuration = jiff::SignedDuration::from_secs(30);

/// The machine the cordon file names now, if it names one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cordoned(Option<String>);

impl Cordoned {
    /// Stands in till the reader is written: gives `machine` nothing.
    pub fn give(&self, machine: &mut facts::Machine) {
        let _ = (&self.0, machine);
    }
}

/// The file `--cordon` names, if any.
pub(super) struct Cordon {
    file: Option<PathBuf>,
}

impl Cordon {
    /// What is held of `file`, before any read of it.
    pub(super) fn at(file: Option<PathBuf>) -> Self {
        Self { file }
    }

    /// Stands in till the reader is written: names no machine.
    pub(super) fn read(&self, now: jiff::Timestamp) -> Cordoned {
        self.read_as(now, rustix::process::getuid().as_raw())
    }

    /// Stands in till the reader is written: names no machine.
    fn read_as(&self, now: jiff::Timestamp, me: u32) -> Cordoned {
        let _ = (&self.file, now, me);
        Cordoned::default()
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::Path;

    use serde_json::json;

    use super::super::{Demand, Given, said_nothing, taint, taints_said};
    use super::*;
    use crate::declared::{Effect, Taint};
    use crate::placement::CORDONED;

    /// The moment the tests take as now, so none hangs on the clock.
    fn pinned_now() -> jiff::Timestamp {
        jiff::Timestamp::from_second(1_800_000_000).expect("a time")
    }

    fn heard(name: &str) -> facts::Machine {
        facts::Machine {
            state: facts::Readiness::Ready,
            ..facts::measure(name, &facts::Sources::nowhere())
        }
    }

    /// `name`, heard saying something of itself, if only that it
    /// declares nothing in particular.
    fn declaring(name: &str) -> facts::Machine {
        facts::Machine {
            declared: Some(said_nothing()),
            ..heard(name)
        }
    }

    /// Writes `said` to `file` whole, with no write bit but its
    /// owner's.
    fn holding(file: &Path, said: &str) {
        std::fs::write(file, said).expect("written");
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).expect("set");
    }

    /// Writes `file` whole as a packer does, saying it was written `at`
    /// and naming `machines`, with no write bit but its owner's.
    fn written(file: &Path, at: jiff::Timestamp, machines: &[&str]) {
        let said = json!({"v": 1, "at": at.to_string(), "cordoned": machines});
        holding(file, &said.to_string());
    }

    /// The taints `machine` carries by the cordon's key.
    fn cordons(machine: &facts::Machine) -> Vec<Taint> {
        let taints = machine.declared.iter().flat_map(|said| said.taints.iter());
        taints
            .filter(|taint| taint.key == CORDONED)
            .cloned()
            .collect()
    }

    /// Whether `cordon`, read at `now`, gives a machine named `name`
    /// that says something of itself its taint.
    fn cordoned(cordon: &Cordon, now: jiff::Timestamp, name: &str) -> bool {
        let mut machine = declaring(name);
        cordon.read(now).give(&mut machine);
        !cordons(&machine).is_empty()
    }

    /// Each line said on this thread of a cordon file.
    fn said_of_it() -> Vec<String> {
        let said = crate::lines::said().into_iter();
        said.filter(|line| line.contains("the cordon file"))
            .collect()
    }

    /// How many lines said on this thread of a cordon file hold `words`.
    fn said_times(words: &str) -> usize {
        let said = said_of_it();
        said.iter().filter(|line| line.contains(words)).count()
    }

    // KP0L6A's first bound (2026-12-06): what a cordon gives only prefers
    // not, so work that only its machine fits still goes there.
    #[test]
    fn a_cordon_gives_its_one_machine_a_taint_that_only_prefers_not() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));

        // By hand: given as `never`, or given again at each read, this
        // leg fails.
        let (mut osprey, mut wren) = (declaring("osprey"), declaring("wren"));
        for _ in 0..2 {
            cordon.read(now).give(&mut osprey);
            cordon.read(now).give(&mut wren);
        }
        let effects: Vec<_> = cordons(&osprey)
            .into_iter()
            .map(|taint| (taint.effect, taint.why))
            .collect();
        assert_eq!(
            effects,
            [(Effect::PreferNot, "the cordon file names it".to_owned())],
            "the machine named would rather not, said once however often it is read"
        );
        assert!(
            cordons(&wren).is_empty(),
            "one not named is left as it said"
        );

        // By hand: with the machine it names unsaid, this leg fails.
        let said = said_of_it();
        assert!(
            matches!(&said[..], [one] if one.contains("cordon.json names osprey, so new work \
                goes there only where no other machine takes it")),
            "which machine it cordons is said once, read as often: {said:?}"
        );

        // By hand: with the cordon's taint put over a machine's own by
        // that key, this leg fails.
        let refuses = Taint {
            key: CORDONED.to_owned(),
            effect: Effect::Never,
            why: "it says so itself".to_owned(),
        };
        let mut own = declaring("osprey");
        let declared = own.declared.as_mut().expect("declared");
        declared.taints.push(refuses.clone());
        cordon.read(now).give(&mut own);
        assert_eq!(
            cordons(&own),
            [refuses],
            "a machine that says the key of itself keeps its own word of it"
        );

        // By hand: with a file naming none read as a refusal, or its
        // lifting unsaid, this leg fails.
        written(&file, now, &[]);
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a file naming none lifts it"
        );
        let said = said_of_it();
        assert!(
            matches!(&said[..], [_, lifted] if lifted.contains("names no machine now")
                && !lifted.contains("so it cordons no machine")),
            "which is said once, and is no refusal: {said:?}"
        );
        let none = Cordon::at(None);
        assert!(
            !cordoned(&none, now, "osprey") && said_of_it().len() == 2,
            "a node given no file cordons none and says nothing of one"
        );
    }

    // KP0L6A's third bound: a file naming more than one machine gives
    // nothing, so a packer gone wrong can't turn work from a realm.
    #[test]
    fn a_cordon_naming_two_machines_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "one machine named is cordoned"
        );

        // By hand: with the first of two taken, or all of them, this
        // leg fails.
        written(&file, now, &["osprey", "wren"]);
        for _ in 0..3 {
            assert!(
                !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "wren"),
                "two named, neither is cordoned"
            );
        }
        let said = said_of_it();
        let refused: Vec<_> = said
            .iter()
            .filter(|line| line.contains("so it cordons no machine"))
            .collect();
        assert!(
            matches!(&refused[..], [one] if one.contains("names 2 machines")
                && one.contains("cordon.json")
                && !one.contains("osprey")
                && !one.contains("wren")),
            "said once, read as often, with which file and why and no word of the \
             file's own: {said:?}"
        );

        // By hand: with a refusal held past the read that ends it,
        // this leg fails.
        written(&file, now, &["wren"]);
        assert!(
            cordoned(&cordon, now, "wren") && cordoned(&cordon, now, "wren"),
            "one named again is cordoned"
        );
        assert_eq!(
            said_times("is read again and names wren"),
            1,
            "and that it is read again is said once: {:?}",
            said_of_it()
        );
    }

    // KP0L6A's fourth bound: the file carries the moment it was written
    // and gives nothing once that is far from now, so a packer that
    // stopped leaves no machine cordoned behind it.
    #[test]
    fn a_cordon_past_its_time_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        let later = now + STANDS_FOR;
        assert!(cordoned(&cordon, later, "osprey"), "it stands to the bound");

        // By hand: with a file of any age taken, this leg fails.
        let past = later + jiff::SignedDuration::from_secs(1);
        for _ in 0..3 {
            assert!(
                !cordoned(&cordon, past, "osprey"),
                "past it, none is cordoned"
            );
        }
        assert_eq!(
            said_times("says it was written more than five minutes ago"),
            1,
            "said once, read as often, with how old is too old: {:?}",
            said_of_it()
        );

        // By hand: with a file from as far ahead of now as behind it
        // taken, this leg fails.
        let behind = now - AHEAD_BY_MOST;
        assert!(
            cordoned(&cordon, behind, "osprey"),
            "one written a little past the node's clock stands, as a clock set back \
             between the two leaves it"
        );
        let far_behind = behind - jiff::SignedDuration::from_secs(1);
        assert!(
            !cordoned(&cordon, far_behind, "osprey") && !cordoned(&cordon, far_behind, "osprey"),
            "one written further past the node's clock gives nothing either"
        );
        assert_eq!(
            said_times("says it was written more than 30 seconds past now"),
            1,
            "said once, for its own reason: {:?}",
            said_of_it()
        );
    }

    // Refused as the taints file is, since a file others may write would
    // let them say where new work goes last.
    #[test]
    fn a_cordon_file_others_may_write_or_own_gives_nothing_and_says_so_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file.clone()));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "kept to its owner, it cordons"
        );

        // By hand: with a file read whatever its mode, this leg fails.
        for mode in [0o664, 0o646, 0o664] {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).expect("set");
            assert!(
                !cordoned(&cordon, now, "osprey"),
                "a file of mode {mode:o} is refused, so none is cordoned"
            );
        }
        assert_eq!(
            said_times("its group or anyone may write it, so it cordons no machine"),
            1,
            "said once, read as often: {:?}",
            said_of_it()
        );

        // By hand: with a file read whoever owns it, this leg fails.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).expect("set");
        let another = rustix::process::getuid().as_raw() + 1;
        let mut osprey = declaring("osprey");
        for _ in 0..2 {
            cordon.read_as(now, another).give(&mut osprey);
        }
        // Root's own file is taken by any user, so this says nothing
        // where the tests run as root.
        let roots = rustix::process::getuid().is_root();
        assert!(
            roots || (cordons(&osprey).is_empty() && said_times("another user owns it") == 1),
            "a file another user owns is refused, said once: {:?}",
            said_of_it()
        );

        // By hand: with what was last read held once the file is gone,
        // this leg fails.
        std::fs::remove_file(&file).expect("removed");
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a file gone cordons none"
        );
        assert_eq!(
            said_times("isn't there, so it cordons no machine"),
            1,
            "and that it is gone is said once: {:?}",
            said_of_it()
        );
    }

    // DU4LUY's council on the first shape (2026-12-06): nothing held
    // that a file of another shape, size or kind gives nothing, nor
    // that the journal says why in the node's words alone, whatever
    // the file holds.
    #[test]
    fn a_cordon_file_of_another_shape_size_or_kind_gives_nothing_in_the_nodes_own_words() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        let at = now.to_string();
        let cordon = Cordon::at(Some(file.clone()));

        // By hand: with a field the node doesn't know refused, this
        // leg fails.
        let more = json!({"v": 1, "at": at, "cordoned": ["osprey"], "by": "a packer"});
        holding(&file, &more.to_string());
        assert!(
            cordoned(&cordon, now, "osprey"),
            "a file saying more than the node reads still cordons"
        );

        // By hand: with any `v` read as 1, this leg fails.
        let newer = json!({"v": 2, "at": at, "cordoned": ["osprey"]});
        holding(&file, &newer.to_string());
        assert!(
            !cordoned(&cordon, now, "osprey") && !cordoned(&cordon, now, "osprey"),
            "a file of another `v` gives nothing"
        );
        assert_eq!(
            said_times("is of a shape this node doesn't read, v 2"),
            1,
            "said once: {:?}",
            said_of_it()
        );

        // By hand: with the reader's own error said, this leg fails.
        for said in [
            json!({"v": 1, "at": at, "cordoned": "hunter2"}).to_string(),
            json!({"v": 1, "at": "hunter2", "cordoned": ["osprey"]}).to_string(),
            json!({"v": "hunter2"}).to_string(),
            "{\"v\": 1, \"at\"".to_owned(),
        ] {
            holding(&file, &said);
            assert!(
                !cordoned(&cordon, now, "osprey"),
                "one that doesn't read as a cordon gives nothing: {said}"
            );
        }
        assert!(
            said_times("doesn't read as a cordon") >= 1 && said_times("hunter2") == 0,
            "and why is said in the node's own words, with none of the file's: {:?}",
            said_of_it()
        );

        // By hand: with a file of any length read, this leg fails.
        let fits = json!({"v": 1, "at": at, "cordoned": ["osprey"]}).to_string();
        let padded = |bytes: usize| format!("{fits}{}", " ".repeat(bytes - fits.len()));
        holding(&file, &padded(4096));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "a file of 4096 bytes is read"
        );
        holding(&file, &padded(4097));
        assert!(
            !cordoned(&cordon, now, "osprey") && said_times("it holds more than 4096 bytes") == 1,
            "one a byte longer is refused unread: {:?}",
            said_of_it()
        );

        // By hand: with whatever stands at the path read, this leg
        // fails.
        std::fs::remove_file(&file).expect("removed");
        std::fs::create_dir(&file).expect("a folder in its place");
        assert!(
            !cordoned(&cordon, now, "osprey") && said_times("it isn't a plain file") == 1,
            "what is no plain file is refused: {:?}",
            said_of_it()
        );
    }

    // The taints file holds a machine that said nothing of itself out of
    // reach, since a taint needs a word to ride on. A cordon mustn't:
    // KP0L6A ruled it passes such a machine over. By hand: given
    // through [`taint`], as the taints file's are, the second half
    // fails.
    #[test]
    fn a_cordon_passes_over_a_machine_that_said_nothing_of_itself() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let file = dir.path().join("cordon.json");
        let now = pinned_now();
        written(&file, now, &["osprey"]);
        let cordon = Cordon::at(Some(file));
        assert!(
            cordoned(&cordon, now, "osprey"),
            "saying something of itself, osprey is cordoned"
        );

        let mut silent = heard("osprey");
        cordon.read(now).give(&mut silent);
        assert!(
            silent.declared.is_none(),
            "it is given no word it didn't say"
        );
        assert_eq!(
            silent.state,
            facts::Readiness::Ready,
            "and it stays in reach, taking work as before"
        );
    }

    // The person's taints file is theirs alone. By hand: with what the
    // cordon names joined to what [`Demand::tainted`] gives, or with
    // the cordon refusing as a line of that file does, this fails.
    #[test]
    fn the_taints_file_and_its_taints_stand_untouched_beside_a_cordon() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (taints, cordon) = (
            dir.path().join("vias-taints"),
            dir.path().join("cordon.json"),
        );
        let lines = "osprey unshown not yet shown\nwren unshown\n";
        holding(&taints, lines);
        let now = pinned_now();
        written(&cordon, now, &["osprey"]);
        let given = Given {
            taints: Some(taints.clone()),
            cordon: Some(cordon),
            ..Given::default()
        };
        let demand = Demand::of(given, "work");

        let mut osprey = declaring("osprey");
        let mut silent = heard("wren");
        for _ in 0..2 {
            let tainted = demand.tainted();
            assert_eq!(
                tainted,
                taints_said(lines),
                "what the taints file gives is its own lines' and nothing more"
            );
            taint(&mut osprey, &tainted);
            taint(&mut silent, &tainted);
            demand.cordoned(now).give(&mut osprey);
            demand.cordoned(now).give(&mut silent);
        }
        let carried: Vec<_> = osprey
            .declared
            .iter()
            .flat_map(|said| said.taints.iter())
            .map(|taint| (taint.key.as_str(), taint.effect))
            .collect();
        assert_eq!(
            carried,
            [("unshown", Effect::Never), (CORDONED, Effect::PreferNot)],
            "the file's taint refuses as ever, and the cordon's beside it only prefers not"
        );
        assert_eq!(
            silent.state,
            facts::Readiness::Unreachable,
            "a silent machine the taints file names is held out of reach as ever"
        );
        assert_eq!(
            std::fs::read_to_string(&taints).expect("read"),
            lines,
            "and the file itself is as the person wrote it"
        );
    }
}
