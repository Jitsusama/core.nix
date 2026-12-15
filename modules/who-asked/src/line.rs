//! What the asker of a line to say on a window's row is answered
//! where it is refused for who asked it. A line is held to whom a
//! show is held, by the one reading, and its refusal opens on what
//! was asked: a session that asked for a line is told of a line,
//! not of a cell it never named.

use serde_json::{Value, json};

use crate::{NOT_THE_PERSONS, Refused};

/// What every refusal of a line opens on: what was asked, and whose
/// it is to ask.
const THEIRS: &str = "a line on a window's row is the person's own programs' to say";

/// The way on for a session, which is a show's: its word to the
/// person is a look they open themselves.
const A_LOOK: &str = "point them at it with a look, which they open themselves";

/// What the asker of a refused line is answered, with no id yet.
#[must_use]
pub fn refusal(why: &Refused) -> Value {
    let message = match why {
        Refused::Unnamed => format!(
            "{THEIRS}, and the kernel names no process on this machine as the one that asked, \
             so nothing was said: ask from a process of the person's own account on this \
             machine"
        ),
        Refused::Unread(asked) => format!(
            "{THEIRS}, and process {asked} that asked ended or can't be read, so whose it is \
             isn't known and nothing was said: ask again from a process the person's own \
             account can read"
        ),
        Refused::ASessionS {
            asked,
            mark,
            carrier,
        } if carrier == asked => {
            format!("{THEIRS}, and {mark} is set where this was asked from: {A_LOOK}")
        }
        Refused::ASessionS { mark, carrier, .. } => format!(
            "{THEIRS}, and {mark} is set for process {carrier}, which started the one that \
             asked: {A_LOOK}"
        ),
    };
    json!({"error": {"code": NOT_THE_PERSONS, "message": message}})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::A_SESSION_S;

    /// Each refusal there is, with the longest number and name it
    /// can hold.
    fn refusals() -> [Refused; 4] {
        let longest = A_SESSION_S
            .into_iter()
            .max_by_key(|mark| mark.len())
            .expect("a session carries a name");
        [
            Refused::Unnamed,
            Refused::Unread(u32::MAX),
            Refused::ASessionS {
                asked: u32::MAX,
                mark: longest,
                carrier: u32::MAX,
            },
            Refused::ASessionS {
                asked: u32::MAX,
                mark: longest,
                carrier: u32::MAX - 1,
            },
        ]
    }

    #[test]
    fn every_refusal_of_a_line_opens_on_the_line_and_fits_one() {
        for why in refusals() {
            let said = refusal(&why);
            assert_eq!(said["error"]["code"], NOT_THE_PERSONS, "{why:?}: {said}");
            let message = said["error"]["message"].as_str().unwrap_or_default();
            assert!(
                message
                    .starts_with("a line on a window's row is the person's own programs' to say"),
                "{why:?}: a refused line is told of {message:?}"
            );
            assert!(
                !message.contains("show"),
                "{why:?}: a refused line is told of a show: {message:?}"
            );
            assert!(
                message.chars().count() < 240,
                "a refusal runs to {} letters: {said}",
                message.chars().count()
            );
        }
    }

    #[test]
    fn a_line_refused_for_what_can_t_be_read_says_nothing_was_said_and_a_way_on() {
        let unnamed = refusal(&Refused::Unnamed);
        let unread = refusal(&Refused::Unread(4312));

        assert_eq!(
            unnamed["error"]["message"],
            "a line on a window's row is the person's own programs' to say, and the kernel \
             names no process on this machine as the one that asked, so nothing was said: ask \
             from a process of the person's own account on this machine"
        );
        assert_eq!(
            unread["error"]["message"],
            "a line on a window's row is the person's own programs' to say, and process 4312 \
             that asked ended or can't be read, so whose it is isn't known and nothing was \
             said: ask again from a process the person's own account can read"
        );
    }

    #[test]
    fn a_session_s_line_is_told_which_process_carries_the_name_and_of_a_look() {
        let own = refusal(&Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
            carrier: 4312,
        });
        let started = refusal(&Refused::ASessionS {
            asked: 4312,
            mark: "PI_BASH_CALL",
            carrier: 900,
        });

        assert_eq!(
            own["error"]["message"],
            "a line on a window's row is the person's own programs' to say, and PI_BASH_CALL \
             is set where this was asked from: point them at it with a look, which they open \
             themselves"
        );
        assert_eq!(
            started["error"]["message"],
            "a line on a window's row is the person's own programs' to say, and PI_BASH_CALL \
             is set for process 900, which started the one that asked: point them at it with \
             a look, which they open themselves"
        );
    }
}
