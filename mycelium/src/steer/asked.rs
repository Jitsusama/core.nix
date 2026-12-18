//! Who asked a steer: what its own words claim of it, and what the
//! node lays on its line once it proved it. That is which of the
//! person's surfaces asked, and that the person typed its words.
//! And where it goes past the machine a link reaches: the machine
//! its session lives on, which the node lays for its link's end as
//! it lays who asked, and whether it is a pick or a clearing, which
//! alone go that way.

use serde_json::{Value, json};

use super::{Steer, answering, turns};

/// The field of a steer's line saying who asked it, as the node that
/// wrote the line proved it: the person, by which surface, and when
/// on that node's clock, in milliseconds. The node alone lays it
/// ([`Steer::asked_by`]): it is none of the fields a steer's own
/// words are read for, so one said there is passed over.
const ASKED: &str = "asked";

/// The field of a steer's line saying the person typed its words
/// themselves, at a surface of theirs away from the session's own
/// window: `true`, and nothing else. Its session reads such words
/// as a line typed in it, where words without it come from outside,
/// so the node alone lays it, and only on proof ([`Steer::seen`],
/// [`Steer::crossed`]). An asker says it among a steer's own words,
/// and a node that can't prove it refuses the steer whole: told
/// with the word dropped, the person's line would be read as a
/// stranger's and nobody the wiser.
const TYPED: &str = "typed";

/// The field of a steer the node hands a link's end saying the
/// machine its session lives on, where that is another than the
/// link's far end: one whose session that end's node told this
/// one of by a stub, and passes the steer on to. The node alone
/// lays it ([`Steer::passed_to`]), from the stub and never from
/// an asker: it is none of the fields a steer's own words are
/// read for, so one said there is passed over. The link's end
/// says it as a word of the steer's frame and takes it off the
/// steer's words ([`Steer::passed_afar`]), so no line bears it.
const ON: &str = "on";

/// Why a node tells no steer said typed at its own socket by an
/// asker it didn't see was the person's own login.
const UNSEEN: &str = "this line says the person typed it, and this node didn't see the person's \
                      own login say it, so it isn't told as theirs: say it without `typed`, and \
                      it is told as words from outside";

/// Why an end writes no steer said typed by an end that isn't this
/// machine's maker, or whose node didn't see the person ask.
const NOT_ITS_MAKER: &str = "a line the person typed crosses a link only from the machine that \
                             made this one, where its node saw the person's own login say it: \
                             say it on that machine, or without `typed`";

/// Why no steer but the person's bare words is said typed.
const ONLY_WORDS: &str = "only words of the person's own are said as typed, and this steer does \
                          an act or names another writer: say it without `typed`";

/// Why a steer says typed one way alone.
const ONE_WAY: &str = "a line the person typed says `\"typed\": true`, and nothing else is said \
                       of it: say that, or leave `typed` out";

/// What a node passes on for a session living on another machine
/// than its link reaches ([`Steer::passes`]): each is named in the
/// refusals and the log by its own word, so a person who cleared an
/// ask is never told of a pick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passed {
    /// A choice an ask or a look showed ([`Steer::picks`]).
    Pick,
    /// That an ask is cleared, with no yes and no no
    /// ([`Steer::clears`]).
    Clearing,
}

impl Passed {
    /// What it is called: `pick` or `clearing`.
    #[must_use]
    pub const fn named(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Clearing => "clearing",
        }
    }

    /// What the person is told to do to make it: `pick` or `clear`.
    #[must_use]
    pub const fn made_by(self) -> &'static str {
        match self {
            Self::Pick => "pick",
            Self::Clearing => "clear",
        }
    }

    /// The making of it, as a sentence says it under way: `picking`
    /// or `clearing`.
    #[must_use]
    pub const fn making(self) -> &'static str {
        match self {
            Self::Pick => "picking",
            Self::Clearing => "clearing",
        }
    }
}

/// What an end of a link knows of the end a steer came from.
#[derive(Clone, Copy, Debug)]
pub struct Crossed {
    /// Whether that end's node said it saw the person's own process
    /// ask, as a link's `checked` carries it.
    pub checked: bool,
    /// Whether that end is the machine that made this one, over a
    /// link a key proved: the proof a here-mark is kept by.
    pub makers: bool,
}

impl Crossed {
    /// From an end that made nothing here, its node having `checked`
    /// who asked or not.
    #[must_use]
    pub const fn seen(checked: bool) -> Self {
        let makers = false;
        Self { checked, makers }
    }
}

