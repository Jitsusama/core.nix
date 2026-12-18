//! Whether a hold's scope is one its service manager delegated to its
//! holder, which only the manager says.
//!
//! A holder may make a control group below its scope only where the
//! manager delegated the scope: below any other, the manager takes
//! back what it finds at its next look. The system's manager marks a
//! group it delegated (`user.delegate`), and the manager of an account,
//! which is the one that makes a hold's scope, marks none, so the
//! holder asks it, over D-Bus with `busctl`, as it asks the person's
//! environment ([`ServiceManager`](super::super::environment)).

use std::process::Command;

use serde::Deserialize;

/// How long the manager has to answer, as `busctl` is told it.
const ANSWERS_WITHIN: &str = "--timeout=2";

/// The name of the scope a service manager runs the hold `id` in.
pub(super) fn named(id: &str) -> String {
    format!("mycelium-pi-{id}.scope")
}

/// The words that ask the account's manager, through `busctl`, whether
/// it delegated the scope of the hold `id`. The scope's object is named
/// as D-Bus names a unit's: each character of the unit's name that is
/// no letter or digit as `_` and its two hexadecimal digits.
pub(super) fn asks(id: &str) -> Vec<String> {
    let unit: String = (named(id).bytes())
        .map(|byte| match byte {
            byte if byte.is_ascii_alphanumeric() => char::from(byte).to_string(),
            byte => format!("_{byte:02x}"),
        })
        .collect();
    let object = format!("/org/freedesktop/systemd1/unit/{unit}");
    let asked = [
        "--user",
        ANSWERS_WITHIN,
        "--json=short",
        "get-property",
        "org.freedesktop.systemd1",
        object.as_str(),
        "org.freedesktop.systemd1.Scope",
        "Delegate",
    ];
    asked.map(str::to_owned).to_vec()
}

/// Whether `answer` is the manager's yes, as `busctl --json=short` says
/// a property that is one: `{"type":"b","data":true}`.
pub(super) fn says(answer: &[u8]) -> bool {
    #[derive(Deserialize)]
    struct Property {
        data: bool,
    }
    serde_json::from_slice::<Property>(answer).is_ok_and(|property| property.data)
}

/// Whether the account's manager says it delegated the scope of the
/// hold `id`. A manager that doesn't answer, or says anything else, is
/// read as a no: the holder then freezes nothing, and its program parks
/// by quitting.
pub(super) fn by_its_manager(id: &str) -> bool {
    let answer = Command::new("busctl").args(asks(id)).output();
    answer.is_ok_and(|answer| answer.status.success() && says(&answer.stdout))
}
