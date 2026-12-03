//! How a machine's going down or coming back reaches Joel, as a desktop
//! notice, and the orchestrator and its owner, as a finding, each once.
//! Machines told in the same tick are told together: at 19:08 on 29
//! November 28 cloud machines were unlinked at once, and Joel had 28
//! critical notices and the orchestrator 28 alarms, one for each.

use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use super::{Tell, Told};

/// What Joel is shown: its title, its body, how urgent it is, and the
/// notice it replaces, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub urgency: &'static str,
    pub replaces: Option<u32>,
}

/// Tells `tells`, each tick's at once: every machine gone down and not yet
/// shown Joel in one notice by `notify`, its id kept in each one's spell,
/// and in one finding by `send` to each of the orchestrator and the owners
/// `owner_of` names for `down:<machine>`, naming each machine they haven't
/// had. Machines back are told to each who had their going down, in one
/// finding, and each notice they were shown in is replaced by one saying
/// they're back and naming any it showed that are still down. A going down
/// not told to all is left untold in `told`, so the next tick tells the
/// rest.
///
/// # Errors
///
/// The last error sending one, once each is tried.
pub fn tell<E>(
    tells: &[Tell],
    told: &mut Told,
    orchestrator: &str,
    owner_of: impl Fn(&str) -> Option<String>,
    notify: impl Fn(&Notice) -> Option<u32>,
    send: impl Fn(&str, String) -> Result<(), E>,
) -> Result<(), E> {
    let mut failed = None;
    let downs: Vec<(&Tell, Vec<String>)> = tells
        .iter()
        .filter(|one| matches!(one, Tell::Down { .. }))
        .map(|one| {
            let mut to = vec![orchestrator.to_owned()];
            to.extend(
                owner_of(&format!("down:{}", one.machine()))
                    .filter(|owner| !owner.eq_ignore_ascii_case(orchestrator)),
            );
            told.machines.entry(one.machine().to_owned()).or_default();
            (one, to)
        })
        .collect();
    let unshown: Vec<&Tell> = downs
        .iter()
        .map(|(one, _)| *one)
        .filter(|one| told.machines[one.machine()].notice.is_none())
        .collect();
    if !unshown.is_empty() {
        let id = notify(&gone_notice(&unshown));
        for one in &unshown {
            told.machines
                .entry(one.machine().to_owned())
                .or_default()
                .notice = id;
        }
    }
    for address in in_turn(downs.iter().flat_map(|(_, to)| to)) {
        let due: Vec<&Tell> = downs
            .iter()
            .filter(|(one, to)| {
                to.contains(&address) && !told.machines[one.machine()].sent.contains(&address)
            })
            .map(|(one, _)| *one)
            .collect();
        if due.is_empty() {
            continue;
        }
        let noticed = due
            .iter()
            .all(|one| told.machines[one.machine()].notice.is_some());
        match send(&address, gone_finding(&due, noticed)) {
            Ok(()) => {
                for one in &due {
                    let spell = told.machines.entry(one.machine().to_owned()).or_default();
                    spell.sent.insert(address.clone());
                }
            }
            Err(err) => failed = Some(err),
        }
    }
    for (one, to) in &downs {
        let spell = told.machines.entry(one.machine().to_owned()).or_default();
        spell.told = spell.notice.is_some() && to.iter().all(|a| spell.sent.contains(a));
    }
    let backs: Vec<&Tell> = tells
        .iter()
        .filter(|one| matches!(one, Tell::Back { .. }))
        .collect();
    let mut by_notice: BTreeMap<u32, Vec<&Tell>> = BTreeMap::new();
    for one in &backs {
        if let Tell::Back {
            notice: Some(id), ..
        } = one
        {
            by_notice.entry(*id).or_default().push(one);
        }
    }
    for (id, back) in by_notice {
        // Those shown in the same notice and still down keep it, so it's
        // replaced by one that still names them.
        let still: Vec<String> = told
            .machines
            .iter()
            .filter(|(_, spell)| spell.notice == Some(id))
            .map(|(machine, _)| machine.clone())
            .collect();
        // No notice is numbered 0, so a 0, as the promise's stand-in for
        // notify gives, never takes the place of the id they're shown by.
        let shown = notify(&back_notice(&back, &still, id)).filter(|&new| new != 0);
        for machine in &still {
            told.machines.entry(machine.clone()).or_default().notice = shown.or(Some(id));
        }
    }
    // A coming back not sent is let go, as the machine is back.
    for address in in_turn(backs.iter().flat_map(|one| match one {
        Tell::Back { to, .. } => to.iter().collect(),
        Tell::Down { .. } => Vec::new(),
    })) {
        let due: Vec<&Tell> = backs
            .iter()
            .copied()
            .filter(|one| matches!(one, Tell::Back { to, .. } if to.contains(&address)))
            .collect();
        if let Err(err) = send(&address, back_finding(&due)) {
            failed = Some(err);
        }
    }
    failed.map_or(Ok(()), Err)
}

/// Each of `addresses` once, in the order first given, so the orchestrator
/// is told before an owner.
fn in_turn<'a>(addresses: impl IntoIterator<Item = &'a String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for address in addresses {
        if !seen.contains(address) {
            seen.push(address.clone());
        }
    }
    seen
}

