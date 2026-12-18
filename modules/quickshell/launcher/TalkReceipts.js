// What a session said came of Joel's answers to it (the agents daemon's receipts, by the
// talk each answer named), laid over what the node said of putting them, and the journal's
// line for each that turned: TalkAnswers.js keeps the answers these read, and Agents.qml's
// receiptsHeard lays them. And, before any receipt, what the daemon's own reply made of an
// answer as it went, each word by its name, for Agents.qml's answerWant, answerKept and
// answerIn. tests/talk-answers.qml holds it to its cases in Qt's own engine.
.pragma library

.import "TalkAnswers.js" as Answers
.import "TalkSentOn.js" as SentOn

// How much of a session's own why the journal keeps: its words, of any length.
const WHY_KEPT = 120;
// What the journal says the node had said of an answer, by the stage it stood at.
const NODE_SAID = { sent: "hadn't yet said it put", unheard: "never said it put",
    failed: "said it hadn't put", answered: "said it put" };

// Each run of space in a session's why, a line end among them: said on one line.
const GAPS = /\s+/gu;

// The why a session gave for taking nothing of the answer that named `talk`, by that talk's
// receipt among `receipts`, on one line and whole: "" where it gave none, or one that is
// no text, which the agents daemon serves as none (its receipts.rs).
function gaveOf(receipts, talk) {
    const gave = (receipts ?? []).find(heard => heard?.id === talk)?.why;
    return typeof gave === "string" ? gave.replace(GAPS, " ").trim() : "";
}

// A session's answers (`list`) once it has said what came of them (`receipts`, the agents
// daemon's `{ id, stage, why }`, by the talk each answer named): one it took nothing of is
// not delivered, with the why its session gave (`gave`, gaveOf's) and, where it gave none,
// `why`, the launcher's own words: his Talk read the launcher's alone, and what the session
// said went to the journal, so a press it turned back told him nothing of why (VV0WMB,
// 2026-12-17). Not delivered whatever the node said of putting it, since the node says an answer
// is put as its steer is written and its session reads it after, taking nothing of one to
// an ask it has raised again or lowered by then. Let go already, so its words are never
// given back to answer what it asks since. One it took reads answered, whatever the node
// said of putting it, sent still, unheard or not put, since its session has it: left not
// known to have arrived, it let a second Return go to an ask already answered once
// SENT_STANDS_MS passed, and read by which word came first, one the node said it hadn't
// put stayed not delivered (#9277's round). `list` itself where none of them turns.
function receipted(list, receipts, why) {
    const stageOf = one => (one.talk === undefined ? undefined
        : (receipts ?? []).find(each => each?.id === one.talk)?.stage);
    const untaken = one => stageOf(one) === "failed" && one.untaken !== true;
    const taken = one => stageOf(one) === "taken" && one.untaken !== true
        && one.stage !== "answered";
    if (!(list ?? []).some(one => untaken(one) || taken(one))) {
        return list;
    }
    return list.map(one => {
        if (untaken(one)) {
            const gave = gaveOf(receipts, one.talk);
            return Object.assign({}, one, { stage: "failed", why: gave || String(why ?? ""),
                gave, letGo: true, untaken: true });
        }
        return taken(one) ? Object.assign({}, one, { stage: "answered", why: "", taken: true })
            : one;
    });
}

// The answers of `now` its session took nothing of that `before` didn't say so of: the
// `want` each was to, when he gave it (`at`), the why its session gave (`gave`, "" for
// none) and whether the node had spoken of it by then (`late`). One the node hasn't spoken
// of is told to whoever gave it as the node does (TalkAnswers.js's laid); one it had is
// heard by nobody but this, and its row read answered on (F31DTY's read of 2026-12-17).
function turnedBack(before, now) {
    return (now ?? []).map((one, at) => ({ one, was: (before ?? [])[at] }))
        .filter(each => each.one.untaken === true && each.was?.untaken !== true)
        .map(each => ({ want: String(each.one.want ?? ""), at: String(each.one.at ?? ""),
            gave: String(each.one.gave ?? ""), late: (each.was?.stage ?? "sent") !== "sent" }));
}

