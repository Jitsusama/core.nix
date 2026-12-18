.pragma library
// What pi's sessions landed, as Agents' Landed shows it (VKCF3Z,
// 2026-11-06): how Landed's row stands, and when each landed, as words.
// Which landings are worth his reading, whose each is, whether he has
// read it, which wait in For You to try and each one's drawer are the
// agents daemon's (modules/agents/src/landed.rs), which serves them
// ready; what is left here is saying their times. Said apart from
// Agents.qml so tests/landed.qml holds it in Qt's own engine.

// How Landed stands, said at its row's right: how many landed today, "5
// today", or "none today". What's still to read is For You's alone to
// count, since saying it here too would be a second inbox (VKCF3Z,
// 2026-11-10); nothing after its name, since a place's row says nothing
// there (VKCF3Z, adba1297). `said` gives the words, `today` holding
// `{count}`, and `none`.
function stands(today, said) {
    return today > 0 ? String(said.today ?? "").replace("{count}", today)
        : String(said.none ?? "");
}

// When a landing landed, as its row says it at its side: its time today,
// "11:19", and before today its day as When says one, "yesterday",
// "Saturday", "7 Nov", since a row's side says why it's there. `said`
// gives `clock(at)` and `day(at)`, When's; a landing with no time says
// none. It's kept in `sides` by its moment for the day `day` names, so
// Landed's thousand rows made again at each opening say each moment once
// a day. `sides` is { day, sides }, and starts again once `day` turns,
// when today's time may read as yesterday.
function landedSide(sides, at, day, said) {
    if (sides.day !== day) {
        sides.day = day;
        sides.sides = new Map();
    }
    const moment = String(at ?? "");
    if (!sides.sides.has(moment)) {
        const time = Date.parse(moment);
        const dayOf = Number.isNaN(time) ? "" : said.day(time);
        sides.sides.set(moment, Number.isNaN(time) ? "" : dayOf === "" ? said.clock(time) : dayOf);
    }
    return sides.sides.get(moment);
}

// A landing's side, `one` as the daemon serves it: while what Joel said of it is on its way,
// the word its talk's stage says (`saying`), as a session's row says its talk's, so he sees it
// go without opening it; then how a review it approved for him stands once that is other than
// approved (approvalSide, by `said.approval`, Landed's own words); otherwise when it landed,
// as landedSide says.
function sideOf(one, sides, day, said) {
    const saying = String(one?.saying ?? "");
    if (saying !== "") {
        return saying;
    }
    const stood = approvalSide(one?.approval ?? null, said.approval ?? {});
    return stood !== "" ? stood : landedSide(sides, one?.at, day, said);
}

// How a review a session approved for him stands, `approval` as the agents daemon serves it
// (modules/agents/src/approval.rs) and `said` Landed's words: taken back, which is its
// session's word and no more; not taken back, with the host's words where it gave any.
// Nothing while it stands approved, whether or not its session can be asked to take it back
// now, or for a landing that approved nothing, whose rows say when they landed.
function approvalSide(approval, said) {
    if (approval === null || typeof approval !== "object") {
        return "";
    }
    const withdrawn = approval.withdrawn ?? null;
    if (withdrawn?.taken === true) {
        return String(said.withdrawn ?? "");
    }
    if (withdrawn === null || typeof withdrawn !== "object") {
        return "";
    }
    const why = String(withdrawn.why ?? "");
    return why === "" ? String(said.notWithdrawnUnsaid ?? "")
        : String(said.notWithdrawn ?? "").replace("{why}", () => why);
}

// The ask that takes back the review `one` approved, which the daemon lays whole on the
// landing's record while it can be sent, so the shell sends nothing it made; null for any
// other landing, once the review was taken back, and while its session isn't held live.
function withdrawOf(one) {
    const ask = one?.approval?.withdraw ?? null;
    return ask !== null && typeof ask.ask === "string" ? ask : null;
}

// What his Withdraw on the landing `one` comes to: null where its record carries no ask;
// `{ refused }`, in the words `outside` gives for it, where the Return wasn't his own
// (`own` other than true, Sprouting.fromJoel's), since the ask speaks to the change's host
// in his name; else `{ ask }`, the record's own ask, to be sent whole.
function withdrawal(one, own, outside) {
    const ask = withdrawOf(one);
    if (ask === null) {
        return null;
    }
    return own === true ? { ask } : { refused: String(outside ?? "") };
}

