//! A pause plan for a test, naming stand-ins for the machine's systemd
//! and mycelium that write down what each was asked, so a case reads
//! what a stop or a look asked of the machine.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::shell_written;

/// A pause plan naming a fake systemctl and mycelium, each writing down
/// what it was asked in `asked`, and the plan's path. The mycelium
/// answers each act on starts with how they then stand, as its node
/// does, since only that says one was done; where `state` holds a file
/// named `refuses`, each fails what is asked of starts, and where it
/// holds one named `blocks`, each asked to list units puts a folder in
/// the way of every stop's record of what it pauses, so none is
/// written again, and where it holds one named `unlists`, each fails
/// to list units. Where `state` holds a file named `said`, as a case
/// that hands the command one for what it notes leaves there, the
/// mycelium keeps what it held when first asked, as
/// `said-as-first-asked`. Each also writes down when it ran in
/// `asked-at`, by the machine's count of the time since it started,
/// for a case that times what lies between two asks.
pub fn written(state: &Path) -> PathBuf {
    let asked = state.join("asked");
    let fake = |name: &str| {
        let path = state.join(name);
        shell_written::program(
            &path,
            &format!(
                "#!/bin/sh\nread up _ < /proc/uptime && echo \"{name} $up\" >> '{stamps}'\n\
                 echo \"{name} $*\" >> '{}'\n\
                 [ {name} = mycelium ] && [ -e '{said}' ] && [ ! -e '{said}-as-first-asked' ] \
                 && cp '{said}' '{said}-as-first-asked'\n\
                 [ -e '{}' ] && [ \"$2\" = list-units ] && for f in '{}'/stop-all-*.json; do \
                 [ -e \"$f\" ] && mkdir -p \"${{f%.json}}.new\"; done\n\
                 [ -e '{unlists}' ] && [ \"$2\" = list-units ] && exit 1\n\
                 [ -e '{}' ] && [ \"$1\" = starts ] && exit 1\n\
                 [ \"$1\" = sessions ] && echo '{{\"Ok\":{{\"Sessions\":[]}}}}'\n\
                 [ \"$1\" = starts ] && echo \"{{\\\"Ok\\\":{{\\\"Starts\\\":\
                 {{\\\"stopped\\\":$([ \"$2\" = stop ] && echo true || echo false)}}}}}}\"\n\
                 exit 0\n",
                asked.to_string_lossy(),
                state.join("blocks").to_string_lossy(),
                state.join("pineapple/paused").to_string_lossy(),
                state.join("refuses").to_string_lossy(),
                said = state.join("said").to_string_lossy(),
                stamps = state.join("asked-at").to_string_lossy(),
                unlists = state.join("unlists").to_string_lossy()
            ),
        );
        path
    };
    let plan = state.join("pause.json");
    fs::write(
        &plan,
        json!({
            "systemctl": fake("systemctl"),
            "mycelium": fake("mycelium"),
            "timers": ["cadence*.timer"],
        })
        .to_string(),
    )
    .expect("a plan");
    plan
}
