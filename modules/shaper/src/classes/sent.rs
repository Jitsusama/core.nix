//! What a link's upload has sent across the connection, all told and by
//! the class each lane's queue sits under, read from `tc -s -j qdisc show
//! dev`. The shaper writes it to `status.json` each second, so a program
//! with no session reads what went up Joel's line a minute by the
//! difference of two reads, such as a mover pacing what it copies up by
//! it. Nothing the shaper decides reads it.

use serde_json::Value;

use crate::qdisc::shaping;

/// What each class has sent, in bytes, since the shaper last put the
/// queues on, when a total falls back to nothing. All is every shaped
/// queue together, the home network's class left out. A class the link
/// has no queue under, as on one with no lanes, is said as none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sent {
    pub all: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joel: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vpn: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nodes: Option<u64>,
}

/// What `tc -s -j qdisc show dev` says a link's upload sent; none where it
/// shows no shaped queue, or a read failed.
pub fn in_queues(queues: &[Value]) -> Option<Sent> {
    let all = shaping(queues)?.filter_map(|q| q["bytes"].as_u64()).sum();
    let class = |parent: &str| {
        queues
            .iter()
            .find(|q| q["parent"] == parent)
            .and_then(|q| q["bytes"].as_u64())
    };
    Some(Sent {
        all,
        joel: class("1:3"),
        vpn: class("1:4"),
        agents: class(crate::lanes::AGENTS_CLASS),
        nodes: class(crate::lanes::NODE_CLASS),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(json: &str) -> Option<Sent> {
        in_queues(&serde_json::from_str::<Vec<Value>>(json).ok()?)
    }

    #[test]
    fn each_lane_s_class_is_said_with_what_its_queue_sent() {
        let lanes = r#"[{"kind":"htb","handle":"1:","root":true,"bytes":99},
            {"kind":"cake","handle":"2:","parent":"1:3","bytes":6000},
            {"kind":"fq_codel","handle":"4:","parent":"1:4","bytes":8000},
            {"kind":"fq_codel","handle":"10:","parent":"1:1","bytes":5000},
            {"kind":"cake","handle":"5:","parent":"1:5","bytes":2000},
            {"kind":"cake","handle":"6:","parent":"1:6","bytes":9000}]"#;
        assert_eq!(
            sent(lanes),
            Some(Sent {
                all: 25_000,
                joel: Some(6_000),
                vpn: Some(8_000),
                agents: Some(2_000),
                nodes: Some(9_000),
            }),
            "each lane's class wasn't said with what its queue sent, apart from the local class"
        );
    }

    #[test]
    fn a_link_with_no_lanes_says_only_all() {
        assert_eq!(
            sent(r#"[{"kind":"cake","handle":"2:","parent":"1:2","bytes":700}]"#),
            Some(Sent {
                all: 700,
                ..Sent::default()
            }),
            "a link with no lanes was said with classes it hasn't"
        );
        assert_eq!(sent(""), None, "a failed read was said as nothing sent");
    }
}
