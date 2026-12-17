//! Why a view names nothing the record holds, in the three parts a
//! failure is read in (docs/commands.md, Errors): what was asked that
//! isn't there, what there is, and the line to type next. The views
//! say it in parts so the command line sets each on a line of its own,
//! and a watch, which says a miss on one line, joins them.

use std::fmt;

use terminal_kit::failure::shell_word;
use terminal_kit::flags::nearest;

/// A name that found nothing, or more than one thing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed {
    /// What was asked for that the record doesn't hold.
    pub what: String,
    /// What it does hold, or where the thing asked for went.
    pub why: Option<String>,
    /// The line that lists what could have been meant, or shows the
    /// nearest name there is.
    pub try_this: Option<String>,
}

impl Missed {
    pub fn new(what: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            why: None,
            try_this: None,
        }
    }

    #[must_use]
    pub fn because(mut self, why: impl Into<String>) -> Self {
        self.why = Some(why.into());
        self
    }

    #[must_use]
    pub fn try_this(mut self, line: impl Into<String>) -> Self {
        self.try_this = Some(line.into());
        self
    }

    /// The line to type for a name that found nothing: `listing` with the
    /// nearest of the `names` there are, where one is near enough to be
    /// what was meant, and else `listing` alone, which lists them. A name
    /// is read in any case, so the nearest is looked for that way, and is
    /// said back as the record spells it, quoted for a shell.
    #[must_use]
    pub fn try_nearest(self, listing: &str, asked: &str, names: &[&str]) -> Self {
        let lowered: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        let known: Vec<&str> = lowered.iter().map(String::as_str).collect();
        let near = nearest(&asked.to_lowercase(), &known)
            .and_then(|near| known.iter().position(|name| *name == near))
            .map(|at| names[at]);
        match near {
            Some(name) => self.try_this(format!("{listing} {}", shell_word(name))),
            None => self.try_this(listing),
        }
    }
}

/// A miss a view met some other way than by a name, as a record that
/// wouldn't be written as JSON, which has only what went wrong to say.
impl From<String> for Missed {
    fn from(what: String) -> Self {
        Self::new(what)
    }
}

/// A miss on one line, its parts set apart by a semicolon, as a watch
/// says one.
impl fmt::Display for Missed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.what)?;
        if let Some(why) = &self.why {
            write!(f, "; {why}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Missed;

    #[test]
    fn the_line_to_type_names_the_nearest_name_as_the_record_spells_it() {
        let names = ["Hall", "Study", "Living Room"];
        let tried = |asked: &str| {
            Missed::new("no node is called that")
                .try_nearest("eero nodes", asked, &names)
                .try_this
        };
        assert_eq!(tried("stdy").as_deref(), Some("eero nodes Study"));
        assert_eq!(
            tried("living rom").as_deref(),
            Some("eero nodes 'Living Room'"),
            "a name of two words wasn't quoted for a shell"
        );
        assert_eq!(
            tried("attic").as_deref(),
            Some("eero nodes"),
            "a name near none was put right to one"
        );
    }

    #[test]
    fn a_miss_reads_on_one_line_as_its_parts_set_apart() {
        let missed = Missed::new("no node is called Attic")
            .because("the nodes are Hall, Study and Den")
            .try_this("eero nodes");
        assert_eq!(
            missed.to_string(),
            "no node is called Attic; the nodes are Hall, Study and Den"
        );
        assert_eq!(Missed::from("it broke".to_owned()).to_string(), "it broke");
    }
}
