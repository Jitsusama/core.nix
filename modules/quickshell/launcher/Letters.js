// The letters on the cat's ledge as one pile Super+N goes through, a thing
// at a time (Joel, 2026-12-14: "i love the ability for me to actually go
// through that backlog going one at a time. i think Super+n might be better
// than Super+o for that"): which thing opens next and why, where he is in
// the pile, and what an opened one says of itself. An opened letter is the
// launcher's card holding one thing, called a card where it was drawn for
// him; here it's a letter, since a card is the frame every surface is drawn
// in (Card.qml). What it wants of him sets its kind, never where it came
// from: his answer, an act only he can do, or only to be read. Which thing
// is which is said by what For You and the margin's pieces hold
// (launcher/LetterPile.qml's things), each a plain `{ is, from, asks, does,
// since }`, so tests/letters.qml holds every rule here in Qt's own engine.
.pragma library
.import "Order.js" as Order

// The kinds in the order they open: somebody waiting on his word leads,
// then what only he can do, then what is only to read (E6N55C's ruling,
// 2026-12-15, from Joel's "i really only care to step through the
// important stuff", 2026-12-14).
const KINDS = ["answer", "do", "read"];

// Where each thing comes from that can say all six parts today, and so
// opens as a letter: what a session asks, a thing to do it left him, a
// meeting and the machine's own pieces. Anything else opens where it came
// from, as Super+N's rows did before (E6N55C, 2026-12-15): Slack's and
// mail's daemons don't hand over the lines around a message yet.
const OPENED = ["session", "todo", "meeting", "machine"];

// The blanks a line of an ask ends on, and a gap of more than one empty
// line, which taking the ask's own line out of the whole leaves behind.
const LINE_END = /\s+$/u;
const GAPS = /\n{3,}/gu;

// Every run of blanks, a line's end among them, which a letter's head
// says as one space: its lines are the head's to break.
const BLANKS = /\s+/gu;

// What a thing wants of him: his answer where somebody waits on his word
// (`asks`), an act where only he can do it (`does`), and otherwise only to
// be read.
function kindOf(thing) {
    if (thing?.asks === true) {
        return "answer";
    }
    return thing?.does === true ? "do" : "read";
}

// Whether a thing opens as a letter of its own, by where it comes from.
function opened(thing) {
    return OPENED.includes(String(thing?.from ?? ""));
}

// A time as milliseconds, from a number or an ISO time, or null.
function when(at) {
    if (typeof at === "number") {
        return Number.isFinite(at) ? at : null;
    }
    const read = typeof at === "string" && at !== "" ? Date.parse(at) : Number.NaN;
    return Number.isNaN(read) ? null : read;
}

// The pile: `things` each with its `kind`, in the order they open, a
// thing named twice kept once. His answers first, then what only he can
// do, then what is only to read; within a kind what people wait on him
// for leads the machine's own, as a meeting begun leads a battery about
// to go (E6N55C, 2026-12-15: "people wait on him there"), then the one
// that has waited longest, one saying no time after every one that does,
// and those alike in the order they came. An ask he has answered
// (`answered`, withSession's) is none of it, though its session asks still.
function pile(things) {
    const named = {};
    const once = (things ?? []).filter(thing => {
        const name = String(thing?.is ?? "");
        const fresh = name !== "" && named[name] !== true && thing.answered !== true;
        named[name] = true;
        return fresh;
    }).map(thing => Object.assign({}, thing,
        { kind: kindOf(thing), since: when(thing.since) }));
    const machines = thing => (thing.from === "machine" ? 1 : 0);
    return Order.sorted(once, Order.then(
        (one, other) => KINDS.indexOf(one.kind) - KINDS.indexOf(other.kind),
        (one, other) => machines(one) - machines(other),
        Order.smaller(thing => thing.since)));
}

