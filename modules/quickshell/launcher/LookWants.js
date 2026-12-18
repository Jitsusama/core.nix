// A look a session can't put on Joel's list, as a cloud room's can't, since no launcher reads a
// room's looks folder: the harness raises it instead as the session's want (its look-want.ts),
// and this reads such a want back into a look, as Looks.js reads one from its file, so For You
// lists it among the looks rather than under what a session asks (WCJQSG, 2026-12-02). Its
// Open opens what it points at and its choices answer the want, the session's own road back,
// as Now.qml's openLook and answerLook do. Kept apart from the view, so the
// `a-look-leads-to-its-cell` check runs it in Qt's own engine (tests/look-cells.qml).
.pragma library
.import "ForYou.js" as ForYou
.import "LookCopies.js" as LookCopies
.import "LookForm.js" as LookForm
.import "LookPlaces.js" as LookPlaces
.import "Looks.js" as Looks
.import "Raised.js" as Raised
.import "Shows.js" as Shows

// What such a look may be about: a page or a pull request, on the web, or a page that is a
// place of the launcher's own (LookPlaces.js). A room's path, diff or terminal names something
// on the room, and any other scheme would have this machine open what a room picked, so a want
// pointing at one stays what its session asks, unless it offers choices, when it is a look
// that leads to its session (leadsThere), or asks nothing back, when it is no row (asking).
const KINDS = ["pr", "page"];
const WEB = /^https:\/\/[^\s/]+(?:\/\S*)?$/u;
// How many of a look's choices are offered, as Looks.js's OFFERED.
const OFFERED = 4;
// How the harness words such a want, where it says no look of its own (harness #2650 adds
// `ask.look`; a room's image before it, and a look whose parts held a secret, say only these).
const TITLED = "Look: ";
const OPENS = "Open: ";
// The most characters of a room's file a want carries, as the harness holds it
// (look-want.ts, which cuts a longer file at its end and says so): a want saying more is
// none the harness raised, so no file of it is read here.
const TEXT_MOST = 32000;
// What a carried file's name here is made of: anything else in its look's id, which holds
// its session's address as the room says it, is written as a dash (copied).
const UNPLAIN = /[^A-Za-z0-9.-]/gu;
const MARKDOWN = /\.(?:md|markdown)$/iu;

function named(value) {
    return typeof value === "string" && value.trim() !== "";
}

// The look `title` and `target` say, of the kind LookCopies.js's kindAt reads of `kind`, or
// null where either is missing or the target is neither on the web nor a page of this
// machine's own sites.
function pointing(title, target, kind) {
    const called = String(title ?? "").trim();
    const at = String(target ?? "").trim();
    if (called === "" || !(WEB.test(at) || LookCopies.sitePage(at))) {
        return null;
    }
    return { title: called, target: at, kind: LookCopies.kindAt(kind, at) };
}

// The look a room's file is where its want carries the file's words (`look.text`, the
// harness's look-want.ts, with `look.cut` where it sent only their start): nothing here
// opens a room's path, yet its words written to a file of this machine's own can be read,
// so its Open does that (Now.qml's openLook, copied) where the want was a row of choices
// with nothing to read them against (WCJQSG, 2026-12-10). It has no target, since the
// room's path names nothing here and is never opened; `form` is how its file here ends,
// this machine's pick of two by how the room's path ends, never the room's word. Null
// where it says no title, no words, or more of them than the harness sends.
function carried(given) {
    const called = String(given.title ?? "").trim();
    const { text } = given;
    if (called === "" || typeof text !== "string" || text.trim() === ""
        || text.length > TEXT_MOST) {
        return null;
    }
    return { title: called, target: "", kind: "file", text, cut: given.cut === true,
        form: MARKDOWN.test(String(given.target ?? "")) ? "md" : "txt", reads: readsAs(text) };
}

