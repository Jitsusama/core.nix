//! What the other end last declared of its machine, kept through a short
//! silence about it.
//!
//! A link another machine dialled runs apart from that machine's node and
//! asks the node what it measures the machine to be; a node restarting,
//! or too busy to answer, isn't asked, so the end says its machine with
//! nothing declared. Taken as it is said, that machine would read for a
//! while as declaring no fence, and a carry ordered then would be refused
//! for ground the machine still stands on. So what it last declared is
//! kept, for [`KEPT_FOR`] at most, while it declares nothing, and dropped
//! after, since a machine that truly stops declaring itself must come to
//! read so. A declaration said again takes its place at once, whatever it
//! says, and so does an end saying its node answered declaring nothing,
//! as one whose declaration was taken away does: only a silence is kept
//! through.
//!
//! With it stands what each end's machine is taken for by what it
//! declares, as the link's own end ([`Here`]) and as the other's
//! ([`There`]).

use std::time::Duration;

use tokio::time::Instant;

use crate::declared::Declared;
use crate::guarded::Guarded;

/// How long what the other end last declared stands while it declares
/// nothing: a node's restart, or a few slow answers, and not much more.
pub(super) const KEPT_FOR: Duration = Duration::from_secs(10 * 60);

/// What this end's own machine is, as this end last said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Here {
    /// No node stands behind this end, as behind none a node or
    /// `mycelium link` runs, only a test's: it isn't judged, and carries
    /// what it was given with every end.
    Unjudged,
    /// Its node has yet to answer, no keep has gone by since the link
    /// opened and the other end has said nothing of a quest: it says
    /// nothing of one until either does.
    Asking,
    /// It has yet to say, as while its node is too slow to answer, and is
    /// taken for a worker until it does.
    Unsaid,
    /// It says that it always reaches a network, and this end's node
    /// has given no answer of the networks it guards: it is held to a
    /// worker's rules as one yet to say is, given no worker's
    /// standing, and stays so through a declaration that reads as
    /// nothing, as a worker does, until what it declares is judged by
    /// an answer.
    Held,
    /// It declares itself a worker ([`Declared::given_as_worker`]), or
    /// did when it last declared anything: a declaration that can't be
    /// read makes no worker a lasting machine.
    Worker,
    /// It declares itself no worker, or has declared nothing at all.
    Lasting,
}

impl Here {
    /// What an end is as its link opens, with a node `behind` it or
    /// not, linked with the end that `made` its machine or with
    /// another. A made machine's end waits on no keep: one that says it
    /// is a worker shares with its maker whatever either declares, and
    /// until its node says what it is, with a maker that declares no
    /// worker, or nothing.
    pub(super) const fn opening(behind: bool, made: bool) -> Self {
        match (behind, made) {
            (false, _) => Self::Unjudged,
            (true, true) => Self::Unsaid,
            (true, false) => Self::Asking,
        }
    }

    /// What the log calls it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Unjudged => "not judged",
            Self::Asking => "waiting on its node",
            Self::Unsaid => "undeclared",
            Self::Held => "held by a reach",
            Self::Worker => "a worker",
            Self::Lasting => "no worker",
        }
    }
}

/// What the other end's machine is taken for, by its own word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum There {
    /// It has yet to say its machine, which an end that takes facts does
    /// as the link opens.
    Unheard,
    /// It said its machine and never what that declares, as an end whose
    /// node is too slow to answer does, and nothing of a quest: it is
    /// waited on.
    Awaited,
    /// It went on to speak of a quest, still declaring nothing, and is
    /// served as a worker until it declares itself.
    Unsaid,
    /// It declared that it always reaches a network, and this end's
    /// node has given no answer of the networks it guards: it is
    /// served as one yet to declare itself is, and stays so through a
    /// declaration that reads as nothing, as a worker does, until
    /// what it declares is judged by an answer.
    Held,
    /// It declared itself a worker when it last declared anything: a
    /// declaration that reads as nothing after that makes it no more.
    Worker,
    /// It declares itself no worker, and that stands
    /// ([`DeclaredHeard`]).
    Lasting,
    /// It declares nothing that stands and was no worker by its last
    /// word: its node answered so, what it declared lapsed, or it takes
    /// no facts and so can say nothing.
    Nothing,
}