// How long an ask stays its session's after that session is first heard to have taken
// his answer. Its want says it's written to (`writtenTo`) before its receipt is written,
// but the two reach the shell by two roads, the want by the node and a link's pace, ten
// seconds where it moves alone, the receipt by its inbox, and nothing orders them
// (LNDDM0, 2026-12-16: "keep a taken answer out a few seconds more"). Without it the
// letter came back between the two and left again, the blink E6N55C ruled out the same
// day; a reply that ends inside it has its letter back that much late, nothing worse.
const TAKEN_HOLDS_MS = 20_000;

function takenHolds() {
    return TAKEN_HOLDS_MS;
}

// Whether what a session asks (`asked`: its want's id, what it `says` as TalkAnswers.js's
// asksOf has it, and its `writtenTo`) waits on that session and on him no more, at
// `nowMs`. It does while the want says he has written to it, in the card, a Talk or its
// own window, which its session says until its reply settles the ask (LNDDM0 and VV0WMB,
// 2026-12-16). And while one of the answers the shell keeps for the session
// (`heard.list`, Agents.qml's answeredTo) is to that very ask, as TalkAnswers.js's
// sameAsk tells it, stands answered, which it does once the node has put it in the
// session's inbox, isn't one its session took nothing of, and is yet to be taken or was
// first heard taken (`heard.took`, when, by the talk it named) inside TAKEN_HOLDS_MS.
// So the ask leaves the pile at the node's word and never at his
// Return (E6N55C, 2026-12-16: "at the node's word that his answer is in the session's
// inbox, not at his Return; a failed send leaves the card with why on the foot"),
// whichever row or place gave the answer, and is back where its session took nothing
// of it, asks something else, or took it and asks the same again: its count of
// raisings doesn't move then, so only the answer's being taken and the want's saying
// written to no more tell that from the ask he answered. For You's count reads the
// same test, so the two can't part (Y2YBTS and 0AC8C136, the same day).
function withSession(heard, asked, nowMs) {
    if (typeof asked?.writtenTo === "string" && asked.writtenTo !== "") {
        return true;
    }
    const since = one => heard.took?.[one.talk];
    return putTo(heard, asked)
        .some(one => since(one) === undefined || nowMs - since(one) < TAKEN_HOLDS_MS);
}

// The answers kept for a session (`heard.list`) that are to the very ask `asked`
// names and stand answered, but for one its session took nothing of, newest first.
function putTo(heard, asked) {
    const toIt = one => one?.want === asked.want
        && (asked.says === undefined || one.says === undefined || one.says === asked.says);
    return typeof asked?.want === "string" && asked.want !== ""
        ? (heard?.list ?? []).filter(one => toIt(one) && one.stage === "answered"
            && one.untaken !== true) : [];
}

// His newest answer to the very ask `asked` names that its session said it took, or
// null: for an ask that is his again (withSession says no), the one it asks again past.
function answeredBefore(heard, asked) {
    return putTo(heard, asked).find(one => heard.took?.[one.talk] !== undefined) ?? null;
}

// The most letters of his own words a letter says back to him.
const OWN_SAID = 60;

// The line a letter says last under what led to it where he answered this very ask
// `before` and its session, having taken that, asks it again: what he answered, an
// answer by its label and his `own` words in quotes, cut at a whole word, and when
// (`clock` says a time as the launcher does), so the card that returns says so
// (E6N55C, 2026-12-16: "A card that comes back after he answered it, saying nothing
// of that, will read to him as a card that ignored him"). It stands apart, as the
// lines its session labelled do, and is `kept` where what led to it is cut. None
// where no such answer is kept, as after the shell started again.
function againSaid(before, tells, clock) {
    if (before === null) {
        return [];
    }
    const all = oneLine(before.words);
    const ends = all.lastIndexOf(" ", OWN_SAID);
    const brief = all.length <= OWN_SAID ? all
        : `${all.slice(0, ends > 0 ? ends : OWN_SAID)}\u2026`;
    const said = filled(before.own === true ? tells.answeredOwn : tells.answered,
        { part: before.own === true ? brief : all, clock: clock(before.at) });
    return [{ said, hung: false, apart: true, kept: true }];
}