impl Steer {
    /// Lays on its line that the person asked it by `surface`, as the
    /// node proved `at`, and says whether it did: a wake leaves no
    /// line in an inbox, so nothing is laid on one.
    pub fn asked_by(&mut self, surface: &str, at: i64) -> bool {
        if self.only_wakes() {
            return false;
        }
        let asked = json!({"by": "person", "surface": surface, "at": at});
        self.body.insert(ASKED.to_owned(), asked);
        true
    }

    /// This steer as the node hands it to a link that takes it to
    /// another machine: bearing who asked ([`Self::asked_by`]) where
    /// the node checked it and proved `surface` asked. That link's
    /// end says the word on its frame and takes the key off the
    /// steer's words ([`Self::asked_afar`]), so no line bears it
    /// there: the far node's mark of the steer does.
    #[must_use]
    pub fn afar_as(&self, surface: Option<&str>) -> Self {
        let mut afar = self.clone();
        if let Some(surface) = surface.filter(|_| self.checked) {
            afar.asked_by(surface, jiff::Timestamp::now().as_millisecond());
        }
        afar
    }

    /// Takes off its words who asked it, which the node lays for its
    /// link's end alone ([`Self::afar_as`]), and answers the surface
    /// that named where the node checked the steer: the word the end
    /// says on the steer's frame.
    pub fn asked_afar(&mut self) -> Option<String> {
        let surface = self.asked_as().0;
        self.body.remove(ASKED);
        surface.filter(|_| self.checked)
    }

    /// This steer as the node hands it to a link whose far end told
    /// it a stub of the steer's session, for that end's node to pass
    /// on to the machine `on`, where the stub says the session lives.
    #[must_use]
    pub fn passed_to(mut self, on: &str) -> Self {
        self.body.insert(ON.to_owned(), on.into());
        self
    }

    /// The machine its session lives on, where the node laid one
    /// for a link's far end to pass it on to ([`Self::passed_to`]).
    #[must_use]
    pub fn passes_to(&self) -> Option<&str> {
        self.body.get(ON).and_then(Value::as_str)
    }

    /// Takes off its words the machine its session lives on, which
    /// the node lays for its link's end alone ([`Self::passed_to`]),
    /// and answers it: the word the end says on the steer's frame.
    pub fn passed_afar(&mut self) -> Option<String> {
        let on = self.body.remove(ON)?;
        on.as_str().map(str::to_owned)
    }

    /// Whether it is a pick: an answer that gives a choice an ask
    /// or a look showed, with no words of anybody's beside it. A
    /// node passes only a pick on for another, since what the
    /// person types stays on the machine they typed it on.
    #[must_use]
    pub fn picks(&self) -> bool {
        let says = |field: &str| self.body.contains_key(field);
        let answers = self.body.get("act").and_then(Value::as_str) == Some("answer");
        answers && says("value") && !["other", "text", TYPED].into_iter().any(says)
    }

    /// Whether it is a clearing: an answer that says `cleared` in
    /// place of a choice, with no words of anybody's beside it. It
    /// grants nothing a choice or the person's words would, so a
    /// node passes one on for another as it does a pick.
    #[must_use]
    pub fn clears(&self) -> bool {
        let says = |field: &str| self.body.contains_key(field);
        let answers = self.body.get("act").and_then(Value::as_str) == Some("answer");
        let cleared = self.body.get("cleared") == Some(&Value::Bool(true));
        answers && cleared && !["value", "other", "text", TYPED].into_iter().any(says)
    }

    /// What it is that a node passes on for another, where it is
    /// either: a pick or a clearing, and nothing where it is words
    /// or any other act.
    #[must_use]
    pub fn passes(&self) -> Option<Passed> {
        if self.picks() {
            Some(Passed::Pick)
        } else {
            self.clears().then_some(Passed::Clearing)
        }
    }

    /// What its line bears of who asked it, as the node's mark of it
    /// says the same: the surface laid on it ([`Self::asked_by`]),
    /// none where none was, and whether it bears [`TYPED`].
    #[must_use]
    pub fn asked_as(&self) -> (Option<String>, bool) {
        let asked = self.body.get(ASKED).and_then(|asked| asked.get("surface"));
        let surface = asked.and_then(Value::as_str).map(str::to_owned);
        (surface, self.body.get(TYPED) == Some(&Value::Bool(true)))
    }

