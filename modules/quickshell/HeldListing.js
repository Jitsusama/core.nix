.pragma library

// How a listing of what is held on this machine ended, as Sessions.qml
// reads one before it begins a session beside what may be held already
// (SessionStarts.js's holdsAsked asks it, and holdResuming reads the
// holds it names).

// Why a listing that printed `listed`, and whose program ended as
// `ended`, tells nothing of what is held, and "" where it tells: it had
// no answer (null), or it ended as other than done and so listed none,
// or fewer than are held, as the node's does where its folder of holds
// can't be read (77). Read by its words alone, such a listing said
// nothing is held, and a second session was begun beside one held
// still. One whose end isn't said, as one that couldn't be run at all
// tells none, is read by its words.
function unlisted(listed, ended) {
    if (listed === null) {
        return "what is held here listed to no answer";
    }
    return typeof ended === "number" && ended !== 0
        ? `the listing of what is held here failed, ending ${ended}` : "";
}