// The names of the pile as it's held while the launcher is open: those it
// held (`was`) that still stand, in the order they stood, and each
// newcomer of `now` at the end, so no letter is reordered under him
// (E6N55C's ruling, 2026-12-15: the count holds still while the launcher
// is open, and a newcomer joins at the end). One that left, answered,
// done or put off, is counted no more, so the one after an answer of
// "1 of 3" is "1 of 2" (the same day: "once his answer is sent that
// letter is gone"). It's asked only as a letter opens, so the count
// never moves on the letter he reads.
function held(was, now) {
    const stands = (now ?? []).map(String);
    const kept = (was ?? []).map(String).filter(name => stands.includes(name));
    return kept.concat(stands.filter(name => !kept.includes(name)));
}

// Where a letter is in the pile held, `{ at, of }`, counted from one, or
// null for one it doesn't hold.
function placed(names, name) {
    const at = names.indexOf(String(name));
    return at < 0 ? null : { at: at + 1, of: names.length };
}

// The name of the letter that opens once `from` is done with: the first
// still `standing` after it in the pile held, a newcomer counting as
// after all it held, else the first standing before it, so one stepped
// past is come back to, else "". With no `from` it's the first standing,
// as Super+N opens.
function nextOf(names, standing, from) {
    const stands = name => standing.includes(name);
    const all = names.concat(standing.filter(name => !names.includes(name)));
    const at = all.indexOf(String(from ?? ""));
    return all.slice(at + 1).find(stands) ?? all.slice(0, Math.max(at, 0)).find(stands) ?? "";
}

// The name of the letter beside `from`, the next still standing (`by` 1)
// or the one before (-1), as ]b and [b step, or "" at either end: a step
// leaves the letter lying and never wraps, so the pile has an end he can
// find. A newcomer counts as after all the pile held, as it does once
// the pile is held anew, so one come while the last letter is open is
// the one after it and never passed over.
function besideOf(names, standing, step) {
    const all = names.concat(standing.filter(name => !names.includes(name)));
    const at = all.indexOf(String(step.from));
    if (at < 0) {
        return "";
    }
    const side = step.by < 0 ? all.slice(0, at).reverse() : all.slice(at + 1);
    return side.find(name => standing.includes(name)) ?? "";
}

// Which of a letter's `rows` is its way in, where Return on what it is
// goes: its session for what a session asks, where a thing to do is done
// or else its session, a meeting's first act, which joins its call or
// opens it, and for the machine's own the act that goes into a place of
// the launcher's. Never an answer, nor an act that changes how things
// stand, since Super+N then Return was a habit before a letter opened and
// must send nothing unread (E6N55C, 2026-12-15, from Joel's "it is quite
// dangerous how in insert mode i can type in a name of a wifi network and
// then hitting enter disconnects from it", 2026-11-04); null with none.
function wayOf(from, rows) {
    const keyed = id => rows.find(row => String(row.key ?? "")
        .startsWith(`verb:on:waiting:${id}:`)) ?? null;
    if (from === "session") {
        return keyed("go");
    }
    if (from === "todo") {
        return keyed("go") ?? keyed("deal");
    }
    if (from === "meeting") {
        return rows[0] ?? null;
    }
    return rows.find(row => String(row.into ?? "") !== "") ?? null;
}

// The key every door to a cell's page in Agents starts with (Doors.qml's
// cellAct), as a session's ask holds one among its acts, Its Cell.
const CELL = "verb:agent:cell:";

// The rows a letter lists under what it is, of the `rows` the thing has
// where it stands: all but its way in, which is Return on what it is and
// would be said twice as a row, and the door to its cell's page, a third
// way into the one session (E6N55C, 2026-12-16: "drop «Go To» AND «Its
// Cell» from a letter; the question's Return is the one way in"). What
// he chooses among is left: its answers, then its other acts.
function listed(from, rows) {
    const way = wayOf(from, rows);
    return rows.filter(row => row !== way && !String(row.key ?? "").startsWith(CELL));
}

