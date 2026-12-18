// His words to what a session asked that never went because it asks something else by then,
// sent on at his own Return as a plain line of his (DM2UB0's ruling of 2026-12-18, 4e74b649):
// typed as an answer and refused for naming a want its session asks no more, they stood in
// its Talk not delivered, and he typed them again. The Talk's entry of such an answer offers
// one Return while it's picked (Agents.qml's answerRead), which hands the words the shell
// itself holds of that send, whole, to the session he typed them to, by the road a line
// typed in that Talk takes, naming no want and no raising, so they are never the answer to
// what it asks now. The key leaves at the handing, whatever comes of it, so no words go
// twice. TalkAnswers.js keeps the answers these read, and tests/talk-answers.qml holds this
// to its cases in Qt's own engine.
.pragma library

.import "../Told.js" as Told
.import "TalkAnswers.js" as Answers

// The one kind of refusal the key hangs on, as the agents daemon says it inside its error
// (`refusedBy`, wants/gave_way.rs's refused): his own words named another want than the one
// its session asks.
const REPLACED = "replaced";

// The kind of refusal the agents daemon's `reply` to an answer says, where it's one this
// shell knows, else "": the key hangs on that word alone, never on the error's code, which
// a refused pick bears too, nor on its sentence, and a word this shell doesn't know, or one
// that's no text, offers nothing.
function refusedBy(reply) {
    return reply?.error?.refusedBy === REPLACED ? REPLACED : "";
}

// His answer `one` (TalkAnswers.js's saidTo) as it's kept where it went with `fields`: where
// they are his own words and no pick (`other` that says something, no `value`), with those
// words as they were sent (`ownWords`), the only ones a Return ever sends on; `one` itself
// for a pick, whose label is no line of his.
function saidAs(one, fields) {
    const own = typeof fields?.other === "string" && fields.other.trim() !== ""
        && fields.value === undefined;
    return own ? Object.assign({}, one, { ownWords: fields.other }) : one;
}

// Whether the answer `one` is `other`'s: said at the same moment to the same want, as
// TalkAnswers.js's kept tells two apart.
function same(one, other) {
    return one.at === other.at && one.want === other.want;
}

// Whether the kept answer `one` may be marked to go on: his own words, held whole, standing
// not delivered, which its session said nothing of. One its session took nothing of went,
// and was read there as an answer, so it's no line now.
function mayGoOn(one) {
    return typeof one.ownWords === "string" && one.stage === "failed" && one.untaken !== true;
}

// A session's answers (`list`) once the daemon's reply to the answer `sent` said the kind
// of its refusal (`by`, refusedBy's): where it was refused for naming a want replaced and
// stands not delivered as his own words, it's marked to go on (`goesOn`). `list` itself
// for any other kind, and for an answer that may not go on.
function offered(list, sent, by) {
    const marks = one => same(one, sent) && mayGoOn(one) && one.goesOn !== true
        && one.sentOn === undefined;
    if (by !== REPLACED || !(list ?? []).some(marks)) {
        return list;
    }
    return list.map(one => (marks(one) ? Object.assign({}, one, { goesOn: true }) : one));
}

// A session's answers (`list`, TalkAnswers.js's refusedKept's) once the shell itself
// refused the newest, their first, before it went, for its ask having been replaced, the
// only refusal it keeps an answer of: marked to go on as one the daemon refused so is,
// where it's his own words, the fact being the shell's own. `list` itself where it isn't,
// and null for a refusal that kept nothing.
function offeredHere(list) {
    const [first] = list ?? [];
    if (first === undefined || first.refused !== true || !mayGoOn(first)) {
        return list;
    }
    return [Object.assign({}, first, { goesOn: true })].concat(list.slice(1));
}

// Whether the kept answer `one` offers its Return: marked to go on, and not handed yet.
function offers(one) {
    return one?.goesOn === true && one.sentOn === undefined && mayGoOn(one);
}

// What the steer of his words `words` sent on says, beside whom it's to: the words alone,
// as a line typed in a Talk does (Agents.qml's talked), so it names no want and no
// raising, and is no answer whatever the words say.
function lineOf(words) {
    return { text: words };
}

// A session's answers (`list`) as his Return on the entry of `one` hands its words on at
// `nowMs`, and the `words` handed: that entry bears the handing (`sentOn`, its `stage`
// "handing" until the node says) and offers nothing more. Null where no entry of `list`
// is `one`'s and still offers, as one handed already, so nothing is sent twice.
function handing(list, one, nowMs) {
    const held = (list ?? []).find(each => same(each, one) && offers(each));
    if (held === undefined) {
        return null;
    }
    const at = new Date(nowMs).toISOString();
    return { words: held.ownWords, list: list.map(each => (each === held
        ? Object.assign({}, each, { sentOn: { stage: "handing", at } }) : each)) };
}

