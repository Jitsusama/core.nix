//! The clearings of strangers' scratches, each in its turn.

use super::elsewhere::{a_strangers_run_begins, declares_strangers_first};
use super::*;

// A node that looked at the scratches a stopped node left began
// what clears each at once: on a machine where 28 stood, 28 runs
// through the launcher and the fence together. One is cleared at a
// time. What clears one here holds a folder for as long as it
// goes, the first waiting a moment for another to come; one that
// comes while it is held says so.
#[tokio::test]
async fn scratches_the_nodes_own_hand_is_refused_are_cleared_one_at_a_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let at = |name: &str| dir.path().join(name).display().to_string();
    let (held, first, came, ended) = (at("held"), at("first"), at("came"), at("ended"));
    let turns = format!(
        "case \"$(pwd -P)\" in */stranger.[78]) if mkdir '{held}' 2>/dev/null; then n=0; \
         while [ ! -e '{first}' ] && [ ! -e '{came}' ] && [ $n -lt 20 ]; do sleep 0.1; \
         n=$((n+1)); done; : > '{first}'; rmdir '{held}'; else : > '{came}'; fi; \
         echo ended >> '{ended}'; exit 7;; esac"
    );
    declares_strangers_first(&link, &turns);
    let left = ["stranger.7", "stranger.8"].map(|name| dir.path().join("scratch").join(name));
    for left in &left {
        shut(&left.join("tmp").join("kept"));
    }
    a_strangers_run_begins(&link).await;
    let both = || fs::read_to_string(&ended).is_ok_and(|ended| ended.lines().count() == 2);
    let both = comes(both).await;
    for left in &left {
        opened(&left.join("tmp").join("kept"));
    }
    assert!(both, "what clears each ended: {:?}", crate::lines::said());
    assert!(
        !Path::new(&came).exists(),
        "none began while another went: {:?}",
        crate::lines::said()
    );
}
