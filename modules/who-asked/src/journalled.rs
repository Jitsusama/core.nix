//! Why a show was refused for who asked it, as a journal says it: the
//! one wording for the daemon's journal and each window's, so a person
//! reading either reads the same of the same ask.

use crate::Refused;

impl Refused {
    /// Why, as a journal says it beside the process that asked.
    #[must_use]
    pub fn journalled(&self) -> String {
        match self {
            Refused::Unnamed => "the kernel names no process that asked".to_owned(),
            Refused::Unread(_) => "it ended or can't be read".to_owned(),
            Refused::ASessionS {
                asked,
                mark,
                carrier,
            } if carrier == asked => format!("it carries {mark}"),
            Refused::ASessionS { mark, carrier, .. } => {
                format!("process {carrier}, which started it, carries {mark}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn why_a_show_was_refused_is_said_to_a_journal_in_one_wording() {
        let (mark, asked) = ("PI_BASH_CALL", 4312);
        let its_own = Refused::ASessionS {
            asked,
            mark,
            carrier: asked,
        };
        let its_starters = Refused::ASessionS {
            asked,
            mark,
            carrier: 900,
        };

        assert_eq!(
            Refused::Unnamed.journalled(),
            "the kernel names no process that asked"
        );
        assert_eq!(
            Refused::Unread(asked).journalled(),
            "it ended or can't be read"
        );
        assert_eq!(its_own.journalled(), "it carries PI_BASH_CALL");
        assert_eq!(
            its_starters.journalled(),
            "process 900, which started it, carries PI_BASH_CALL"
        );
    }
}