// A few letters that tell one carried text from another: how long it is and Qt's digest
// of it. A carried look points at nothing, so without them two files raised under one
// id with the same title, lines and choices read as one look, and a choice pressed on a row
// held still went for words he never opened (saysOf; #9420's round). A sum of its
// characters each times 31 told texts apart against accident alone: "Aa" and "BB" gave
// one mark, as did any text with two characters traded one up and thirty-one down, which
// whoever writes the room's file could pick (#9430's round).
function readsAs(text) {
    return `${text.length}:${Qt.md5(text)}`;
}

// Whether look `one` is a room's file whose words its want carries: the one test by which
// its drawer says a copy opens and its Open writes one (Now.qml's lookDrawer and openLook).
// Asked of its words alone, a look's file naming a `text`, which any session can write, had
// its drawer say a copy where its Open opened what the file points at (#9420's round).
function opensCopy(one) {
    return one?.want !== undefined && one.kind === "file" && typeof one.text === "string";
}

// Which of the drawer's words say what such a look's Open opens: only the start of its file
// where its room cut it, else a copy of it; "" for any other look, whose drawer says what
// it points at.
function opensSaid(one) {
    if (!opensCopy(one)) {
        return "";
    }
    return one.cut === true ? "opensStart" : "opensCopy";
}

// The copy a carried look's words are written to: `name`, its file's in a folder of this
// machine's own, its id with all but letters, digits, dots and dashes written as dashes, so it
// holds no step into another folder and nothing a shell or a program reads as more than a name,
// behind a word of the shell's so it's never a name of dots alone.
//
// And `by`, what opens it, the file's path to follow: a markdown copy is read in the reader,
// asked for by its own program (`reader`, "" on a machine without one), and anything else,
// a markdown copy with no reader too, is written as plain text and opened by what opens
// that. Opened by its ending alone, a copy went to whatever the desktop took its kind to
// be, and the desktop reads a file's first bytes as well as its name: a markdown copy whose
// words began with a bare svg tag was a picture's, while plain text's ending held whatever
// its words began with (#9420's round; tried 2026-12-10). One answer gives both, so a
// file never ends as markdown where nothing here is asked to read it as that.
function copied(one, reader) {
    const reads = one?.form === "md" && named(reader);
    const plain = String(one?.id ?? "").replace(UNPLAIN, "-").slice(0, 120);
    return { name: `quickshell-look-${plain}.${reads ? "md" : "txt"}`,
        by: reads ? [reader] : ["xdg-open"] };
}

// The look the want carries: its own `ask.look`, else from its words, "Look: <title>" and a
// last line "Open: <target>"; null where it says neither.
function pointedBy(wants, quest) {
    const given = wants.ask?.look;
    if (given !== undefined && given !== null) {
        if (given.kind === "file") {
            return carried(given) ?? LookCopies.wordless(given, quest);
        }
        // A path, diff or terminal a room points at is the room's, so a want naming one
        // points at nothing here (leadsThere), and its words aren't read for another.
        return !KINDS.includes(given.kind) && given.kind !== undefined ? null
            : LookPlaces.pointing(given) ?? pointing(given.title, given.target, given.kind);
    }
    const said = String(wants.said ?? "");
    const lines = String(wants.asked ?? "").split("\n");
    const last = lines.pop() ?? "";
    if (!(said.startsWith(TITLED) && last.startsWith(OPENS))) {
        return null;
    }
    return pointing(said.slice(TITLED.length), last.slice(OPENS.length), undefined);
}

// The want an answer names, as the agents daemon keys it (modules/agents/src/wants.rs's
// answers): `<kind>@<since>`, its time to the millisecond, so one raised since is refused
// rather than answered; "" where its time can't be read.
function keyOf(wants) {
    const since = ForYou.when(wants.since);
    return since === null ? "" : `${wants.kind}@${new Date(since).toISOString()}`;
}

// The id of the look the session at `address` raised as its want `asks` (keyOf's).
function idOf(address, asks) {
    return `want:${address}:${asks}`;
}

// What a want offers, as a look's choices: each by its value, labelled, with what follows it
// and what picking it bids where it says (ForYouAsks.js's bidOf reads that).
function offersOf(wants) {
    const choices = Array.isArray(wants.ask?.choices) ? wants.ask.choices : [];
    return choices.filter(one => named(one?.value)).slice(0, OFFERED).map(one => Object.assign({
        value: one.value,
        label: named(one.label) ? one.label : one.value,
        follows: named(one.description) ? one.description : ""
    }, one.bid === undefined ? {} : { bid: one.bid }));
}