// Words on one line, as a row says them after a name: what follows an
// answer, which its session may have written over several.
function oneLine(words) {
    return String(words ?? "").replace(BLANKS, " ").trim();
}

// What led to an ask, out of its `whole` question: everything it says but
// its own `line`, which the letter already says as what it is; "" where
// the whole says no more than the line, so the letter says its session
// left it out.
function ledBy(line, whole) {
    const asked = String(line ?? "").trim();
    const all = String(whole ?? "").trim();
    if (all === "" || all === asked) {
        return "";
    }
    const at = asked === "" ? -1 : all.indexOf(asked);
    const rest = at < 0 ? all : `${all.slice(0, at)}\n${all.slice(at + asked.length)}`;
    return rest.split("\n").map(each => each.replace(LINE_END, ""))
        .join("\n").replace(GAPS, "\n\n").trim();
}

// A phrase of the vocabulary's, its blanks filled, each as it stands.
function filled(words, blanks) {
    let said = String(words ?? "");
    for (const key of Object.keys(blanks)) {
        said = said.replace(`{${key}}`, () => String(blanks[key]));
    }
    return said;
}

// A chord as the launcher draws one (Launcher.qml's chordText), from its
// keys as Shortcuts holds them: "Super+N".
function chordSaid(keys) {
    return (keys ?? []).map((key, at) => (at === 0 ? key.text
        : `${key.after === true ? " " : "+"}${key.text}`)).join("");
}

// Where he is in the pile, as the path says it after the letter's name,
// "\u00b7 1 of 4" (E6N55C's brief for this build, 2026-12-15: "For You \u203a
// Needs You \u203a Receipts Filed by Trip \u00b7 1 of 4"); "" for a letter
// the pile doesn't hold.
function countSaid(place, said) {
    return place === null ? "" : filled(said.onPath, { count: filled(said.count, place) });
}

// The key that opens the letter after this one, as the foot says a key,
// its chord as it's drawn and its word, ["Super+N", "next"]: going
// through them is one press he can see, where ]b is one he'd have to know
// (E6N55C, 2026-12-15: "the way to the next one is nowhere on the
// screen"). Null with no chord, or with none standing after it (`more`
// false), since a key that would only close says nothing here.
function nextKey(chord, said, more) {
    return more === true && String(chord ?? "") !== "" ? [String(chord), String(said.next ?? "")]
        : null;
}

// A time with how long ago it was, as a drawer's fact says since when:
// "22:32 \u00b7 12 min ago". `clock` and `ago` say each as the launcher does.
function sinceSaid(at, clock, ago) {
    return `${clock(at)} \u00b7 ${ago(at)}`;
}

// How a letter stands, on the one line under what led to it: who is in
// what began, as a meeting, "with Ada Lovelace and 2 others"; else what
// it holds up, "holds up March's other 140 receipts", or, where that is
// only the thing its path already names, that its own work waits. ""
// where it says what he's to do instead (`does`), which its row says, or
// has none of these: a part it doesn't have isn't said, never as
// "nobody" or by naming the thing again (E6N55C, 2026-12-15: "no part
// says a thing twice or says nothing").
function standsSaid(letter, said) {
    const waits = String(letter.holds ?? "");
    if (String(letter.does ?? "") !== "" || waits === "") {
        return "";
    }
    if (letter.began === true) {
        return filled(said.by, { names: waits });
    }
    return waits === String(letter.triggered ?? "") ? String(said.holdsOwn ?? "")
        : filled(said.holds, { name: waits });
}

