//! How a pi session stands, and what that lets Joel do with it, said once
//! for every place the launcher shows a session (Joel, 2026-10-28: "we
//! need to not have different versions of these sort of elements. they
//! need to be treated the same everywhere").

use serde_json::Value;

use crate::said::Said;

/// How a session can stand, in the one order every list of sessions
/// keeps: what only Joel can move first, then what's under way, then
/// what waits for work, then what he put down, then what gave its memory
/// back until it's wanted (the harness's park-workflow), and last one
/// with no presence at all. One idle is listening, never waiting, which
/// is only ever said of something waiting on Joel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Stands {
    Needs,
    Working,
    InLine,
    Listening,
    Paused,
    Parked,
    Off,
}

/// Every way a running session stands, in their order.
pub const RUNNING: [Stands; 6] = [
    Stands::Needs,
    Stands::Working,
    Stands::InLine,
    Stands::Listening,
    Stands::Paused,
    Stands::Parked,
];

impl Stands {
    /// Its id, as the launcher and the vocabulary name it.
    pub fn id(self) -> &'static str {
        match self {
            Self::Needs => "needs",
            Self::Working => "working",
            Self::InLine => "inLine",
            Self::Listening => "listening",
            Self::Paused => "paused",
            Self::Parked => "parked",
            Self::Off => "off",
        }
    }

    /// Whether it only waits, so an orchestration may fold it away.
    pub fn waits(self) -> bool {
        self >= Self::Listening
    }
}

/// How a session stands, from its presence, whether its want is Joel's
/// (`asks`) and whether it waits in the queue (`queued`). A want not his
/// reads as what it does; one parked stays parked, its want For You's,
/// since Wake is its only act.
pub fn state(presence: Option<&Value>, asks: bool, queued: bool) -> Stands {
    let Some(presence) = presence.filter(|presence| !presence.is_null()) else {
        return Stands::Off;
    };
    let said = presence.get("state").and_then(Value::as_str).unwrap_or("");
    if said == "parked" {
        Stands::Parked
    } else if asks {
        Stands::Needs
    } else if said == "paused" {
        Stands::Paused
    } else if queued {
        Stands::InLine
    } else if truthy(presence.get("busy")) || said == "busy" {
        Stands::Working
    } else {
        Stands::Listening
    }
}

/// Whether a value is set, as the harness's JavaScript reads one.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(set)) => *set,
        Some(Value::Number(number)) => number.as_f64().is_some_and(|n| n != 0.0),
        Some(Value::String(text)) => !text.is_empty(),
        Some(_) => true,
    }
}

/// The acts a running session offers, by their vocabulary's ids, in the
/// order every kind keeps (docs/design.md, the order of actions): what
/// leaves it as it is before what changes it, and what ends it last.
/// Every session on the mesh reads its steer inbox, so each can be talked
/// to, paused, resumed and stopped; one with no window offers no Go To,
/// and only one under way can be stopped. One parked has no process to
/// pause or stop and no window known to go to: it can be woken, or talked
/// to, which wakes it too. Only one here can be closed, last, since the
/// harness ends a session on a close Joel steers it from this machine and
/// drops one a node relays (harness #1023). Where the daemon was told of
/// the realm's map (`mapped`), each can be opened on it, live or parked,
/// after Talk: it leaves the session as it is, and with no map told there
/// is none to open, so none is offered (Joel, 2026-12-05: "go from it to
/// the web or a terminal (most likely a terminal) easily").
pub fn acts(stands: Stands, windowed: bool, here: bool, mapped: bool) -> Vec<&'static str> {
    let map = mapped.then_some("map");
    if stands == Stands::Parked {
        return ["wake", "talk"].into_iter().chain(map).collect();
    }
    let mut ids = Vec::with_capacity(6);
    if windowed {
        ids.push("switch");
    }
    ids.push("talk");
    ids.extend(map);
    ids.push(if stands == Stands::Paused {
        "resume"
    } else {
        "pause"
    });
    if matches!(stands, Stands::Working | Stands::InLine) {
        ids.push("stop");
    }
    if here {
        ids.push("close");
    }
    ids
}