// The look a want offering choices of its own is where nothing here opens what it points
// at, a room's path, diff or terminal, or a page off the web: one that leads to its session,
// `address`, which waits on him with them. A room's ask is a look of its own window with
// choices, and said as what its session asks its row read the session's name and "needs
// your yes", its title, what happened and what follows each choice nowhere (XL4N3E,
// 2026-12-10). Only one carrying a look that says its kind and title, as the harness
// raises one, so a gate's approval, however worded, stays its session's; as does one that
// also takes his words, which a look's row has no way to give. Never one that only shows
// him something (Shows.js): its row asked nothing and led to a window that said nothing of
// why he was there (Joel, 2026-12-16: "my look list sent me here, what is up?"), so it is
// no look, and no row of its session's either (asking).
function leadsThere(wants, address) {
    const given = wants.ask?.look;
    const chosen = typeof given?.kind === "string" && named(given.title)
        && wants.ask.allowOther !== true && offersOf(wants).length > 0;
    return chosen && !Shows.only(wants)
        ? { title: given.title.trim(), target: address, kind: "terminal" } : null;
}

// The look a session's want is, or null for any other want: only an approval, which the
// harness raises a look as, saying what it points at on the web, or, offering choices,
// leading to its session (leadsThere), from a time it can be answered by. Its id is
// its session's and its want's, so a want raised once the last was lowered is a look of its
// own, while one raised over another keeps its id (reworded). It has no file, so nothing
// settles it but the session lowering its want; `want`
// names the session its answer goes to and the want it answers (`asks`), so an answer never
// reaches a later want, with the count of its raising where its session says one (`raised`,
// Raised.js), since a second look alike in every word is raised under the same id, and
// `cell` the session Talk reaches. It names no `address` of its own,
// by which ForYou.js's lookThing would count it as blocking that session, since raising it
// never stops the session (look-want.ts).
function look(session) {
    const wants = session?.presence?.wants;
    const address = String(session?.address ?? "");
    if (wants?.kind !== "approval" || address === "") {
        return null;
    }
    const quest = String(session.presence.questInfo?.id ?? session.presence.quest ?? "");
    const pointed = pointedBy(wants, quest) ?? leadsThere(wants, address);
    const asks = keyOf(wants);
    if (pointed === null || asks === "") {
        return null;
    }
    // What happened and why it matters, the lines before what it opens, as look-want.ts's
    // askedOf writes them.
    const lines = String(wants.asked ?? "").split("\n").map(line => line.trim());
    const told = lines.filter(line => line !== "" && !line.startsWith(OPENS));
    const raised = Raised.count(wants.ask?.raised);
    const one = Object.assign(pointed, {
        v: 1,
        id: idOf(address, asks),
        state: "waiting",
        happened: told[0] ?? "",
        matters: told.slice(1).join(" "),
        why: told.join(" "),
        since: ForYou.when(wants.since),
        resolved: null,
        offers: offersOf(wants),
        cell: address,
        quest,
        file: "",
        whole: pointed.kind === "file" ? LookCopies.whole(wants.ask?.look?.copy, quest) : null,
        want: Object.assign({ address, asks }, raised === null ? {} : { raised })
    });
    one.words = LookForm.wordsOf(LookCopies.summed(one));
    // One that only shows him something asks nothing back, as one offering nothing does; one
    // that also takes his words asks, as the daemon says its session does.
    one.shows = Shows.only(wants);
    one.asks = one.offers.length > 0 && !one.shows;
    // Whether its session's machine is out of reach (PiSource.js's `reachable`), which its
    // row says, and where what he gives it is kept until it's back (Now.qml's answerLook).
    one.unreached = session.reachable === false;
    // One raised beside what its session leads with (ForYouAsks.js's ledByLook) says so.
    one.besides = session.besides === true;
    return one;
}