// A session's answers (`list`) once his Return on the entry of `one` found its session
// ended: the entry says so and offers nothing more, and nothing was sent. `list` itself
// where no entry still offers.
function ended(list, one) {
    const held = (list ?? []).find(each => same(each, one) && offers(each));
    return held === undefined ? list : list.map(each => (each === held
        ? Object.assign({}, each, { sentOn: { stage: "ended" } }) : each));
}

// What came of a handing, by the agents daemon's `reply` to its steer (`wired` whether a
// wire was there to send it on): "sent" where the node says it put it; "unknown" where
// nothing says, as TalkAnswers.js's unheard reads an answer's reply, since it may have
// gone; else "unsent", with the `error` that refused it, none where no daemon was there.
function endOf(wired, reply) {
    if (reply?.steered?.machine) {
        return { stage: "sent" };
    }
    if (Answers.unheard(wired, reply) || (reply !== null && reply !== undefined
        && reply.error === undefined)) {
        return { stage: "unknown" };
    }
    return { stage: "unsent", error: reply?.error ?? null };
}

// A session's answers (`list`) once the handing of the entry of `one` ended as `end`
// (endOf's stage, with `why`, the words the entry says of a refusal): laid on the entry
// still being handed, and on no other, so no later word moves one already said. `list`
// itself where none is.
function handed(list, one, end) {
    const held = (list ?? []).find(each => same(each, one)
        && each.sentOn?.stage === "handing");
    return held === undefined ? list : list.map(each => (each === held
        ? Object.assign({}, each, { sentOn: Object.assign({}, each.sentOn,
            { stage: end.stage }, end.stage === "unsent" ? { why: String(end.why ?? "") }
                : {}) }) : each));
}

// A session's answers (`list`) once its talks as the daemon serves them (`served`,
// SessionTalks.js's) are read for each entry handed on with nothing said of whether it
// went: one whose words stand among them, served no earlier than handed (Told.js's
// talkOf), arrived, and reads sent, or not sent with that talk's why where it says it
// failed; and each `turned` so, with its stage and why. `list` itself where none turns.
function arrived(list, served) {
    const turned = [];
    const now = (list ?? []).map(one => {
        if (one.sentOn?.stage !== "unknown") {
            return one;
        }
        const talk = Told.talkOf(served, one.ownWords, Date.parse(one.sentOn.at));
        if (talk === null) {
            return one;
        }
        const end = talk.stage === "failed" ? { stage: "unsent", why: String(talk.why ?? "") }
            : { stage: "sent" };
        turned.push(end);
        return Object.assign({}, one, { sentOn: Object.assign({}, one.sentOn, end) });
    });
    return turned.length === 0 ? { list, turned } : { list: now, turned };
}

// How the entry of the kept answer `one` stands under his words, where it offers its
// Return or was handed on, else null, and TalkAnswers.js's shown says it: not delivered
// and why as ever, then that Return here sends it on (`words.sendsOn`), or that its
// session has ended (`words.sessionEnded`) where `gone`; being sent on; sent on, and
// when (`clockOf` its handing, the clock its side says); handed on with nothing said of
// whether it arrived; or not sent on, and why.
function standsOf(one, gone, words, clockOf) {
    const undelivered = last => [String(words.unsent ?? ""), String(one.why ?? ""), last]
        .filter(part => part !== "").join(" \u00b7 ");
    if (offers(one)) {
        return undelivered(String((gone ? words.sessionEnded : words.sendsOn) ?? ""));
    }
    const stage = one?.sentOn?.stage;
    if (stage === "ended") {
        return undelivered(String(words.sessionEnded ?? ""));
    }
    if (stage === "handing") {
        return String(words.sendingOn ?? "");
    }
    if (stage === "sent" || stage === "unknown") {
        return Answers.filled(stage === "sent" ? words.sentOn : words.handedOn,
            { clock: clockOf(one.sentOn.at) });
    }
    if (stage === "unsent") {
        return [String(words.notSentOn ?? ""), String(one.sentOn.why ?? "")]
            .filter(part => part !== "").join(" \u00b7 ");
    }
    return null;
}

// The journal's line for his words to the session at `to` handed on, by how it ended
// (endOf's stage): the one the hour counts where the node said it put them, and one each
// where nothing said and where it refused, with `why`, the refusal as the journal may say
// it, quoted whole by whoever hands it (ActsSaid.js's errorShown). None says his words.
function journalled(to, stage, why) {
    if (stage === "sent") {
        return `launcher: his words to ${to}, not sent for another want, went on as a line`
            + " at his Return";
    }
    if (stage === "unknown") {
        return `launcher: his words to ${to}, not sent for another want, were handed on as a`
            + " line at his Return, and nothing said whether they arrived";
    }
    return `launcher: his words to ${to}, not sent for another want, were not sent on as a`
        + ` line at his Return: ${why}`;
}