// The answers receipted turned, `now` against `before`, of the session at `to`: the talk
// each named, the journal's `line` for it, and the words to take `back` from his field.
// The line says what the node had said of it by then and, of one it took nothing of, the
// session's own why, by that talk's receipt among `receipts`, cut to WHY_KEPT letters.
// The words are those of one the node said it hadn't put, given back to his field then,
// which its session took: left there, they'd answer what it asks next (#9285's round).
function turned(before, now, receipts, to) {
    const lineOf = (one, was) => {
        const node = NODE_SAID[was];
        if (one.untaken !== true) {
            return `launcher: ${to} took the answer ${one.talk}, which the node ${node}: its`
                + " Talk says answered";
        }
        const gave = String((receipts ?? []).find(heard => heard?.id === one.talk)?.why ?? "");
        return `launcher: ${to} took nothing of the answer ${one.talk}, which the node ${node}`
            + `, saying ${JSON.stringify(gave.slice(0, WHY_KEPT))}: its Talk says it wasn't`
            + " delivered";
    };
    const backOf = (one, was) => (one.untaken !== true && was === "failed"
        && one.beside === undefined ? String(one.typed ?? one.words) : "");
    return (now ?? []).map((one, at) => ({ one, was: (before ?? [])[at] }))
        .filter(each => each.one !== each.was)
        .map(each => ({ one: each.one, was: each.was?.stage ?? "" }))
        .map(each => ({ talk: each.one.talk, line: lineOf(each.one, each.was),
            back: backOf(each.one, each.was) }));
}

// What the agents daemon's `reply` to an answer sent (`sent`, TalkAnswers.js's unheard's)
// made of it, as `{ put, why, unheard, held }`, each word by its name: told by its place,
// answerWant said held fourth and answerKept said it again fifth, its own fourth being
// refused, and no case read either (#13895's round). The first that holds. `held`, where
// the reply says the daemon kept it: the node wouldn't hand it its session, whose machine
// is out of reach or which nothing goes by just then, so the daemon owes it and hands it
// on until the node takes it (the daemon's unreached.rs). It's neither put nor refused,
// so it's never read as a steer's answer, and nothing one says is said of it; a reply
// saying both kept and an error is the error's. `unheard`, with what the daemon said of
// it. Else the node's word, `put` or not as `steered(reply)` reads it, asked once and of
// this alone (Sessions.qml's steered, which says a refusal on the foot), with its `why`
// and, where the daemon says a kind of refusal this shell knows, that kind (`refusedBy`,
// TalkSentOn.js's), which no other word bears.
function repliedAs(sent, reply, steered) {
    const why = String(reply?.error?.message ?? "");
    if (reply?.kept !== undefined && reply?.error === undefined) {
        return { put: false, why: "", unheard: false, held: true };
    }
    if (Answers.unheard(sent, reply)) {
        return { put: false, why, unheard: true, held: false };
    }
    const by = SentOn.refusedBy(reply);
    return Object.assign({ put: steered(reply) === true, why, unheard: false, held: false },
        by === "" ? {} : { refusedBy: by });
}

// A session's answers (`list`) once what the daemon's reply made of the answer `sent`
// (`heard`, repliedAs's) is laid among them (`kept`), and what whoever gave it is `told`.
// One the daemon holds stands as sent, `list` itself, the node having said nothing of
// putting it, and its giver is told that word: held, and owed its session. Any other is
// TalkAnswers.js's laid, with `foot` the sentence for one its session took nothing of,
// and, where the daemon refused it for naming a want replaced, marked to go on at his
// Return where it may (TalkSentOn.js's offered).
function toldOf(list, sent, heard, foot) {
    if (heard.held === true) {
        return { kept: list, told: heard };
    }
    const laid = Answers.laid(list, sent, heard, foot);
    return { kept: SentOn.offered(laid.kept, sent, heard.refusedBy ?? ""), told: laid.told };
}

// What a Talk's foot says of his answer once its giver is `told` how it went (toldOf's,
// with answerKept's `refused`), the first that holds: why, where it was refused before it
// went or by its session; that it may not have arrived (`words.unheardWhy`, with the
// session's `fills.name`) where nothing said; that it's kept (`words.answerKept`, with the
// choice's `fills.label`) where the daemon holds it for its session; and the node's why
// where it wasn't put and the node gave one. Else null: the foot goes on saying sent.
function footOf(told, words, fills) {
    if (told.refused === true) {
        return String(told.why ?? "");
    }
    if (told.unheard === true) {
        return Answers.filled(words.unheardWhy ?? "", { name: fills.name });
    }
    if (told.held === true) {
        return Answers.filled(words.answerKept ?? "", { label: fills.label });
    }
    return told.put !== true && (told.why ?? "") !== "" ? String(told.why) : null;
}

// Whether his answer went, as its giver is `told` (toldOf's): put, held by the daemon for
// its session, or not known to have arrived, which may have, so his field gives its words
// back for none of them (TalkAnswers.js's keepsWords).
function went(told) {
    return told.put === true || told.unheard === true || told.held === true;
}