// What a letter says of itself above its rows, in the card, so it stays
// while he moves over its answers (Joel, 2026-12-14: "it is also super
// important if I am given a choice dialog that I have the context needed
// to handle it in that dialog"): what `led` to it, its lines the head's
// to break, and under it what its session `labelled` apart, each begun
// on a line of its own so the one it would choose is found at a line's
// start and not inside fourteen lines run together; which of those
// lines are `hung`, a wrapped one set in so it doesn't blur into the
// next; which lines stand `apart`, half a line under the one before,
// as the choice does under what led to it and the options under the
// choice (E6N55C, 2026-12-16: "a blank half-line between what led to it
// and the choice, as the card already parts the context from the
// question", and of the options' label: "the same half-line above it
// as the choice has, so the choice stands alone between two breaths");
// where its source left what led to it out, that it did
// (`left`); how it `stands`; and `when`, the time it has waited since
// with how long ago, which what began says it began. `since` is that
// time said as the launcher says one (sinceSaid), "" with none. And how
// many of its last lines the head `keeps` whole where it cuts the rest.
function headSaid(letter, said, since) {
    const flowed = part => String(part ?? "").replace(BLANKS, " ").trim();
    const own = flowed(letter.led);
    const under = (letter.labelled ?? [])
        .map(part => Object.assign({}, part, { said: flowed(part.said) }))
        .filter(part => part.said !== "");
    const lines = (own === "" ? [] : [{ said: own }]).concat(under);
    const led = lines.map(line => line.said).join("\n");
    const began = letter.began === true && since !== "";
    return {
        led,
        left: led === "" ? leftSaid(letter, said) : "",
        stands: standsSaid(letter, said),
        when: began ? filled(said.began, { ago: since }) : since,
        hung: lines.map(line => line.hung === true),
        apart: lines.map((line, at) => at > 0 && line.apart === true),
        keeps: lines.length - 1 - lines.map(line => line.kept === true).lastIndexOf(false)
    };
}

// Whether a letter's head says anything: one that says nothing takes no
// room above its rows.
function headSays(head) {
    return [head?.led, head?.left, head?.stands, head?.when]
        .some(part => String(part ?? "") !== "");
}

// A sentence's end with a full stop after it, as a part that ends its
// own sentence makes of the words that end it for one that doesn't.
const ENDED_TWICE = /([.!?\u2026])\.$/;

// What parts one option from the next in the line its session lists
// them in.
const PARTED = /;\s+/u;

// The one an ask's session would choose, where he may agree to it at a
// press: its want lists no answer to choose among, takes his own words
// and says its `choice` apart (`parts.recommended`). With it the `words`
// that agree, which go as his own: `yes` with the choice as its session
// wrote it (E6N55C, 2026-12-16: "it sends «Yes, go with your choice: »
// and then the session's `recommended` as written"). Null for any other
// want, one that serves answers among them: its choice is a row there.
function goesWith(want, yes) {
    const answers = want?.answers ?? null;
    const choice = String(want?.parts?.recommended ?? "").trim();
    const worded = answers !== null && answers.own === true
        && Array.isArray(answers.choices) && answers.choices.length === 0;
    return worded && choice !== "" && String(yes ?? "") !== ""
        ? { choice, words: filled(yes, { part: choice }).replace(ENDED_TWICE, "$1") } : null;
}

// The one an ask's session would choose and then the options it listed,
// each under the label its session wrote it by (`tells`) and ended as a
// sentence, for the letter to say under what led to it: lines, each
// `said`, whether a wrapped one is `hung` and whether it stands `apart`
// from the line before. The choice is first, since it's the thing he
// may just agree to and he reads it before the list (E6N55C,
// 2026-12-16: "«I'd choose: …» stands FIRST, right under what led to
// it, then «Options:»"). Options its session parted with "; " each take
// a line of their own under the label's, hung, begun with a capital and
// without the semicolon (E6N55C, the same day: "so it reads as a line
// of the card and not a clause of a sentence"); one alone stays on the
// label's line, a sentence. They're `given` only for an ask that
// serves no answers to choose among: one that does says them as its
// rows, where each is his to press.
function labelled(given, tells) {
    const under = (words, part) => {
        const told = String(part ?? "").trim();
        return told === "" ? "" : filled(words, { part: told }).replace(ENDED_TWICE, "$1");
    };
    const each = String(given?.options ?? "").trim().split(PARTED);
    const lined = each.length < 2 ? [under(tells.options, each[0])]
        : [filled(tells.options, { part: "\n" }).split("\n")[0].trim()]
            .concat(each.map(one => one.charAt(0).toUpperCase() + one.slice(1)));
    return [{ said: under(tells.chooses, given?.recommended), hung: false, apart: true }]
        .concat(lined.map((said, at) => ({ said, hung: at > 0, apart: at === 0 })))
        .filter(line => line.said !== "");
}

