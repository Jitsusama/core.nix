// How long a secret ask's line was on Joel's screen when he said yes, which
// the yes tells the daemon, so that a yes made faster than a line can be read
// is refused as unread (the passwords daemon's least_shown_ms). Counted from
// the first frame niri presented with the line selected in this opening, the
// line Joel reads and acts on, so never longer than it was in front of him.
// A yes whose line no frame presented, or whose line changed since, says no
// time at all; one made while the launcher is walked from outside, as its
// IPC's do and run walk it, isn't sent, since only Joel's own key press on
// the drawn line grants an ask, and any process running as him reaches the
// IPC. A process that can type into niri itself, through its virtual
// keyboard, can give the key too; the agents' fence keeps them off it
// (modules/pi/fence-display), and anything outside the fence can already
// do whatever Joel can.
.pragma library

// What a yes says of its line, which only the launcher may say.
const stampedFields = ["shown", "opening"];

// Return, which answers a line rather than reads it.
const answering = /^(.*\+)?(Return|Enter)$/;

// Whether a key, by its name, answers a line rather than reads it.
function answers(name) {
    return answering.test(name);
}

// What the keys Joel pressed since they were last read, by name and oldest
// first, do to the selected ask's line: "arms" where the last only moved
// over the rows (`moved`, the launcher taking it as a move there, as j and
// Down are, even where nothing can move, and never on the find, where Up
// and Down are a terminal's history too), so the line is timed from its
// next frame; "passes" for Return, which leaves it as it was; and "resets"
// for any other, typing above all, and for any key but Return before the
// last, whose move is no longer known, so its time starts again only from
// a move after it. A line is timed only from his own key, since a launcher
// opened from outside, as any process running as him may, could have its
// next keys be his, typed into another window (ISXEG8, 2026-11-17).
function keyed(names, moved) {
    const last = names[names.length - 1] ?? "";
    if (!names.slice(0, -1).every(answers)) {
        return "resets";
    }
    if (answers(last)) {
        return "passes";
    }
    return moved ? "arms" : "resets";
}

// The frames seen, by the row's key, each the line's digest and when the
// first frame with it selected reached the screen; a new digest starts the
// count again. Returns the same object when nothing changed, so a binding
// that holds it isn't told.
function noted(seen, key, digest, at) {
    if (seen[key]?.digest === digest) {
        return seen;
    }
    const next = Object.assign({}, seen);
    next[key] = { digest, at };
    return next;
}

// The frames seen, keeping only the selected row's, so a line left and come
// back to counts again from its return rather than from when it was first
// shown; nothing for `key` undefined, with nothing selected. Returns the
// same object when nothing changed, as `noted` does.
function kept(seen, key) {
    const others = Object.keys(seen).filter(name => name !== key);
    if (others.length === 0) {
        return seen;
    }
    return key in seen ? { [key]: seen[key] } : {};
}

// Whether an ask is one a walk from outside is never sent: a yes, which
// only his own key press on the drawn line grants. Its row says so to
// the launcher (ReadyRows.qml's walkWithheld), and so does the ask's own
// row, whose Return is the same yes, so a walk runs either and is told
// in the place's words rather than having it offered for a Return he
// may have meant for something else.
function walkWithheld(ask) {
    return ask?.ask === "release";
}

// The ask a verb sends, as the row served it, with how long its line was
// shown and in which opening where a frame presented exactly that line; any
// time the served ask held is dropped, so only the launcher's own is sent.
// `launcher` is the moment it's sent in: `now` on the frames' clock, the
// `opening` drawn, and whether it's `cataloguing`, walked from outside, when
// it's null, sending nothing. Only a yes needs its line read: a no and
// anything else go as served.
function stamped(ask, seen, key, launcher) {
    if (!walkWithheld(ask)) {
        return ask;
    }
    if (launcher.cataloguing) {
        return null;
    }
    // Copied by hand, since Qt's engine has no Object.fromEntries.
    const said = {};
    for (const name of Object.keys(ask)) {
        if (!stampedFields.includes(name)) {
            said[name] = ask[name];
        }
    }
    const frame = seen?.[key];
    if (!frame || frame.digest !== ask.digest) {
        return said;
    }
    return Object.assign(said, {
        shown: Math.max(0, Math.round(launcher.now - frame.at)),
        opening: launcher.opening
    });
}