// The looks among `sessions`' wants, as Looks.js's looks splits a folder's: `waiting`, those
// that ask something, and `reading`, those that ask nothing, each the oldest first; and
// `addresses`, the sessions led by one, whose want For You lists as a look rather than again
// as what the session asks: never one that raised it beside what it leads with (besides).
function looks(sessions) {
    const found = (sessions ?? []).map(look).filter(one => one !== null)
        .sort((a, b) => (a.since ?? 0) - (b.since ?? 0));
    return {
        waiting: found.filter(one => one.asks),
        reading: found.filter(one => !one.asks),
        addresses: found.filter(one => !one.besides).map(one => one.want.address)
    };
}

// The value that answers opening look `one`, where opening answers it: one that only shows him
// something was seen; else null, since a look with choices, or one taking his words, waits.
function openAnswers(one) {
    return one.want !== undefined && one.shows === true ? Shows.SEEN : null;
}

// Whether `choice` says only that he saw it: the one answer kept to send later, at an instant
// no Return of his stands behind, since "he saw it" is true of what his Return gave whatever
// the want has become by then, and a choice among several isn't (HBZALA, 2026-12-09).
function saysSeen(choice) {
    return choice?.value === Shows.SEEN;
}

// How many times a look read away is said so to its session once it's back, before it's put
// on his list again as one unanswered: a send the node refuses each time would else go out
// at every word of its sessions, for as long as the want stood.
const AWAY_TRIES = 3;

// `held`, what Joel gave each look he read while its session's machine was out of reach, by
// the look's id (Now.qml's looksSeenAway), with `choice` kept for `id` and no send tried yet,
// or `id` let go where `choice` is null. One whose want was lowered meanwhile is named by no
// look again and stays held until the shell next starts: a few words for each such look, as
// often as a machine drops away. What the look said as he read it is kept where `choice`
// says it (`says`, saysOf's), so another look heard under its id since is told (reworded).
function readAway(held, id, choice) {
    const next = Object.assign({}, held);
    delete next[id];
    if (choice !== null) {
        next[id] = Object.assign({ value: choice.value, label: choice.label, tries: 0 },
            choice.says === undefined ? {} : { says: choice.says });
    }
    return next;
}

// What look `one` says, in words that tell it from another its session raises under the same
// id: what it's called, what it opens, why, the values it offers and whether it only shows,
// and the count of its raising where its session says one, by which a second look alike in
// every word is another; and, of a room's file, the mark of the words it carries (readsAs),
// which every other look lacks, so what was kept of one before reads as it did.
function saysOf(one) {
    return JSON.stringify([one.title, one.target, one.why,
        (one.offers ?? []).map(each => each.value), one.shows === true,
        one.want?.raised ?? null].concat(one.reads === undefined ? [] : [one.reads]));
}

// The ids of the looks of `found` that read otherwise now than when Joel answered them
// (`answers`, Now.qml's lookAnswers) or read them away (`held`), each kept with what the look
// then said (`says`, saysOf's). A look's id is its session's and its want's, and the harness
// keeps a want's id, its kind and when that kind first stood, through every look raised
// while another stands (its wants.ts): a second look, or the one beneath once the topmost is
// answered, is heard under the id of the first, whose answer isn't its own. One kept with
// nothing of what it said, as a file's look is, is never one of them.
function reworded(found, answers, held) {
    const other = (kept, one) => kept !== undefined && kept.says !== undefined
        && kept.says !== saysOf(one);
    return found.waiting.concat(found.reading)
        .filter(one => other(keptOf(answers, one.id), one) || other(held[one.id], one))
        .map(one => one.id);
}

// Which showing of itself a file's look `one` is, the count its record names (Raised.js),
// or null where it names none: an answer to it is kept with it.
function shownAt(one) {
    return Raised.count(one.raised);
}

// The ids of the files' looks of `listed` whose answer (`answers`, Now.qml's lookAnswers)
// was given to another showing than the look now names. A file's look keeps its id when its
// session points at the same thing again, and its count moves; his answer names the showing
// he was shown, so the session takes it for no other. Kept by the id alone, an answer its
// session had refused for its count left the look shown again off his list as answered
// (#9183's round). A look a session raised as its want is `reworded`'s, never one of these.
function shownAgain(listed, answers) {
    return listed.filter(one => one.want === undefined && keptOf(answers, one.id) !== undefined
        && (keptOf(answers, one.id).raised ?? null) !== shownAt(one)).map(one => one.id);
}