// What led to a letter whole, and under it in a paragraph of their own
// the lines its session labelled apart, as the drawer of the row saying
// what it is says them where the head had to cut them.
function ledWhole(letter) {
    return [String(letter.led ?? "").trim(),
        (letter.labelled ?? []).map(line => line.said).join("\n")]
        .filter(part => part !== "").join("\n\n");
}

// How a letter's card is laid: how `tall` its room stands under the
// head's hairline, how many `lines` of what led to it are drawn and how
// many of its `rows` are on the glass, so he decides with the context in
// front of him (E6N55C, 2026-12-16: "what led to the question is never
// cut below three lines, and the question and every answer are on the
// glass without a scroll for up to four answers"). Room is found in its
// order: the card grows past the height it opened at, `room.home`, by
// what is missing, up to the most the screen gives, `room.most` ("the
// card grows to the tallest the launcher allows on that screen before
// anything is cut"); then the rows that may stand `below` the fold, the
// last of them first, give their place up, the card standing at whole
// rows as a card on a small screen does (Steady.js's tallFor); and only
// then is what led to it cut, to as many lines as the rows that stay
// leave it and never under `head.least` of them. On a screen too small
// even for that its lines stay and a row scrolls, the first never.
// `rows` are each `{ tall, below }` as they stand in the list, and
// `head` is `{ lines, more, pad, pitch, least }`: the lines its words
// take whole, the lines under them, the room over and under them all
// and a line's pitch (Letter.qml's sized).
function laid(rows, head, room) {
    const headed = drawn => (drawn + head.more === 0 ? 0
        : head.pad + (drawn + head.more) * head.pitch);
    const upTo = first => rows.slice(0, first).reduce((sum, row) => sum + row.tall, 0);
    const giving = rows.slice().reverse().findIndex(row => row.below !== true);
    const kept = giving === -1 ? Math.min(1, rows.length) : rows.length - giving;
    for (let count = rows.length; count >= kept; count -= 1) {
        const tall = headed(head.lines) + upTo(count);
        if (tall <= room.most) {
            return { tall: count === rows.length ? Math.max(room.home, tall) : tall,
                lines: head.lines, rows: count };
        }
    }
    const lines = Math.max(Math.min(head.least, head.lines),
        Math.floor((room.most - upTo(kept) - head.pad) / head.pitch) - head.more);
    let count = kept;
    while (count > 1 && headed(lines) + upTo(count) > room.most) {
        count -= 1;
    }
    return { tall: headed(lines) + upTo(count), lines, rows: count };
}

// What a letter says in place of what led to it, where its source left
// that out: plainly, whose it was to say (Joel, 2026-12-11: "the iteeem
// tells me nothing about what they are wanting to let me know"). A
// session's ask that doesn't say it still opens, and says so, until the
// tool it asks through refuses one (E6N55C, 2026-12-15). Nothing where
// nobody is named whose it was, or only the thing itself, as a thing to
// do with no session is: it never left its own context out.
function leftSaid(letter, said) {
    const whose = String(letter?.triggered ?? "");
    const told = String(letter?.led ?? "").trim() !== "";
    return told || whose === "" || String(letter?.is ?? "").includes(whose) ? ""
        : filled(said.ledLeftOut, { name: whose });
}
