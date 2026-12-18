// What the sign of a copy a session makes to his clipboard says, and what
// becomes of it (CopySign.qml), worked out apart from what the shell
// knows so tests/copy-sign.qml holds each case through Quickshell itself.
// A node's act puts a session's text on the clipboard of the desktop he
// is at (modules/desktop-acts' copy-text), and a clipboard changed unseen
// can be pasted where it can't be taken back, so the same run asks the
// shell for a sign first: one line, for a moment, naming the session and
// how many bytes, never the text. The sign is shown or dropped, never
// held: one raised later would tell of a copy made a while ago as though
// it were made now.
.pragma library
.import "SessionLines.js" as SessionLines
.import "Viewers.js" as Viewers
.import "launcher/Numbers.js" as Numbers
.import "launcher/TalkTo.js" as TalkTo

// A session's address as its node proves it to an act: six to thirty-two
// capitals and digits.
const ADDRESS = /^[0-9A-Z]{6,32}$/u;
const ADDRESS_MOST = 32;
// A count of bytes as an act says it, and the most a copy may hold.
const COUNT = /^[1-9][0-9]{0,4}$/u;
const MOST = 65536;

// The shell's answer to an ask it refuses.
const UNSIGNED = "unsigned";

// An ask as the act made it: the `address` of the session that copies and
// how many `bytes`, a whole number from 1 to MOST, or what it `lacks`, the
// address or the bytes. Each comes as the words the ask was made with, so
// a count is read here, by its digits, never by what a number makes of
// words that hold one.
function asked(address, bytes) {
    if (!ADDRESS.test(String(address))) {
        return { lacks: "address" };
    }
    if (!COUNT.test(String(bytes)) || Number(bytes) > MOST) {
        return { lacks: "bytes" };
    }
    return { address: String(address), bytes: Number(bytes) };
}

// Why a sign is dropped, or "" where it shows: `away` while he has said
// he's away, the desktop's mark standing, and `locked` while his screen is, as the want bell reads
// each (SessionLines.wantBell), `call` while one is heard on this machine
// (CallHeard.qml), and `shared` while another program may see the screen
// (launcher/Shared.js), the first of them that holds. None of them would
// let him see it: he is gone, the lock covers it, or it would draw into a
// call. Held notices and his keys an hour still drop none, since the sign
// makes no sound and its session is one he wrote to minutes ago. His mark
// and a call each read as the bell and the knock read them, so neither
// holds until this shell has first heard of it, nor a call on a machine
// that keeps no word of calls; a share alone drops until niri has said.
function dropped(his) {
    if (his.away) {
        return "away";
    }
    if (his.locked) {
        return "locked";
    }
    if (his.calling) {
        return "call";
    }
    return his.shared ? "shared" : "";
}

// Whether a `frame` niri says it showed is one of the sign that took the
// line when `after` was the newest frame its window had begun, as
// FramePresentation numbers them: only one begun later can have drawn it.
function ownFrame(frame, after) {
    return frame > after;
}

// What the shell answers an ask it took, by why its sign was dropped.
function answer(why) {
    return why === "" ? "shown" : `dropped ${why}`;
}

// A mark that shapes the character before it and draws nothing alone: one
// of the two joiners, which a script's letters and an emoji of several
// parts are written with, or a variation selector. Each apart, since in
// one class they'd read as joined to the mark beside them.
const SHAPES = /^(?:\u200c|\u200d|[\ufe00-\ufe0f])$/u;
const SELECTOR = /^[\ufe00-\ufe0f]$/u;
const JOINER = "\u200d";

// Whether such a mark has something to shape after `before`, what was
// drawn of the character ahead of it: a character of its own, or for the
// joiner a selector, as an emoji of several parts is written. A run of
// them is one mark, or a selector and the joiner, and no longer.
function shapes(mark, before) {
    if (before === "" || before === " ") {
        return false;
    }
    return SHAPES.test(before) ? mark === JOINER && SELECTOR.test(before) : true;
}

// A character of a session's record as the sign draws it after `before`,
// what it drew of the character ahead: a line end or a control is a space,
// a mark that shapes stays where a character was drawn for it to shape,
// and any other that draws as nothing or turns its line's direction
// (Viewers.drawsNothing) is left out, so no name reverses or hides the
// words after it, which are the shell's own, or grows a width of nothing.
const SPACE = /^\s$/u;
function drawn(character, before) {
    if (Viewers.controlCharacter(character) || SPACE.test(character)) {
        return " ";
    }
    if (SHAPES.test(character)) {
        return shapes(character, before) ? character : "";
    }
    return Viewers.drawsNothing(character) ? "" : character;
}

// Words from a session's record on one line, each character as drawn:
// runs of space are one, and none leads or ends them.
function oneLine(words) {
    const text = typeof words === "string" ? words : "";
    let before = "";
    const each = Viewers.charactersOf(text).map(character => {
        before = drawn(character, before);
        return before;
    });
    return each.join("").replace(/\s+/gu, " ").trim();
}

// The session at `address` as the sign names it: what `titleOf` says of
// its presence, its hypha's title or else its label, as the launcher's
// rows name it (Sessions.named); with neither, a session and its machine;
// and where no session of `sessions` goes by the address, a session.
// Never the address, which names nothing he would know it by.
function named(sessions, address, titleOf) {
    const session = TalkTo.sessionAt(sessions, address);
    if (session === null) {
        return "a session";
    }
    const title = oneLine(titleOf(session.presence).title);
    const machine = oneLine(session.machine);
    if (title !== "") {
        return title;
    }
    return machine === "" ? "a session" : `a session on ${machine}`;
}

// The sign's line for a copy of `bytes` by the session called `name`, in
// two parts, so a name too long for the line gives way and the rest is
// said whole.
const COUNTED = { one: "{count} byte", many: "{count} bytes" };
function line(name, bytes) {
    return { name, rest: ` copied ${Numbers.counted(bytes, COUNTED)} to the clipboard` };
}

// The want bell's word for what holds it, by why a sign is dropped, so
// the journal says each in the bell's own words (SessionLines.heldSince).
const BELL = { away: "held", locked: "locked", call: "called" };

// A copy as the journal says it: the address the ask was handed, quoted,
// and the bytes as counted. Never the session's name, which is its own to
// choose.
function copySaid(ask) {
    return `${Viewers.wordsSaid(ask.address, ADDRESS_MOST)} copied ${ask.bytes} `
        + (ask.bytes === 1 ? "byte" : "bytes");
}

// The journal's line for an ask the shell took: that the sign was shown,
// or dropped and why. One dropped for a share says what `sees` the screen
// as the copies' hiding says it (Shared.why): a cast, or that niri hasn't
// said its casts yet, which answers the same and is no share.
function said(ask, why, sees) {
    const copied = copySaid(ask);
    if (why === "") {
        return `clipboard: showed that ${copied}`;
    }
    const since = why === "shared" ? `since ${sees}` : SessionLines.heldSince(BELL[why]);
    return `clipboard: dropped the sign that ${copied}, ${since}`;
}

// The journal's line for a sign that went, by its moment or for another
// copy's, with no frame of it seen: the act was answered that it was
// shown, so this is the one trace that the copy it signed went unseen all
// the same.
function unseen(ask) {
    return `clipboard: the sign that ${copySaid(ask)} went unseen, no frame of it said shown`;
}

// The journal's line for an ask refused for what it `lacks`, which says
// nothing of what was handed in its place.
function refused(lacks) {
    const what = lacks === "address" ? "session's address" : "count of bytes";
    return `clipboard: refused a sign asked with no ${what}`;
}