// The answer `answers` (Now.qml's lookAnswers) keeps under the id itself, or undefined. A
// file's look is named by its session, and one named as a member every object has, as
// "constructor", read as answered with nothing kept: off his list in shownAgain (#9209's
// round), and never answerable wherever else the answers were read by the id alone, since
// an answer that isn't there read as one still out (#9227's round; Looks.js reads its own
// the same way). Qt's engine has no Object.hasOwn to ask with.
function keptOf(answers, id) {
    return Object.keys(answers ?? {}).includes(id) ? answers[id] : undefined;
}

// Why a press on a look's row, drawn as `one`, answers nothing now, or "" where it may:
// "unlisted" where a session's want look is no longer among those `listed` (For You's, or
// those heard while it's read away), and "again" where what stands under its id is
// another, a want's look that reads otherwise among `listed` or a file's look that `told`
// (the files' looks as they're told, answered or not) names as another showing. A file's
// look is read as told, never as listed: one whose answer was taken leaves the list, so a
// row of an older showing found nothing there, sent, and laid its answer over the one
// kept for the newer (#9209's round). One told no longer, its file resolved or its time
// past since the row was drawn, is "unlisted" too: read as answerable, a row held still
// sent its answer to a look already settled and kept it as one still out (#9227's round).
// Each is found among its own kind alone: a file's look can't carry a want look's id,
// which the to-do daemon reads from no file (its stream.rs's own_file), and a look of one
// kind is never taken for the other's all the same.
function staleAs(one, listed, told) {
    const wants = one.want !== undefined;
    const now = (wants ? listed : told)
        .find(each => each.id === one.id && (each.want !== undefined) === wants);
    if (now === undefined) {
        return "unlisted";
    }
    const moved = wants ? saysOf(now) !== saysOf(one) : shownAt(now) !== shownAt(one);
    return moved ? "again" : "";
}

// The words a stale press is told in (words/on.json's waiting): off his list, or
// answered already where it left his list as the answer kept under its id (`kept`) was
// taken, which is why it's gone and says more than that it is (#9271's round); or shown
// again, where what now stands is his to answer as it reads, or was answered since
// (`kept`, taken or still out), so it's listed no more: "it's listed as it now reads"
// was said of one that had just left his list as answered (#9227's round).
function staleSaid(stale, kept) {
    const answered = !!kept && !kept.failed;
    if (stale !== "again") {
        return answered && kept.taken === true ? "answeredAlready" : "offList";
    }
    return answered ? "shownAnswered" : "shownAgain";
}

// Why a press on a look's row, drawn as `one`, sends nothing though the look stands, from
// the answer `answers` (Now.qml's lookAnswers) keeps under its id, as the words it's told
// in, or "" where it may send: answered already once the node took one; and, while one
// is out with no word come of it (Looks.js's awaiting, which keeps its choices off the
// row too, so both ask one thing), still on its way, or, at `nowMs` past when a word of
// it comes (Looks.js's unanswered, as the row's side says by then), that nothing has
// come of it: "on its way" was said of one an hour out (#9289's round). A second can't
// follow one that may yet reach its session. One that failed may be answered again, and
// so may a file's look gone quiet. Each was refused with no word but a file's taken one,
// and a Return that did nothing and said nothing read as one unheard (#9271's round).
function spentAs(one, answers, nowMs) {
    const kept = keptOf(answers, one.id);
    if (!kept || kept.failed) {
        return "";
    }
    if (kept.taken === true) {
        return "answeredAlready";
    }
    if (!Looks.awaiting(one, answers)) {
        return "";
    }
    return Looks.unanswered(one, answers, nowMs) === "unheard" ? "answerUnheard"
        : "answerOnItsWay";
}