/// `ids`, a session's acts, with the carry that brings its quest home
/// among them: after what leaves it as it is or holds it, since a carry
/// ends it there and starts it here, and before what ends its turn or
/// ends it for good, so last where nothing does. Only one on another
/// machine is offered it (row.rs's `carries_home`), told apart there, not
/// by one more flag here.
pub fn with_carry(mut ids: Vec<&'static str>) -> Vec<&'static str> {
    let at = ids
        .iter()
        .position(|id| matches!(*id, "stop" | "close"))
        .unwrap_or(ids.len());
    ids.insert(at, "carry");
    ids
}

/// The act Return does, one of `acts`: the one its state makes harmless
/// (VKCF3Z, 2026-11-06). Go To one at work or waiting on Joel, Talk to
/// one listening, Resume one paused and Wake one parked; one with no
/// window to go to is talked to. Stop and Close end it, so they are never
/// Return's.
pub fn returns(stands: Stands, windowed: bool) -> &'static str {
    match stands {
        Stands::Parked => "wake",
        Stands::Paused => "resume",
        Stands::Listening => "talk",
        _ if windowed => "switch",
        _ => "talk",
    }
}

/// The theme's role its glyph is drawn in: a program's, as a live one
/// is, and muted for one paused, parked or closed, which never looks live
/// (#2052; VKCF3Z, 2026-11-07). A live one with a tier 2 figure is nearing
/// a limit, in the warning's role, as a budget near its allowance is. One
/// waiting on Joel is in the alert's, "something that needs Joel", ahead
/// of a nearing limit, since how it stands is why he'd look at it now.
pub fn hue(stands: Stands, warns: bool) -> &'static str {
    match stands {
        Stands::Needs => "alert",
        Stands::Paused | Stands::Parked | Stands::Off => "muted",
        _ if warns => "warning",
        _ => "program",
    }
}

/// The hue its row would wear if it didn't wait on Joel, the program's or,
/// as its limit nears, the warning's: what For You keeps, since every row
/// there waits (row.rs `mark_hue`).
pub fn unwaited_hue(stands: Stands, warns: bool) -> &'static str {
    if stands == Stands::Needs {
        hue(Stands::Listening, warns)
    } else {
        hue(stands, warns)
    }
}

