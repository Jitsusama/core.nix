//! The history's keeper: the one thread that writes it, and which of
//! telling the watches and keeping the history a burst of changes does
//! first.
//!
//! A burst that holds an arrival is kept before any watch is told of
//! it, so a notice the shell has been told of is already on the disk:
//! one shown and then lost to a stop would be on no screen and in no
//! history. Any other burst is told first and kept after. What Joel
//! does with a notice, a sender taking one back and a sender's daemon
//! answering for one each change a notice already kept, and the row he
//! pressed otherwise waits on the whole history reaching the disk
//! before it's drawn again: at its thousand kept and with the daemon
//! alone, 17 to 55 ms of each let-go were the history's text being
//! made and laid, before any watch was told (2026-12-18).
//!
//! Either way the history is written with the state unlocked: its text
//! is made under the lock and laid on the keeper's own thread, so an ask
//! of the shell's never waits on the disk. What's handed while one is
//! being laid is laid once, the newest, and a text the same as the last
//! laid isn't laid again, as a watch beginning changes nothing kept.
//!
//! Known wrong: a stop between the telling and the keeping loses what
//! was told in between, his acts, a sender's withdrawals and a daemon's
//! answers since the last text was laid, so a notice he let go stands
//! open again at the next start, though its sender was told it closed.
//! No arrival is lost so, and nothing the history held before.

use std::sync::{Mutex, PoisonError, mpsc};
use std::thread::JoinHandle;

use crate::daemon::State;
use crate::store;

/// A text of the history for the keeper's thread to lay, and who waits
/// to hear it's laid.
struct Handed {
    text: String,
    laid: Option<mpsc::Sender<()>>,
}

/// The history's keeper. Dropped, it lays what it was handed and ends.
pub struct Keeper {
    hands: Option<mpsc::Sender<Handed>>,
    writer: Option<JoinHandle<()>>,
}

impl Keeper {
    /// A keeper of the history in `file`, which says in the journal
    /// each time it can't be written.
    pub fn over(file: std::path::PathBuf) -> Keeper {
        Keeper::laying(move |text| match store::lay(&file, text) {
            Ok(()) => true,
            Err(why) => {
                eprintln!("notices: can't write {}: {why}", file.display());
                false
            }
        })
    }

    /// A keeper that lays each text with `lay`, which answers whether
    /// it's laid: one that isn't is laid again when next handed, the
    /// same or not.
    pub fn laying(lay: impl FnMut(&str) -> bool + Send + 'static) -> Keeper {
        let (hands, handed) = mpsc::channel();
        Keeper {
            hands: Some(hands),
            writer: Some(std::thread::spawn(move || write(&handed, lay))),
        }
    }

    /// Hands the keeper's thread the history's text to lay, waiting until
    /// it's laid where `waits`. A text that couldn't be made is said and
    /// nothing is handed, and a thread that's gone is said, since
    /// nothing is kept from then on.
    fn hand(&self, text: std::io::Result<String>, waits: bool) {
        let text = match text {
            Ok(text) => text,
            Err(why) => return eprintln!("notices: can't write the history: {why}"),
        };
        let (laid, hears) = mpsc::channel();
        let handed = Handed {
            text,
            laid: waits.then_some(laid),
        };
        let taken = self.hands.as_ref().map(|hands| hands.send(handed));
        let kept = matches!(taken, Some(Ok(()))) && (!waits || hears.recv().is_ok());
        if !kept {
            eprintln!("notices: the history's writer is gone, so nothing more is kept");
        }
    }

