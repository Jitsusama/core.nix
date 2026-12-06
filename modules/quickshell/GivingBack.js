.pragma library
// Which window Reopen Them All (Sessions.qml) takes as Joel's, the only one
// a wait gives the focus back to, and what the journal says of it as
// sessions join a walk or one begins. tests/places.qml holds each to its
// cases.

// The window a walk takes as Joel's (Sessions' giveBack), as sessions join
// it, it settles again or one begins: the one `current`ly focused, unless
// the walk opened or gave the keys to it, in `own`, since the focus is then
// where its sessions left it; else where he was as it last settled
// (`back`), unless that's its own too; else where it `began`, which the walk
// never counts as its own (Sessions' walksOwn), as a window once taken as
// his stays his. No window
// focused counts as his, an empty workspace he went to, so nothing is given
// back. A walk judged by whether it was done instead gave a session's
// window the keys, joined as its late window took them (core.nix#8310's
// rounds).
function joelsWindow(current, back, began, own) {
    const owned = id => id !== null && own.some(one => String(one) === String(id));
    if (!owned(current)) {
        return current;
    }
    if (back !== null && !owned(back)) {
        return back;
    }
    return began;
}

// The journal line said as `count` sessions join a walk with `current`
// focused: whose window that is, and where a wait gives the focus back,
// `joel` (joelsWindow), so a give-back missed or misplaced can be read.
function joinedSaid(count, current, joel) {
    const head = `sessions: ${count} join a reopening with `;
    if (current === null) {
        return `${head}no window focused, so it gives nothing back`;
    }
    if (String(current) === String(joel)) {
        return `${head}window ${current} focused, taken as Joel's`;
    }
    const to = joel === null ? "nothing back" : `back to window ${joel}`;
    return `${head}window ${current} focused, its own, so it gives ${to}`;
}

// The journal line said as a walk begins with no window of Joel's, `joel`
// (joelsWindow), so its waits giving nothing back read as meant rather than
// broken, as after a boot; none for one begun in his window. One begun in
// the window the last walk left the keys in, `leftIn`, takes nothing as
// his while they stay there, and puts them back there at its end if a move
// took them.
function begunSaid(joel, leftIn) {
    if (joel !== null) {
        return "";
    }
    if (leftIn !== null && leftIn !== undefined) {
        return `sessions: a reopening begins in window ${leftIn}, where the last left the keys, `
            + "so it gives nothing back while they stay, and focuses it at its end after a move";
    }
    return "sessions: a reopening begins with no window of Joel's focused, "
        + "so it gives nothing back until sessions join it or it settles";
}

// The journal line said as a walk follows Joel to `current`, a window none
// of its own or an empty workspace, out of a session he asked for or the
// window the last walk left the keys in, so a give-back there reads as
// his.
function followedSaid(current) {
    if (current === null) {
        return "sessions: Joel went to a workspace with no window, "
            + "so the reopening gives nothing back";
    }
    return `sessions: Joel went to window ${current}, none of the reopening's, `
        + "so it gives the focus back there";
}
