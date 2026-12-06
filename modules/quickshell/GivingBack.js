.pragma library
// Which window Reopen Them All (Sessions.qml) takes as Joel's, the only one
// a wait gives the focus back to, and what the journal says of it as
// sessions join a walk. tests/places.qml holds both to their cases.

// The window a walk takes as Joel's (Sessions' giveBack), as sessions join
// it, it settles again or one begins: the one `current`ly focused, unless
// the walk opened or gave the keys to it, in `own`, since the focus is then
// where its sessions left it; else where he was as it last settled
// (`back`), unless that's its own too; else where it `began`. No window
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
    return owned(began) ? null : began;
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