// His own `words` typed to a session this machine doesn't hear, which the agents daemon
// refused for naming a want replaced and keeps nothing of, as the shell keeps them beside
// that session: with the daemon's `why`, when (`nowMs`), and the ask they were typed to
// (`known`, the want as its record names it), which is never the one they are shown on.
// They left his field at their Return and stand nowhere else, so kept here they are read
// on the row of the ask that replaced theirs (besideAsk), and no row sends them (DM2UB0,
// 2026-12-18, 15e2f8b7).
function keptUnheard(words, why, nowMs, known) {
    return { words: String(words), why: String(why ?? ""), at: nowMs,
        typedTo: String(known ?? ""), on: null };
}

// Words of his refused so (`kept`, keptUnheard's) where earlier ones are kept beside that
// session still (`held`, or none): both, as one, the earlier above the later on lines of
// their own, nothing of either cut or joined into a sentence, to be pinned and shown
// together on the one ask that replaces theirs (DM2UB0, 2026-12-18, edf980a0). Before, the
// later were written over the earlier, which no row had shown.
function keptWith(held, kept) {
    return held === null || held === undefined ? kept
        : Object.assign({}, kept, { words: `${held.words}\n${kept.words}` });
}

// Those words (`kept`, keptUnheard's, or none) as a row of the ask its record names `known`
// finds them: pinned to the first ask that isn't the one they were typed to, the one that
// replaced it, so no later ask of the session says them; `kept` itself where nothing
// changes. Told by the record's name alone, never by a clock, a session's machine keeping
// its own.
function besideAsk(kept, known) {
    const pins = kept !== null && kept !== undefined && kept.on === null
        && String(known ?? "") !== "" && String(known) !== kept.typedTo;
    return pins ? Object.assign({}, kept, { on: String(known) }) : kept ?? null;
}

// What the row of the ask named `known` says of an answer of his before (`before`, Now.qml's
// gaveBefore) where those words are kept beside it (`kept`, besideAsk's): that his answer
// could not be given and why, in the words `says.said` holds for one the daemon let go
// (on:waiting's answerRefused and answerRefusedWhole, `says.clock` saying when), and his
// words, all he typed (`wordsCut` false), to an ask that is not this one (`sameAsk`
// false), so no row sends them again as they are. `here` marks them the shell's own.
// `before` itself for any other ask, and where none are kept.
function unheardBefore(before, kept, known, says) {
    if (kept === null || kept === undefined || kept.on === null || kept.on !== String(known)) {
        return before;
    }
    const side = Answers.filled(says.said?.answerRefused, { why: kept.why });
    return Object.assign({}, before, { side,
        whole: Answers.filled(says.said?.answerRefusedWhole,
            { clock: says.clock(kept.at), why: kept.why }),
        words: kept.words, wordsCut: false, sameAsk: false, turned: [], here: true });
}

// The key those words are kept under among his drafts (Drafts.qml), so a shell started
// again still holds them: one of its own for the session at `address`, which no field
// opens by, so none fills with them by itself.
function keptKey(address) {
    return `refused-unheard:${String(address).toUpperCase()}`;
}

// The address such a draft's `key` keeps words beside, and "" for any other draft's.
function keptAddress(key) {
    const opens = keptKey("");
    return String(key).startsWith(opens) ? String(key).slice(opens.length) : "";
}

// Those words (`kept`, keptUnheard's) as that draft's text, and "" for none, which drops
// the draft.
function keptText(kept) {
    return kept === null || kept === undefined ? "" : JSON.stringify(kept);
}

// What such a draft's `text` holds: the words as they were kept, or null where it holds
// none, or anything that isn't one this file wrote, which is shown as nothing rather than
// as words he never typed.
function keptRead(text) {
    let read = null;
    try {
        read = JSON.parse(String(text ?? "") || "null");
    } catch (_error) {
        return null;
    }
    const whole = typeof read?.words === "string" && read.words !== ""
        && typeof read.why === "string" && Number.isFinite(read.at)
        && typeof read.typedTo === "string" && (read.on === null || typeof read.on === "string");
    return whole ? { words: read.words, why: read.why, at: read.at, typedTo: read.typedTo,
        on: read.on } : null;
}

// The journal's line for such words kept beside the row of the session at `to`, which the
// hour counts; it says none of them.
function keptSaid(to) {
    return `launcher: his words to ${to}, refused unheard for another want, were kept beside`
        + " its row";
}

// The journal's line for such words that the week every draft of his is kept for
// (Drafts.js's daysKept) passed over, said as a shell's start finds them so (Drafts.qml):
// only his answer on the row that says them lets them go, so words gone this way had
// none, and the hour counts each (DM2UB0, 2026-12-18, edf980a0). It says none of them.
function agedSaid(to) {
    return `launcher: his words to ${to}, kept beside its row from a refusal unheard, aged`
        + " out at seven days with no answer given there";
}
