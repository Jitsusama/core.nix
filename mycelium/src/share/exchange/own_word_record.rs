//! A quest's record crossing with a session that a worker machine
//! carries to a worker machine beside it on its own word, the
//! machine that made both having said nothing of the two.
//!
//! Such a carry ([`super::on_its_word`]) brought the machine it
//! lands on the quest's handover and none of its record, so the
//! session arrived at a quest it couldn't read. Here the record
//! crosses with it over the two machines' own link, by what each
//! keeps of that carry and by no word of the machine that made
//! them, so with that machine out of reach.
//!
//! The machine left says the record, and sends what is asked of it,
//! to a worker beside it that it gave the quest to write, where the
//! machine that made it said nothing of that worker and the quest
//! ([`Exchange::says_record_on_its_word`]). The machine landed on
//! takes it from that machine alone, and only of a quest it holds
//! on that machine's own word ([`Exchange::takes_record_on_its_word`]):
//! by its mark, never by a ledger, since it holds none of the quest
//! until that machine's word of it is first heard. What crosses is
//! what crosses by a maker's word ([`super::beside_record`]), a
//! plain file of the record a worker may write, never a deletion
//! and never a copy written apart from this machine's own, and
//! what was taken is held back from the maker as it is there.
//!
//! The quest's README crosses so too, which a maker's word never
//! brings between two workers, as a first copy and no more: only
//! while the machine landed on holds no README of the quest, and
//! only one that is text and says its word within what a look
//! reads ([`Exchange::readme_lands`]). Two machines writing one
//! README with no maker between them is a clash nothing settles,
//! so one that stands is never written over, and what either
//! writes in it after reaches the other only once their maker
//! gives the machine landed on the quest.

use std::fs;
use std::io;

use super::{Exchange, README, local, says_nothing};

impl Exchange {
    /// Whether quest `id`'s handover is taken from the other end for a
    /// carry ([`Places::take_for_a_carry`]); not where the mark can't
    /// be looked for.
    ///
    /// [`Places::take_for_a_carry`]: super::Places::take_for_a_carry
    pub(super) fn takes_carry(&self, id: &str) -> bool {
        self.places.takes_carry(&self.other, id).unwrap_or(false)
    }

    /// Whether this end says and sends quest `id`'s record to the
    /// worker beside it on this machine's own word: it gave that
    /// worker the quest to write, as the share step of a carry there
    /// does and a person's gift to write made here, and the machine
    /// kept as having made this one said nothing of that worker and
    /// the quest, read as this machine's own-word carry reads it
    /// ([`Places::sibling_given`]). A gift to read says nothing by
    /// this; where the maker said that worker was given the quest the
    /// record crosses by that word alone; and where no maker is kept,
    /// or its word can't be read, nothing is said, as no carry goes
    /// on this machine's word then.
    ///
    /// [`Places::sibling_given`]: super::Places::sibling_given
    pub(super) fn says_record_on_its_word(&self, id: &str) -> bool {
        let (places, to) = (&self.places, &self.other);
        let made = || matches!(places.maker(), Ok(Some(_)));
        let unsaid = || matches!(places.sibling_given(to, id), Ok(false));
        self.sibling() && places.given_to_write(to, id) && made() && unsaid()
    }

    /// Whether this end takes what the worker beside it says of quest
    /// `id`'s record on that machine's own word: this machine holds
    /// the quest on it ([`Places::held_on_its_word`]), the mark a
    /// session's own arrival from that machine made, or a lane that
    /// machine sprouted here of a quest it gave, and nothing else
    /// makes. So no other machine's say of the quest is taken by it,
    /// and none where the mark can't be looked for.
    ///
    /// [`Places::held_on_its_word`]: super::Places::held_on_its_word
    pub(super) fn takes_record_on_its_word(&self, id: &str) -> bool {
        let held = || self.places.held_on_its_word(&self.other, id);
        self.sibling() && held().unwrap_or(false)
    }

    /// Whether file `key` of quest `id` is the quest's README, said
    /// and sent to the worker beside this one on this machine's own
    /// word, as the rest of its record is
    /// ([`Self::says_record_on_its_word`]).
    pub(super) fn says_readme_on_its_word(&self, id: &str, key: &str) -> bool {
        key == README && self.says_record_on_its_word(id)
    }

    /// Whether file `key` of quest `id` is the quest's README, asked
    /// of and taken from the worker beside this one on that machine's
    /// own word: of a quest held on that word
    /// ([`Self::takes_record_on_its_word`]) that the machine that
    /// made this one hasn't said that worker was given, and only
    /// while no README of the quest stands here, a link, or one that
    /// can't be looked for, among what stands. So it is a first copy,
    /// and never written over one this machine holds.
    pub(super) fn asks_readme_on_its_word(&self, id: &str, key: &str) -> bool {
        let from = &self.other;
        let given = || self.places.sibling_given(from, id).unwrap_or(false);
        let none_here = || {
            let readme = self.places.record(id).join("README.md");
            fs::symlink_metadata(readme).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        };
        key == README && self.takes_record_on_its_word(id) && !given() && none_here()
    }

    /// Whether `body`, sent by the worker beside this one as file
    /// `key` of quest `id`, may land here as far as a README is held
    /// to: any file but a README may, and a README only where it is
    /// text whose word a look would read as it lands, its front
    /// matter whole in what a worker's may fill and its first line
    /// within what a look reads ([`says_nothing`]). A look reads in a
    /// README whether its quest ended and which quest it names above,
    /// and this machine holds none to put another beside, so one
    /// that says nothing is not taken, as a worker's is not where
    /// the machine that made it holds none. The log says each as it
    /// is refused: this end asks for a README only as that end says
    /// it holds one, so the line comes once for each time it does.
    pub(super) fn readme_lands(&self, id: &str, key: &str, body: &[u8]) -> bool {
        if key != README {
            return true;
        }
        let text = std::str::from_utf8(body).is_ok();
        let says = says_nothing(&local(body, &self.places.home)).is_none();
        if !(text && says) {
            said!(
                "{}, a worker beside this one, sent a README of {} that is no text or says \
                 nothing a look reads, so it isn't taken: this machine holds none, and that \
                 hypha's other files cross as ever",
                self.other,
                crate::declared::controls_escaped(id),
            );
        }
        text && says
    }
}