// `held` with one more send tried for `id`, where it holds it.
function tried(held, id) {
    const one = held[id];
    return one === undefined ? held
        : Object.assign({}, held, { [id]: Object.assign({}, one, { tries: one.tries + 1 }) });
}

// Whether a send of the answer kept for a look (`answer`, Now.qml's lookAnswers') is too
// soon to try again at `nowMs`: one that went with nothing heard of it may have arrived, so
// the launcher takes no second answer to its session for `standsMs` (TalkAnswers.js's
// SENT_STANDS_MS). A try inside that sends nothing, and counted, it spent one of the few a
// look read away is given (#9118's round). One the node refused, or never sent, isn't held.
// Nor is one dated after `nowMs`, as a clock set back leaves it: read as too soon, it was
// held unsent and uncounted for as long as the clock went back (#9146's round), where a
// try that may send nothing is bounded by the few a look is given.
function tooSoon(answer, nowMs, standsMs) {
    const since = nowMs - (answer?.at ?? Number.NaN);
    return answer?.failed === "dropped" && since >= 0 && since < standsMs;
}

// Look `one` as `found` hears it now, by its id, or `one` where it's heard no longer: a row
// held still on screen gives the look as it stood when the row was made, and its machine
// may have come back, or gone, since (#9078's round).
function heardAs(found, one) {
    return found.waiting.concat(found.reading).find(each => each.id === one.id) ?? one;
}

// The looks of `found` whose kept answer is due to go: in reach again, still only showing
// him something, held by `held`, and with no answer of `answers` (Now.qml's lookAnswers) on
// its way or taken. One whose send failed is due again, and one refused before it went.
function dueBack(found, held, answers) {
    return found.waiting.concat(found.reading).filter(one => {
        const answer = keptOf(answers, one.id);
        return one.unreached !== true && one.shows === true && held[one.id] !== undefined
            && (answer === undefined || Boolean(answer.failed));
    });
}

// The ids `held` names whose answer the node took and whose look `found` hears no longer:
// said, and its session's want lowered, so there's nothing left to hold. Until its session
// lowers it the look is heard still, and let go then it would come back on his list, said
// answered, for as long as its session took to read the answer.
function saidBack(found, held, answers) {
    const heard = found.waiting.concat(found.reading).map(one => one.id);
    return Object.keys(held)
        .filter(id => keptOf(answers, id)?.taken === true && !heard.includes(id));
}

// The ids `held` names whose look `found` hears as one that no longer only shows him
// something: its session's want came to ask under the same id, so "seen" isn't its answer
// and it's his to answer, on his list.
function askedBack(found, held) {
    return found.waiting.concat(found.reading)
        .filter(one => held[one.id] !== undefined && one.shows !== true)
        .map(one => one.id);
}

// `found`, as looks gives them, less those `held` names (readAway): read while their machine
// was away, they're on his list no longer, though their sessions' wants are looks still.
function unseen(found, held) {
    if (Object.keys(held).length === 0) {
        return found;
    }
    const left = one => held[one.id] === undefined;
    return {
        waiting: found.waiting.filter(left),
        reading: found.reading.filter(left),
        addresses: found.addresses
    };
}

// The looks of `split`, Looks.js's, with `wanted`'s beside them (looks), so Joel's answer to
// one moves it to History as it moves a look from a file (Looks.js's taken).
function joined(split, wanted) {
    return {
        waiting: split.waiting.concat(wanted.waiting),
        reading: (split.reading ?? []).concat(wanted.reading),
        history: split.history ?? []
    };
}

// `sessions` that want Joel, but for those whose want is a look (looks), which count as the
// looks they are instead, so one counts once, and one asking nothing back not at all, as a
// look from a file does (ForYouHolds.qml; Now.qml's sessions): where nothing here opens
// what it shows it is no look either (leadsThere), and stays no row of its session's.
// One raised beside what its session leads with takes that session from here no more.
function asking(sessions) {
    const theirs = looks(sessions).addresses;
    return (sessions ?? []).filter(session => !theirs.includes(String(session?.address ?? ""))
        && (session?.besides === true || !Shows.only(session?.presence?.wants)));
}