impl There {
    /// What the other end is as the link opens: one that takes `facts`
    /// has yet to say its machine, and one that takes none never will.
    pub(super) const fn opening(facts: bool) -> Self {
        if facts { Self::Unheard } else { Self::Nothing }
    }

    /// What the log calls it.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Unheard => "unheard",
            Self::Awaited => "waited on",
            Self::Unsaid => "undeclared",
            Self::Held => "held by a reach",
            Self::Worker => "a worker",
            Self::Lasting => "no worker",
            Self::Nothing => "declaring nothing",
        }
    }
}

/// What the other end last declared, and when, as one link heard it.
#[derive(Debug, Default)]
pub(super) struct DeclaredHeard {
    last: Option<(Declared, Instant)>,
    /// Whether what was last declared stands in for nothing now, so the
    /// log says so once each time it starts and once as it ends.
    standing_in: bool,
    /// Whether what it declared lapsed, or was taken away, since it last
    /// declared anything, so the log says when it declares itself again.
    dropped: bool,
}

impl DeclaredHeard {
    /// What `machine` is taken to declare, heard saying `said` at `now`,
    /// with whether its node answered declaring nothing: what it says,
    /// where it says anything; nothing, where its node answered so; and
    /// otherwise, through a silence, what it last said, while that is no
    /// older than [`KEPT_FOR`].
    pub(super) fn heard(
        &mut self,
        machine: &str,
        (said, answered_nothing): (Option<Declared>, bool),
        now: Instant,
    ) -> Option<Declared> {
        if let Some(declared) = said {
            if self.standing_in || self.dropped {
                said!("{machine} declares itself again");
            }
            self.standing_in = false;
            self.dropped = false;
            self.last = Some((declared.clone(), now));
            return Some(declared);
        }
        let (last, at) = self.last.as_ref()?;
        let since = now.saturating_duration_since(*at);
        if answered_nothing {
            said!(
                "{machine}'s node says it declares nothing of itself, so what it declared {}s \
                 ago is no longer taken for it",
                since.as_secs()
            );
            return self.drop_last();
        }
        if since > KEPT_FOR {
            said!(
                "{machine} has declared nothing of itself for {}s, so what it declared before \
                 is no longer taken for it",
                since.as_secs()
            );
            return self.drop_last();
        }
        if !self.standing_in {
            said!(
                "{machine} declares nothing of itself, as its node does while it restarts or \
                 can't answer, so what it declared {}s ago stands for up to {}s",
                since.as_secs(),
                KEPT_FOR.as_secs()
            );
            self.standing_in = true;
        }
        Some(last.clone())
    }

    /// Whether what the machine last declared stands in for nothing now.
    pub(super) fn standing_in(&self) -> bool {
        self.standing_in
    }

    /// Forgets what the machine declared, which is taken for it no longer.
    fn drop_last(&mut self) -> Option<Declared> {
        self.last = None;
        self.standing_in = false;
        self.dropped = true;
        None
    }
}

/// Whether a machine taken to declare `declared` is withheld the quests
/// above those shared with it: a worker is, and so is one declaring
/// nothing, and one whose last declaration is `standing_in` for nothing,
/// since what it declares now is unknown, though what it stands on for a
/// carry is kept.
pub(super) fn withheld_above(
    declared: Option<&Declared>,
    standing_in: bool,
    guarded: &Guarded,
) -> bool {
    standing_in || declared.is_none_or(|said| said.held_as_worker(guarded))
}

/// What this end's own machine is by what it `declared`: a worker
/// where it is given a worker's standing; held where it is only
/// held to a worker's rules, as a machine that says a reach is while
/// this end's node has given no answer of what it guards; and else
/// one of the person's lasting machines.
pub(super) fn here_as(declared: &Declared, guarded: &Guarded) -> Here {
    if declared.given_as_worker(guarded) {
        Here::Worker
    } else if declared.held_as_worker(guarded) {
        Here::Held
    } else {
        Here::Lasting
    }
}

