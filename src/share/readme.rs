//! A quest's README, merged when only its sessions and trees differ.
//!
//! Every machine holding a quest writes the sessions it runs and the trees
//! it cut into the README's front matter, so two machines writing at once
//! differ there and nowhere else. Two such copies merge entry by entry:
//! each entry names the machine it belongs to (`hostId` in a session's
//! `process`, `host` on a tree), and that machine's copy decides it, so a
//! session detached or a tree released there stays gone. An entry of a
//! third machine, or of none, is kept from either copy, this end's first.
//! `updated` takes the later day. Any other difference, in the body or the
//! rest of the front matter, is not merged, and the copies are kept apart
//! as before.

/// The README both ends' entries make, from this end's copy `ours` and
/// the other end's `theirs`, where this end is machine `here` and the
/// other `there`; `None` where they differ in more than entries.
#[must_use]
pub fn merged(_ours: &str, _theirs: &str, _here: &str, _there: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "# 🧭 A Quest\n\n## 📍 Summary\n\nWhat it is for.\n";

    fn session(id: &str, machine: &str, status: &str) -> String {
        format!(
            "  - id: {id}\n    cwd: /srv/work\n    status: {status}\n    process:\n      hostId: {machine}\n      pid: 7\n"
        )
    }

    fn tree(path: &str, machine: &str) -> String {
        format!("  - path: {path}\n    providerId: git-worktree\n    host: {machine}\n")
    }

    fn readme(updated: &str, sessions: &[String], trees: &[String], body: &str) -> String {
        let list = |key: &str, items: &[String]| {
            if items.is_empty() {
                format!("{key}: []\n")
            } else {
                format!("{key}:\n{}", items.concat())
            }
        };
        format!(
            "---\nid: QEST-20261119-A2VLJN\nstatus: active\nupdated: {updated}\n{}{}---\n{body}",
            list("sessions", sessions),
            list("trees", trees),
        )
    }

    #[test]
    fn each_machines_new_session_is_kept() {
        let ours = readme("2026-12-03", &[session("a", "kestrel", "active")], &[], BODY);
        let theirs = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        assert_eq!(
            merged(&ours, &theirs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[session("a", "kestrel", "active"), session("b", "skiff", "active")],
                &[],
                BODY
            )),
            "both sessions, this end's first"
        );
    }

    #[test]
    fn a_session_detached_on_its_machine_stays_detached() {
        // kestrel detached its session a; skiff's copy still lists it.
        let kestrels = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        let skiffs = readme(
            "2026-12-03",
            &[session("a", "kestrel", "active"), session("b", "skiff", "active")],
            &[],
            BODY,
        );
        let gone = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(gone.clone()),
            "kestrel merging keeps its detach"
        );
        assert_eq!(
            merged(&skiffs, &kestrels, "skiff", "kestrel"),
            Some(gone),
            "and skiff merging takes it"
        );
    }

    #[test]
    fn the_machine_a_session_runs_on_decides_its_entry() {
        let kestrels = readme("2026-12-03", &[session("b", "skiff", "active")], &[], BODY);
        let skiffs = readme("2026-12-03", &[session("b", "skiff", "ended")], &[], BODY);
        let ended = readme("2026-12-03", &[session("b", "skiff", "ended")], &[], BODY);
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(ended.clone()),
            "skiff's word on its own session stands on kestrel"
        );
        assert_eq!(
            merged(&skiffs, &kestrels, "skiff", "kestrel"),
            Some(ended),
            "and on skiff"
        );
    }

    #[test]
    fn a_third_machines_session_is_kept_from_either() {
        let ours = readme("2026-12-03", &[session("c", "tern", "active")], &[], BODY);
        let theirs = readme("2026-12-03", &[session("d", "osprey", "active")], &[], BODY);
        assert_eq!(
            merged(&ours, &theirs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[session("c", "tern", "active"), session("d", "osprey", "active")],
                &[],
                BODY
            )),
            "neither end decides another machine's, so both are kept"
        );
    }

    #[test]
    fn trees_join_by_machine_and_a_released_one_stays_released() {
        let kestrels = readme(
            "2026-12-03",
            &[],
            &[tree("/srv/one", "kestrel"), tree("/srv/two", "skiff")],
            BODY,
        );
        // skiff released two and cut three; it still lists kestrel's one.
        let skiffs = readme(
            "2026-12-03",
            &[],
            &[tree("/srv/one", "kestrel"), tree("/srv/three", "skiff")],
            BODY,
        );
        assert_eq!(
            merged(&kestrels, &skiffs, "kestrel", "skiff"),
            Some(readme(
                "2026-12-03",
                &[],
                &[tree("/srv/one", "kestrel"), tree("/srv/three", "skiff")],
                BODY
            )),
            "skiff's release and its new tree both stand"
        );
    }

    #[test]
    fn updated_takes_the_later_day() {
        let ours = readme("2026-12-02", &[session("a", "kestrel", "active")], &[], BODY);
        let theirs = readme("2026-12-03", &[], &[], BODY);
        assert_eq!(
            merged(&ours, &theirs, "kestrel", "skiff"),
            Some(readme("2026-12-03", &[session("a", "kestrel", "active")], &[], BODY)),
            "the later day, and an empty list on the other end takes nothing of this end's"
        );
    }

    /// That `ours` merges with a copy differing only in a session, so a
    /// `None` after it is the difference's and not the merge's.
    fn merges_without_the_difference(ours: &str) {
        let theirs = ours.replace("sessions: []", &format!("sessions:\n{}", session("b", "skiff", "active")));
        assert!(
            merged(ours, &theirs, "kestrel", "skiff").is_some(),
            "a copy differing only in a session merges"
        );
    }

    #[test]
    fn a_different_body_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = readme("2026-12-03", &[], &[], "# 🧭 A Quest\n\nChanged.\n");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }

    #[test]
    fn other_front_matter_differing_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = ours.replace("status: active", "status: paused");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }

    #[test]
    fn a_readme_without_front_matter_is_not_merged() {
        merges_without_the_difference(&readme("2026-12-03", &[], &[], BODY));
        assert_eq!(merged(BODY, "# Other\n", "kestrel", "skiff"), None);
    }

    #[test]
    fn a_list_written_inline_is_not_merged() {
        let ours = readme("2026-12-03", &[], &[], BODY);
        merges_without_the_difference(&ours);
        let theirs = ours.replace("sessions: []", "sessions: [{id: a}]");
        assert_eq!(merged(&ours, &theirs, "kestrel", "skiff"), None);
    }
}