// Whether an ask of `daemon` (a Daemon.qml) would be written at all: it holds a wire to
// write on. With none, Daemon.qml answers an ask with nothing at once, having sent nothing,
// which is known, where an ask written and never answered isn't.
function written(daemon) {
    return (daemon?.wire ?? null) !== null;
}

// The code the daemon answers an ask it sent to a node that gave no answer in time
// (modules/agents/src/acts.rs).
const UNANSWERED = "unanswered";

// What Joel is told of his Withdraw, by the daemon's `answer` to it: nothing where it
// names the machine the ask was steered to, as the node answers one it took
// (mycelium/src/daemon), when the row says how it went once its session answers; where
// the daemon itself refused it or never reached its node (code `unsteered`,
// modules/agents/src/acts.rs, which the node says of nothing), its words of why in
// Landed's sentence for words not sent (`said.unsent`), and alone where the vocabulary
// has none; for any other error, a node sent it and silent or the node's own answer,
// those words alone, since the ask left the daemon and a far machine may have taken it,
// an error in no words told by its code. An answer that says both is its error's. Null
// where nothing is known of it: no answer came at all, the daemon gone before it
// answered, one came that names no machine it was steered to and no error in any
// words, or the daemon sent the ask and its node gave no answer in the daemon's time
// (code `unanswered`), which is shorter than the node allows a far machine to take it,
// so the review may be taken back all the same.
function unsentOf(answer, said) {
    const refused = answer?.error ?? null;
    if (refused === null) {
        const machine = answer?.steered?.machine;
        return typeof machine === "string" && machine !== "" ? "" : null;
    }
    if (refused.code === UNANSWERED) {
        return null;
    }
    const why = typeof refused === "string" ? refused
        : String(refused.message ?? "") || String(refused.code ?? "");
    const sentence = String(said.unsent ?? "");
    if (why === "" || sentence === "" || refused.code !== "unsteered") {
        return why === "" ? null : why;
    }
    return sentence.replace("{why}", () => why);
}

// What the foot says of his Withdraw: Landed's sentence for one never written, no
// daemon holding a wire (`wrote` other than true); its sentence for one written whose
// answer leaves nothing known ([unsentOf] null); else what [unsentOf] tells, which is
// nothing where it was sent. Nothing as well where the vocabulary names no such
// sentence, when the journal alone says it.
function footOf(wrote, answer, said) {
    if (wrote !== true) {
        return String(said.unwritten ?? "");
    }
    const unsent = unsentOf(answer, said);
    return unsent === null ? String(said.unanswered ?? "") : unsent;
}

// Where a landing's words are cut for a line that names it, and the daemon's for one
// that quotes them.
const NAMED = 80;
const QUOTED = 200;
// A run of blanks.
const BLANKS = / +/gu;

// Whether a line of the launcher's may hold the UTF-16 unit `code` as it is: a
// printable ASCII character, a Latin letter or mark past it, or a dash, a curled quote
// or a row of dots. Every other is left out, a control, a line's end, a mark that
// turns or hides text, half of a pair and every letter this list doesn't name, so that
// nothing unseen passes for want of a name in a list of what to keep out.
function plain(code) {
    return (code >= 0x20 && code <= 0x7e) || (code >= 0xa1 && code <= 0x24f && code !== 0xad)
        || (code >= 0x2010 && code <= 0x2027);
}

// Whether the unit `code` is a double quote, the mark a line holds others' words
// between, or one that reads as it: the curled ones and the angled.
function quotes(code) {
    return code === 0x22 || code === 0xab || code === 0xbb || (code >= 0x201c && code <= 0x201f);
}

// The unit `code` of `letter` as such a line says it: a double quote of any kind a
// single one, any other that isn't plain a space.
function plainly(code, letter) {
    if (quotes(code)) {
        return "'";
    }
    return plain(code) ? letter : " ";
}