/// What the other end's machine is by what it `declared`, by the
/// same two questions as [`here_as`]: one only held to a worker's
/// rules is shared with by a lasting machine as one yet to declare
/// itself is, and takes no carry as a worker beside one.
pub(super) fn there_as(declared: &Declared, guarded: &Guarded) -> There {
    if declared.given_as_worker(guarded) {
        There::Worker
    } else if declared.held_as_worker(guarded) {
        There::Held
    } else {
        There::Lasting
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Here, There};
    use super::*;
    /// A machine declaring a fence, though none of its kinds: enough to
    /// tell from one declaring nothing.
    fn fenced() -> Declared {
        Declared {
            fence: Some(std::collections::BTreeMap::new()),
            ..Declared::default()
        }
    }

    /// Nothing declared, through a silence.
    const SILENT: (Option<Declared>, bool) = (None, false);

    #[test]
    fn a_machine_declaring_nothing_for_a_while_keeps_what_it_declared() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);

        let restarting = declaring.heard("tern", SILENT, began + Duration::from_secs(30));

        assert_eq!(restarting, Some(fenced()));
    }

    #[test]
    fn what_a_machine_declared_stands_up_to_its_bound_and_not_past_it() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);

        let at_the_bound = declaring.heard("tern", SILENT, began + KEPT_FOR);
        let past_it = declaring.heard("tern", SILENT, began + KEPT_FOR + Duration::from_secs(1));

        assert_eq!((at_the_bound, past_it), (Some(fenced()), None));
    }

    #[test]
    fn a_silence_counts_from_the_last_declaration_not_the_last_silence() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);
        declaring.heard("tern", SILENT, began + Duration::from_secs(5 * 60));
        declaring.heard("tern", SILENT, began + Duration::from_secs(9 * 60));

        let gone = declaring.heard("tern", SILENT, began + KEPT_FOR + Duration::from_secs(1));
        let after = declaring.heard("tern", SILENT, began + KEPT_FOR + Duration::from_secs(2));

        assert_eq!((gone, after), (None, None));
    }

    #[test]
    fn a_machine_that_declares_again_is_taken_at_its_word() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);
        declaring.heard("tern", SILENT, began + Duration::from_secs(30));

        let unfenced = declaring.heard(
            "tern",
            (Some(Declared::default()), false),
            began + Duration::from_secs(60),
        );
        let then_silent = declaring.heard("tern", SILENT, began + Duration::from_secs(90));

        assert_eq!(
            (unfenced, then_silent),
            (Some(Declared::default()), Some(Declared::default())),
            "what it declares now replaces what it declared, kept through a silence after"
        );
    }

    #[test]
    fn a_node_answering_that_its_machine_declares_nothing_is_taken_at_its_word() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);

        let withdrawn = declaring.heard("tern", (None, true), began + Duration::from_secs(30));
        let then_silent = declaring.heard("tern", SILENT, began + Duration::from_secs(40));

        assert_eq!((withdrawn, then_silent), (None, None));
    }

    #[test]
    fn a_machine_never_heard_declaring_declares_nothing() {
        let mut declaring = DeclaredHeard::default();

        assert_eq!(declaring.heard("tern", SILENT, Instant::now()), None);
    }

    #[test]
    fn quests_above_stay_withheld_while_a_declaration_stands_in() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        let declared = declaring.heard("tern", (Some(fenced()), false), began);
        assert!(
            !withheld_above(
                declared.as_ref(),
                declaring.standing_in(),
                &Guarded::of(&[])
            ),
            "a peer declaring itself is shared quests above"
        );

        let kept = declaring.heard("tern", SILENT, began + Duration::from_secs(30));

        assert!(
            kept.is_some()
                && withheld_above(kept.as_ref(), declaring.standing_in(), &Guarded::of(&[])),
            "kept for a carry, it is withheld them while it says nothing"
        );
    }

    #[test]
    fn declaring_again_ends_the_stand_in_so_quests_above_are_shared_again() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);
        declaring.heard("tern", SILENT, began + Duration::from_secs(30));

        let again = declaring.heard(
            "tern",
            (Some(fenced()), false),
            began + Duration::from_secs(60),
        );

        assert!(
            !declaring.standing_in()
                && !withheld_above(again.as_ref(), declaring.standing_in(), &Guarded::of(&[])),
            "a peer that declares itself again is no longer withheld quests above"
        );
    }

    #[test]
    fn a_node_answering_nothing_while_a_declaration_stands_in_ends_it() {
        let mut declaring = DeclaredHeard::default();
        let began = Instant::now();
        declaring.heard("tern", (Some(fenced()), false), began);
        declaring.heard("tern", SILENT, began + Duration::from_secs(30));

        let withdrawn = declaring.heard("tern", (None, true), began + Duration::from_secs(40));

        assert_eq!(
            (withdrawn, declaring.standing_in()),
            (None, false),
            "what stood in for a silence goes once the node answers declaring nothing"
        );
        assert!(
            withheld_above(None, declaring.standing_in(), &Guarded::of(&[])),
            "declaring nothing, it is still withheld quests above"
        );
    }

    /// What a machine that always reaches `cove`, costs nothing and
    /// never leaves declares: a worker by its reach or not at all.
    fn reaching_cove() -> Declared {
        Declared {
            reach: vec!["cove".to_owned()],
            ..Declared::default()
        }
    }

    // A lead's rulings of 11 and 12 December 2026: held to a worker's
    // rules, a machine that says a reach is withheld the quests above
    // where this end's node gave no answer of what it guards, since
    // the network may be one it guards.
    #[test]
    fn a_machine_that_says_a_reach_is_withheld_quests_above_where_no_node_answered() {
        let said = reaching_cove();
        assert!(
            !withheld_above(Some(&said), false, &Guarded::of(&[])),
            "one of the person's own to a node that guards nothing"
        );
        assert!(
            withheld_above(Some(&said), false, &Guarded::of_no_node()),
            "held as a worker where no node answered"
        );
    }

    /// Skiff's end of a link with a machine that didn't make it,
    /// once skiff has said that it declares `own` and the other end
    /// that it declares `other`, each judged by `guarded`.
    fn taken(own: &Declared, other: &Declared, guarded: &Guarded) -> super::super::Homed {
        use super::super::{Here, Homed, Reached, There};
        let mut skiff = crate::placement::tests::machine("skiff", "linux", 60, &[]);
        skiff.declared = Some(own.clone());
        let (here, there) = (Here::Asking, There::Unheard);
        let mut homed = Homed::new(true, here, there, false, Reached::AsItDeclares);
        homed.said(&skiff, guarded);
        homed.heard(Some(other), false, guarded);
        homed
    }

    // The same rulings, and our council 000016: an end takes a
    // machine that says a reach, its own or the other end's, as a
    // worker only where its node named that network or the source
    // names it, and else where its node gave no answer as held by
    // its reach, which is a thing of
    // its own: the log's word for it names neither a worker nor one
    // yet to declare itself, since it declared itself in full and
    // the answer waited on is the end's own node's.
    #[test]
    fn an_end_takes_a_machine_that_says_a_reach_as_held_where_its_node_gave_no_answer() {
        let words = |guarded: &Guarded| {
            let homed = taken(&reaching_cove(), &reaching_cove(), guarded);
            (homed.here.word(), homed.there.word())
        };
        assert_eq!(
            words(&Guarded::of(&["cove"])),
            ("a worker", "a worker"),
            "workers both to a node that named the network"
        );
        assert_eq!(
            words(&Guarded::of(&[])),
            ("no worker", "no worker"),
            "the person's own to a node that guards nothing"
        );
        assert_eq!(
            words(&Guarded::of_no_node()),
            ("held by a reach", "held by a reach"),
            "held, each, where no node answered"
        );
    }

    // Our council 000016: taken as one yet to declare itself, a
    // machine held by its reach fell to one of the person's own at
    // the next declaration that read as nothing, as one that can't
    // be read does, where a worker stays a worker. It stays held
    // through that, on either side, and is judged again by what it
    // next declares once an answer is held.
    #[test]
    fn a_machine_held_by_its_reach_stays_held_through_a_declaring_that_reads_as_nothing() {
        let (unanswered, free) = (Guarded::of_no_node(), Guarded::of(&[]));
        let mut homed = taken(&reaching_cove(), &reaching_cove(), &unanswered);
        let mut skiff = crate::placement::tests::machine("skiff", "linux", 60, &[]);
        (skiff.declared, skiff.declares_nothing) = (None, true);
        homed.said(&skiff, &unanswered);
        homed.heard(None, true, &unanswered);
        assert_eq!(
            (homed.here.word(), homed.there.word()),
            ("held by a reach", "held by a reach"),
            "a declaration that reads as nothing frees neither"
        );
        homed.said(&skiff, &free);
        homed.heard(None, true, &free);
        assert_eq!(
            (homed.here.word(), homed.there.word()),
            ("held by a reach", "held by a reach"),
            "nor does an answer, until a declaration is read to judge by it"
        );
        (skiff.declared, skiff.declares_nothing) = (Some(reaching_cove()), false);
        homed.said(&skiff, &free);
        homed.heard(Some(&reaching_cove()), false, &free);
        assert_eq!(
            (homed.here.word(), homed.there.word()),
            ("no worker", "no worker"),
            "and each is the person's own once it declares its reach to a node that guards none"
        );
    }

    // The same council: each line an end says of a machine held by
    // its reach names the answer waited on, its own node's. A
    // lasting machine shares with a held one, in a way of its own,
    // so the link ends to begin again once that machine is known
    // for a worker (our council 000017); a held end shares all with
    // a lasting machine; two held ends share nothing.
    #[test]
    fn an_end_says_of_a_machine_held_by_its_reach_whose_answer_is_waited_on() {
        let unanswered = Guarded::of_no_node();
        let (plain, held) = (Declared::default(), reaching_cove());

        let lasting = taken(&plain, &held, &unanswered);
        let began = begins_said(&lasting);
        let shares = "tern says it always reaches a network and skiff's node has given no answer \
                      of the networks it guards, so until tern says what it declares after an \
                      ask of that node has read an answer it is shared only the quests given \
                      to it, and of what it says of one only what it was given to write is \
                      taken, as with a worker, though no quest it names is taken up as one it \
                      began; the link ends to begin again where that answer makes it a worker \
                      or one of the person's own";
        assert_eq!(
            began.as_deref(),
            Some(shares),
            "a lasting machine shares with a held one, and says whose answer is waited on"
        );
        let named = taken(&plain, &held, &Guarded::of(&["cove"]));
        assert!(
            named.now().is_some() && named.now() != lasting.now(),
            "otherwise than with one its node's answer makes a worker, so the link moves then"
        );
        let to_lasting = taken(&held, &plain, &unanswered);
        let began = begins_said(&to_lasting);
        assert!(
            began
                .as_ref()
                .is_some_and(|said| said.contains("whose node has yet to say what it guards")),
            "a held end shares with a lasting machine, said as a held end's: {began:?}"
        );
        let mut both = taken(&held, &held, &unanswered);
        let apart = apart_told(&mut both);
        let shares_none = "skiff says it always reaches a network and skiff's node has given no \
                           answer of the networks it guards, so skiff's end is held to a \
                           worker's rules and shares no quest with tern, which skiff doesn't \
                           take for one of the person's lasting machines, and is judged again \
                           by what skiff declares at the first keep of this link after an ask \
                           of that node reads an answer, or as tern says what it declares";
        assert!(
            both.now().is_none() && apart.as_deref() == Some(shares_none),
            "two held ends share nothing, the log saying whose answer is waited on: {apart:?}"
        );
    }

    /// What an end taken as `here` and `there`, of a link whose
    /// other end `made` this machine or didn't, answers each thing
    /// it is asked, by the name of what asks it, once it has settled
    /// how it carries, so what reads its course answers by it. Every
    /// function of `Homed` that asks and moves nothing is named
    /// here: a source case holds this list to the source.
    fn answers(here: Here, there: There, made: bool) -> Vec<(&'static str, String)> {
        use super::super::asks::quests::stands_beside;
        use super::super::{Homed, Reached, sends_a_quest};
        let mut homed = Homed::new(true, here, there, made, Reached::AsItDeclares);
        homed.settle();
        let said = |answer: &dyn std::fmt::Debug| format!("{answer:?}");
        vec![
            ("now", said(&homed.now())),
            ("shares", said(&homed.now().is_some())),
            ("apart", said(&homed.apart())),
            ("hands_nothing", said(&homed.hands_nothing())),
            ("passing", said(&homed.passing())),
            ("marks_heard", said(&homed.marks_heard())),
            (
                "may_be_kept_as_a_workers",
                said(&homed.may_be_kept_as_a_workers()),
            ),
            ("tells_few", said(&homed.tells_few())),
            (
                "reads_all",
                said(&(homed.reads_all(false), homed.reads_all(true))),
            ),
            (
                "tells_talks",
                said(&(homed.tells_talks(false), homed.tells_talks(true))),
            ),
            ("keeps_few", said(&homed.keeps_few())),
            ("unheard", said(&homed.unheard())),
            ("hears_a_worker", said(&homed.hears_a_worker())),
            ("keeps_copies", said(&homed.keeps_copies())),
            ("siblings", said(&homed.siblings())),
            ("told_as_beside", said(&told_beside(&homed))),
            ("works_here", said(&homed.works_here())),
            ("both_work", said(&homed.both_work())),
            ("refuses_asks", said(&homed.refuses_asks())),
            ("over", said(&homed.over())),
            ("sends_a_quest", said(&sends_a_quest(here, true))),
            (
                "stands_beside",
                said(&stands_beside((here, there), made, true)),
            ),
        ]
    }

    /// Whether `homed` tells the other end each session as a worker
    /// beside it reads one.
    fn told_beside(homed: &super::super::Homed) -> bool {
        homed.told_as_beside()
    }

    /// What skiff's log is told as `homed` begins to share quests
    /// with tern, where it does.
    fn begins_said(homed: &super::super::Homed) -> Option<String> {
        (homed.now()).and_then(|carrying| homed.began_said(carrying, "skiff", "tern"))
    }

    /// What skiff's log is told of why `homed` shares no quest with
    /// tern.
    fn apart_told(homed: &mut super::super::Homed) -> Option<String> {
        homed.apart_said("skiff", "tern")
    }

    /// The names of what `held` and `unsaid`, two ends alike but for
    /// one taking, answer otherwise.
    fn differ(
        held: &[(&'static str, String)],
        unsaid: &[(&'static str, String)],
    ) -> Vec<&'static str> {
        let unlike = held
            .iter()
            .zip(unsaid)
            .filter(|(held, unsaid)| held != unsaid);
        unlike.map(|((name, _), _)| *name).collect()
    }

    // A lead's ruling of 12 December 2026 and the link keeper's
    // read: a machine held by its reach is not known to be a
    // worker, which is what an end yet to hear what a machine
    // declares takes it for. Written wherever that is and nowhere a
    // worker stands without it, it opens nothing a worker's standing
    // opens: sharing as the machine's maker, ways, a room beside,
    // lends, a sibling proven by a dial. So at every end, made or
    // not, and beside each thing the other end may be, what a held
    // end answers is what one yet to hear answers, but for six
    // that close: it refuses what a worker's end refuses of an end
    // not known to be lasting, so holds that end's words until it
    // says its machine, and it keeps no word said back under a
    // worker's label; and it tells no more of its sessions than a
    // worker tells, each as a worker beside reads one, and keeps no
    // more of a worker's. And what an end answers of a machine held
    // is what it answers of one yet to say what it declares, but
    // that a lasting machine shares with it in a way of its own,
    // and that a worker, or an end held as it is, tells it few and
    // as a worker beside reads them.
    #[test]
    fn a_machine_held_by_its_reach_is_asked_and_answered_as_one_not_known_to_be_a_worker() {
        let held = taken(&reaching_cove(), &reaching_cove(), &Guarded::of_no_node());
        let (ours, theirs) = (held.here, held.there);
        let theres = [There::Unheard, There::Awaited, There::Unsaid, theirs];
        let theres = theres
            .into_iter()
            .chain([There::Worker, There::Lasting, There::Nothing]);
        let closes = ["may_be_kept_as_a_workers", "unheard", "refuses_asks"];
        let closes = closes
            .into_iter()
            .chain(["tells_few", "keeps_few", "told_as_beside"]);
        let closes: Vec<&str> = closes.collect();
        let mut differed = std::collections::BTreeSet::new();
        for (there, made) in theres.flat_map(|there| [(there, false), (there, true)]) {
            let unlike = differ(
                &answers(ours, there, made),
                &answers(Here::Unsaid, there, made),
            );
            assert!(
                unlike.iter().all(|name| closes.contains(name)),
                "a held end beside {there:?}, made {made}, answers otherwise: {unlike:?}"
            );
            differed.extend(unlike);
        }
        assert_eq!(
            differed,
            closes.into_iter().collect(),
            "and each of the six closes somewhere"
        );
        let heres = [Here::Unjudged, Here::Asking, Here::Unsaid, ours];
        let heres = heres.into_iter().chain([Here::Worker, Here::Lasting]);
        for (here, made) in heres.flat_map(|here| [(here, false), (here, true)]) {
            let unlike = differ(
                &answers(here, theirs, made),
                &answers(here, There::Unsaid, made),
            );
            let own_way = match (here, made) {
                (Here::Lasting, _) => vec!["now"],
                (Here::Worker | Here::Held, false) => vec!["tells_few", "told_as_beside"],
                _ => Vec::new(),
            };
            assert_eq!(
                unlike, own_way,
                "an end taken as {here:?}, made {made}, answers otherwise of a held machine"
            );
        }
    }

    // The same ruling's sixth term. One yet to declare itself waits
    // a minute at five places, and a held machine may wait at each
    // as long as its link stands, so what waits at each is bounded
    // or kept nowhere: the words its machine heard, no more than
    // 4096 read again a minute and the rest set aside, each kept
    // for the next link as this one ends (`messages/sent/
    // held_back.rs`); the lines it owes again, 4096 remembered an
    // hour each (`ahead.rs`); the ways its maker said, 256 of 4096
    // bytes, a later saying of one machine in place of the earlier
    // (`ways_passed.rs`); the talks the other asked to follow, the
    // last list said alone; and of a quest nothing, but that some
    // word of one was let go. This holds that a held end waits at
    // each as one yet to declare does, by what it answers there, so
    // an arm that has it wait otherwise meets those bounds here.
    #[test]
    fn a_held_end_waits_at_each_of_the_five_places_one_yet_to_declare_itself_waits() {
        use super::super::{Homed, Reached};
        let held = taken(&reaching_cove(), &reaching_cove(), &Guarded::of_no_node()).here;
        let waits = [
            ("passing", "Unsettled"),
            ("marks_heard", "true"),
            ("works_here", "None"),
            ("tells_talks", "(false, false)"),
            ("now", "None"),
        ];
        let beside_a_worker = answers(held, There::Worker, false);
        let undeclared = answers(Here::Unsaid, There::Worker, false);
        for (place, waiting) in waits {
            let at = |answers: &[(&'static str, String)]| {
                let found = answers.iter().find(|(asked, _)| *asked == place);
                found.map(|(_, answer)| answer.clone())
            };
            let waiting = Some(waiting.to_owned());
            assert_eq!(at(&beside_a_worker), waiting, "{place}, of a held end");
            assert_eq!(at(&undeclared), waiting, "{place}, of one yet to declare");
        }
        let mut homed = Homed::new(true, held, There::Worker, false, Reached::AsItDeclares);
        let first = homed.lets_go();
        let kept = format!("{homed:?}");
        let again = (0..1000).any(|_| homed.lets_go());
        assert!(
            first && !again && format!("{homed:?}") == kept,
            "of a quest an end that waits keeps one mark, however much it lets go: {kept}"
        );
    }

    // Our council 000017: a held end refused nothing a held sibling
    // asked, where an answer naming the network would have had it
    // refuse all. Held to a worker's rules, it refuses what an end
    // that didn't make it and isn't known to be lasting asks: one
    // held by its reach here, and each other such end in `taken.rs`.
    #[test]
    fn a_held_end_refuses_what_a_held_end_asks_of_it_unless_that_end_made_it() {
        let unanswered = Guarded::of_no_node();
        let (plain, held) = (Declared::default(), reaching_cove());
        let paid = Declared {
            costs_money: true,
            ..Declared::default()
        };
        let refuses =
            |own: &Declared, other: &Declared| taken(own, other, &unanswered).refuses_asks();
        assert!(refuses(&held, &held), "a held end, of a held one");
        assert!(refuses(&paid, &held), "a worker's end, of a held one");
        assert!(!refuses(&held, &plain), "and nothing of a lasting machine");
        assert!(
            !refuses(&plain, &held),
            "nor does a lasting machine, which weighs by the way in"
        );
        let mut made = taken(&held, &held, &unanswered);
        made.made = true;
        assert!(
            !made.refuses_asks(),
            "nor a held end of the end that made it"
        );
    }
}
