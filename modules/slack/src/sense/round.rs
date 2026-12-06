//! How the rounds of sensing stand, as the journal is told: counts
//! alone, that hold from one round to the next whichever units a round
//! asked of, so a line is said only when what cells sense changes.

/// What is said where cells sense nothing and none has since the
/// daemon started, of what else that may mean: a node whose table of
/// senses is older than the machine's word for the workspace refuses
/// each cell's sense of Slack, and then answers that none is wanted,
/// as one whose cells want none does. It shares no phrase with the
/// warning of a node that refused what was found, so a search of the
/// journal for that one finds it alone.
const OPENS_AS_IT_STARTS: &str = "A node opens the units of Slack its machine's table of senses \
                                  says only as it starts, so one started before that table \
                                  said them opens none until its next start";

/// How the rounds of sensing stand, in counts that hold from one round
/// to the next whichever units a round asked of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The units the node's cells want of Slack.
    pub wanted: usize,
    /// Those of them nothing here reads: of another workspace, of no
    /// shape a unit of Slack has, of a direct message, or of what waits
    /// on somebody else.
    pub unread: usize,
    /// Those of them at rest: that Slack wouldn't read with the sign-in
    /// when last asked, or that held nothing, or whose conversation it
    /// wouldn't say the sort of, or that it kept stopping at, by a
    /// fault of its own as by a refusal.
    pub refused: usize,
}

impl Round {
    /// The rounds in a line for the journal: counts alone. `opened` is
    /// whether a cell has wanted a unit of Slack read here since the
    /// daemon started, which a node that opens none of the machine's
    /// could not have said, so the idle line then says nothing of the
    /// node. A unit of another word for the workspace shows no such
    /// thing: a node started under an earlier word opens that one's.
    pub fn line(&self, opened: bool) -> String {
        if self.wanted == 0 {
            let idle = "<5>cells sense no unit of Slack, so it is asked nothing for them";
            return if opened {
                idle.to_owned()
            } else {
                format!("{idle}. {OPENS_AS_IT_STARTS}")
            };
        }
        let short: Vec<String> = [
            (self.unread, "of no unit read here"),
            (self.refused, "Slack wouldn't read or kept failing on"),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, what)| format!("{count} {what}"))
        .collect();
        let wanted = match self.wanted {
            1 => "1 unit".to_owned(),
            wanted => format!("{wanted} units"),
        };
        if short.is_empty() {
            format!("<5>cells sense {wanted} of Slack, read for the node as they change")
        } else if self.unread + self.refused >= self.wanted {
            // A warning where Slack is why: units of no shape read here
            // are the machine's to open or not.
            let level = if self.refused > 0 { 4 } else { 5 };
            format!(
                "<{level}>cells sense {wanted} of Slack, none read for the node: {}",
                short.join(", ")
            )
        } else {
            format!(
                "<5>cells sense {wanted} of Slack: {}, the rest read for the node as they change",
                short.join(", ")
            )
        }
    }
}

#[cfg(test)]
mod tests;
