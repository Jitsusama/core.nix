// The pile of letters Super+N goes through, as Now holds it (Now.qml's
// letters): what For You holds that needs Joel now and the margin's pieces
// that want him this minute, handed to Letters.js as plain things, and the
// one opened as a place of the launcher's own, so -, Escape, ]b and [b, d,
// the foot and the timing lines are the launcher's (Y2YBTS, 2026-12-15). It
// works nothing out of its own: which opens is Letters.js's to say, and a
// letter's rows are the rows the thing has where it stands today, For You's
// for a session's ask or a thing to do, Now's for a piece, led by one row
// saying what it is, under a head saying what led to it and how it
// stands (Letter.qml).
//
// The place is one row, whatever letter it holds, saying the letter opened
// as it's asked: the launcher keeps the steps into a place between
// openings (Launcher.qml's keepPlace), and a row made for each letter would
// be drawn for a frame naming the letter before.
import qs
import QtQuick
import "Ago.js" as Ago
import "AskAnswered.js" as AskAnswered
import "AskChanged.js" as AskChanged
import "ForYouAsks.js" as ForYouAsks
import "Letters.js" as Letters
import "TalkAnswers.js" as TalkAnswers

QtObject {
    id: pile

    // Now, whose rows a letter's are and whose launcher it opens in.
    required property var now

    // The letter opened, by its name among what the pile holds, or "".
    property string on: ""
    // The pile's names as held since the launcher opened (Letters.held).
    property var held: []
    // The key of the row Super+N last led to, a letter's place, Needs You
    // on the row of a thing that is no letter, or For You, while the
    // launcher still holds it open: pressed again on a thing of the
    // pile's it opens the next, and on For You past the last it closes.
    property string through: ""
    // Super+N's chord as it's drawn, which a letter's place says opens the
    // next (Letters.nextKey), read from the action that opens this place
    // as the pieces read theirs (pieces/Waiting.qml).
    readonly property string chord: Letters.chordSaid((Shortcuts.actions
        .find(action => action.opens === "next") ?? { chord: [] }).chord)
    // The words a letter is said in.
    readonly property var said: Words.of("on:waiting:next").said ?? {}
    // The sentences it says of its own in a letter's head.
    readonly property var tells: Words.of("on:waiting:next").tells ?? {}
    readonly property bool up: now.launcher?.open === true
    // Shut, the pile is let go whole, so one opened next, by Super+N or by
    // the launcher's own row for it, is counted afresh from its first and
    // never taken up where an earlier opening left it.
    onUpChanged: {
        if (up)
            return;
        through = "";
        on = "";
        held = [];
    }
    // The names still standing while a letter is opened, so one that
    // leaves, answered, done or put off, opens the next (followed). Bound
    // only then: the pieces move every few seconds, and nothing reads the
    // pile while the launcher is shut.
    readonly property var standing: up && on !== "" ? things().map(thing => thing.is) : []
    // After the turn that changed them, so the act that ended a letter is
    // through with the launcher before the next opens under it.
    onStandingChanged: Qt.callLater(pile.followed)
    // The talks his kept answers named that their sessions have said they took, by
    // the receipts the agents daemon serves beside a session's talks, as one line,
    // which tells only as it changes: the receipts are said again as they were at
    // every hearing. The kept answer itself says taken only where that came before
    // the node's word, and never when (TalkReceipts.js's receipted). What the daemon
    // holds is changed in place and tells nothing, so Agents' count of its talks'
    // moves is read here for this to be read again as a receipt comes.
    readonly property string takenNow: {
        const agents = now.source("agents");
        void agents?.talksMoves;
        const kept = agents?.answeredTo ?? {};
        const said = to => agents?.rowsKind?.held?.[`talks:agents:${to}`]?.receipts ?? [];
        return Object.keys(kept).map(to => (kept[to] ?? []).map(one => one.talk)
            .filter(talk => said(to).some(each => each?.id === talk
                && each.stage === "taken")).join(" ")).filter(talks => talks !== "")
            .join(" ");
    }
    // When each was first heard taken here, by its talk, which Letters.withSession
    // holds its ask out from; laid anew as a hold ends, so what reads it reads again,
    // without those whose answers are kept no more.
    property var took: ({})
    onTakenNowChanged: {
        const fresh = takenNow.split(" ").filter(talk => talk !== ""
            && took[talk] === undefined);
        if (fresh.length === 0)
            return;
        const stamped = Object.assign({}, took);
        for (const talk of fresh)
            stamped[talk] = Date.now();
        took = stamped;
        holds.restart();
    }
    readonly property Timer holds: Timer {
        interval: Letters.takenHolds()
        onTriggered: {
            const kept = pile.now.source("agents")?.answeredTo ?? {};
            const named = talk => Object.keys(kept).some(to => (kept[to] ?? [])
                .some(one => one.talk === talk));
            const still = {};
            for (const talk of Object.keys(pile.took).filter(named))
                still[talk] = pile.took[talk];
            pile.took = still;
        }
    }

    // What For You weighs as needing him now, each named as For You names
    // it, and the pieces that want him this minute: the machine's own, as
    // a battery about to go, and a meeting begun that he's in with others
    // (Piece.qml's now and waited). A session's ask, or a look it blocks
    // on or raised to be answered, waits on his word; a thing to do and a
    // piece are his to do; a notice only tells him. A person's piece that wants him now, as a
    // call ringing, has a surface of its own and is none of the pile's;
    // nor is a piece people wait on that says no letter of its own, as
    // the meeting's does while the meeting it tells isn't the one they
    // wait in (modules/google/Starting.qml), so no letter names, times or
    // joins another meeting than theirs. A session's ask he has answered
    // is none of it from the moment the node has put his answer, though
    // its session asks it still, nor one he has written to (left), its
    // session heard or not.
    function things() {
        const from = item => item.kind === "agent" ? "session"
            : item.toDo !== undefined ? "todo" : item.kind;
        const ours = now.forYouBands.all.map(item => ({
            is: item.is,
            from: from(item),
            asks: item.kind === "agent"
                || item.kind === "look" && (item.thing?.asks === true
                    || Number(item.thing?.blocks ?? 0) > 0),
            does: item.kind === "do",
            since: item.thing?.since ?? null,
            item
        })).map(thing => Object.assign(thing, { answered: left(thing) }));
        const wanting = Facts.all.filter(fact => fact.entry.mark !== null
            && fact.entry.mark !== "forYou" && fact.piece?.present && fact.piece.active
            && fact.piece.wants);
        const begun = piece => piece.waited === true && piece.letter?.began !== undefined;
        const pieces = wanting.filter(fact => begun(fact.piece)
            || fact.piece.now === true && fact.piece.hue === "machine").map(fact => ({
                is: `piece:${fact.entry.mark}`,
                from: begun(fact.piece) ? "meeting" : "machine",
                does: true,
                since: fact.piece.letter?.began ?? null,
                fact
            }));
        return Letters.pile(ours.concat(pieces));
    }

    // Whether the ask `thing` is waits on its session and on him no more (has). One
    // the daemon keeps while its session is unheard is answered through the daemon,
    // which says of it on its own row, so no answer the shell keeps is read for it:
    // it waits on him no more only where its record bears the mark of a line he
    // typed to its session (AskAnswered.unheard), which the daemon keeps as last
    // heard. Read as his there, an ask he had answered was a letter again the
    // moment its session dropped out of reach, asking twice for a yes that is
    // asked for once (Joel, 2026-12-18).
    function left(thing) {
        if (thing.from !== "session")
            return false;
        const kept = thing.item.unheard ?? null;
        if (kept !== null)
            return AskAnswered.unheard(kept) !== null;
        return has(thing.item.cell().address, wantOf(thing).want);
    }

    // Whether what the session at `address` asks, `asked` as the agents daemon serves
    // it, waits on that session: he has written to it, or the node has put his answer
    // to it and its session is yet to take that or took it this moment
    // (Letters.withSession), by the answers the shell keeps for the session.
    function has(address, asked) {
        const to = String(address).toUpperCase();
        return Letters.withSession({ list: now.source("agents")?.answeredTo?.[to], took },
            { want: asked?.answers?.want, says: TalkAnswers.asksOf(asked),
                writtenTo: asked?.writtenTo }, Date.now());
    }

    // His answer to the ask `thing` is that its session took and asks again past
    // (Letters.answeredBefore): what he answered, when, and whether in his `own`
    // words, which it is unless it names an answer the ask lists or the row that
    // agrees to its choice. Null with none kept, as for one whose session is unheard.
    function answeredBefore(thing) {
        if (thing.from !== "session" || (thing.item.unheard ?? null) !== null)
            return null;
        const asked = wantOf(thing).want;
        const to = String(thing.item.cell().address).toUpperCase();
        const one = Letters.answeredBefore({ list: now.source("agents")?.answeredTo?.[to],
            took }, { want: asked?.answers?.want, says: TalkAnswers.asksOf(asked) });
        const named = (asked?.answers?.choices ?? [])
            .map(each => String(each.label ?? each.value))
            .concat(Words.name("on:waiting:goWith"));
        return one === null ? null : { words: one.words, at: Letters.when(one.at),
            own: !named.includes(one.words) };
    }

    // The same of a session's first ask, which For You's row and count read
    // (Now.qml's askAnswered), so the pile and they can't part.
    function answered(address) {
        return has(address, now.source("agents")?.wantOf(address) ?? null);
    }

    // The thing whose letter the place holds: the one opened while it
    // stands, and once it has left the one that opens next (followed), so
    // the place never lists an earlier letter between the two. With none
    // opened yet, as when the place is reached by its name alone from the
    // launcher's own row for Super+N, it's the first that opens as one.
    // Null with none.
    function current() {
        const all = things();
        const names = all.map(thing => thing.is);
        const name = names.includes(on) ? on : Letters.nextOf(held, names, on);
        const thing = all.find(each => each.is === name) ?? null;
        if (thing !== null && Letters.opened(thing))
            return thing;
        return on === "" ? all.find(each => Letters.opened(each)) ?? null : null;
    }

    // The row a thing has where it stands today: For You's, made as For
    // You makes it, or Now's for a piece.
    function own(thing) {
        return thing.fact ? now.made(thing.fact) : thing.item.make(Date.now());
    }

    // What a session's ask says beyond its row, the want the agents daemon
    // serves for it: its first, or the one beside it that For You names.
    // With it goes the title of the session that asks. One the daemon
    // keeps while its session is unheard has no session to read, so its
    // record says all three, as its row in For You is made of it alone
    // (Now.qml's unheardRow): read as a session's, its letter threw as
    // the launcher showed it (a gate on main, 2026-12-16).
    function wantOf(thing) {
        const kept = thing.item.unheard ?? null;
        if (kept !== null) {
            const title = String(kept.title || kept.address);
            return { title, line: String(kept.said || kept.asked || title), want: kept };
        }
        const session = thing.item.cell();
        const beside = now.besideAsks.find(each => each.session.address === session.address
            && ForYouAsks.wantNamed(session.address, each.one.wants, each.one.since) === thing.is);
        if (beside)
            return { title: session.title, line: String(beside.one.said || session.title),
                want: beside.one };
        const agents = now.source("agents");
        return { title: session.title, first: true,
            line: String(agents?.askedOf?.(session.address) || session.title),
            want: agents?.wantOf(session.address) ?? null };
    }

    // The parts a letter says above its rows, from where the thing stands
    // today: what triggered it, what it is, what led to it, what it holds
    // up and since when. A session's ask says what led to it and what it
    // holds up where its want carries them apart (`parts`, as LNDDM0 and
    // this agreed them, 2026-12-16), and else what led to it only as its
    // whole question does past its own line (Letters.ledBy), holding up
    // its session. A thing to do that blocks any holds up its session, or
    // what it says it does where others wait on that session, as one
    // standing not presenting says how many (NotPresenting.js's toDo).
    // The options its parts list, and the one it would
    // choose, are said under what led to it only where it serves no
    // answers, which are its rows (Letters.labelled); and the one it would
    // choose not there either where a row of its agrees to it, so it's
    // said once (E6N55C, 2026-12-16: "the choice is said once, on the
    // row"). That row is its session's first ask's alone, heard (Now.qml's
    // wantRow), so one kept unheard or asked beside says it above still.
    // A piece says
    // what its letter holds past its notice (Piece.qml's letter): what
    // he's to do and what happens otherwise, or when it began and who is
    // in it, and nothing where it has neither.
    function saysOf(thing) {
        if (thing.from === "session") {
            const asked = wantOf(thing);
            const parts = asked.want?.parts ?? {};
            const served = (asked.want?.answers?.choices ?? []).length > 0;
            const led = parts.ledTo || Letters.ledBy(asked.line, TalkAnswers.whole(asked.want));
            const agreed = asked.first === true && Letters.goesWith(asked.want,
                Words.of("on:waiting:goWith").tells?.yes) !== null;
            const listed = agreed ? Object.assign({}, parts, { recommended: "" }) : parts;
            return { triggered: asked.title, is: asked.line,
                holds: String(parts.holdsUp || asked.title),
                led, labelled: Letters.labelled(served ? null : listed, tells)
                    .concat(Letters.againSaid(answeredBefore(thing), tells,
                        now.forYouSaid(Date.now()).clock))
                    .concat(AskChanged.line(asked.want, tells,
                        now.forYouSaid(Date.now()).clock)),
                since: thing.since };
        }
        if (thing.from === "todo") {
            const each = thing.item.toDo;
            // Its cell, as For You stands it under one: the session behind it.
            const session = thing.item.cell();
            const steps = (Array.isArray(each.steps) ? each.steps : [])
                .map((step, at) => `${at + 1}. ${step}`);
            return { triggered: WaitingOnYou.questOf(each) || session?.title || each.title,
                is: each.title, holds: Number(thing.item.thing.blocks ?? 0) > 0
                    ? String(each.holds || session?.title || "") : "",
                led: [String(each.why ?? "")].concat(steps).filter(part => part !== "")
                    .join("\n"), since: thing.since };
        }
        const piece = thing.fact.piece;
        const more = piece.letter ?? {};
        const began = Letters.when(more.began) !== null;
        // What began says when it began on its own line, so what its
        // notice says under its summary, the hours it runs, isn't said
        // over that: the time it started would stand twice.
        return { triggered: piece.title, is: piece.summary || piece.hint || piece.title,
            holds: String(more.by ?? ""), does: String(more.does ?? ""),
            began: began, since: more.began ?? null,
            led: more.unless || (began ? "" : piece.message || piece.context) };
    }

    // Whether the head drew what led to the letter cut short, as it says
    // once it has laid its lines (Letter.qml, through `cuts` below): only
    // then does the row saying what it is hold a drawer, with those words
    // whole.
    property bool cut: false

    // What the letter the place holds says of itself above its rows
    // (Letters.headSaid), or null with none or with nothing to say. With
    // it go `cuts`, which the head calls with whether it had to cut
    // what led to it, and `lays`, by which the launcher lays the card
    // for it (Letters.laid).
    function head() {
        const thing = current();
        if (thing === null)
            return null;
        const says = saysOf(thing);
        const since = Letters.when(says.since);
        const ago = at => Ago.ago(at, Date.now());
        const head = Letters.headSaid(says, said, since === null ? ""
            : Letters.sinceSaid(since, now.forYouSaid(Date.now()).clock, ago));
        return Letters.headSays(head) ? Object.assign(head, { cuts: was => pile.cut = was,
            lays: Letters.laid }) : null;
    }

    // A letter's rows: what it is, first, where the cursor lands, and then
    // the rows the thing has where it stands, an answer saying what
    // follows it after its name on every row at once, cursor or not, so
    // he compares them from the question (E6N55C, 2026-12-16: "to decide
    // he must compare"; `noteStands`). One too long for its row is cut
    // there at a whole word, and is whole at the row's side once he's on
    // it: its drawer is that note, which the launcher shows only where
    // the row cut it (Launcher.qml's drawerOf). The row that agrees to the
    // choice of an ask serving no answers is one of them, what follows it
    // being that choice (Now.qml's goWith). An ask's other acts, to
    // deal with it or put it off, may stand `below` the fold where its
    // card, as tall as its screen lets it be, can't hold them with what
    // led to it, its question and its answers (E6N55C, 2026-12-16: "«Deal
    // With It» and «Put It Off» are the rows that go below the fold,
    // never the context, the question or an answer"). A piece's are its
    // acts, however few, and all stay. Its way in and the door to its
    // cell aren't listed (Letters.listed).
    function rows() {
        const thing = current();
        const stood = thing === null ? null : own(thing);
        if (stood === null)
            return [];
        // Each choice as its row says it, so one that bids is followed by the launcher's
        // words and never by what its session wrote under a label like it (Now's bidWorded).
        const follows = (thing.from === "session"
            ? wantOf(thing).want?.answers?.choices ?? [] : []).map(one => now.bidWorded(one));
        const inside = thing.fact ? now.acts(thing.fact)
            : typeof stood.verbs === "function" ? stood.verbs() : [];
        const acts = inside.filter(row => row !== null).map(row => {
            const answer = follows.find(one => one.label === row.copies && one.side === row.side)
                ?? follows.find(one => one.label === row.copies && one.side === undefined);
            const leads = Letters.oneLine(answer?.description ?? row.goesWith);
            if (thing.from === "session" && answer === undefined && leads === "")
                return Object.assign({}, row, { below: true });
            return leads === "" ? row : Object.assign({}, row, {
                note: leads,
                noteStands: true,
                thing: true,
                drawer: () => ({ title: row.name, body: leads, prose: true })
            });
        });
        return [first(thing, stood, acts)].concat(Letters.listed(thing.from, acts));
    }

    // The row saying what a letter is: its line, and after it what he's
    // to do where it says so, as a battery's "plug in to keep going". It
    // has no number: what led to it and how it stands are the head's,
    // above it, where they stay as he moves over its answers, and the
    // rows under it count from one, so the answers read 1, 2, 3 (E6N55C,
    // 2026-12-15: "the question's row carries no number"). It holds a
    // drawer only where the head had to cut what led to it, saying those
    // words whole, in their paragraphs (E6N55C, 2026-12-16: "on the
    // question's row only where the block cut the context"). Its
    // Return is the way in (Letters.wayOf),
    // as Super+N then Return went to a notice's sender before, and never
    // an answer (E6N55C, 2026-12-15); with no way in it's held still and
    // says why, as a session out of reach is: that what he can do is
    // below, or, for one with no act at all, as a battery already saving
    // power, that there's nothing to press.
    function first(thing, stood, acts) {
        const says = saysOf(thing);
        const way = Letters.wayOf(thing.from, acts);
        return now.thing(Object.assign({
            key: `on:waiting:next:is:${thing.is}`,
            letterSays: true,
            unnumbered: true,
            thing: true,
            drawer: () => pile.cut
                ? { title: says.is, body: Letters.ledWhole(says), prose: true } : null,
            name: says.is,
            glyph: stood.glyph,
            hue: stood.hue,
            note: String(says.does ?? "")
        }, way === null ? {
            still: true,
            stillWhy: stood.stillWhy ?? (acts.length > 0 ? said.noWay : said.noAct) ?? "",
            verb: ""
        } : {
            // Its Return is that act whole (Launcher.qml's returnOf), so its run, the
            // foot's word for it and what it asks first never disagree with the act's row.
            returns: way
        }));
    }

    // The place Super+N opens: named for what triggered the letter it
    // holds, saying after that name where it is in the pile, in the room
    // the head keeps for what a place asks (`ask`), so the count is never
    // cut; what the letter says of itself above its rows (`letter`); the
    // key that opens the one after, among the foot's (`footKey`); and
    // what's beside it for ]b and [b.
    readonly property var place: {
        const made = now.member({
            key: "on:waiting:next",
            forYou: { kind: "do", source: "needs-you" },
            verb: "more",
            stays: true,
            thing: true,
            nested: true,
            name: Words.name("on:waiting:next"),
            glyph: Words.glyph("on:waiting:next"),
            hue: "muted",
            empty: Words.of("on:waiting:next").empty ?? "",
            letter: () => pile.head(),
            footKey: () => Letters.nextKey(pile.chord, pile.said,
                pile.after(pile.standing) !== ""),
            beside: by => pile.step(by),
            stepped: () => pile.adopted(),
            verbs: () => pile.rows(),
            targets: () => pile.rows(),
            run: () => pile.now.launcher?.enter(pile.place)
        });
        return now.gotten(made, { name: () => pile.named(),
            ask: () => Letters.countSaid(Letters.placed(pile.held, pile.on), pile.said) });
    }

    // What triggered the letter the place holds, or the place's own name
    // with none.
    function named() {
        const thing = current();
        return thing === null ? Words.name("on:waiting:next") : saysOf(thing).triggered;
    }

    // Whether the launcher shows what Super+N last led to.
    function shown() {
        const steps = now.launcher?.held ?? [];
        return up && through !== "" && steps[steps.length - 1]?.row?.key === through;
    }

    // Whether that's a thing of the pile's, which Super+N again goes on
    // from: a letter, or Needs You on the row of one that opens where it came
    // from, so such a thing never ends the walk before the letters after
    // it. Not For You past the last, or with nothing standing, where
    // Super+N closes.
    function goesOn() {
        return shown() && on !== "";
    }

    // Stepped into with no letter opened, as from the launcher's own row
    // for Super+N, which goes into the place by its name: the letter it
    // holds then is taken as opened, counted and followed as one Super+N
    // opened is.
    function adopted() {
        const thing = on === "" ? current() : null;
        if (thing === null)
            return;
        held = Letters.held([], things().map(each => each.is));
        on = thing.is;
        through = place.key;
    }

    // The letter standing after the one opened, among `names` still
    // standing, or "".
    function after(names) {
        return Letters.besideOf(held, names, { from: on, by: 1 });
    }

    // Super+N while a thing of the pile's is open: the next one, the one
    // left lying as ]b leaves it, so going through them is the one press
    // he opened them by (E6N55C, 2026-12-15, from Joel's "i love the
    // ability for me to actually go through that backlog going one at a
    // time", 2026-12-14); past the last For You opens, the foot saying so,
    // and there Super+N closes.
    function next() {
        if (after(things().map(thing => thing.is)) !== "") {
            // The chord is no key of the field's, so the foot is told to let go of what
            // the key before said, as it does at any key: a Return held on the letter
            // before said so, which is no word about this one.
            now.launcher.say([]);
            step(1);
            return;
        }
        on = "";
        now.launcher.intoOn("forYou", () => false, true);
        through = now.waiting?.key ?? "";
        now.launcher.say([[said.past ?? "", ""]], true);
    }

    // Opens the pile, the line in normal as Super+N's notices were: the
    // letter opened where it still stands, else the next, the cursor on
    // the row saying what it is; Needs You, inside For You, on the row of
    // a thing that opens where it came from; and For You on its first row
    // with none standing. From shut it's counted afresh from its first,
    // the pile let go as the launcher shut.
    function open() {
        const launcher = now.launcher;
        if (!launcher)
            return;
        const all = things();
        const names = all.map(thing => thing.is);
        // Found among the pile as it was held, the one that left still in
        // its place, and only then is that one counted no more.
        if (!names.includes(on))
            on = Letters.nextOf(held, names, on);
        held = Letters.held(held, names);
        const thing = all.find(each => each.is === on) ?? null;
        const stood = thing === null ? null : own(thing);
        if (stood !== null && Letters.opened(thing)) {
            launcher.intoOn("next", row => row.letterSays === true, true);
            through = place.key;
            return;
        }
        // What needs him now stands inside Needs You, For You's first
        // menu, so a thing's own row is reached through it; with none
        // standing For You opens on its menus.
        if (stood === null) {
            launcher.intoOn("forYou", () => false, true);
            through = now.waiting?.key ?? "";
            return;
        }
        launcher.intoOn("needsYou", row => row.key === stood.key, true);
        through = now.needsYouKey;
    }

    // ]b and [b: the letter beside the one opened, which stays lying; at
    // either end of the pile the foot says so, since a press must never
    // do nothing (Joel, 2026-11-15).
    function step(by) {
        const beside = Letters.besideOf(held, things().map(thing => thing.is),
            { from: on, by });
        if (beside === "") {
            now.launcher?.say([[(by < 0 ? said.first : said.last) ?? "", ""]], true);
            return;
        }
        on = beside;
        open();
    }

    // As what stands changes while a letter's place is the one held: the
    // letter opened having left, the next opens by itself, and with none
    // left For You does, the foot saying so, never the launcher shut on
    // nothing (Y2YBTS, 2026-12-15). What opens so opened under him by no
    // key of his, at a moment its source chose, so the launcher is told
    // and holds the Return pressed next, once, saying why: a Return meant
    // for the letter that left never goes into the next one's session or
    // joins its call (E6N55C, 2026-12-16, from Joel's "it is quite
    // dangerous", 2026-11-04, as Launcher.qml's unchosen quotes it whole).
    // It holds after his own answer too, since when the node says that's
    // in its session's inbox is no moment he chose. Where the last left
    // because he answered it, For You lists its ask until its session
    // takes that, so the foot keeps what he did, as its answer said it,
    // and says nothing more needs him only where that's so (E6N55C,
    // 2026-12-16: "Two statements on one glass that deny each other is
    // worse than either wrong alone").
    function followed() {
        const steps = now.launcher?.held ?? [];
        if (!up || on === "" || standing.includes(on)
                || steps[steps.length - 1]?.row?.key !== place.key)
            return;
        open();
        now.launcher.unchosen();
        const listed = now.forYouBands.all.some(item => item.kind === "agent"
            && left({ from: "session", item }));
        if (on === "" && !listed)
            now.launcher.say([[said.none ?? "", ""]], true);
    }
}