    /// Keeps whether the node asked at its own socket `checked` that
    /// the person's own login asked, and lays [`TYPED`] where `said`
    /// says the person typed it and the node did see that.
    ///
    /// # Errors
    ///
    /// Says why where `said` says typed of what isn't the person's
    /// bare words, or in another way than `true`, or to a node that
    /// didn't see the person's own login ask: the steer is refused
    /// whole.
    pub fn seen(&mut self, said: &Value, checked: bool) -> Result<(), String> {
        self.checked = checked;
        if says_typed(said)? {
            if !checked {
                return Err(UNSEEN.to_owned());
            }
            self.body.insert(TYPED.to_owned(), true.into());
        }
        Ok(())
    }

    /// As [`Self::seen`], of a steer the node's own socket took,
    /// `asked` by the surface the node proved, where it proved one.
    /// The log counts a `no_turn` the steer lost for claiming the
    /// person ([`turns::counted`]), naming that surface.
    ///
    /// # Errors
    ///
    /// As [`Self::seen`] says why.
    pub fn taken(
        &mut self,
        said: &Value,
        checked: bool,
        asked: Option<&str>,
    ) -> Result<(), String> {
        self.seen(said, checked)?;
        let road = asked.map_or_else(
            || "asked by no surface this node proved".to_owned(),
            |surface| format!("asked by {surface}"),
        );
        turns::counted(&self.address, said, &road);
        Ok(())
    }

    /// A steer for `address` saying `said`, as [`Self::new`] reads
    /// it, that crossed a link `from` its other end. It bears
    /// [`TYPED`] where `said` says the person typed it and that end
    /// is this machine's maker, whose node saw the person ask. The
    /// log counts a `no_turn` it lost for claiming the person, which
    /// only a node from before that hands over ([`turns::counted`]).
    ///
    /// # Errors
    ///
    /// Says why where `said` is no steer, or says typed of what
    /// isn't the person's bare words, in another way than `true`, or
    /// from any other end: the steer is refused whole.
    pub fn crossed(address: &str, said: &Value, from: Crossed) -> Result<Self, String> {
        let mut steer = Self::new(address, said)?;
        if says_typed(said)? {
            if !(from.checked && from.makers) {
                return Err(NOT_ITS_MAKER.to_owned());
            }
            steer.body.insert(TYPED.to_owned(), true.into());
        }
        turns::counted(&steer.address, said, "handed over by a link");
        Ok(steer)
    }

    /// Why `said` is no steer for `address` by what it says alone,
    /// or nothing where it is one: what [`Self::new`] refuses, and
    /// `typed` said of what isn't the person's bare words or other
    /// than as `true`. Who asks is weighed nowhere here, so a steer
    /// this passes may still be refused its asker ([`Self::seen`],
    /// [`Self::crossed`]), and one it names no asker has told.
    #[must_use]
    pub fn not_one(address: &str, said: &Value) -> Option<String> {
        let read = Self::new(address, said).and_then(|_| says_typed(said));
        read.err()
    }
}

/// Whether `said` says the person typed its words, or why it may
/// not say so: only the person's bare words are typed, and only as
/// `true`.
///
/// Words that say `kept` at all, in its shape or any other, are an
/// answer the person gave earlier than this, handed now: they say
/// typed of nothing, and are refused for nothing either, so no
/// session reads them as a line typed as they arrive and nothing
/// times the person's last line to it by them.
fn says_typed(said: &Value) -> Result<bool, String> {
    let bare = claims_the_person(said) && said.get("act").is_none();
    match said.get(TYPED) {
        None => Ok(false),
        Some(Value::Bool(true)) if bare => Ok(said.get(answering::KEPT).is_none()),
        Some(Value::Bool(true)) => Err(ONLY_WORDS.to_owned()),
        Some(_) => Err(ONE_WAY.to_owned()),
    }
}

/// Whether `said` claims to be from the person, as the harness reads a
/// steer's `from`: naming nobody, Joel, or the person, in any case.
#[must_use]
pub fn claims_the_person(said: &Value) -> bool {
    names_the_person(said.get("from"))
}

/// As [`claims_the_person`], of a steer's `from` alone, said or not.
pub(super) fn names_the_person(from: Option<&Value>) -> bool {
    let from = from.and_then(Value::as_str).unwrap_or("");
    from.is_empty() || from.eq_ignore_ascii_case("joel") || from.eq_ignore_ascii_case("person")
}
