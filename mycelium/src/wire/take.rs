//! A signed build a machine is asked to take, as a client or the end
//! of a link asks it of a node.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Have `machine` take the signed build of `kind` at the store path
/// `path`, and say how that ended ([`crate::take`]). Nothing in it
/// names a key or a cache: the machine's own nix fetches the path and
/// says whether a key it trusts signed it. Another machine is asked
/// only through a link that reaches it directly, whichever end
/// dialled it, and takes it only where something proved which
/// machine asked: the key its link came in by, or between two
/// machines this node's own dial of a line of its SSH file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakeAsked {
    /// The machine to take it.
    pub machine: String,
    /// Which build it is.
    pub kind: crate::take::Kind,
    /// Its store path.
    pub path: PathBuf,
    /// The machine whose node asked, as the link's end handing its
    /// take to this node says; absent where a client asks for
    /// itself. It is logged with the take, and decides nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Whether the take is one passed on, as the link's end
    /// handing it heard of any end but the machine that made
    /// this one: the node of `from` proved the build by its own
    /// health and passes it on, or the take names this machine
    /// among the machines the build goes onward to. A build of the
    /// revision this node runs is then left, and the mark that keeps
    /// this machine on the build it runs holds it, so it only ever has
    /// less taken.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub passed: bool,
    /// Whether a machine beside this one vouched for the build, as
    /// the link's end handing the take knows: `true` where it held its
    /// asker as a machine beside this one and heard it say its node
    /// proved the build and passes it on; `false` where the take said
    /// no such thing and only names this machine; left out where the
    /// end can't tell, the asker having said so while the end held it
    /// as no such machine, and by an end older than the word. Read only
    /// beside `passed`, and kept, never judged by: every take
    /// told as `passed` is held alike
    /// ([`crate::take::Passed`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vouched: Option<bool>,
    /// Whether the build is to go onward, and to which machines: once
    /// `machine` proves it, its node asks those of them beside it to
    /// take it too, each asked the same ([`crate::take::Onward`]).
    /// Machines are named as `to`, every machine as `onward` with
    /// `to_all`, and a bare `onward` is refused. Absent, the take is of
    /// `machine` alone.
    #[serde(flatten)]
    pub onward: crate::take::Onward,
}