/// Joel's notice of `gone`, each a going down: one machine's by its name,
/// as ever, and several in one, each by its name and minutes. Critical, as
/// going down stops its work, so it waits in For You until read; coming
/// back needs nothing of him, unless another it showed is still down.
pub(super) fn gone_notice(gone: &[&Tell]) -> Notice {
    let body = match gone {
        [one] => one.notice(),
        many => format!(
            "Links from here are down to {}. Whether each still runs isn't known, and their \
             work waits until each link is back.",
            listed(many)
        ),
    };
    Notice {
        title: titled(gone.iter().map(|one| one.machine())),
        body,
        urgency: "critical",
        replaces: None,
    }
}

/// What replaces notice `id` once `back` are back: still critical and
/// naming those of it `still` down, if any are.
pub(super) fn back_notice(back: &[&Tell], still: &[String], id: u32) -> Notice {
    let (title, body, urgency) = match (back, still) {
        ([one], []) => (one.machine().to_owned(), one.notice(), "normal"),
        (back, []) => (
            titled(back.iter().map(|one| one.machine())),
            format!("Back: {}. Their work carries on.", listed(back)),
            "normal",
        ),
        (back, still) => (
            titled(still.iter().map(String::as_str)),
            format!(
                "Back: {}. Links from here still down: {}, and their work waits until each is \
                 back.",
                listed(back),
                still.join(", ")
            ),
            "critical",
        ),
    };
    Notice {
        title,
        body,
        urgency,
        replaces: Some(id),
    }
}

/// A notice's title for `machines`: one by its name, several by how many
/// and each name. The notices daemon folds a new notice into an open one
/// of the same title, so a title shared by two groups would close the
/// first one's alarm while its machines are still down.
fn titled<'a>(machines: impl IntoIterator<Item = &'a str>) -> String {
    let machines: Vec<&str> = machines.into_iter().collect();
    match machines.as_slice() {
        [one] => (*one).to_owned(),
        many => format!("{} machines: {}", many.len(), many.join(", ")),
    }
}

/// Each of `tells` by its machine and its minutes, as a notice lists them.
fn listed(tells: &[&Tell]) -> String {
    tells
        .iter()
        .map(|one| match one {
            Tell::Down {
                machine,
                minutes,
                held,
                ..
            } => match held {
                Some(held) => format!("{machine} for {minutes} min ({})", held.said()),
                None => format!("{machine} for {minutes} min"),
            },
            Tell::Back {
                machine,
                minutes,
                at_least,
                ..
            } => {
                let least = if *at_least { "at least " } else { "" };
                format!("{machine} after {least}{minutes} min")
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The finding of `gone` going down, saying whether Joel was `noticed`:
/// one machine's as ever, several in one naming each with its realm.
fn gone_finding(gone: &[&Tell], noticed: bool) -> String {
    if let [one] = gone {
        return one.finding(noticed);
    }
    let each: Vec<String> = gone
        .iter()
        .filter_map(|one| match one {
            Tell::Down {
                machine,
                realm,
                minutes,
                held,
            } => Some(match held {
                Some(held) => format!(
                    "{machine} in the {realm} realm for {minutes} min, holding {} when last \
                     read ready",
                    held.said()
                ),
                None => format!("{machine} in the {realm} realm for {minutes} min"),
            }),
            Tell::Back { .. } => None,
        })
        .collect();
    let joel = if noticed {
        "Joel has one notice of them all."
    } else {
        "Joel's notice of them couldn't be shown."
    };
    format!(
        "Cadence alarm: this machine's links to {} machines have read unreachable, each after \
         reading ready within the hour before, with no battery and a session on it busy. \
         Whether each itself runs isn't known, as a node reads a machine stopped, lost or cut \
         off alike: {}. {joel}",
        gone.len(),
        each.join("; ")
    )
}

/// The finding of `back` reading ready again: one machine's as ever,
/// several in one naming each with its minutes down.
fn back_finding(back: &[&Tell]) -> String {
    match back {
        [one] => one.finding(true),
        many => format!(
            "{} machines read ready again, after time down: {}.",
            many.len(),
            listed(many)
        ),
    }
}

/// The notice's body as markup reads it, so nothing in it is taken for a
/// tag or a link.
pub(super) fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// What `notify-send` is given to show `notice`: printing the id it's
/// shown by, and replacing the notice it names. An id kept for hours
/// stays its notice's across a restart of the shell, since the notices
/// daemon keeps its next id with its store and replaces only a notice
/// still open, giving a new id otherwise; only a store it can't read,
/// which it sets aside, numbers from 1 again.
pub(super) fn notice_args(notice: &Notice) -> Vec<String> {
    let mut args: Vec<String> = ["-p", "-a", "Machines", "-u", notice.urgency]
        .map(str::to_owned)
        .into();
    if let Some(id) = notice.replaces {
        args.extend(["-r".to_owned(), id.to_string()]);
    }
    args.extend(["--".to_owned(), notice.title.clone(), escaped(&notice.body)]);
    args
}

/// Shows Joel `notice`, with its id when it was shown.
pub(super) fn notify(notice: &Notice) -> Option<u32> {
    let out = Command::new("notify-send")
        .args(notice_args(notice))
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    Some(
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .unwrap_or(0),
    )
}
