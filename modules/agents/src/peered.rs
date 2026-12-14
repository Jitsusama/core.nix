//! The daemon's own asks that are answered by the connection each came
//! on (daemon-serve's `peered`), so what only the shell may ask is told
//! apart from what any program of the account sends the socket.

use std::path::PathBuf;
use std::sync::{Arc, mpsc};

use daemon_serve::serve::Shared;
use serde_json::json;

use crate::asker;
use crate::clock;
use crate::named;
use crate::offers;
use crate::places;
use crate::said::Said;
use crate::sources::Heard;
use crate::sprout;
use crate::starts::{self, Keeping, Starts};
use crate::starts_stopped;

/// Start New Work, asked of `node` for the shell or a portal, and where
/// it can begin, whether the cloud can take it and Let Them Start, asked
/// only for the shell, each told apart by the connection it came on,
/// so no agent lifts the stop Joel put on their starts or reads his
/// places; what the node says of the starts once they're let start is
/// `stood` at once, rather than at the next poll. Feedback, a sprout,
/// the places and letting them start wait on the node, so none holds up
/// an ask after it. Each start the shell names by a
/// token is kept on disk before the node is asked, its end before the
/// shell hears it, and its told before that's answered, until the shell
/// says it told Joel its end (starts.rs), so neither a restart of the
/// shell nor one of this daemon ends it untold or tells it twice. The
/// loop is told each change, to serve the starts' records anew.
pub fn sprouts_for_the_shell(
    shared: &Shared,
    node: Option<PathBuf>,
    keeping: Keeping,
    told: mpsc::Sender<Heard>,
    (stood, words): (Arc<starts_stopped::Told>, Said),
) {
    shared.peered(
        &[
            sprout::ASK,
            places::ASK,
            offers::ASK,
            starts::TOLD,
            starts::KEPT,
            starts_stopped::ASK,
        ],
        Box::new(move |said, stream| {
            if said["ask"] == places::ASK {
                return Some(places::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == offers::ASK {
                return Some(offers::answer(|| asker::the_shell(stream), node.as_deref()));
            }
            if said["ask"] == starts_stopped::ASK {
                let (answer, now) =
                    starts_stopped::answer(asker::the_shell(stream), node.as_deref(), &words);
                if let Some(now) = now {
                    stood.tell(now);
                }
                return Some(answer);
            }
            // Whether the change reached the disk: a start or its end is
            // answered either way, the shell being told as it would be with
            // no file, but a told isn't taken, so the shell sends it again
            // rather than a restart serving it a second time.
            let keep = |change: &dyn Fn(&mut Starts)| {
                let kept = keeping.change(change);
                if let Err(why) = &kept {
                    eprintln!("agents: can't keep {}: {why}", starts::FILE);
                }
                let _ = told.send(Heard::StartsMoved);
                kept
            };
            if said["ask"] == starts::KEPT {
                return Some(json!({"kept": keeping.kept(&starts::told_of(said))}));
            }
            let asker = asker::the_shell(stream);
            if said["ask"] == starts::TOLD {
                return Some(match asker {
                    Ok(()) => {
                        let tokens = starts::told_of(said);
                        match keep(&|kept: &mut Starts| kept.told(&tokens)) {
                            Ok(()) => json!({"told": tokens.len()}),
                            Err(why) => json!({"error": {"code": "unkept",
                                "message": format!("can't keep {}: {why}", starts::FILE)}}),
                        }
                    }
                    Err(why) => json!({"error": {"code": "untold", "message": why}}),
                });
            }
            // Only the shell's are kept, so no other program fills the file.
            let token = asker.as_ref().ok().and_then(|()| starts::token_of(said));
            if let Some(token) = &token {
                let at = clock::now_ms();
                let _ = keep(&|kept: &mut Starts| kept.begun(token, at));
            }
            let answer = sprout::answer(said, asker::surface(asker, stream), node.as_deref());
            if let Some(token) = &token {
                let _ = keep(&|kept: &mut Starts| kept.ended(token, &answer));
            }
            Some(answer)
        }),
    );
    // Told asks the shell's systemd who the shell is, as a sprout does.
    // An answer waits on the node up to acts.rs's PATIENCE, so queued
    // behind the shell's other acts it could come back after the Talk lets
    // a second go (TalkAnswers.js's SENT_STANDS_MS). A search of the
    // mycelium's places waits on the loop (asks.rs), and would hold the
    // next letter's search and a star behind it.
    shared.slow(&[
        "answer",
        "feedback",
        "search",
        named::ASK,
        sprout::ASK,
        places::ASK,
        offers::ASK,
        starts::TOLD,
        starts_stopped::ASK,
    ]);
}