    /// Does one burst of changes: takes what's to be told of it from the
    /// state, with `take`, tells it, with `tell`, and keeps the history,
    /// in the order the burst asks.
    pub fn turn<T>(
        &self,
        state: &Mutex<State>,
        take: impl FnOnce(&mut State) -> T,
        tell: impl FnOnce(T),
    ) {
        let held = || state.lock().unwrap_or_else(PoisonError::into_inner);
        // What's told of an arrival is taken under the lock its text is
        // made under, so no watch is told of one that came after the
        // text and isn't in it.
        let (taken, arrived) = {
            let mut held = held();
            let arrived = std::mem::take(&mut held.arrived);
            let text = arrived.then(|| store::text(&held.holding));
            (take(&mut held), text)
        };
        if let Some(text) = arrived {
            self.hand(text, true);
            tell(taken);
        } else {
            tell(taken);
            // One that arrived since is in this text, and is kept again
            // before it's told, at its own burst.
            let text = store::text(&held().holding);
            self.hand(text, false);
        }
    }
}

impl Drop for Keeper {
    fn drop(&mut self) {
        drop(self.hands.take());
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

/// Lays each text handed, for as long as there's a keeper to hand one:
/// of those handed while one was laid, the newest alone, and none the
/// same as the last laid. Everyone waiting on one handed is told once
/// the newest is dealt with, laid or not, as a history that can't be
/// written holds no notice back from the screen.
fn write(handed: &mpsc::Receiver<Handed>, mut lay: impl FnMut(&str) -> bool) {
    let mut last: Option<String> = None;
    while let Ok(first) = handed.recv() {
        let mut waiting: Vec<mpsc::Sender<()>> = first.laid.into_iter().collect();
        let mut newest = first.text;
        for next in handed.try_iter() {
            newest = next.text;
            waiting.extend(next.laid);
        }
        if last.as_deref() != Some(newest.as_str()) && lay(&newest) {
            last = Some(newest);
        }
        for laid in waiting {
            let _ = laid.send(());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::*;
    use crate::daemon::Sent;
    use crate::held::Holding;
    use crate::judged::Judge;

    /// What was done, in the order it was: each telling, and each text
    /// laid by how many notices it holds open.
    type Done = Arc<Mutex<Vec<String>>>;

    fn state(name: &str) -> Mutex<State> {
        // A folder that's never made: nothing here reads Quiet's file
        // but to find none, and no notice comes with pixels to write.
        let folder = std::env::temp_dir().join(format!("notices-keeper-{name}"));
        Mutex::new(State::new(
            Holding::default(),
            Judge::default(),
            folder.join("quiet"),
            folder.join("pictures"),
        ))
    }

    /// A keeper that lays nothing on a disk, and says in `done` what
    /// each text it was handed keeps open.
    fn keeper(done: &Done) -> Keeper {
        let done = Arc::clone(done);
        Keeper::laying(move |text| {
            let kept: Value = serde_json::from_str(text).expect("the history's text reads");
            let notices = kept["notices"].as_array().expect("its notices");
            let open = notices.iter().filter(|one| one["live"] == true).count();
            done.lock().expect("done").push(format!("kept {open} open"));
            true
        })
    }

    /// One burst, which tells nothing but that it told.
    fn turn(keeper: &Keeper, state: &Mutex<State>, done: &Done) {
        let told = || done.lock().expect("done").push("told".to_owned());
        keeper.turn(state, |_| (), |()| told());
    }

    /// One burst, as `turn`, and the keeper's thread waited for after
    /// it, so the next burst's telling can't come before this one's
    /// keeping: the text as it stands is handed again, which is laid
    /// once however the thread takes the two.
    fn turn_kept(keeper: &Keeper, state: &Mutex<State>, done: &Done) {
        turn(keeper, state, done);
        let text = store::text(&state.lock().expect("the state").holding);
        keeper.hand(text, true);
    }

    fn arrives(state: &Mutex<State>, summary: &str) -> u32 {
        let sent = Sent {
            app: "kitty".into(),
            summary: summary.into(),
            expire: -1,
            ..Sent::default()
        };
        state.lock().expect("the state").notify(sent, 10)
    }

    fn asked(state: &Mutex<State>, ask: &Value) {
        let (answer, changed) = state.lock().expect("the state").ask(ask, 20);
        assert_eq!(answer["done"], true, "{ask} was refused");
        assert!(changed, "{ask} changed nothing");
    }

    fn done_by(keeper: Keeper, done: &Done) -> Vec<String> {
        drop(keeper);
        done.lock().expect("done").clone()
    }

    #[test]
    fn an_arrival_is_kept_before_its_told_and_what_he_does_with_one_is_told_first() {
        let (state, done) = (state("order"), Done::default());
        let keeper = keeper(&done);
        let (first, second) = (arrives(&state, "First"), arrives(&state, "Second"));
        turn_kept(&keeper, &state, &done);
        // Each of his acts, and its sender taking one back, changes one
        // already kept, so none waits on the disk to be told.
        asked(&state, &json!({"ask": "mark", "notices": [first]}));
        turn_kept(&keeper, &state, &done);
        asked(&state, &json!({"ask": "dismiss", "notices": [first]}));
        turn_kept(&keeper, &state, &done);
        state.lock().expect("the state").withdraw(second, 30);
        turn_kept(&keeper, &state, &done);
        // A burst that holds an arrival among his acts is an arrival's.
        let third = arrives(&state, "Third");
        asked(&state, &json!({"ask": "dismiss", "notices": [third]}));
        let fourth = arrives(&state, "Fourth");
        turn_kept(&keeper, &state, &done);
        asked(&state, &json!({"ask": "dismiss", "notices": [fourth]}));
        turn_kept(&keeper, &state, &done);
        assert_eq!(
            done_by(keeper, &done),
            [
                "kept 2 open",
                "told",
                // Read, which closes nothing, then let go, then taken back.
                "told",
                "kept 2 open",
                "told",
                "kept 1 open",
                "told",
                "kept 0 open",
                "kept 1 open",
                "told",
                "told",
                "kept 0 open",
            ]
        );
    }

    #[test]
    fn a_burst_that_changes_nothing_kept_is_told_and_writes_nothing() {
        let (state, done) = (state("same"), Done::default());
        let keeper = keeper(&done);
        arrives(&state, "First");
        turn(&keeper, &state, &done);
        // As a watch beginning or the desktop's entries changing is.
        turn(&keeper, &state, &done);
        turn(&keeper, &state, &done);
        let done = done_by(keeper, &done);
        assert_eq!(done, ["kept 1 open", "told", "told", "told"]);
    }

    #[test]
    fn those_handed_while_one_is_laid_are_laid_once_the_newest() {
        let (laying, begun) = mpsc::channel();
        let (go_on, goes_on) = mpsc::channel::<()>();
        let laid = Done::default();
        let keeper = {
            let laid = Arc::clone(&laid);
            Keeper::laying(move |text| {
                let _ = laying.send(());
                let _ = goes_on.recv();
                laid.lock().expect("laid").push(text.to_owned());
                true
            })
        };
        keeper.hand(Ok("one".into()), false);
        begun.recv().expect("the first is being laid");
        for text in ["two", "three", "four"] {
            keeper.hand(Ok(text.into()), false);
        }
        drop(go_on);
        assert_eq!(done_by(keeper, &laid), ["one", "four"]);
    }

    #[test]
    fn one_that_couldnt_be_laid_is_laid_when_next_handed_and_holds_no_telling_back() {
        let done = Done::default();
        let keeper = {
            let (done, mut full) = (Arc::clone(&done), true);
            Keeper::laying(move |_| {
                let laid = !std::mem::take(&mut full);
                let said = if laid { "kept" } else { "couldn't keep" };
                done.lock().expect("done").push(said.to_owned());
                laid
            })
        };
        let state = state("full");
        arrives(&state, "First");
        turn(&keeper, &state, &done);
        turn(&keeper, &state, &done);
        let done = done_by(keeper, &done);
        assert_eq!(done, ["couldn't keep", "told", "told", "kept"]);
    }
}