/// The mark its row wears: the agent's, or the shape an orchestrator's
/// network is drawn by (`shape`), and for one waiting on Joel his own,
/// the person with a clock that For You's to-dos wear, over either. The
/// word at a row's right is the first thing a narrow row cuts, so the
/// mark alone has to say it waits on him (Joel, 2026-11-20: "no clue how
/// to see from that view that a thing is waiting").
pub fn glyph(stands: Stands, shape: Option<&'static str>) -> &'static str {
    if stands == Stands::Needs {
        return "waitsOnJoel";
    }
    shape.unwrap_or("agent")
}

/// What Close's ask says stays, so ending a session never reads as losing
/// its work (VKCF3Z, 2026-11-06: "Close 8IDU4E? Its worktree and 1 to-do
/// stay."): its worktree, or its folder where it works outside one, and
/// its quest's to-dos, by their count.
pub fn leaves(in_tree: bool, needs: usize, said: &Said) -> String {
    let place = said.word(if in_tree { "tree" } else { "folder" });
    if needs == 0 {
        return said.fill("stays", &[("kept", place)]);
    }
    let count = needs.to_string();
    let items = said.fill(
        if needs == 1 { "toDo" } else { "toDos" },
        &[("count", &count)],
    );
    let kept = format!("{place} {} {items}", said.word("and"));
    said.fill("stay", &[("kept", &kept)])
}

/// Whether closing a session standing as `state` (its id) costs enough
/// to ask first: only while a turn is under way, at work, in line for
/// the machine or waiting on Joel mid-turn, since closing cuts what it
/// runs. One listening, paused or parked loses nothing, since :reopen
/// brings it back and its tree and to-dos stay, so Close does it at once
/// (Joel, 2026-11-13: "we should only require confirmation if it is
/// really a dangerous action or an action of significant consequence").
pub fn closing_costs(state: &str) -> bool {
    [Stands::Needs, Stands::Working, Stands::InLine]
        .iter()
        .any(|stands| stands.id() == state)
}

/// Where a session standing as `state` (its id) comes in the one order
/// every list keeps, served on its row so the launcher, picking one of
/// several (Ask's orchestrator), keeps the order Agents lists in rather
/// than a copy of its own; one not running comes after them all.
pub fn rank(state: &str) -> usize {
    RUNNING
        .iter()
        .position(|stands| stands.id() == state)
        .unwrap_or(RUNNING.len())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_session_stands_as_its_presence_says() {
        let cases = [
            (
                "one wanting Joel needs him",
                json!({"busy": true}),
                true,
                false,
                "needs",
            ),
            (
                "a want that isn't his reads as what it does",
                json!({"busy": true}),
                false,
                false,
                "working",
            ),
            (
                "one at work is working",
                json!({"busy": true}),
                false,
                false,
                "working",
            ),
            (
                "one waiting its turn is in line",
                json!({"busy": true}),
                false,
                true,
                "inLine",
            ),
            (
                "one idle is listening, never waiting",
                json!({"busy": false}),
                false,
                false,
                "listening",
            ),
            (
                "one the harness says is waiting is still only listening",
                json!({"busy": false, "state": "waiting"}),
                false,
                false,
                "listening",
            ),
            (
                "one paused is paused",
                json!({"state": "paused"}),
                false,
                true,
                "paused",
            ),
            (
                "one paused that wants Joel needs him",
                json!({"state": "paused"}),
                true,
                false,
                "needs",
            ),
            (
                "one parked is parked, never listening",
                json!({"state": "parked"}),
                false,
                false,
                "parked",
            ),
            (
                "one parked that wants Joel is still parked",
                json!({"state": "parked"}),
                true,
                false,
                "parked",
            ),
            ("none at all is off", Value::Null, false, false, "off"),
        ];
        for (what, presence, asks, queued, want) in cases {
            assert_eq!(state(Some(&presence), asks, queued).id(), want, "{what}");
        }
        assert_eq!(
            state(None, true, true),
            Stands::Off,
            "one with no presence is off"
        );
    }

    #[test]
    fn every_list_keeps_one_order_of_states() {
        let mut order = [
            Stands::Paused,
            Stands::Parked,
            Stands::Listening,
            Stands::Off,
            Stands::InLine,
            Stands::Needs,
            Stands::Working,
        ];
        order.sort();
        let said: Vec<_> = order.iter().map(|stands| stands.id()).collect();
        assert_eq!(
            said.join(" "),
            "needs working inLine listening paused parked off"
        );
        let ranked: Vec<_> = order.iter().map(|stands| rank(stands.id())).collect();
        assert_eq!(
            ranked,
            [0, 1, 2, 3, 4, 5, 6],
            "a served rank keeps the same order, one off last"
        );
        assert_eq!(rank("lost"), RUNNING.len(), "a state not known comes last");
    }

    #[test]
    fn a_sessions_acts_follow_how_it_stands() {
        let cases = [
            (Stands::Working, true, true, "switch talk pause stop close"),
            (Stands::Working, true, false, "switch talk pause stop"),
            (Stands::InLine, false, true, "talk pause stop close"),
            (Stands::Listening, true, true, "switch talk pause close"),
            (Stands::Needs, true, false, "switch talk pause"),
            (Stands::Paused, true, true, "switch talk resume close"),
            (Stands::Parked, false, true, "wake talk"),
        ];
        for (stands, windowed, here, want) in cases {
            let got = acts(stands, windowed, here, false).join(" ");
            assert_eq!(got, want, "the acts of one {}, here {here}", stands.id());
            // With a map told, each is opened on it right after Talk, and
            // nothing else of its acts moves.
            let mapped = acts(stands, windowed, here, true).join(" ");
            let wanted = want.replacen("talk", "talk map", 1);
            assert_eq!(
                mapped,
                wanted,
                "one {} with a map, here {here}",
                stands.id()
            );
            // Carried home, it's asked after what holds it and before
            // what ends it, and nothing else of its acts moves.
            let carried = with_carry(acts(stands, windowed, here, false)).join(" ");
            let ending = [" stop", " close"].into_iter().find(|id| want.contains(id));
            let wanted = ending.map_or_else(
                || format!("{want} carry"),
                |id| want.replacen(id, &format!(" carry{id}"), 1),
            );
            assert_eq!(carried, wanted, "one {} carried, here {here}", stands.id());
        }
    }

    #[test]
    fn return_does_the_act_its_state_makes_harmless() {
        let cases = [
            (Stands::Working, true, "switch"),
            (Stands::InLine, true, "switch"),
            (Stands::Needs, true, "switch"),
            (Stands::Working, false, "talk"),
            (Stands::Listening, true, "talk"),
            (Stands::Paused, true, "resume"),
            (Stands::Paused, false, "resume"),
            (Stands::Parked, false, "wake"),
        ];
        for (stands, windowed, want) in cases {
            let got = returns(stands, windowed);
            assert_eq!(
                got,
                want,
                "Return on one {}, windowed {windowed}",
                stands.id()
            );
            let offered = acts(stands, windowed, true, false);
            assert!(
                offered.contains(&got),
                "Return on one {} isn't among its acts",
                stands.id()
            );
        }
    }

    #[test]
    fn one_not_live_never_looks_live() {
        let hues: Vec<_> = RUNNING
            .iter()
            .chain([Stands::Off].iter())
            .map(|stands| format!("{}:{}", stands.id(), hue(*stands, false)))
            .collect();
        let want = "needs:alert working:program inLine:program listening:program \
                    paused:muted parked:muted off:muted";
        assert_eq!(hues.join(" "), want);
        let warned: Vec<_> = [
            Stands::Needs,
            Stands::Working,
            Stands::Listening,
            Stands::Paused,
            Stands::Off,
        ]
        .iter()
        .map(|stands| format!("{}:{}", stands.id(), hue(*stands, true)))
        .collect();
        let want = "needs:alert working:warning listening:warning paused:muted off:muted";
        assert_eq!(
            warned.join(" "),
            want,
            "a tier 2 figure warns only on one live and not waiting on Joel"
        );
    }

    #[test]
    fn the_hue_kept_for_for_you_is_the_one_it_would_wear_unwaited() {
        let kept: Vec<_> = [
            (Stands::Needs, false),
            (Stands::Needs, true),
            (Stands::Working, false),
            (Stands::Working, true),
            (Stands::Paused, true),
            (Stands::Parked, false),
        ]
        .iter()
        .map(|(stands, warns)| format!("{}:{warns}:{}", stands.id(), unwaited_hue(*stands, *warns)))
        .collect();
        assert_eq!(
            kept.join(" "),
            "needs:false:program needs:true:warning working:false:program \
             working:true:warning paused:true:muted parked:false:muted",
            "one waiting keeps a live one's hue, warned as its limit nears; one not live stays muted"
        );
    }

    #[test]
    fn close_says_what_stays() {
        let said =
            Said::from_vocabulary(crate::said::LAUNCHERS).expect("the launcher's words read");
        let cases = [
            (true, 0, "its worktree stays."),
            (true, 1, "its worktree and 1 to-do stay."),
            (false, 2, "its folder and 2 to-dos stay."),
            (false, 0, "its folder stays."),
        ];
        for (in_tree, needs, want) in cases {
            let got = leaves(in_tree, needs, &said);
            assert_eq!(
                got, want,
                "what Close leaves, in a tree {in_tree}, with {needs}"
            );
        }
    }

    #[test]
    fn closing_costs_only_while_a_turn_is_under_way() {
        for stands in RUNNING {
            let under_way = matches!(stands, Stands::Needs | Stands::Working | Stands::InLine);
            assert_eq!(
                closing_costs(stands.id()),
                under_way,
                "closing one {} costs only while a turn is under way",
                stands.id()
            );
        }
        assert!(
            !closing_costs(Stands::Off.id()),
            "one off has nothing to lose"
        );
    }

    #[test]
    fn every_mark_a_session_wears_is_one_the_theme_draws() {
        // The launcher draws a served mark by its theme key, falling back
        // to the agent's where none matches, so a mark named out of step
        // with the theme would wear the agent's with nothing going red.
        let theme = include_str!("../../theme/glyphs.nix");
        let keys: Vec<&str> = theme
            .lines()
            .filter_map(|line| line.strip_prefix("  ")?.strip_suffix(" = {"))
            .collect();
        let worn = crate::shape::SHAPES
            .iter()
            .map(|shape| crate::shape::mark(shape).expect("the theme marks each shape"));
        for shape in std::iter::once(None).chain(worn.map(Some)) {
            for stands in RUNNING.into_iter().chain([Stands::Off]) {
                let mark = glyph(stands, shape);
                assert!(
                    keys.contains(&mark),
                    "one {} wears {mark}, which the theme doesn't draw",
                    stands.id()
                );
            }
        }
    }
}
