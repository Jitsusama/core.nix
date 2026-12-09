//! The one line a resume Joel typed ends on: what it resumed, what its
//! undo left and why, and whether agents carry on. They do within a
//! minute only where nothing holds them still: a stop on everything
//! that stands after the resume holds every agent, and a step the undo
//! couldn't take holds what it names, so the line says of each no more
//! than is so.

use super::words::one_line;
use super::{Took, said};

/// What a resume Joel typed came to, as [`line`] says it.
pub struct Typed<'a> {
    /// The stops it marked resumed, by id.
    pub resumed: &'a [String],
    /// How each machine took the undo; none where nothing was undone.
    pub undone: &'a [Took],
    /// What stops resumed still hold, read where nothing was undone
    /// ([`left`](super::left)).
    pub left: &'a [String],
    /// The stop on everything that stands after it, by id, if one does
    /// ([`stands`](super::stands)).
    pub stands: Option<&'a str>,
    /// Why the resume itself couldn't be kept, where it couldn't.
    pub unkept: Option<&'a str>,
}

/// The line, ended. Where a stop on everything stands still, no undo
/// was taken and none is tried while it stands, so what is left is
/// said bare and agents are said to stay stopped until that stop is
/// resumed too. Otherwise what is left is tried again each minute, as
/// each step [`said`] names is, and only the agents nothing was left
/// of are said to carry on.
#[must_use]
pub fn line(typed: &Typed) -> String {
    let resumed = typed.resumed.join(", ");
    let unkept = typed
        .unkept
        .map_or_else(String::new, |why| format!("; {why}"));
    let tried = if typed.stands.is_some() {
        ""
    } else {
        ", tried again each minute"
    };
    let body = if !typed.undone.is_empty() && typed.resumed.is_empty() {
        said("resuming", typed.undone, None)
    } else if !typed.undone.is_empty() {
        format!(
            "resumed {resumed}; {}",
            said("resuming", typed.undone, None)
        )
    } else if typed.left.is_empty() {
        format!("resumed {resumed}")
    } else {
        format!("resumed {resumed}; still {}{tried}", typed.left.join(", "))
    };
    let some_left = !typed.left.is_empty() || typed.undone.iter().any(|one| !one.failed.is_empty());
    let close = match typed.stands {
        Some(id) => format!(
            "{} still stands, so agents stay stopped until it is resumed too",
            one_line(id, " ")
        ),
        None if some_left => "other agents carry on within a minute".to_owned(),
        None => "agents carry on within a minute".to_owned(),
    };
    format!("{body}{unkept}; {close}\n")
}

#[cfg(test)]
mod tests {
    use super::{Took, Typed, line};

    fn took(machine: &str, failed: &[&str]) -> Took {
        Took {
            machine: machine.to_owned(),
            failed: failed.iter().map(|why| (*why).to_owned()).collect(),
            recorded: true,
            reached: true,
            realm: None,
        }
    }

    fn typed<'a>(resumed: &'a [String], undone: &'a [Took], left: &'a [String]) -> Typed<'a> {
        Typed {
            resumed,
            undone,
            left,
            stands: None,
            unkept: None,
        }
    }

    #[test]
    fn a_resume_that_left_nothing_says_agents_carry_on() {
        let ids = ["stop-all-1".to_owned()];
        let whole = [took("here", &[])];
        assert_eq!(
            (
                line(&typed(&ids, &whole, &[])),
                line(&typed(&[], &whole, &[])),
                line(&typed(&ids, &[], &[])),
            ),
            (
                "resumed stop-all-1; resuming every session on here; agents carry on within a \
                 minute\n"
                    .to_owned(),
                "resuming every session on here; agents carry on within a minute\n".to_owned(),
                "resumed stop-all-1; agents carry on within a minute\n".to_owned(),
            ),
            "an undo taken whole, one with no record to mark, and one a look took first \
             each end on agents carrying on"
        );
    }

    #[test]
    fn a_resume_that_left_a_step_says_only_other_agents_carry_on() {
        let ids = ["stop-all-1".to_owned()];
        let stuck = [took("here", &["couldn't thaw work-1.scope: refused"])];
        let left = ["work-1.scope frozen".to_owned()];
        let unkept = Typed {
            unkept: Some("couldn't keep the resume: no room"),
            ..typed(&ids, &[], &left)
        };
        assert_eq!(
            (line(&typed(&ids, &stuck, &[])), line(&unkept)),
            (
                "resumed stop-all-1; resuming every session on here; here couldn't thaw \
                 work-1.scope: refused, tried again each minute; other agents carry on \
                 within a minute\n"
                    .to_owned(),
                "resumed stop-all-1; still work-1.scope frozen, tried again each minute; \
                 couldn't keep the resume: no room; other agents carry on within a minute\n"
                    .to_owned(),
            ),
            "what a step left holds isn't said to carry on, whether this resume's undo \
             left it or a look's did"
        );
    }

    #[test]
    fn a_resume_under_a_stop_on_everything_that_stands_says_agents_stay_stopped() {
        let ids = ["stop-all-1".to_owned()];
        let left = ["work-1.scope frozen".to_owned()];
        let stood = |left: &[String]| {
            line(&Typed {
                stands: Some("stop-all-2"),
                ..typed(&ids, &[], left)
            })
        };
        assert_eq!(
            (stood(&left), stood(&[])),
            (
                "resumed stop-all-1; still work-1.scope frozen; stop-all-2 still stands, so \
                 agents stay stopped until it is resumed too\n"
                    .to_owned(),
                "resumed stop-all-1; stop-all-2 still stands, so agents stay stopped until it \
                 is resumed too\n"
                    .to_owned(),
            ),
            "no undo is tried while another stop on everything stands, and no agent \
             carries on, so the line says neither"
        );
    }
}