// `words` that aren't the launcher's own, as a line of its may say them between double
// quotes: on one line, each run of blanks one and none at its ends, `most` letters at
// the most, the last a row of dots where any were cut. Only the first of the words
// are read, four times as many; words that say nothing so are no words.
function quoted(words, most) {
    const all = typeof words === "string" ? words : "";
    const given = all.slice(0, most * 4);
    let line = "";
    for (let at = 0; at < given.length; at += 1) {
        line += plainly(given.charCodeAt(at), given[at]);
    }
    const whole = line.replace(BLANKS, " ").trim();
    if (whole === "" || (whole.length <= most && given.length === all.length)) {
        return whole;
    }
    return `${whole.slice(0, most - 1).trim()}\u2026`;
}

// The name a Withdraw's lines say the landing `one` by, in the journal and on the
// foot: its name, else what landed, else its ref, the first that says anything as
// [quoted] gives it, else `last`, the launcher's own word for a landing it can't name,
// since the foot draws nothing under a name of no letters and a Withdraw that failed
// would then look like one sent. The words are its session's own, a far machine's
// among them, and the journal's line holds the name in quotes: a line break in it
// would begin a line that reads as the shell's own.
function named(one, last) {
    return quoted(one?.name, NAMED) || quoted(one?.what, NAMED) || quoted(one?.ref, NAMED)
        || String(last ?? "");
}

// The daemon's words of why the node gave no answer to a Withdraw it was sent (code
// `unanswered`), as the journal may quote them, and null of any other answer.
function unheard(answer) {
    const refused = answer?.error ?? null;
    return refused?.code === UNANSWERED ? quoted(refused.message, QUOTED) : null;
}

// The line the journal gets of a Withdraw on the landing named `name`: that it wasn't
// sent, where it was never written (`wrote` other than true); that the daemon sent it
// and its node gave no answer, in the daemon's words, with the way on ([unheard]);
// that nothing is known, where its answer says neither that it was sent nor why not
// ([unsentOf] null); and none of one sent or refused, which the row or the foot says.
// The name and the daemon's words are quoted as JSON, so a backslash [quoted] left in
// either can't carry the string past its closing quote.
function journalled(name, wrote, answer, said) {
    const opening = `launcher: a Withdraw on ${JSON.stringify(name)} `;
    const row = "its row in Landed says how it stands once its session answers";
    if (wrote !== true) {
        return `${opening}wasn't sent, the agents daemon not being connected: Withdraw on `
            + "its row sends it once that daemon answers again";
    }
    const words = unheard(answer);
    if (words !== null) {
        return `${opening}was sent to its node, which gave the agents daemon no answer `
            + `(${JSON.stringify(words)}), so whether the review was taken back isn't known: `
            + `${row}, and Withdraw there, while its row offers it, sends it again`;
    }
    if (unsentOf(answer, said) !== null) {
        return "";
    }
    return `${opening}got no answer from the agents daemon that says it was sent or why `
        + `not, so whether the review was taken back isn't known: ${row}`;
}

// A landing's record by its own `key`, which a page's row of it steps to (`landing/<key>`,
// modules/agents/src/its_landings.rs): among `own`, the records of Agents' place by key,
// which holds the last day's, else among `day`, those of the day he is in; null where
// neither holds it, as for an older landing whose day he hasn't opened.
function recordOf(key, own, day) {
    return own[`landed:agents:${key}`]
        ?? Object.values(day).find(one => one?.kind === "landed" && one.landed?.key === key)
        ?? null;
}

// Whether `record` is one of Agents' own place rather than a day's, by its key.
function ofOwnPlace(record) {
    return String(record?.key ?? "").startsWith("landed:agents:");
}

// What For You holds of the landings, of `held`, the daemon's records by key: each `try`
// it serves (landed.rs), in the order `ordered` puts them, as the landing it names and when
// he read it, null while it waits in To Try. One naming a landing that isn't held is left
// out. A landing's own record decides nothing here, so one the daemon serves no `try` for,
// as one its sender took back before he read it, is in For You nowhere.
function tries(held, ordered) {
    const served = Object.values(held).filter(one => one?.kind === "try" && one.try);
    return ordered(served)
        .map(one => ({ one: held[one.try.landing]?.landed ?? null, read: one.try.read }))
        .filter(tried => tried.one !== null);
}

// Those of `all`, what `tries` gave, that wait in To Try, `waiting`, each its landing, and
// those he has read, `read`, for For You's History, each with when; one that says neither
// is in neither.
function sifted(all) {
    return {
        waiting: all.filter(tried => tried.read === null).map(tried => tried.one),
        read: all.filter(tried => typeof tried.read === "number")
    };
}
