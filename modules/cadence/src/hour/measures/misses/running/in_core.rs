//! A core change that reaches the harness, which is a folder of core's. A
//! switch brings none of that folder to a session: pi-packages installs
//! the harness from its own mirror, at its own pace, and a pi host keeps
//! the program it started with. So what such a change did under the
//! folder runs once the harness installed carries its merge, as a change
//! to the harness's own repository did before the folder was core's, and
//! only the rest of it runs by the last switch. Told by the switch alone,
//! a fix to the harness would read as fixed on a machine whose install
//! still lacks it.

use crate::axes::landings::IN_CORE;

/// The files a core merge changed, one a line, apart: the harness's, each
/// named from its folder's top, as the program's own imports name them,
/// and the rest.
pub(super) fn apart(files: &str) -> (String, String) {
    let mut harness = Vec::new();
    let mut rest = Vec::new();
    for file in files.lines() {
        match file
            .strip_prefix(IN_CORE)
            .and_then(|below| below.strip_prefix('/'))
        {
            Some(below) => harness.push(below),
            None => rest.push(file),
        }
    }
    (harness.join("\n"), rest.join("\n"))
}

/// Why a core change doesn't run here yet, if it doesn't, from the `files`
/// its merge changed, `None` where git couldn't say: what it changed
/// outside the harness as `switched` judges it, by the last switch, and
/// what it changed inside as `installed` judges it, by the harness
/// installed. A change wholly inside the harness waits on no switch, and
/// the switch speaks first for one that is both, since a session can't
/// run a fix whose other half isn't on the machine.
pub(super) fn judged(
    files: Option<&str>,
    switched: impl FnOnce(Option<String>) -> Option<&'static str>,
    installed: impl FnOnce(String) -> Option<&'static str>,
) -> Option<&'static str> {
    let Some(files) = files else {
        return switched(None);
    };
    let (harness, rest) = apart(files);
    if harness.is_empty() {
        return switched(Some(rest));
    }
    let by_switch = if rest.is_empty() {
        None
    } else {
        switched(Some(rest))
    };
    by_switch.or_else(|| installed(harness))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_core_changes_harness_files_are_named_from_the_folders_top() {
        let files = "harness/scripts/pi-host.mjs\nmodules/pi/host.nix\nharnesses/x.nix\nharness";
        assert_eq!(
            apart(files),
            (
                "scripts/pi-host.mjs".to_owned(),
                "modules/pi/host.nix\nharnesses/x.nix\nharness".to_owned()
            ),
            "a harness file kept the folder's name, or a file beside the folder was taken for \
             one inside it"
        );
        assert_eq!(
            apart(""),
            (String::new(), String::new()),
            "a merge that changed nothing changed something"
        );
    }

    #[test]
    fn a_change_inside_the_harness_runs_by_the_install_and_never_by_the_switch() {
        let unasked =
            |_: Option<String>| -> Option<&'static str> { panic!("the switch was asked") };
        assert_eq!(
            judged(
                Some("harness/extensions/quest/index.ts"),
                unasked,
                |inside| (inside == "extensions/quest/index.ts")
                    .then_some("the harness installed doesn't carry it"),
            ),
            Some("the harness installed doesn't carry it"),
            "a fix to the harness alone, on a machine whose install lacks it, read as running"
        );
        assert_eq!(
            judged(Some("harness/docs/host.md"), unasked, |_| None),
            None,
            "a harness change the install carries waited on something else"
        );
    }

    #[test]
    fn a_change_outside_the_harness_runs_by_the_switch_alone() {
        let unasked = |_: String| -> Option<&'static str> { panic!("the install was asked") };
        assert_eq!(
            judged(
                Some("modules/cadence/src/main.rs"),
                |rest| (rest.as_deref() == Some("modules/cadence/src/main.rs"))
                    .then_some("the last switch doesn't carry it"),
                unasked,
            ),
            Some("the last switch doesn't carry it"),
            "a core change outside the harness wasn't judged by the switch on its own files"
        );
        assert_eq!(
            judged(None, |rest| rest.is_none().then_some("unread"), unasked),
            Some("unread"),
            "a merge whose files git couldn't say wasn't left to the switch to say so"
        );
    }

    #[test]
    fn a_change_to_both_waits_on_the_switch_and_then_on_the_install() {
        let both = "modules/pi/home.nix\nharness/lib/core/x.ts";
        assert_eq!(
            judged(Some(both), |_| Some("switch"), |_| Some("install")),
            Some("switch"),
            "the install spoke before the switch"
        );
        assert_eq!(
            judged(
                Some(both),
                |rest| (rest.as_deref() != Some("modules/pi/home.nix")).then_some("misread"),
                |inside| (inside == "lib/core/x.ts").then_some("install"),
            ),
            Some("install"),
            "a change the switch carries ran though the harness installed lacks its other half"
        );
        assert_eq!(
            judged(Some(both), |_| None, |_| None),
            None,
            "a change carried both ways was held"
        );
    }
}
