//! How the rounds of sensing stand, as the journal is told: counts
//! alone, that hold from one round to the next whichever units a round
//! asked of, so a line is said only when what cells sense changes.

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
    /// Those of them Slack wouldn't read with the sign-in when last
    /// asked, or that held nothing, or whose conversation it wouldn't
    /// say the sort of, or that it stopped two rounds running at.
    pub refused: usize,
}

impl Round {
    /// The rounds in a line for the journal: counts alone.
    pub fn line(&self) -> String {
        if self.wanted == 0 {
            return "<5>cells sense no unit of Slack, so it is asked nothing for them".to_owned();
        }
        let short: Vec<String> = [
            (self.unread, "of no unit read here"),
            (self.refused, "Slack wouldn't read with this sign-in"),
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
