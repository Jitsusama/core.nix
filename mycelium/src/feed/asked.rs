//! How a change came to ask the person's review, as GitHub's receptor
//! says it: of the person's own login, or through a team the person is
//! in.

use std::collections::BTreeMap;
use std::io;

use serde::{Deserialize, Serialize};

use super::said::missaid;
use super::{LONGEST_NAME, Named, Reason, is_login};
use crate::receptor::Source;

/// How a change came to ask the person's review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Asked {
    /// Of the person's own login.
    Directly,
    /// Through a team the person is in, as `org/slug`.
    Through(String),
}

/// What every refusal of a way a review was asked ends on.
const WAYS: &str = "the ways it takes are `directly` and `through:ORG/SLUG`";

impl Asked {
    /// The way `said` names, as `directly` or `through:ORG/SLUG`.
    fn of(said: &str) -> Option<Self> {
        match said.strip_prefix("through:") {
            Some(team) => Some(Self::Through(team.to_owned())).filter(Self::sound),
            None => (said == "directly").then_some(Self::Directly),
        }
    }

    /// Whether it holds a way GitHub could give: a team named whole,
    /// its organisation a login and its slug a team's.
    fn sound(&self) -> bool {
        match self {
            Self::Directly => true,
            Self::Through(team) => is_team(team),
        }
    }

    /// The clause a review item's words take after the change.
    #[must_use]
    pub fn words(&self) -> String {
        match self {
            Self::Directly => ", asked of your person directly".to_owned(),
            Self::Through(team) => format!(", asked of your person through team {team}"),
        }
    }
}

/// Whether `team` is a team as GitHub names one, `org/slug`: the
/// organisation a login's shape, the slug letters, digits, `.`, `-`
/// and `_`, at most [`LONGEST_NAME`].
fn is_team(team: &str) -> bool {
    team.split_once('/').is_some_and(|(org, slug)| {
        is_login(org)
            && !slug.is_empty()
            && slug.len() <= LONGEST_NAME
            && slug
                .bytes()
                .all(|each| each.is_ascii_alphanumeric() || b".-_".contains(&each))
    })
}

/// How each of `items` was asked of the person, as `said` says it for
/// `source`'s receptor, each as `owner/name#N=WAY`: the change one of
/// the items, as it names it, and the way `directly` or
/// `through:ORG/SLUG`. A change said twice in one way is taken once.
/// What is said of a change none of the items names is never said
/// back, since it is words a sayer passed freely.
///
/// # Errors
///
/// As [`is_missaid`](super::is_missaid) tells apart, when a way is
/// said for a source other than GitHub's, holds no `=`, is of no
/// change among the items or is none it takes, or a change is said in
/// two ways.
pub fn asked_by(
    source: Source,
    said: &[String],
    items: &[(Named, Reason, Option<String>)],
) -> io::Result<BTreeMap<Named, Asked>> {
    if source != Source::Github && !said.is_empty() {
        return Err(missaid(format!(
            "only GitHub's receptor says how a review was asked, never the {} receptor: leave \
             --asked out",
            source.name()
        )));
    }
    let mut asked = BTreeMap::new();
    for each in said {
        let (change, way) = each.split_once('=').ok_or_else(|| {
            missaid(format!(
                "a way a review was asked is said as CHANGE=WAY, not {} characters with no =: \
                 {WAYS}",
                each.chars().count()
            ))
        })?;
        let named = items
            .iter()
            .map(|(named, ..)| named)
            .find(|named| named.claim() == change)
            .ok_or_else(|| {
                missaid(format!(
                    "a way is said of a change of {} characters none of the items names: {WAYS}",
                    change.chars().count()
                ))
            })?;
        let way = Asked::of(way).ok_or_else(|| {
            missaid(format!(
                "{change}: the way said, of {} characters, is none it takes: {WAYS}",
                way.chars().count()
            ))
        })?;
        if asked.get(named).is_some_and(|was| *was != way) {
            return Err(missaid(format!(
                "{change} is said to be asked in two ways: {WAYS}"
            )));
        }
        asked.insert(named.clone(), way);
    }
    Ok(asked)
}

/// Whether `asked` is what `source`'s receptor may say of `items`:
/// nothing, or GitHub's alone, of changes among them, each in a way
/// GitHub could give.
///
/// # Errors
///
/// As [`asked_by`], where it isn't.
pub(super) fn asked_rightly(
    source: Source,
    items: &[(Named, Reason, Option<String>)],
    asked: &BTreeMap<Named, Asked>,
) -> io::Result<()> {
    let said: Vec<String> = asked
        .iter()
        .map(|(named, way)| match way {
            Asked::Directly => format!("{}=directly", named.claim()),
            Asked::Through(team) => format!("{}=through:{team}", named.claim()),
        })
        .collect();
    asked_by(source, &said, items).map(drop)
}

/// Whether an item of `source`'s file may hold `asked`: none, or one
/// GitHub's receptor said in a way GitHub could give.
pub(super) fn may_say_asked(source: Source, asked: Option<&Asked>) -> bool {
    asked.is_none_or(|asked| source == Source::Github && asked.sound())
}

/// The way a change's `asked` holds: a way alone, so an `asked` that
/// says nothing, as `null`, is no item any receptor wrote, where an
/// item that leaves `asked` out says no way.
pub(super) fn said_way<'de, D: serde::Deserializer<'de>>(
    from: D,
) -> Result<Option<Asked>, D::Error> {
    Asked::deserialize(from).map(Some)
}
