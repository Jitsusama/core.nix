// Drives Now's own rows (modules/quickshell/launcher/Now.qml) through
// Quickshell itself, with the margin's pieces, the agents' waiting list,
// the launcher, the weather and the calendar stood in, and Location.qml's
// own, reading whereabouts itself over its socket, with no GeoClue to ask
// and a link for the clock's zone (the check says how). After
// what's on come the time, the date, the location, the weather and the
// next meeting, with no Today to step into. The time, the date and the
// weather are each the row the launcher places for that thing (its
// `resolved`), never one Now draws itself; the location says its town,
// and where the place keeps another zone than the clock, says so; the
// weather is read once the launcher opens and again when it hears from
// Open-Meteo, keeping what it knew while it asks again; the meeting is the
// calendar's own row; and Now counts nothing while only they are there.
// For You, asked again what it holds, makes none of its rows again: its
// looks, its to-dos, the sessions wanting Joel and its bands' own rows,
// only one whose file or what it says changed once one does; and what's
// on, made again as any one piece moves, makes only that piece's rows
// again. Its Lately rows are kept too, so one notice arriving makes only
// Desktop's row again, History stepped into again hands back the rows it
// held, one read making only its row again, and a session's move that
// changes nothing For You
// reads of it, its want the same, makes none; For You held still hears a
// change its own row doesn't count, once the change is done. For You is
// banded once for each change, asked again it bands nothing, and the
// files an opening reads are taken together, one read as it was not at all.
// It exits 0 once every case holds, and otherwise 1, saying which didn't.
// History lists the looks done with as the to-do daemon serves them,
// making none itself, among the notices by when each was done, and has
// its rows made while the launcher is shut, so a step finds them made.
// Its done rows are kept while each reads the same, made again or not.
// Long because its cases run in turn on one Now, its stand-ins and its
// stand-in notices and to-do daemons, which each file split from it would
// build again.
import qs
import Quickshell
import QtQuick
import "Hearing.js" as Hearing
import "launcher" as Launcher
import "launcher/ForYouClears.js" as Clears
import "launcher/ForYouLater.js" as Later
import "launcher/Reached.js" as Reached
import "pieces" as Pieces

ShellRoot {
    id: root

    function expect(what, holds, said) {
        if (!holds)
            throw new Error(`${what}: ${said}`);
    }

    // That what was said is what was meant, compared as JSON, as
    // tests/lib/Expect.js's same does.
    function same(what, said, meant) {
        const was = JSON.stringify(said);
        expect(what, was === JSON.stringify(meant), `said ${was}, meant ${JSON.stringify(meant)}`);
    }

    // Whether d ends a row, as the launcher reads it (Operators.js's
    // endingOf): the row itself or one of its acts is an ending.
    function rowEnds(row) {
        return (typeof row.operands === "function" ? row.operands() : row.verbs?.() ?? [])
            .concat([row]).some(one => one.act === "ending");
    }

    // For You's rows as one run: what each of its menus holds, in the
    // menus' order, and History as its own row while it keeps anything.
    // Most cases here are about a row and what it holds, wherever among
    // the menus it stands; the cases of the menus read them from
    // waitingRows itself. Later's are left out, being what he took out
    // of the rest: its cases read them from `later`.
    function laid() {
        return now.waitingRows().reduce((all, menu) => all.concat(
            menu.key === "on:waitingOnYou:menu:later" ? []
            : menu.key !== "on:waiting:history" ? menu.verbs()
            : now.resolvedCount > 0 ? [menu] : []), []);
    }

    // What Later holds, as its menu lists it.
    function later() {
        return now.waitingRows()[3].verbs();
    }

    // The weather provider as Now reads it: an answer to its first word,
    // and `answered` when a forecast arrives.
    QtObject {
        id: weather

        signal answered
        readonly property var settings: ({ name: "weather" })
        property string sky: "7\u00b0 \u00b7 cloudy"
        property bool asking: false
        property int asked: 0

        function answer(typed) {
            asked += 1;
            if (typed !== "weather")
                return null;
            if (asking)
                return { headline: "\u2026", rows: [], note: "asking Open-Meteo", asking: true };
            return {
                headline: sky,
                rows: [{ name: "Conditions", side: sky, glyph: "sky" }],
                note: "Kelpwater \u00b7 Open-Meteo"
            };
        }
    }

    // The calendar provider's next meeting, as its row gives it.
    QtObject {
        id: calendar

        readonly property var settings: ({ name: "calendar" })
        property bool joined: false
        property var next: ({
            key: "calendar:meeting:standup",
            name: "Standup",
            side: "in 12 min",
            verb: "join",
            later: true,
            run: () => calendar.joined = true
        })
    }

    // A place that keeps its rows as a provider's things, as Cameras does,
    // whose row's drawer a piece of Now's borrows (Piece.qml's drawnBy).
    QtObject {
        id: cameras

        readonly property var settings: ({ name: "cameras" })
        readonly property var things: [{
            key: "camera:front",
            drawer: () => ({ eyebrow: "built in \u00b7 camera", facts: [] })
        }]
    }

    // A place that lists every row it answers with, each holding its drawer
    // made, as Power does.
    QtObject {
        id: power

        readonly property var settings: ({ name: "power" })
        readonly property var all: [{
            key: "power:energy",
            drawer: { eyebrow: "held \u00b7 battery", facts: [] }
        }]
    }

    // Time, as Now's plate reads it: the reading Timekeeping keeps, as
    // Clocks.qml gives it. It's among the launcher's sources only for the
    // plate's kept-reading cases, so no other case reads a clock.
    QtObject {
        id: clocks

        readonly property var settings: ({ name: "time" })
        readonly property var kept: Timekeeping.reading
        // How Time says the clock's figures, as Clocks.qml builds it.
        readonly property var clockSaid: Object.assign({ point: "." },
            Words.of("time:clock").said ?? {})
    }

    // Quests, as Now's What Moved reads it: each workstream that moved, as
    // its rows, what showing them shows, and what each ask to count them
    // looked at gave back.
    QtObject {
        id: quests

        readonly property var settings: ({ name: "quests" })
        property int movedRevision: 0
        property var movedRows: []
        property var shown: []
        property var lookedAsked: []
        // Every quest's row, as Quests lists them.
        property var rows: []

        function moved() {
            return movedRows;
        }
        function movedSeen() {
            return shown;
        }
        function looked(seen) {
            lookedAsked = lookedAsked.concat([seen]);
        }
        function everything() {
            return rows;
        }
        function folders() {
            return [];
        }
    }

    // Agents, as For You reads it: each session wanting Joel as Agents'
    // row for it, kept as Agents keeps its own, so a session's row For
    // You makes is made again only when For You's own making is; what each
    // asks as the agents daemon serves it (wants), and each answer asked
    // of it kept as it was sent, said put or not as the case sets (puts).
    QtObject {
        id: agents

        readonly property var settings: ({ name: "agents" })
        property var toReopen: null
        readonly property var rows: ({})
        property var wants: ({})
        property var answered: []
        // His answers kept for each session, as Agents' answeredTo has them, which only a
        // case sets: answerKept here keeps none.
        property var answeredTo: ({})
        // What its daemon holds, of which a case sets a session's receipts alone: changed
        // in place, telling nothing, as Daemon's `held` is, with the count of its talks'
        // moves that Agents keeps beside it.
        readonly property var rowsKind: ({ held: {} })
        property int talksMoves: 0
        property bool puts: true
        // Whether an answer not put went unheard: sent, with nothing said of it.
        property bool unheard: false
        // Whether the daemon kept an answer, the node refusing to hand it its session just
        // then, which Agents' answerKept tells as held: neither put nor refused.
        property bool keeps: false
        // What it gives For You, as a source's `forYou` (ForYou.js's given).
        property var forYou: []

        function wantOf(address) {
            return wants[address] ?? null;
        }

        // What it serves a session asks, as Agents' askedOf has it: what a case set
        // (`asked`), and "" for every other, as the daemon serves a line it holds back
        // or a session that asks nothing. Never the presence's own line, which a
        // daemon may hold back: a case that reads the ask's words sets them here.
        property var asked: ({})
        function askedOf(address) {
            return String(asked[address] ?? "");
        }

        // What it serves of a session's ask, as words, as Agents' servedSaid has it: its
        // row all but its order, and its want.
        function servedSaid(address) {
            void remade;
            const row = rows[address] ? Object.assign({}, rows[address], { order: 0 }) : null;
            return JSON.stringify([row, wants[address] ?? null]);
        }

        // Why answerKept refuses an answer (a walk's, or a second to an ask), or "" where it
        // takes it. Agents' own keeps one refused for its ask having moved, to show in its
        // Talk (TalkAnswers.refusedKept); this keeps none, since no case here reads a Talk.
        property string refuses: ""
        // Why its session took nothing of an answer that went, said before the node's word of
        // it, which Agents' answerKept tells as refused with `put` true; "" where none did.
        property string untakes: ""
        // Agents' word that a session turned back an answer the node had put, which a
        // case says as Agents does on that session's receipt.
        signal answerTurnedBack(string address, string want)
        // Whether, as Agents' answerKept, it takes no second answer to a session for `heldFor`
        // once one went there unheard, refusing it as answered already; and when each went.
        property bool holds: false
        readonly property int heldFor: 30000
        property var unheardAt: ({})

        // Whether each answer taken was said to be a key of his, oldest first and never
        // let go, so a case reads its own from the end (Agents' answerKept's `his`, which
        // only true says).
        property var answeredHis: []

        // As Agents' answerKept, which keeps the answer among the session's before it goes,
        // or refuses it, sending nothing.
        function answerKept(address, fields, chose, then, his) {
            const went = unheardAt[address];
            if (refuses !== "" || (holds && went !== undefined && Date.now() - went < heldFor)) {
                then(false, refuses !== "" ? refuses : "answered already", false, true);
                return;
            }
            answered = answered.concat([Object.assign({ address: address, fields: fields,
                label: chose.label, want: chose.answers.want },
            chose.answers.says === undefined ? {} : { says: chose.answers.says },
            chose.beside === undefined ? {} : { beside: chose.beside })]);
            answeredHis = answeredHis.concat([his === true]);
            if (keeps) {
                then(false, "", false, false, true);
                return;
            }
            if (!puts && unheard)
                unheardAt = Object.assign({}, unheardAt, { [address]: Date.now() });
            if (untakes !== "") {
                then(true, untakes, false, true);
                return;
            }
            then(puts, "", !puts && unheard);
        }

        // Moved when a row's words move, as Agents' rows say they have.
        property int remade: 0

        function made(session) {
            void remade;
            // It says operands of its own, as Agents' row does (its copy),
            // so a row made of it must say its ending among them for d.
            if (!(session.address in rows))
                rows[session.address] = { key: `agent:${session.address}`,
                    name: session.title, side: "", operands: () => [] };
            return rows[session.address];
        }

        // How a session stands, read from its row's record as Agents'
        // own reads it, without making a row.
        function standingOf(address) {
            void remade;
            const row = rows[address];
            return row ? { name: row.name, doing: row.doing ?? "" } : null;
        }

        // An act of Agents' own on a session, as its drawer offers it,
        // saying whom it goes to.
        function sessionAct(session, id) {
            return { key: `verb:agent:${id}`, name: id, to: session.address };
        }

        // Whether a session has a window, as a look's Go To asks: as the
        // case gives it one.
        function windowedOf(session) {
            return !!session?.window;
        }

        // His answers that reached nobody, as Agents' answersUngiven lists the
        // daemon's records of them, which a case sets.
        property var answersUngiven: []
    }

    // The launcher's placing of an answered thing, as Launcher.qml's
    // resolved gives it: named by the thing, what it says beside, its
    // parts a step in. Each row it gives is marked, so the test knows Now
    // showed the launcher's row and not one of its own.
    QtObject {
        id: theLauncher

        property bool open: false
        // Whether it's drawing its first frame, before `open` follows.
        property bool opening: false
        // Whether a source's rows are wanted (Provider.qml's wanted), as
        // they aren't while the launcher is shut or open elsewhere.
        property bool wanting: true
        // Nothing is held, so no step gathers the notices.
        property var held: []
        // Whether it's walked from outside (Launcher.qml's cataloguing),
        // and what a walk was told it couldn't do (its walkRefused).
        property bool cataloguing: false
        // No act asked from outside runs (Launcher.qml's walking), so it
        // holds no list of what a walk was told, as the launcher holds
        // none then, and a why told with no walk is told to nobody.
        property bool walking: false
        property var walkTold: null

        function walkRefused(why) {
            if (walkTold !== null)
                walkTold = walkTold.concat([why]);
        }

        function wants(source) {
            return wanting;
        }
        // Nothing is drawn here, so what waits on a frame runs at once.
        function afterFrame(then) {
            then();
        }
        // Whether it's feeling an opening, and the work it was told of
        // while it was, as Launcher.qml's feltSpan hears it: its name and
        // when it began, with how many placings it had been asked for and
        // whether Now said it had opened as that work ended.
        property bool spansHeard: false
        property var felt: []

        function feltSpan(name, from) {
            felt = felt.concat([{ name, from, placed: theLauncher.placed,
                opened: now.openedAt < Number.POSITIVE_INFINITY }]);
        }
        // The rows it was asked to step into, by key (Launcher.qml's enter).
        property var entered: []

        function enter(row) {
            entered = entered.concat([row?.key ?? ""]);
            return true;
        }
        // A row landed on is said among them, in the order asked (Launcher.qml's land).
        function land(row) {
            entered = entered.concat([`landed ${row?.key ?? ""}`]);
        }
        // What the foot was last told, and whether it was told it loose.
        property var said: []
        property bool saidLoose: false

        function say(keys, loose) {
            said = keys;
            saidLoose = loose === true;
        }
        // His drafts by key, as Drafts.qml keeps them: what a key opens with, and what is
        // typed under one. Now keeps his words refused unheard among them.
        property var draftTexts: ({})
        readonly property var drafts: ({
            kept: key => ({ text: String(theLauncher.draftTexts[key] ?? ""), caret: 0 }),
            typed: (key, text) => {
                theLauncher.draftTexts = Object.assign({}, theLauncher.draftTexts,
                    { [key]: text });
            }
        })
        // What it was given to tell at its next opening, as Launcher.qml's tellOnOpen
        // keeps a word given while it's shut: each with its words, whether loose, and
        // what it's about, and none of it on the foot.
        property var toldShut: []

        function tellOnOpen(told, loose, about) {
            toldShut = toldShut.concat([[told, loose === true, about ?? null]]);
        }
        // What it was told failed, as toldThat's what and why, and the place
        // it was last asked to open into.
        property var told: []
        property string intoAsked: ""
        // How often it opened to say what's held for its next opening, his
        // first keys held back, as an act that did nothing asks of one shut.
        property int hereTold: 0

        function toldThat(what, why) {
            told = told.concat([{ what: what, why: why }]);
        }
        function into(name) {
            intoAsked = name;
        }
        // Each place it was asked to open with the cursor on a row (Launcher.qml's
        // intoOn), by its name and whether normal was asked, and the last one's test
        // of a row.
        property var ledOn: []
        property var landsOn: null

        function intoOn(name, wanted, normal) {
            ledOn = ledOn.concat([[name, normal === true]]);
            landsOn = wanted;
        }
        // How often it was told a place was opened by no key of his
        // (Launcher.qml's unchosen), which holds the Return pressed next.
        property int unchosenTold: 0

        function unchosen() {
            unchosenTold += 1;
        }
        // Whether a talk line is up, whether an act walked from outside runs
        // once its walk has answered, and who heard that an act did nothing,
        // by the rule Launcher.qml's hearsNothing reads too (Reached.heard,
        // which picks the word a walk is told as well), each time it was
        // asked: a walk told its word; a launcher up or opening asked to
        // stay; over a talk line alone, nobody; and shut, opened to say it
        // (counted as hereTold).
        property bool talkUp: false
        property bool walkedLate: false
        property var heard: []
        // Whether the launcher up is one a link opened, no key of his taken
        // since (Prompt.qml's returnWaits), and what it kept for an opening
        // of his own (Launcher.qml's toldForHim), by what each is about.
        property bool linkedUp: false
        property var toldHis: []

        function heardNothing(why, what) {
            return heardBy(Reached.heard({ walking, late: walkedLate, why, what, open,
                opening, talk: talkUp, linked: false }));
        }
        // As Launcher.qml's toldNothing: who hears is asked first, and the
        // word told only where he hears it (Reached.saidAt), a failure's as
        // toldThat records it and any other as tellOnOpen does.
        function toldNothing(tell, why, what) {
            const hears = Reached.heard({ walking, late: walkedLate, why, what, open, opening,
                talk: talkUp, linked: linkedUp });
            const where = Reached.saidAt(hears.by);
            if (where === "open" && tell.failed === true)
                toldThat(tell.about, why);
            else if (where === "open")
                tellOnOpen(tell.told, tell.loose, tell.about);
            else if (where === "next")
                toldHis = toldHis.concat([tell.about]);
            return heardBy(hears);
        }
        function toldGone(moved) {
            const gone = goneSaid(moved);
            return toldNothing({ told: [[gone.gone, gone.why]], loose: true, about: gone.gone,
                failed: true }, gone.why, gone.gone);
        }
        function heardBy(hears) {
            if (hears.by === "walk" || hears.by === "late")
                walkRefused(hears.word);
            else if (hears.by === "stayed")
                stayUp();
            else if (hears.by === "opened")
                hereTold += 1;
            heard = heard.concat([hears.by]);
            return hears.by;
        }
        // Whether its words for a session gone say no why, as words edited
        // so might.
        property bool whyless: false

        function goneSaid(moved) {
            return { gone: `gone:${moved}`, why: whyless ? "" : `why:${moved}` };
        }
        // How often an act run at once asked it to stay (Launcher.qml's stayUp).
        property int stayAsked: 0

        function stayUp() {
            stayAsked += 1;
        }
        // The looks a link waited on that Now handed back once the looks
        // were told (Launcher.qml's lookLinkHeard).
        property var looksHeard: []

        function lookLinkHeard(id) {
            looksHeard = looksHeard.concat([id]);
        }
        // Set without one only by a case that asks what's left without it.
        property var sources: [weather, calendar, cameras, power, pastNotices, agents, quests]
        property int placed: 0

        function resolved(id) {
            placed += 1;
            const now = new Date();
            const row = (name, side, parts) => ({
                key: "",
                is: `answer:${id}`,
                answered: true,
                placed: name,
                name: name,
                side: side,
                verb: "copy",
                fromLauncher: true,
                verbs: () => parts
            });
            if (id === "time")
                return row("Time", Qt.formatDateTime(now, "HH:mm"), [{ name: "Zone" }]);
            if (id === "today")
                return row("Date", Qt.formatDate(now, "dddd d MMMM yyyy"), [{ name: "Week" }]);
            if (id !== "weather")
                return null;
            const said = weather.answer("weather");
            return said && said.rows.length > 0 ? row("Weather", said.headline, said.rows) : null;
        }
    }

    Launcher.Now {
        id: now

        launcher: theLauncher
        settings: ({ name: "on" })
    }

    // The margin's Notices piece, the shell's own, among what's on.
    Pieces.Waiting {
        id: noticesWaiting
    }

    // The margin's in-tray, the shell's own, which says how many need
    // him now and lights while any do.
    Pieces.ForYou {
        id: inTray
    }

    // An opened letter's head (launcher/Letter.qml), as wide as the card,
    // in no window: its lines are laid all the same (letterHeadFits).
    Launcher.Letter {
        id: letterHead

        width: 680
        inset: 24
        textAt: 72
    }

    // The notices' own rows, which Now's Desktop and History hold.
    Launcher.PastNotices {
        id: pastNotices

        launcher: theLauncher
        settings: ({ name: "notices" })
    }

    // Run once whereabouts answered: here, the clock's zone and Location's rows.
    readonly property bool ready: Location.read && Location.clockZone !== ""
        && now.whereaboutsRows.keys.length > 0
    property bool started: false
    onReadyChanged: begin()

    // When the cases' looks came: an hour before they run, as a look a
    // session has just put up, since a fixed date grows three days old and
    // goes quiet (Looks.js's QUIET_AFTER).
    readonly property string lookedAt: new Date(Date.now() - 60 * 60 * 1000).toISOString()
    Component.onCompleted: Qt.callLater(root.begin)

    function begin() {
        if (!ready || started)
            return;
        started = true;
        Qt.callLater(root.cases);
    }

    // Now's own rows, after what's on.
    function moment() {
        return now.everything().filter(row => String(row.is ?? "").startsWith("answer:")
            || row.key === "on:location" || row.key === calendar.next?.key);
    }

    function names() {
        return moment().map(row => row.name);
    }

    function cases() {
        try {
            run();
        } catch (error) {
            console.warn(`FAIL ${error.message ?? error}`);
            Qt.callLater(() => Qt.exit(1));
            return;
        }
        Qt.callLater(root.afterwards);
    }

    // The cases that hold once what a change deferred has run, then once
    // the looks the to-do daemon's stream tells at once are taken,
    // together: each taken alone parsed every look and banded For You
    // afresh, 166 times in each of Joel's openings (2026-11-10). They run
    // in heardOut, once tellWaited has waited for Now's tell.
    function afterwards() {
        tellWaited.began = Date.now();
        tellWaited.toldAt = 0;
        tellWaited.start();
    }

    // A loaded builder found Now had said nothing yet as the case looked,
    // [[],false] (21 November), its cause not traced. Queued calls can't
    // wait for it, since Qt runs those queued while it runs them in one
    // pass, so this waits in time: until a tell has stood 250 ms, long
    // enough for a second to be counted, which heldHears refuses, or 5 s
    // with none. A turn of the clock told after the case's change carries
    // it, since Now reads For You's rows as it tells its own, so the wait
    // ends on a turn as on For You's ask, and heldHears sets a turn aside
    // as such.
    Timer {
        id: tellWaited

        property real began: 0
        property real toldAt: 0

        interval: 25
        repeat: true
        onTriggered: {
            const at = Date.now();
            if (tellWaited.toldAt === 0 && root.nowSaid.some(said => said.why !== ""))
                tellWaited.toldAt = at;
            const told = tellWaited.toldAt > 0;
            if ((told && at - tellWaited.toldAt < 250)
                || (!told && at - tellWaited.began < 5000))
                return;
            tellWaited.stop();
            root.tellWaitedFor = at - tellWaited.began;
            root.heardOut();
        }
    }
    property real tellWaitedFor: 0

    function heardOut() {
        if (tried(() => {
            // Kept words are written among his drafts once the turn that kept them has
            // ended, pinned to the ask that replaced theirs, so a shell started again
            // holds them still (the unheard asks' cases keep two refusals' words for GONEA).
            const drafted = JSON.parse(theLauncher.draftTexts["refused-unheard:GONEA"] || "{}");
            same("his words refused unheard are written among his drafts as they are kept",
                [drafted.words, drafted.on], ["or the shore\nby the cliff path",
                    "GONEA question 2026-12-15T12:20:00.000Z"]);
            heldHears();
            bandedAtReads = now.bandsKept.times;
            const told = {};
            for (const id of ["e", "f", "g"])
                told[`look:${id}`] = { kind: "look", look: { v: 1, id: id, kind: "page",
                    at: root.lookedAt, title: id, why: "Because.",
                    target: "https://example.com", state: "waiting", session: "" } };
            now.looksTold(told);
        }))
            Qt.callLater(root.readsTaken);
    }
    property int bandedAtReads: 0

    // The to-do daemon's records of looks whose texts are `texts`, by file,
    // as its stream tells them.
    function records(texts) {
        const told = {};
        for (const text of Object.values(texts)) {
            const look = JSON.parse(text);
            told[`look:${look.id}`] = { kind: "look", look: look };
        }
        return told;
    }

    function readsTaken() {
        const banded = () => now.bandsKept.times - bandedAtReads;
        if (tried(() => expect("and are taken together, For You banded once",
            JSON.stringify(now.looks.waiting.map(one => one.file))
                === JSON.stringify(["e.json", "f.json", "g.json"]) && banded() === 1
                && now.forYouBands.look.length === 3,
            JSON.stringify([Object.keys(now.lookTexts), banded()]))))
            noticesServed();
    }

    // Now's Desktop holds the notices unread as the notices daemon
    // serves their rows, and its History those done with, each made again
    // only once the daemon says its notice changed: every notice's was
    // made anew at any change, 488 on Joel's shell as he stepped into
    // Desktop (2026-11-10). Desktop's rows are watched while the launcher
    // is open, so it's open for these.
    // Each notice came over an hour ago, so its time says the clock's
    // hour and minute, words only the day's turning moves: one said in
    // minutes is said again as the minute turns, which a busy builder
    // let happen between a case's counts, so they read 4 for 1.
    function noticeOf(id, read) {
        const at = Date.now() - 3600000 - id * 60000;
        return { id: id, at: at, app: "Tester", summary: `Notice ${id}`,
            body: "said", read: read, missed: false, readAt: read ? at : null };
    }
    property var told: []
    property var madeBefore: []
    // What the case waits to have been served, or "" while it waits on
    // nothing.
    property string waiting: ""
    // How many times the notices daemon was asked for the rows past the
    // page once the launcher had closed, so History made ahead is seen to
    // ask for none while it's shut.
    property int rowsAskedShut: -1
    // When the launcher opened again, so the case waits a while, not a
    // count of ticks a slow builder stretches, for History to fill in.
    property real reopenedAt: 0
    function madeNow() {
        return [pastNotices.tally.rows, now.tally.rows];
    }
    function since(before) {
        return madeNow().map((count, at) => count - before[at]);
    }
    function stepIn() {
        const held = now.leadsTo("notices").slice(-1)[0].verbs();
        return { held: held, history: held[held.length - 1].verbs() };
    }
    // Whether History holds notice `id`, as it holds only the read.
    function inHistory(id) {
        return pastNotices.pastRows(["desktop", "slack"]).some(row => row.notice === id);
    }
    function noticesServed() {
        const told = [];
        for (let id = 1; id <= 30; id++)
            told.push(noticeOf(id, id > 3));
        root.told = told;
        theLauncher.open = true;
        Notices.history = told;
        noticesDaemon.unserved = [Object.assign(noticeOf(31, true),
            { summary: "Parcel delivered", body: "at the door" })];
        noticesDaemon.notices = told;
        waiting = "the notices served";
        heardNotices();
    }
    function heardNotices() {
        if (waiting === "the notices served" && pastNotices.desktopHolds(1)
            && inHistory(30))
            firstNotices();
        else if (waiting === "one read" && pastNotices.desktopRows([2]).length === 0
            && inHistory(2))
            oneRead();
    }
    // How many answers the notices said found more.
    property int saidFound: 0
    // The daemon's answer to a search come, the words it answered.
    function heardFound() {
        saidFound += 1;
        if (waiting === "notice searched")
            noticeFound();
        else if (waiting === "notice 1 searched")
            noticeOneFound();
        else if (waiting === "parcel searched")
            parcelFound();
    }
    property var listed: []
    function firstNotices() {
        waiting = "";
        if (!tried(() => {
            const desktop = stepIn();
            expect("Now's Desktop holds the notices unread, then Mark Them Read and History",
                JSON.stringify(desktop.held.map(row => row.name)) === JSON.stringify([
                    "Notice 1", "Notice 2", "Notice 3", "Mark Them Read", "History"])
                    && desktop.history.length === 27,
                JSON.stringify([desktop.held.map(row => row.name), desktop.history.length]));
            const before = madeNow();
            const again = stepIn();
            expect("stepped into again, it makes none of the notices' rows again",
                since(before)[0] === 0, JSON.stringify(since(before)));
            // Desktop hands back the notices' rows it held, each saying the
            // word its keys are alike by, which the read in History don't
            // share: all 1,063 of Joel's unread were new at each step
            // into it, 66 ms of the step's 135 weighing them (2026-12-06).
            const unread = rows => rows.filter(row => row.notice !== undefined);
            const anew = unread(again.held).filter(row => !desktop.held.includes(row));
            expect("stepped into again, Desktop hands back the notices' rows it held",
                unread(again.held).length === 3 && anew.length === 0,
                `${anew.length} of ${unread(again.held).length} new`);
            const alike = new Set(unread(desktop.held).map(row => row.keysAlike));
            expect("and its notices, alike in their acts, share the word their keys are alike by",
                alike.size === 1 && String([...alike][0]).startsWith("notice:")
                    && !desktop.history.some(row => alike.has(row.keysAlike)),
                JSON.stringify([[...alike], desktop.history[0]?.keysAlike]));
            // History's row says whose For You it's in, which the same
            // notice's row among every notice doesn't, so they aren't alike.
            const both = [pastNotices.all(), desktop.history]
                .map(rows => rows.find(row => row.notice === 30)?.keysAlike);
            expect("a notice's row in History and its row among every notice aren't alike",
                both.every(said => String(said).startsWith("notice:")) && both[0] !== both[1],
                JSON.stringify(both));
            // History hands back the rows it held, so the launcher shows
            // none anew: all 594 to 679 of Joel's were new at each step,
            // 81 to 152 ms to the frame (2026-11-13).
            const fresh = again.history.filter(row => !desktop.history.includes(row));
            expect("stepped into again, History hands back the rows it held",
                again.history.length === desktop.history.length && fresh.length === 0,
                `${fresh.length} of ${again.history.length} new`);
            const whole = now.historyRow.verbs();
            const wholeFresh = now.historyRow.verbs().filter(row => !whole.includes(row));
            expect("For You's History asked again hands back the rows it held",
                whole.length > 0 && wholeFresh.length === 0,
                `${wholeFresh.length} of ${whole.length} new`);
            // History's drawer says what its side's count is made of, term
            // by term of resolvedCount, so its facts add up to that count
            // (#7188's round, 2).
            const keptFacts = now.historyRow.drawer()?.facts ?? [];
            const keptSum = keptFacts.reduce((sum, one) => sum + Number(one.value), 0);
            expect("History's drawer counts add up to its row's own count",
                now.resolvedCount > 0 && keptSum === now.resolvedCount,
                JSON.stringify([keptFacts, now.resolvedCount]));
            // Each notice's row is the one the daemon served, muted and
            // For You's as it came (row.rs), with nothing made of it here.
            const served = new Set(pastNotices.pastRows(["desktop", "slack"]));
            const notices = whole.filter(row => row.notice !== undefined);
            const unlike = notices.filter(row => !served.has(row) || row.hue !== "muted"
                || row.forYou?.kind !== "notice" || row.forYou?.source !== row.pastSource);
            expect("For You's History lists each notice's row as the daemon served it",
                notices.length === 27 && unlike.length === 0,
                JSON.stringify([notices.length, unlike.map(row => [row.key, row.hue])]));
            // Desktop lists every notice's row until its own place tells,
            // a frame after the launcher opens, so Now says it changed
            // once it does, or a step into Desktop goes on saying
            // "unread" until something else changes (draws-still's dd).
            const toldBefore = root.nowChanged;
            pastNotices.changed();
            expect("Now says it changed as the notices' rows do",
                root.nowChanged === toldBefore + 1, root.nowChanged - toldBefore);
            const unanswered = pastNotices.search("notice").rows;
            expect("a search lists no notice until the daemon answers it",
                unanswered.length === 0, `${unanswered.length} listed`);
        }))
            return;
        waiting = "notice searched";
    }
    function noticeFound() {
        waiting = "";
        if (!tried(() => {
            listed = pastNotices.search("notice").rows;
            expect("a search lists the notices the daemon found, as it ordered them",
                JSON.stringify(listed.map(row => row.notice))
                    === JSON.stringify(told.map(one => one.id)),
                JSON.stringify(listed.map(row => row.notice)));
            pastNotices.search("notice 1");
        }))
            return;
        waiting = "notice 1 searched";
    }
    function noticeOneFound() {
        waiting = "";
        if (!tried(() => {
            const again = pastNotices.search("notice 1").rows;
            const copied = again.filter(row => !listed.includes(row));
            expect("a key typed on copies none of the notices it listed before",
                again.length > 0 && copied.length === 0,
                `${copied.length} of ${again.length} copied again`);
            pastNotices.search("notice");
            expect("the daemon is asked each search once, one asked again kept",
                JSON.stringify(noticesDaemon.searches) === JSON.stringify(["notice", "notice 1"]),
                JSON.stringify(noticesDaemon.searches));
        }))
            return;
        const read = told.map(one => one.id === 2
            ? Object.assign({}, one, { read: true, readAt: Date.now() }) : one);
        // Stepped into once as things stand, since Desktop's own rows may
        // have come while the searches were answered, so what's counted is
        // what the one read makes again, not rows Desktop made first.
        // Two looks done with, in For You's History beside the notices.
        looksBefore = now.lookTexts;
        const doneLook = id => JSON.stringify({ v: 1, id: id, kind: "page",
            at: root.lookedAt, resolvedAt: root.lookedAt, target: "https://example.com",
            title: `Looked at ${id}`, why: "Because.", state: "opened" });
        now.lookTexts = { "d.json": doneLook("d"), "e.json": doneLook("e") };
        weighedBefore = now.looksWeighed.times;
        now.historyRows();
        historyBefore = stepIn().history;
        steppedBefore = heldMade();
        madeBefore = madeNow();
        Notices.history = read;
        noticesDaemon.notices = read;
        waiting = "one read";
        heardNotices();
    }
    // What stepping in held before the read, to name the rows a read made
    // again where it fails: the case failed 3 of 18 gates under load
    // saying only how many (Y2YBTS, 2026-11-12).
    property var steppedBefore: null
    // History's rows as stepped into before the read.
    property var historyBefore: []
    // The looks as they were before the case's own, and how many times a
    // look's side had been worked out as History held them.
    property var looksBefore: ({})
    property int weighedBefore: 0
    // Every notice's made row, by notice, as search holds them (Desktop's
    // are its copies of its own place's rows, held by its own case).
    // Taken before a count and after its read, so making none adds to it.
    function heldMade() {
        const held = { every: {} };
        for (const row of pastNotices.all())
            held.every[row.notice] = row;
        held.history = {};
        for (const row of pastNotices.pastRows(["desktop", "slack"]))
            held.history[row.notice] = row;
        return held;
    }
    function remadeSince(before, after) {
        const out = [];
        for (const place of Object.keys(after)) {
            const was = before[place] ?? {};
            for (const key of Object.keys(after[place])) {
                if (was[key] !== after[place][key])
                    out.push(place + " " + key + (key in was ? "" : " (new)"));
            }
            for (const key of Object.keys(was)) {
                if (!(key in after[place]))
                    out.push(place + " " + key + " (gone)");
            }
        }
        return out;
    }
    function oneRead() {
        waiting = "";
        if (tried(() => {
            const stepped = stepIn();
            const made = since(madeBefore);
            const after = heldMade();
            // Its row in the mixed place reads otherwise, and History,
            // served as a place of its own, gains it: two, and none more.
            expect("one notice read, stepping in again makes only its rows again",
                made[0] === 2,
                `${JSON.stringify(made)}, made again: `
                    + JSON.stringify(remadeSince(steppedBefore, after)));
            const fresh = stepped.history.filter(row => !historyBefore.includes(row));
            expect("one notice read, History makes only its row again",
                fresh.length === 1 && fresh[0].notice === 2,
                JSON.stringify(fresh.map(row => row.key)));
            // For You's History holds the looks done with too, as the
            // to-do daemon serves their rows, so the shell works out none
            // of their sides, stepping in first or again: Joel's 470 made
            // here took 104 to 226 ms of a fresh shell's first step
            // (2026-11-14).
            const history = now.historyRows();
            const held = history.filter(row => row.key.startsWith("on:look:"));
            expect("For You's History lists the looks as served, making none itself",
                held.length === 2 && now.looksWeighed.times === weighedBefore,
                `${held.length} looks, ${now.looksWeighed.times - weighedBefore} sides made`);
            // Its Return opens the look as the shell holds it, so one gone
            // quiet is written opened, though the daemon names no file.
            expect("a served look opens as the shell holds it",
                now.lookHeld({ id: "d" }).file === "d.json",
                JSON.stringify(now.lookHeld({ id: "d" })));
            const dated = history.filter(row => typeof row.doneAt === "number");
            expect("For You's History joins the looks and notices by when each was done",
                dated.every((row, at) => at === 0 || dated[at - 1].doneAt >= row.doneAt),
                JSON.stringify(dated.map(row => [row.key, row.doneAt])));
            now.lookTexts = looksBefore;
            expect("a search answered before the notices changed waits for its answer again",
                pastNotices.awaits("notice") === true, JSON.stringify(pastNotices.answers.kept));
            expect("a search answered before the notices changed lists none of them meanwhile",
                pastNotices.search("notice").rows.length === 0,
                JSON.stringify(pastNotices.search("notice").rows.map(row => row.key)));
            pastNotices.search("parcel");
        }))
            waiting = "parcel searched";
    }
    // A notice the place never served, as a page served leaves the rest,
    // is listed from the row its answer brings.
    function parcelFound() {
        waiting = "";
        if (tried(() => {
            const found = pastNotices.search("parcel").rows;
            expect("a search lists a notice the place never served, from its answer's row",
                JSON.stringify(found.map(row => [row.notice, row.name]))
                    === JSON.stringify([[31, "Parcel delivered"]]),
                JSON.stringify(found.map(row => [row.notice, row.name])));
            expect("and listed again, it isn't made again",
                pastNotices.search("parcel").rows[0] === found[0], "made again");
            // A letter typed on is answered anew, mostly with what the answer
            // before it found: the same notice under other words is the row
            // already made of it, and one that reads otherwise is made anew.
            const answered = pastNotices.answers.kept;
            const first = answered.find(one => one.words === "parcel");
            const key = first.keys[0];
            const brought = (words, row) => ({ words: words, keys: [key], rows: { [key]: row },
                made: {}, found: 1, at: first.at });
            const same = JSON.parse(JSON.stringify(first.rows[key]));
            const other = Object.assign({}, same, { name: "Parcel delivered twice" });
            pastNotices.answers.kept = answered.concat([brought("parcel d", same),
                brought("parcel t", other)]);
            const madeSoFar = pastNotices.tally.rows;
            const again = pastNotices.search("parcel d").rows;
            expect("a notice an answer before it brought is the row that answer made, made once",
                again[0] === found[0] && pastNotices.tally.rows === madeSoFar,
                `${again[0] === found[0] ? "the same row" : "another row"}, `
                    + `${pastNotices.tally.rows - madeSoFar} made`);
            const anew = pastNotices.search("parcel t").rows;
            expect("a notice an answer brought reading otherwise is made anew",
                anew[0] !== found[0] && anew[0]?.name === "Parcel delivered twice"
                    && pastNotices.tally.rows === madeSoFar + 1,
                `${anew[0]?.name}, ${pastNotices.tally.rows - madeSoFar} made`);
            pastNotices.answers.kept = answered;
            // Two asks typed over, then typed back to what's kept: neither
            // answer is searched again for, and only the last to come says
            // it was dropped, which ends a key's wait on the notices.
            dropped = [];
            pastNotices.awaits("parce");
            pastNotices.awaits("parc");
            expect("typed back to words answered, nothing is awaited",
                pastNotices.awaits("parcel") === false, "it waits");
        }))
            waiting = "asks dropped";
    }
    property var dropped: []
    function heardDropped(came) {
        dropped = dropped.concat([came]);
        // Read once both have come, so one said by the first is counted.
        if (waiting !== "asks dropped" || Object.keys(pastNotices.answers.asking).length > 0)
            return;
        waiting = "";
        if (tried(() => {
            expect("asks typed back from say they were dropped once, by the last answer",
                JSON.stringify(dropped) === "[true]", JSON.stringify(dropped));
            // Two asks the daemon won't answer, the first typed over: the one
            // for what was searched last is said as left unanswered, so a key
            // held for the notices or listed without them waits no longer,
            // and the one typed over says nothing.
            noticesDaemon.refused = ["parch", "parcht"];
            leftSaid = 0;
            expect("words the daemon will refuse wait on it as any do",
                pastNotices.awaits("parch") === true && pastNotices.awaits("parcht") === true,
                JSON.stringify(pastNotices.answers.asking));
        }))
            waiting = "asks refused";
    }
    // How many asks the notices said their daemon left unanswered.
    property int leftSaid: 0
    // When the notices' first refusing began: the launcher's own stamp, aged 42 s.
    property double refusingBegan: 0
    function heardLeft() {
        leftSaid += 1;
        // Read once both have come, so one said by the first is counted.
        if (Object.keys(pastNotices.answers.asking).length > 0)
            return;
        const stage = waiting;
        if (stage !== "asks refused" && stage !== "an ask refused, typed back from"
            && stage !== "an ask refused once it could search")
            return;
        waiting = "";
        if (stage === "asks refused" && tried(() => {
            expect("asks the daemon refused are said as left once, by the one searched last",
                leftSaid === 1 && JSON.stringify(dropped) === "[true]",
                JSON.stringify([leftSaid, dropped]));
            // The refusing's beginning is the notices' own stamp, made at the first of
            // the two refusals just come. It's aged 42 s here and the launcher writes it
            // no more till an answer ends it, so the refusals after it go on from it and
            // the journal's line for its end says how long it stood by it. Every case wrote
            // the beginning by hand after the refusing's last refusal, so the stamping
            // could go, or be made at each refusal, and every check stay green (a
            // council, 2026-12-09).
            const stampedBy = Date.now() - pastNotices.searchlessFrom;
            pastNotices.searchlessFrom -= 42000;
            refusingBegan = pastNotices.searchlessFrom;
            // Any age short of the 42 s one aged reads tells a stamp just made from one
            // unmade or left from before, however the builder stalls.
            expect("the notices' refusing is stamped as it begins",
                stampedBy >= 0 && stampedBy < 30000, stampedBy);
            // A daemon that said it can't search isn't asked again for a minute, so
            // a key waits on it no more than on one that's gone, and its refusal
            // is said in the journal once (the check reads the line, home.nix).
            expect("a daemon that can't search isn't asked again inside a minute",
                pastNotices.searchless && pastNotices.awaits("parchx") === false
                    && Object.keys(pastNotices.answers.asking).length === 0,
                JSON.stringify([pastNotices.searchless, pastNotices.answers.asking]));
            // A stamp ahead of the clock, as one is once the clock is set back, reads as
            // the minute gone: weighed by the stamp alone, the search went unasked for the
            // minute and however far the clock had stepped (a council, 2026-12-09). The
            // minute runs out by the clock, too: a refusal a second short of it still
            // leaves the daemon unasked, and one just past it has the notices ask it. No
            // case aged a refusal, so the minute's far end could go unseen (a later
            // council), and the far end was then asked of the rule the notices weigh by
            // (ReadyRows' refusedLately), not of the notices, whose own asking could
            // weigh by anything else (a council after that). The ask made past the
            // minute is taken off the link and let go, so the stand-in's answer to it
            // goes nowhere and no stage reads an ending of it.
            const minute = pastNotices.whole.ready.searchlessFor;
            const link = pastNotices.whole.ready.link;
            pastNotices.searchlessAt = Date.now() - minute + 1000;
            expect("a refusal a second short of its minute leaves the daemon unasked",
                pastNotices.awaits("parchy") === false
                    && Object.keys(pastNotices.answers.asking).length === 0,
                JSON.stringify(pastNotices.answers.asking));
            pastNotices.searchlessAt = Date.now() - minute - 1;
            const farFrom = link.asked;
            const farAsked = pastNotices.awaits("parchk");
            delete link.awaited[`find-${link.asked}`];
            delete pastNotices.answers.asking.parchk;
            delete pastNotices.answers.marks.parchk;
            expect("and one a moment past its minute has the notices ask their daemon",
                farAsked === true && link.asked === farFrom + 1,
                JSON.stringify([farAsked, link.asked - farFrom]));
            pastNotices.searchlessAt = Date.now() + 3600000;
            noticesDaemon.refused = ["parchm"];
            expect("a daemon whose refusal is stamped ahead of the clock is asked",
                pastNotices.awaits("parchm") === true,
                JSON.stringify(pastNotices.answers.asking));
            // One refused once typed back from, nothing asked since, is the
            // last a key listed without the notices could wait on, so it's
            // said as left too: it says nothing as dropped, never having come.
            expect("refused words typed back from wait on nothing once typed back",
                pastNotices.awaits("parcel") === false,
                JSON.stringify(pastNotices.answers.asking));
        }))
            waiting = "an ask refused, typed back from";
        else if (stage === "an ask refused, typed back from" && tried(() => {
            expect("an ask refused once typed back from is said as left, none said dropped",
                leftSaid === 2 && JSON.stringify(dropped) === "[true]",
                JSON.stringify([leftSaid, dropped]));
            // Refused again past its minute, the daemon is left unasked for another:
            // stamped by the first refusal alone, one refusing for good was asked at
            // every listing from then on (the same council).
            const link = pastNotices.whole.ready.link;
            const asksBefore = link.asked;
            expect("a refusal past the minute begins another",
                pastNotices.awaits("parchn") === false && link.asked === asksBefore,
                JSON.stringify([pastNotices.answers.asking, link.asked - asksBefore]));
            noticesDaemon.refused = [];
            // The wanted words' ask ending first, as it does typed on from and back
            // to with both asks out, the one typed over ends last and says nothing
            // more: one wait is ended once. Ended here by hand, in that order, since
            // an ending that says nothing gives no stage a turn to read it in
            // (Awaited.js's endSays holds every order; this holds that it's asked).
            Object.assign(pastNotices.answers.asking, { parq: 0, parqu: 0 });
            pastNotices.answers.wanted = "parq";
            pastNotices.answers.told = null;
            pastNotices.searchAnswered("parq", null);
            pastNotices.searchAnswered("parqu", null);
            expect("two asks left, the wanted one ending first, are said as left once",
                leftSaid === 3 && Object.keys(pastNotices.answers.asking).length === 0,
                JSON.stringify([leftSaid, pastNotices.answers.asking]));
            // An answer come says the daemon can search again. One to words typed
            // over, an ask still out, so it says nothing a stage would read.
            // The refusing stands from its first refusal still, three refusals on, the
            // notices' own stamp aged 42 s there: the journal's line for its end says
            // how long it stood by when it began, and the script reading it wants 42 or
            // 43 s, where any number passed (the later council).
            expect("a refusing goes on from its first refusal, each one after it refused",
                pastNotices.searchlessFrom === refusingBegan,
                pastNotices.searchlessFrom - refusingBegan);
            // Aged anew here, in the block of the answer that says the line: between the
            // first ageing and this answer sit the stand-in's replies over its socket,
            // so a builder stalled a second and a half there had the line read 44 s and
            // the script fail as a miscount. That the stamp was made, and stood, the two
            // expects before this hold; the line holds that it's told by the stamp (a
            // council, four reading it so, 2026-12-09).
            pastNotices.searchlessFrom = Date.now() - 42000;
            const refusedStill = pastNotices.searchless;
            Object.assign(pastNotices.answers.asking, { parqy: 0, parqz: 0 });
            pastNotices.answers.wanted = "parqy";
            pastNotices.searchAnswered("parqz", { keys: [] });
            delete pastNotices.answers.asking.parqy;
            expect("a daemon that refused is held as searchless till an answer comes",
                refusedStill && !pastNotices.searchless,
                JSON.stringify([refusedStill, pastNotices.searchless]));
            // A daemon gone, its ask ending with nothing, is no daemon that can't search:
            // taken as one, a daemon restarting left the notices unsearched a minute and
            // a line in the journal saying it refused. Typed over, so it says nothing.
            Object.assign(pastNotices.answers.asking, { parqn: 0, parqo: 0 });
            pastNotices.answers.wanted = "parqo";
            pastNotices.searchAnswered("parqn", null);
            delete pastNotices.answers.asking.parqo;
            expect("a daemon gone isn't held as one that can't search",
                !pastNotices.searchless, pastNotices.searchless);
            // Having answered, it's asked inside what was left of the minute, and what
            // it's asked it refuses, which begins the refusing again: the journal says
            // so a second time (the check reads the lines, home.nix).
            noticesDaemon.refused = ["parqa"];
            expect("a daemon that answered is asked again inside the minute",
                pastNotices.awaits("parqa") === true && link.asked === asksBefore + 1,
                JSON.stringify([pastNotices.answers.asking, link.asked - asksBefore]));
        }))
            waiting = "an ask refused once it could search";
        else if (stage === "an ask refused once it could search" && tried(() => {
            const link = pastNotices.whole.ready.link;
            const asksBefore = link.asked;
            expect("a daemon that refuses once it has answered is held as searchless again",
                leftSaid === 4 && pastNotices.searchless
                    && pastNotices.awaits("parqb") === false && link.asked === asksBefore,
                JSON.stringify([leftSaid, pastNotices.searchless, link.asked - asksBefore]));
            noticesDaemon.refused = [];
            // A daemon's hello ends the minute: one put in a refusing daemon's place by
            // a switch went unasked for the rest of the old one's minute, the notices
            // having nothing of their own to search with meanwhile. The ask it makes is
            // let go unanswered here, its answer no case's to read. Its line is held to
            // when the refusing began, as the answer's is above: the notices' own stamp,
            // made anew by the refusal this stage began on and aged in the hello's own
            // block. Written by hand unasked, a stamp made only at the first refusal the
            // shell ever saw passed every check (the same council).
            const stampedAgain = Date.now() - pastNotices.searchlessFrom;
            expect("a refusing begun again is stamped anew",
                stampedAgain >= 0 && stampedAgain < 30000, stampedAgain);
            pastNotices.searchlessFrom = Date.now() - 42000;
            const began = pastNotices.searchlessFrom;
            link.told({ id: "hello" });
            // A second hello with nothing asked between says nothing more and moves
            // nothing, the daemon held as refusing no longer: one reconnecting over and
            // over said it was asked again at every one, and no case said hello twice (a
            // council, 2026-12-09). The script counts the hellos said.
            link.told({ id: "hello" });
            const greeted = !pastNotices.searchless;
            expect("a daemon's hello ends the minute, and the next search asks it",
                greeted && pastNotices.awaits("parqb") === true
                    && link.asked === asksBefore + 1,
                JSON.stringify([greeted, pastNotices.answers.asking, link.asked - asksBefore]));
            delete link.awaited[`find-${link.asked}`];
            delete pastNotices.answers.asking.parqb;
            // A hello has the daemon asked and ends no refusing, whoever is there saying
            // it: the refusing stands from when it began till an answer comes, which
            // says so in the journal though the daemon is held as refusing no longer.
            // Ended at the hello, the journal told of a mending that hadn't happened (a
            // council, 2026-12-09). The answer is one to words typed over, as above.
            const stoodOn = pastNotices.searchlessFrom === began;
            Object.assign(pastNotices.answers.asking, { parqc: 0, parqd: 0 });
            pastNotices.answers.wanted = "parqc";
            pastNotices.searchAnswered("parqd", { keys: [] });
            delete pastNotices.answers.asking.parqc;
            expect("a refusing stands through a hello, and is ended by the answer after it",
                stoodOn && pastNotices.searchlessFrom === 0,
                JSON.stringify([stoodOn, pastNotices.searchlessFrom]));
            // Refusing still after a hello, it's said so again, by its two letters here,
            // and the refusing goes on from when it began, till an answer ends it. Both
            // are to words typed over, the ask for the words wanted let go after.
            pastNotices.searchless = true;
            pastNotices.searchlessFrom = began;
            link.told({ id: "hello" });
            Object.assign(pastNotices.answers.asking, { parqe: 0, parqf: 0, parqg: 0 });
            pastNotices.answers.wanted = "parqg";
            pastNotices.searchAnswered("parqe", { error: { code: "unknown-ask", message: "no" } });
            const wentOn = pastNotices.searchless && pastNotices.searchlessFrom === began;
            pastNotices.searchAnswered("parqf", { keys: [] });
            delete pastNotices.answers.asking.parqg;
            expect("a refusal after a hello goes on from when the refusing began",
                wentOn && !pastNotices.searchless && pastNotices.searchlessFrom === 0,
                JSON.stringify([wentOn, pastNotices.searchless, pastNotices.searchlessFrom]));
            // A key that starts waiting on an ask already out begins a wait no ending
            // has spoken for. Left as `told` stood, what the wanted words' earlier
            // ending said silenced that ask's own, come once typed back from it, so a
            // key listed without the notices kept its mark till the daemon next
            // answered anything, which was called late (a council, 2026-12-09). The
            // waits go through `awaits`, where `told` is kept; the endings by hand.
            const placed = pastNotices.whole.ready.placings;
            Object.assign(pastNotices.answers.asking, { parr: placed, parro: placed });
            pastNotices.awaits("parr");
            pastNotices.searchAnswered("parr", { keys: [] });
            const waitsAnew = pastNotices.awaits("parro");
            const keptBack = pastNotices.awaits("parr");
            const droppedBefore = dropped.length;
            pastNotices.searchAnswered("parro", { keys: [] });
            expect("a wait begun on an ask already out is ended as that ask ends",
                waitsAnew === true && keptBack === false
                    && JSON.stringify(dropped.slice(droppedBefore)) === "[true]",
                JSON.stringify([waitsAnew, keptBack, dropped.slice(droppedBefore)]));
            // The words a listing gives are the ones wanted from then, whether it asks
            // or lists a kept answer, and with no `awaits` before it, as Return's listing
            // inside a key's turn has none. The launcher lists nothing but a held key's
            // own words while one is held (awaited.qml holds that), so a listing's words
            // are never ones typed over. Typed back to kept words and listed with
            // nothing weighed, the ask typed over is wanted no longer and its answer is
            // said as dropped: left as the words wanted, it was said as found, and
            // what's typed was listed once more for nothing (a council, 2026-12-09).
            // Both cases lean on "parcel" being among the answers kept still, one of
            // eight: gone from them, the first fails by its row count and the second
            // passes having asked nothing of what it's for, so it's held here.
            expect("the words listed back to are kept still, as the notices are placed now",
                pastNotices.answers.kept.some(one => one.words === "parcel"
                    && one.at === placed),
                JSON.stringify(pastNotices.answers.kept.map(one => [one.words, one.at])));
            pastNotices.answers.asking.parx = placed;
            const typedOn = pastNotices.awaits("parx");
            const back = pastNotices.search("parcel").rows.length;
            const foundBefore = saidFound;
            const droppedThen = dropped.length;
            pastNotices.searchAnswered("parx", { keys: [] });
            expect("kept words listed over an ask leave that ask's answer said as dropped",
                typedOn === true && back === 1 && saidFound === foundBefore
                    && JSON.stringify(dropped.slice(droppedThen)) === "[true]",
                JSON.stringify([typedOn, back, saidFound - foundBefore,
                    dropped.slice(droppedThen)]));
            // A listing that asks, nothing weighed before it, wants its own answer: said
            // as found, so what's typed is listed again with it.
            pastNotices.answers.asking.pary = placed;
            const asks = pastNotices.search("pary").rows.length;
            pastNotices.searchAnswered("pary", { keys: [] });
            expect("a listing that asks with nothing weighed has its answer said as found",
                asks === 0 && saidFound === foundBefore + 1
                    && dropped.length === droppedThen + 1,
                JSON.stringify([asks, saidFound - foundBefore, dropped.slice(droppedThen)]));
            // An ask out is weighed as the rows' are (ReadyRows' askStands): asked again
            // past its bound, and an ask made again that goes unanswered too left a
            // minute from its making. Unweighed, words a live daemon never answered
            // were never asked again while the shell ran, and each key typed back to
            // them was held for an answer that wasn't coming (a council, 2026-12-09).
            // Each ask's answer is taken from the link as it's made and given by hand,
            // the stand-in's own going nowhere; a mark is aged by when it says it was
            // asked.
            const taken = () => {
                const then = link.awaited[`find-${link.asked}`];
                delete link.awaited[`find-${link.asked}`];
                return then;
            };
            const marks = pastNotices.answers.marks;
            const bound = pastNotices.whole.ready.onTheirWayFor;
            const outBefore = link.asked;
            const waits = pastNotices.awaits("pars");
            const first = taken();
            expect("an ask inside its bound is the one awaited, asked once",
                waits === true && pastNotices.awaits("pars") === true
                    && link.asked === outBefore + 1,
                JSON.stringify([waits, link.asked - outBefore]));
            marks.pars.at -= bound;
            const askedAgain = pastNotices.awaits("pars");
            const second = taken();
            expect("past its bound it's asked again, and awaited",
                askedAgain === true && link.asked === outBefore + 2 && marks.pars.again === true,
                JSON.stringify([askedAgain, link.asked - outBefore, marks.pars]));
            marks.pars.at -= bound;
            const droppedLeft = dropped.length;
            expect("an ask made again, unanswered past its bound too, is left, and awaited by none",
                pastNotices.awaits("pars") === false && link.asked === outBefore + 2,
                JSON.stringify([link.asked - outBefore, marks.pars]));
            // Its leaving is said once, to the launcher as an ask that never came, so a
            // key listed without the notices keeps no mark for the daemon's next answer
            // to be called late by, and in the journal (the check reads the line,
            // home.nix), however often its words are searched meanwhile. It speaks for
            // its words, too: an ask typed over, ending after it as the last out, says
            // nothing more, where it ended the same wait a second time.
            const leftStill = pastNotices.awaits("pars");
            const listedLeft = pastNotices.search("pars").rows.length;
            pastNotices.answers.asking.parw = placed;
            pastNotices.searchAnswered("parw", { keys: [] });
            expect("its leaving is said once, as an ask that never came, however often searched",
                leftStill === false && listedLeft === 0 && link.asked === outBefore + 2
                    && JSON.stringify(dropped.slice(droppedLeft)) === "[false]",
                JSON.stringify([leftStill, listedLeft, dropped.slice(droppedLeft)]));
            // Words asked again have two asks out. The answer to the one before ends the
            // wait, and the one made again's, come after, says nothing: one wait is ended
            // once.
            const foundThen = saidFound;
            const saidThen = [dropped.length, leftSaid];
            first({ keys: [] });
            expect("the answer to the ask before ends the wait, and is kept",
                saidFound === foundThen + 1 && !("pars" in pastNotices.answers.asking)
                    && pastNotices.awaits("pars") === false && link.asked === outBefore + 2,
                JSON.stringify([saidFound - foundThen, pastNotices.answers.asking,
                    link.asked - outBefore]));
            second({ keys: [] });
            expect("and the answer to the one made again, come after, says nothing",
                saidFound === foundThen + 1
                    && JSON.stringify([dropped.length, leftSaid]) === JSON.stringify(saidThen),
                JSON.stringify([saidFound - foundThen, dropped.length, leftSaid, saidThen]));
            // A minute from its making, an ask left is asked once more. The asks before
            // it say nothing as they end with nothing, or with an answer asked as the
            // notices no longer are, the newest ask's own still to come.
            const leftBefore = link.asked;
            pastNotices.awaits("part");
            const older = taken();
            marks.part.at -= bound;
            pastNotices.awaits("part");
            const madeAgain = taken();
            const stale = marks.part;
            const madeAt = stale.at;
            stale.at = madeAt - bound;
            const leftAlone = pastNotices.awaits("part");
            // A second short of the minute it's left still: aged straight to the minute,
            // an ask left for any time past its bound passed (a council, 2026-12-09).
            // Each age is set from the ask's making, as the rows' cases set theirs:
            // summed on the ageing above, it held only while that ageing stayed the bound.
            stale.at = madeAt - pastNotices.whole.ready.searchlessFor + 1000;
            const leftShort = pastNotices.awaits("part");
            stale.at = madeAt - pastNotices.whole.ready.searchlessFor - 1;
            const onceMore = pastNotices.awaits("part");
            const newest = taken();
            const saidBy = [dropped.length, leftSaid];
            expect("an ask left is asked once more a minute from its making, its leaving said",
                leftAlone === false && leftShort === false && onceMore === true
                    && link.asked === leftBefore + 3 && marks.part.again === true
                    && JSON.stringify(dropped.slice(saidThen[0])) === "[false]",
                JSON.stringify([leftAlone, leftShort, onceMore, link.asked - leftBefore, marks.part,
                    dropped.slice(saidThen[0])]));
            older(null);
            stale.placed -= 1;
            madeAgain({ keys: [] });
            expect("earlier asks ending with nothing listable say nothing, the newest still out",
                saidFound === foundThen + 1 && "part" in pastNotices.answers.asking
                    && JSON.stringify([dropped.length, leftSaid]) === JSON.stringify(saidBy)
                    && pastNotices.awaits("part") === true && link.asked === leftBefore + 3,
                JSON.stringify([saidFound - foundThen, dropped.length, leftSaid, saidBy,
                    pastNotices.answers.asking, link.asked - leftBefore]));
            // The ask made a minute on is weighed as the one before it: unanswered past
            // its bound too it's left, and says so itself, once, the saying kept on the
            // ask's own mark. Kept by its words, the first leaving said was the last,
            // however many minutes the daemon sat on them, and no case asked: the third
            // ask was answered as made (a council, 2026-12-09). Its answer, come late,
            // is its words' own, so it's said as found all the same.
            const leftsBy = dropped.length;
            marks.part.at -= bound;
            const leftOnceMore = [pastNotices.awaits("part"), pastNotices.awaits("part")];
            expect("the ask made a minute on, unanswered past its bound too, says its own leaving",
                JSON.stringify(leftOnceMore) === "[false,false]" && link.asked === leftBefore + 3
                    && JSON.stringify(dropped.slice(leftsBy)) === "[false]"
                    && leftSaid === saidBy[1],
                JSON.stringify([leftOnceMore, link.asked - leftBefore, dropped.slice(leftsBy),
                    leftSaid - saidBy[1]]));
            newest({ keys: [] });
            expect("and the newest ask's answer ends the wait",
                saidFound === foundThen + 2 && !("part" in pastNotices.answers.asking)
                    && !("part" in marks),
                JSON.stringify([saidFound - foundThen, pastNotices.answers.asking]));
            // An ask past its bound has no answer on its way, so it counts as out no
            // longer: counted, words the daemon never answered silenced the ending of
            // every ask typed back from for as long as the connection lived, and a key
            // listed without the notices kept its mark till the daemon next answered
            // anything (a council, 2026-12-09). Its own answers, come once that ending
            // spoke, say nothing more: one wait is ended once. The words listed back to
            // are the ones just answered, kept.
            pastNotices.awaits("paru");
            const unheard = taken();
            marks.paru.at -= bound;
            pastNotices.awaits("paru");
            const unheardAgain = taken();
            marks.paru.at -= bound;
            const typedOnTo = pastNotices.awaits("parv");
            const typedOver = taken();
            pastNotices.search("part");
            const droppedBy = dropped.length;
            typedOver({ keys: [] });
            const endedBy = dropped.slice(droppedBy);
            unheard({ keys: [] });
            unheardAgain({ keys: [] });
            expect("an ask past its bound silences no other's ending, and its own say no more",
                typedOnTo === true && JSON.stringify(endedBy) === "[true]"
                    && dropped.length === droppedBy + 1 && saidFound === foundThen + 2
                    && leftSaid === saidBy[1] && !("paru" in pastNotices.answers.asking),
                JSON.stringify([typedOnTo, endedBy, dropped.slice(droppedBy),
                    saidFound - foundThen, leftSaid - saidBy[1], pastNotices.answers.asking]));
            // The same of an ask made once and never searched again, which stands to be
            // asked again for as long as it's out: the plain way words are typed over and
            // their answer never comes, and the one the counting was mended for. Held
            // only for an ask left, as above, a count that let go of those alone passed
            // every case (a council, 2026-12-09).
            const onceFrom = link.asked;
            pastNotices.awaits("park");
            const askedOnce = taken();
            marks.park.at -= bound;
            const onFromOnce = pastNotices.awaits("parz");
            const overOnce = taken();
            pastNotices.search("part");
            const droppedOnce = dropped.length;
            overOnce({ keys: [] });
            const endedOnce = dropped.slice(droppedOnce);
            askedOnce({ keys: [] });
            expect("nor does one asked once and past its bound, never searched again",
                onFromOnce === true && link.asked === onceFrom + 2
                    && JSON.stringify(endedOnce) === "[true]"
                    && dropped.length === droppedOnce + 1 && saidFound === foundThen + 2
                    && leftSaid === saidBy[1] && !("park" in pastNotices.answers.asking),
                JSON.stringify([onFromOnce, link.asked - onceFrom, endedOnce,
                    dropped.slice(droppedOnce), saidFound - foundThen, leftSaid - saidBy[1],
                    pastNotices.answers.asking]));
        }))
            historyPastPage();
    }
    // For You's History lists a notice past the place's page with the row
    // the daemon's `rows` answer brought, asked as History was first
    // stepped into and again as a read joined it, and let go as the
    // launcher closes.
    function historyPastPage() {
        const parcel = noticesDaemon.unserved[0];
        Notices.history = noticesDaemon.notices.concat([parcel]);
        if (tried(() => {
            const history = stepIn().history;
            const row = history.find(one => one.name === "Parcel delivered") ?? null;
            expect("History lists a notice past the page as its notice's row",
                row !== null && row.key === "notice:31" && row.notice === 31,
                JSON.stringify(history.map(one => [one.key, one.name])));
            // Once as History was first stepped into, and once more as the
            // notice read joined it, which what was kept didn't list.
            expect("the rows past the page were asked for once, and again for the read",
                noticesDaemon.rowsAsked === 2, `${noticesDaemon.rowsAsked} asks`);
        }))
            rowSaidNow();
    }
    // A notice's row as it stands now is said by its key, as the launcher
    // asks once an act holds it becoming (Launcher.qml's nowRow): the one
    // copy a search lists of it, with no row made and none asked for past
    // the page. Found among everything(), each d over Joel's history made
    // every row past the page, 875 of 1,000 in the lab, 186 to 343 ms to
    // the frame of an opening's first d (2026-12-17).
    function rowSaidNow() {
        if (tried(() => {
            const listed = pastNotices.keysKnown().find(row => row.key === "notice:2") ?? null;
            const made = pastNotices.tally.rows;
            // Every notice's rows alone: History's may still be on their way.
            const asked = noticesDaemon.rowsAsked;
            const unasked = () => noticesDaemon.rowsAsked === asked && !pastNotices.whole.asking;
            const row = pastNotices.rowNow("notice:2");
            expect("a notice's row is said by its key as the place lists it",
                row !== undefined && row === listed && row.notice === 2,
                JSON.stringify([row?.key, row?.notice, listed?.key, row === listed]));
            expect("and saying it makes no row",
                pastNotices.tally.rows === made, `${pastNotices.tally.rows - made} made`);
            expect("nor asks the daemon for the rows past the page",
                unasked(), asksSaid(asked));
            const left = ["notice:31", "notice:404", "summary:notices", "notices"]
                .map(key => pastNotices.rowNow(key));
            expect("one the page doesn't serve, and what's no notice, is left to be looked for",
                left.every(one => one === undefined), JSON.stringify(left.map(one => one?.key)));
            expect("and none of those asked for the rows past the page either",
                unasked(), asksSaid(asked));
        }))
            sendersCounted();
    }
    // Each sender's notices are counted past the page too, as a program's
    // own row counts its (Applications.qml), as the daemon counts them
    // beside its rows: counted from every row, Joel's 1,000 were made for
    // two fields each, 97 ms of one program's acts (2026-11-14).
    function sendersCounted() {
        if (tried(() => {
            const made = pastNotices.tally.rows;
            const asked = noticesDaemon.rowsAsked;
            const counts = pastNotices.sentCounts();
            const sent = noticesDaemon.notices.concat(noticesDaemon.unserved);
            const want = { count: sent.length, unread: sent.filter(one => !one.read).length };
            expect("each sender's notices are counted, those past the page too",
                JSON.stringify(counts.Tester) === JSON.stringify(want),
                `${JSON.stringify(counts)} for ${JSON.stringify(want)}`);
            expect("and counting them makes none of their rows",
                pastNotices.tally.rows === made, `${pastNotices.tally.rows - made} made`);
            expect("nor asks the daemon for the rows past the page",
                noticesDaemon.rowsAsked === asked, `${noticesDaemon.rowsAsked - asked} asks`);
            expect("asked again over the same notices, it gives the same count",
                pastNotices.sentCounts() === counts, "counted again");
            const copies = () => Object.keys(pastNotices.desktopKept.copies).length;
            const copied = pastNotices.desktopRows([1, 3]).length > 0 ? copies() : 0;
            theLauncher.open = false;
            expect("and the rows past the page go as the launcher closes",
                pastNotices.pastWhole.kept === null,
                JSON.stringify(pastNotices.pastWhole.kept?.keys));
            // Desktop's copies go as it shuts, so none is held for the
            // shell's life, and a listing made while it's shut, which
            // nothing shows, keeps none either.
            expect("and Desktop's copies of its rows with them",
                copied > 0 && copies() === 0, `${copied} held, ${copies()} left`);
            expect("and listed while the launcher is shut, Desktop keeps no copy",
                pastNotices.desktopRows([1, 3]).length > 0 && copies() === 0,
                `${copies()} held`);
            root.rowsAskedShut = noticesDaemon.rowsAsked;
            expect("and nothing's on its way as it closes",
                root.asksNone(root.rowsAskedShut), root.asksSaid(root.rowsAskedShut));
            // A look done with while the launcher is shut, which the case
            // then waits to find among History's rows made, asking for none.
            looksDaemon.looks = looksDaemon.looks.concat([{ id: "f", kind: "page",
                title: "Looked at f", why: "Because.", how: "opened",
                doneAt: Date.parse(root.lookedAt) + 1000 }]);
        }))
            waiting = "made ahead";
    }
    // History's rows as last made, read without making any.
    function historyMade() {
        return (now.historyKept.rows[""]?.row ?? []).map(row => row.key);
    }
    // History's rows are made while the launcher is shut, once the to-do
    // daemon tells a change, so a fresh shell's first step finds them
    // made: made at the step, Joel's 564 took 80 ms of 137 (2026-11-14).
    function madeAhead() {
        waiting = "";
        if (tried(() => {
            const made = now.historyKept.rows[""].row;
            expect("a step into History finds its rows made while the launcher was shut",
                now.historyRows() === made, "made again at the step");
            // Each answer come while it's shut is let go, so asking for one
            // made History's 1.7 MB of Joel's arrive for nothing, about once
            // a minute (the census, 2026-11-18).
            expect("and made shut, it asks for none of the rows past the page",
                root.asksNone(root.rowsAskedShut), root.asksSaid(root.rowsAskedShut));
            // A pick learns as the launcher closes, reading every
            // collection's keys, so its notices' are read without asking.
            // It's opened for this, as a pick is made while it's still
            // open: shut, nothing would ask whatever the keys were read by.
            theLauncher.open = true;
            const keys = pastNotices.keysKnown().map(one => one.key);
            expect("a pick's keys ask for none of the rows past the page",
                root.asksNone(root.rowsAskedShut), root.asksSaid(root.rowsAskedShut));
            const page = pastNotices.all().map(row => row.key);
            expect("and they're the page's keys, as everything() gave",
                keys.length > 0 && keys.join() === page.join(), keys.join());
            // Drawing its first frame, before `open` follows, it isn't shut:
            // History asks for the rows past its page, and keeps them.
            theLauncher.open = false;
            theLauncher.opening = true;
            pastNotices.pastRows(["desktop", "slack"]);
            expect("opening, History asks for the rows past its page",
                pastNotices.pastWhole.asking, root.asksSaid(root.rowsAskedShut));
        }))
            waiting = "opening";
    }
    // The answer to History's ask made as the launcher draws its first
    // frame, come before `open` follows, is kept rather than let go, and
    // stays once the frame is drawn, as the launcher fills in (filled):
    // `open` turns true, then `opening` false.
    Timer {
        running: root.waiting === "opening"
        interval: 50
        repeat: true
        onTriggered: {
            if (pastNotices.pastWhole.asking)
                return;
            root.waiting = "";
            if (root.tried(() => {
                root.expect("and its answer come while opening is kept",
                    pastNotices.pastWhole.kept !== null, "let go");
                theLauncher.open = true;
                theLauncher.opening = false;
                root.expect("and filled in, it keeps what came while opening",
                    pastNotices.pastWhole.kept !== null, "let go");
                // Shut, then opening again, History asks anew.
                theLauncher.open = false;
                theLauncher.opening = true;
                pastNotices.pastRows(["desktop", "slack"]);
                root.expect("opening again, History asks for the rows past its page",
                    pastNotices.pastWhole.asking, root.asksSaid(root.rowsAskedShut));
            }))
                root.waiting = "unfilled";
        }
    }
    // An opening shut again before its first frame, as a second press of
    // the chord does, lets go of what came while it opened.
    Timer {
        running: root.waiting === "unfilled"
        interval: 50
        repeat: true
        onTriggered: {
            if (pastNotices.pastWhole.asking)
                return;
            root.waiting = "";
            if (root.tried(() => {
                root.expect("and its answer come while opening again is kept",
                    pastNotices.pastWhole.kept !== null, "let go");
                // Shut again before its first frame, `open` never changed.
                theLauncher.opening = false;
                root.expect("shut before its first frame, it lets that answer go",
                    pastNotices.pastWhole.kept === null, "still held");
                // So opened again, its step asks anew for what it lists.
                root.reopenedAt = Date.now();
                theLauncher.open = true;
                root.stepIn();
            }))
                root.waiting = "reopened";
        }
    }
    // What was asked since `since`, for a failure to say which of
    // asksNone's three it was.
    function asksSaid(since) {
        return `${noticesDaemon.rowsAsked - since} asks, asking ${pastNotices.whole.asking}`
            + ` and ${pastNotices.pastWhole.asking} past`;
    }
    // Whether the notices daemon was asked for no rows past the page since
    // `since`, neither answered nor on their way, so the count read on the
    // daemon's side can't pass for an ask it hasn't read yet.
    function asksNone(since) {
        return noticesDaemon.rowsAsked === since && !pastNotices.whole.asking
            && !pastNotices.pastWhole.asking;
    }
    // Opened again, a step into History asks for the rows past its page and
    // lists them, as it did before the launcher shut.
    Timer {
        running: root.waiting === "reopened"
        interval: 50
        repeat: true
        onTriggered: {
            // Tried, so a step that throws says so at once rather than
            // waiting out the watchdog.
            root.tried(() => {
                const history = root.stepIn().history;
                if (history.some(one => one.name === "Parcel delivered")) {
                    root.waiting = "";
                    root.cellNoticeServed();
                } else if (Date.now() - root.reopenedAt > 15000) {
                    root.waiting = "";
                    root.expect("opened again, History lists past its page",
                        false, JSON.stringify(history.map(one => one.name)));
                }
            });
        }
    }
    // A session's own notice stands under it among what needs Joel now as
    // the row Desktop's place serves for it (row.rs's placed), so it's
    // shown as well as counted: counted alone, the tray and For You said
    // "1 to do" over a row that wasn't there.
    function cellNoticeServed() {
        Sessions.running = [{ address: "KELP01", title: "Session K",
            presence: { session: "s-k", addresses: ["KELP01", "9F3A2B1C"] } }];
        const notice = { id: 40, at: Date.now(), app: "pi", summary: "Session K is done",
            body: "said", read: false, urgency: "critical",
            cell: "mycelium:cell/9F3A2B1C@heron#notice:40" };
        // What the tray counted before, as the looks still waiting.
        trayBefore = ForYouHolds.count;
        Notices.history = Notices.history.concat([notice]);
        noticesDaemon.notices = noticesDaemon.notices.concat([notice]);
        waiting = "cell notice served";
    }
    property int trayBefore: 0
    function cellNoticeRow() {
        waiting = "";
        const noticed = () => now.forYouBands.now.filter(one => one.kind === "notice");
        const tray = () => ForYouHolds.count - trayBefore;
        const counts = () => JSON.stringify([noticed().length, tray()]);
        // A session's rows stand inside Agents, never at For You's top.
        const asking = "on:waitingOnYou:kind:agent";
        const inside = () => laid().find(one => one.key === asking)?.verbs() ?? [];
        if (tried(() => {
            const top = laid().map(one => one.key);
            const keys = inside().map(one => one.key);
            const row = inside().find(one => one.key === "notice:40") ?? null;
            expect("a session's notice served stands under it in Agents as its row",
                row !== null && tray() === 1 && top.includes(asking) && !top.includes("notice:40")
                    && keys.indexOf("on:heading:cell:KELP01") === keys.indexOf("notice:40") - 1
                    && keys.includes("on:heading:cell:KELP01"),
                `${counts()} ${JSON.stringify([top, keys])}`);
            expect("which :filter holds as a thing to do from the desktop",
                row.forYou?.kind === "do" && row.forYou?.source === "desktop",
                JSON.stringify(row.forYou ?? null));
            expect("and home's row names it", now.homeSays() === "Session K is done",
                now.homeSays());
            // d on it is Clear It: read as cleared by him, so History says
            // so, out of For You and its count at once, and u puts it back
            // unread.
            const marked = Notices.marks.length;
            const clearing = row.operands().find(one => one.act === "ending");
            clearing.run();
            const went = [clearing.name, clearing.cleared, noticed().length, tray(),
                inside().some(one => one.key === "notice:40"), Notices.marks.slice(marked)];
            clearing.undo();
            expect("d on a session's notice is Clear It: read as cleared and out of For You "
                + "and its count at once, and u puts it back unread",
                JSON.stringify([went, noticed().length, tray(), Notices.marks.slice(marked + 1)])
                    === JSON.stringify([["Clear It", true, 0, 0, false, [[40, true, "cleared"]]],
                        1, 1, [[40, false, null]]]),
                JSON.stringify([went, noticed().length, tray(), Notices.marks.slice(marked)]));
            // Gathered into Agents though its session asks nothing, it's
            // what :filter agent holds, as Agents does (round 5 on #6777,
            // F26), and :filter do still holds it by its own kind (round 6).
            const filteredAs = kind => Array.from(now.filterable())
                .filter(one => one.forYou?.kind === kind || one.forYou?.also === kind)
                .map(one => one.key);
            const agentsHolds = inside().filter(one => one.heading !== true).map(one => one.key);
            expect("a session's notice inside Agents is what :filter agent holds, and do's too",
                JSON.stringify(filteredAs("agent")) === JSON.stringify(agentsHolds)
                    && agentsHolds.includes("notice:40")
                    && filteredAs("do").filter(key => key === "notice:40").length === 1,
                JSON.stringify([agentsHolds, filteredAs("agent"), filteredAs("do")]));
            // Its session's want put off, as Sessions says it, the notice is
            // its want's to say, so it stands nowhere and counts nothing.
            Sessions.putOff = { KELP01: true };
            expect("its session's want put off, it stands nowhere and counts nothing",
                noticed().length === 0 && tray() === 0, counts());
            Sessions.putOff = {};
            // Acted on from its row, the daemon reads it and puts it away
            // (daemon.rs's invoke), and it stays where it stood while For
            // You is open, as one read does.
            const done = Date.now();
            const acted = one => one.id !== 40 ? one
                : Object.assign({}, one, { read: true, readAt: done, left: "dismissed",
                    leftAt: done });
            Notices.history = Notices.history.map(acted);
            noticesDaemon.notices = noticesDaemon.notices.map(acted);
            expect("acted on from its row, it stays where it stood, its row with it",
                noticed().length === 1 && tray() === 1
                    && inside().some(one => one.key === "notice:40"), counts());
            // Put away unread, then withdrawn by its session while For You
            // is open, which reads it and leaves it dismissed (held.rs's
            // close), it goes at once, since Joel never read it (Lately.js's
            // readHow).
            Notices.history = Notices.history.map(one => one.id !== 40 ? one
                : Object.assign({}, one, { read: false, readAt: null }));
            Notices.history = Notices.history.map(one => one.id !== 40 ? one
                : Object.assign({}, one, { read: true, readAt: Date.now(), withdrawn: true }));
            expect("withdrawn by its session while For You is open, it goes at once",
                noticed().length === 0 && tray() === 0, counts());
            // Shut, it's gone, and For You counts it no more.
            theLauncher.open = false;
            expect("the launcher shut, it's gone, and For You counts it no more",
                noticed().length === 0 && tray() === 0, counts());
            // Raised again with the launcher shut, For You counts it.
            Notices.history = Notices.history.map(one => one.id !== 40 ? one
                : Object.assign({}, one, { read: false, readAt: null, left: undefined,
                    leftAt: undefined, withdrawn: undefined }));
            expect("raised with the launcher shut, For You counts it", tray() === 1, counts());
        }) && tried(root.movedCases))
            root.keptReadings();
    }

    // The reader's answer, as timekeeping says it, with the clock the plate reads its
    // offset from, updated a while ago.
    readonly property string keptSaid: JSON.stringify({ synchronised: true,
        clock: { lastOffset: -0.000388, lastSync: 1793829480000 } })
    function answerTime() {
        Timekeeping.heard(`{"parameters":${keptSaid}}`);
    }

    // The kept reading's minute, shortened, run out on `letGo` itself: a
    // reader gone quiet while watched has its reading let go; a refusal
    // said while watched isn't the timer's to clear; a wall clock stepped
    // back lets a reading go at once; and unwatched, a reading is kept only
    // for what's left of its time, and watched again it still goes in time
    // while the reader says nothing. Each is read first, so a reading never
    // there can't pass for one let go. No socket is made,
    // so the sandbox's want of a reader can't answer in its place: it's
    // unwatched first, past the second a failed socket waits to try again,
    // so none left from the cases above is made anew mid-stage.
    function keptReadings() {
        Timekeeping.watching = 0;
        keptStage.step = -1;
        keptStage.at = Date.now();
        waiting = "kept readings";
    }
    Timer {
        id: keptStage

        property int step: 0
        property real at: 0

        running: root.waiting === "kept readings"
        interval: 20
        repeat: true
        onTriggered: root.keptReadingsHeld()
    }
    function keptReadingsHeld() {
        const since = Date.now() - keptStage.at;
        const read = JSON.stringify(Timekeeping.reading);
        if (keptStage.step === -1) {
            if (since < 1500)
                return;
            Timekeeping.trying = false;
            Timekeeping.keptFor = 100;
            Timekeeping.watching = 1;
            answerTime();
            if (!tried(() => expect("answered, the reader's reading is read",
                Timekeeping.reading !== null, "null")))
                return;
            keptStage.step = 0;
            keptStage.at = Date.now();
        } else if (keptStage.step === 0) {
            if (Timekeeping.reading !== null && since < 5000)
                return;
            if (!tried(() => expect("watched, a reader gone quiet has its reading let go",
                Timekeeping.reading === null, read)))
                return;
            Timekeeping.watching = 0;
            Timekeeping.watching = 1;
            answerTime();
            Timekeeping.watching = 0;
            Timekeeping.watching = 1;
            Timekeeping.unanswered();
            keptStage.step = 1;
            keptStage.at = Date.now();
        } else if (keptStage.step === 1) {
            if ((since < 3 * Timekeeping.keptFor || Timekeeping.lettingGo()) && since < 5000)
                return;
            if (!tried(() => expect("a refusal said while watched isn't the timer's to clear",
                Timekeeping.refused && Timekeeping.reading === null,
                `${Timekeeping.refused} ${read}`)))
                return;
            Timekeeping.watching = 0;
            Timekeeping.watching = 1;
            answerTime();
            if (!tried(() => expect("answered again, it's read again",
                Timekeeping.reading !== null, "null")))
                return;
            Timekeeping.heardAt = Date.now() + 1e9;
            Timekeeping.watching = 0;
            if (!tried(() => expect("a reading heard later than a wall clock stepped back goes",
                Timekeeping.reading === null, JSON.stringify(Timekeeping.reading))))
                return;
            // Its timer set long, so only a re-arm to what's left lets it go.
            Timekeeping.keptFor = 2000;
            Timekeeping.watching = 1;
            answerTime();
            if (!tried(() => expect("answered once more, it's read",
                Timekeeping.reading !== null, "null")))
                return;
            Timekeeping.heardAt = Date.now() - 1950;
            Timekeeping.watching = 0;
            keptStage.step = 2;
            keptStage.at = Date.now();
        } else if (keptStage.step === 2) {
            if (Timekeeping.reading !== null && since < 1500)
                return;
            if (!tried(() => expect("unwatched, it's kept only for what's left of its time",
                Timekeeping.reading === null, read)))
                return;
            // Stepped out fresh, then back once the wall clock says 1.8 s of
            // a 2 s minute has gone, as after a suspend the step out's timer
            // slept through, with no answer after: a reader that takes the
            // connection and says nothing, which only the timer the step
            // back sets lets go. It goes in what's left, well before the
            // step out's timer or a fresh minute from the step back would.
            Timekeeping.keptFor = 2000;
            Timekeeping.watching = 1;
            answerTime();
            Timekeeping.watching = 0;
            Timekeeping.heardAt = Date.now() - 1800;
            Timekeeping.watching = 1;
            if (!tried(() => expect("watched again within its time, it's still read",
                Timekeeping.reading !== null, "null")))
                return;
            keptStage.step = 3;
            keptStage.at = Date.now();
        } else {
            if (Timekeeping.lettingGo() && since < 3000)
                return;
            if (!tried(() => expect("watched again, a reader quiet since has its reading let go",
                Timekeeping.reading === null, read)))
                return;
            if (!tried(() => expect(
                "and it goes in what's left by the wall clock, not a minute from either step",
                since < 1000, `${since} ms`)))
                return;
            waiting = "";
            Timekeeping.watching = 0;
            Timekeeping.keptFor = 60000;
            Timekeeping.trying = true;
            answerLapses();
        }
    }

    // An answer with no word come, its 5 s let come on its own: the timer
    // hands Now its answers anew, with nothing the case does, which is what
    // redraws an idle For You's rows (lookAnswers), and the look then reads
    // unheard (answersLapse).
    readonly property var lapsing: ({ id: "lapsing", kind: "page", title: "Read L",
        state: "waiting" })
    function answerLapses() {
        now.lookAnswers = { lapsing: { label: "Keep It", at: Date.now() - 4700, sent: -1 } };
        lapseStage.given = answersHanded;
        lapseStage.at = Date.now();
        waiting = "answer lapses";
    }
    // How many times Now's answers were handed it anew.
    property int answersHanded: 0
    Connections {
        target: now

        function onLookAnswersChanged() {
            root.answersHanded += 1;
        }
    }
    Timer {
        id: lapseStage

        property int given: 0
        property real at: 0

        running: root.waiting === "answer lapses"
        interval: 20
        repeat: true
        onTriggered: root.answerLapsed()
    }
    function answerLapsed() {
        // Until it's handed them and nothing's left to redraw, since a timer
        // a millisecond early is armed again for what's left.
        const since = Date.now() - lapseStage.at;
        if ((answersHanded === lapseStage.given || now.answersDue !== -1) && since < 3000)
            return;
        const side = now.lookSide(lapsing, Date.now(), now.forYouSaid(Date.now()));
        if (!tried(() => expect("its 5 s come, the timer hands Now its answers anew, unheard",
            answersHanded > lapseStage.given && now.answersDue === -1
                && side === "Keep It not answered yet \u00b7 no answer",
            JSON.stringify([answersHanded - lapseStage.given, now.answersDue, side]))))
            return;
        waiting = "";
        now.lookAnswers = {};
        latelyShut();
    }

    // Desktop out of For You and the launcher shut, so nothing asks For
    // You's rows: a critical notice that wasn't there lets the row go by
    // what the notices say alone (Now.qml's heldLetGo), so that one read
    // at its card doesn't take the row and its count out again, which the
    // tray alone would show. Read a turn later and never through For
    // You's rows, which let go themselves as they're asked.
    function latelyShut() {
        waiting = "Desktop let go while shut";
        now.openedAt = Number.POSITIVE_INFINITY;
        Notices.history = [shutCritical(1)];
        const whole = [now.toDoCount, ForYouHolds.count];
        now.givenLeaves({ "on:waitingOnYou:lately:desktop":
            JSON.stringify(now.latelyNames(now.latelyCriticalWhole, "desktop")) });
        latelyShutCounts = whole.concat([now.toDoCount, ForYouHolds.count]);
        Qt.callLater(root.latelyShutTold);
    }
    // A turn after the row went out, so what taking it out queued has run
    // and the notice alone is what's heard.
    function latelyShutTold() {
        Notices.history = [shutCritical(2), shutCritical(1)];
        Qt.callLater(root.latelyShutHeard);
    }
    property var latelyShutCounts: []
    function shutCritical(id) {
        return { id: id, at: 1000 * id, app: "power", summary: `Critical ${id}`,
            urgency: "critical", read: false };
    }
    function latelyShutHeard() {
        const kept = Object.keys(now.givenGone).length;
        Notices.history = [shutCritical(1)];
        const [toDo, tray, toDoOut, trayOut] = latelyShutCounts;
        const heard = [toDoOut - toDo, trayOut - tray, kept, now.toDoCount - toDo,
            ForYouHolds.count - tray];
        if (!tried(() => expect("shut, Desktop out is let go by a new critical notice, so that "
            + "one read leaves the first counted",
            JSON.stringify(heard) === "[-1,-1,0,0,0]", JSON.stringify(heard))))
            return;
        now.givenLeaves({});
        Notices.history = [];
        waiting = "";
        Qt.exit(0);
    }

    // What Moved: no row while nothing moved; a workstream that moved is
    // one row after the moment's, never in For You, stepping into its
    // quest's row; stepped into, it stays while the launcher's open, and
    // shut, what it showed as he stepped in is looked at, once, and it
    // goes once nothing's moved since.
    function movedCases() {
        const keys = () => now.everything().map(row => row.key);
        const moved = () => now.everything().find(row => row.key === "on:moved") ?? null;
        theLauncher.open = true;
        expect("nothing moved is no row", moved() === null, JSON.stringify(keys()));
        const quest = { key: "moved:quests:QEST-A", name: "Bootstrap the laptop",
            note: "landed: the fix", movedAsks: { landed: 1, moved: 3 } };
        const fix = { key: "at\tthe fix", landed: 1, expected: null };
        quests.movedRows = [quest];
        quests.shown = [fix];
        quests.movedRevision += 1;
        // The moment's answers share the key "", so they're told by name.
        const all = now.everything();
        const at = all.findIndex(row => row.key === "on:moved");
        const ofMoment = row => row !== undefined && names().includes(row.name);
        expect("a workstream moved is one row, after the moment's",
            at > 0 && ofMoment(all[at - 1]) && !ofMoment(all[at + 1]),
            JSON.stringify(all.map(row => row.name)));
        const row = moved();
        expect("it says how many moved and names each",
            row.name === "What Moved" && row.side === "1 moved"
                && row.note === "Bootstrap the laptop",
            JSON.stringify([row.name, row.side, row.note]));
        // Told again with the same quests moved, as each opening finds
        // them, it's the row it was rather than one made anew: the list is
        // another each ask, as Quests makes it, and its rows the same.
        quests.movedRows = quests.movedRows.slice();
        quests.movedRevision += 1;
        expect("told again with the same quests moved, it's the row it was", moved() === row,
            JSON.stringify(keys()));
        // Its drawer gives what the note can't: how many that moved
        // landed, and where most moved, which moved at least two.
        const facts = () => moved().drawer()?.facts ?? null;
        quests.movedRows = [quest, { key: "moved:quests:QEST-B", name: "Tune the dock",
            note: "a date moved: the dock", movedAsks: { landed: 0, moved: 1 } }];
        quests.movedRevision += 1;
        expect("another quest moved makes it anew", moved() !== row, JSON.stringify(keys()));
        same("its drawer says how many that moved landed, and the busiest", facts(), [
            { label: "Asks Landed", value: "1", qualifier: "of 4 that moved" },
            { label: "Busiest", value: "Bootstrap the laptop", qualifier: "3 asks" }]);
        quests.movedRows = [{ key: "moved:quests:QEST-B", name: "Tune the dock",
            note: "a date moved: the dock", movedAsks: { landed: 0, moved: 1 } }];
        quests.movedRevision += 1;
        same("one workstream has no busiest, its name being the note", facts(), [
            { label: "Asks Landed", value: "0", qualifier: "of 1 that moved" }]);
        quests.movedRows = [quest, { key: "moved:quests:QEST-B", name: "Tune the dock",
            note: "a date moved: the dock", movedAsks: { landed: 0, moved: 3 } }];
        quests.movedRevision += 1;
        same("a tie for the most has no busiest", facts(), [
            { label: "Asks Landed", value: "1", qualifier: "of 6 that moved" }]);
        // The daemon orders workstreams by their latest moment, so the one
        // that moved most may come anywhere.
        quests.movedRows = [{ key: "moved:quests:QEST-B", name: "Tune the dock",
            note: "a date moved: the dock", movedAsks: { landed: 0, moved: 1 } },
            { key: "moved:quests:QEST-D", name: "Mend the mail",
                note: "landed: the mail", movedAsks: { landed: 1, moved: 1 } }, quest];
        quests.movedRevision += 1;
        same("the one that moved most of several is busiest, wherever it comes", facts(), [
            { label: "Asks Landed", value: "2", qualifier: "of 5 that moved" },
            { label: "Busiest", value: "Bootstrap the laptop", qualifier: "3 asks" }]);
        quests.movedRows = [{ key: "moved:quests:QEST-B", name: "Tune the dock",
            note: "a date moved: the dock", movedAsks: { landed: 0, moved: 1 } },
            quest, { key: "moved:quests:QEST-C", name: "Uncounted", note: "" }];
        quests.movedRevision += 1;
        expect("a workstream the daemon never counted leaves every count out, so no drawer",
            moved().drawer() === null, JSON.stringify(moved().drawer()));
        quests.movedRows = [{ key: "moved:quests:QEST-C", name: "Uncounted", note: "" }];
        quests.movedRevision += 1;
        expect("counts the daemon never gave are no facts, so no drawer",
            moved().drawer() === null, JSON.stringify(moved().drawer()));
        quests.movedRows = [quest];
        quests.movedRevision += 1;
        expect("it steps into each quest's row", row.verbs()[0] === quest,
            JSON.stringify(row.verbs()));
        expect("it asks nothing, so it's not in For You",
            !laid().some(one => one.key === "on:moved"),
            JSON.stringify(laid().map(one => one.key)));
        const asked = () => JSON.stringify(quests.lookedAsked);
        row.stepped();
        expect("stepping in looks at nothing yet", quests.lookedAsked.length === 0, asked());
        // Moved again while he's in: the daemon says it, and goes on
        // saying it after, since he stepped in before it, as the daemon
        // would with only the fix given back.
        quests.shown = [fix, { key: "at\tthe next", landed: 2, expected: null }];
        quests.movedRows = [Object.assign({}, quest, { note: "landed: the next" })];
        quests.movedRevision += 1;
        expect("stepped into, it stays while the launcher's open", moved() !== null,
            JSON.stringify(keys()));
        // Looked at from elsewhere meanwhile, so nothing moved: the row
        // stays under him while he's in, rather than going from beneath.
        const moving = quests.movedRows;
        quests.movedRows = [];
        quests.movedRevision += 1;
        expect("nothing left moved while he's in, it stays till shut", moved() !== null,
            JSON.stringify(keys()));
        same("and its drawer says nothing moved", moved().drawer()?.body,
            "Nothing moved since you last looked.");
        quests.movedRows = moving;
        quests.movedRevision += 1;
        theLauncher.open = false;
        expect("shut, what it showed as he stepped in is looked at, once",
            asked() === JSON.stringify([[fix]]), asked());
        theLauncher.open = true;
        expect("what moved after he stepped in is still said", moved() !== null,
            JSON.stringify(keys()));
        theLauncher.open = false;
        expect("shut again unstepped, nothing more is looked at",
            quests.lookedAsked.length === 1, asked());
        quests.movedRows = [];
        quests.movedRevision += 1;
        theLauncher.open = true;
        expect("with nothing moved, it's gone", moved() === null, JSON.stringify(keys()));
        theLauncher.open = false;
    }
    Timer {
        running: root.waiting === "cell notice served"
        interval: 50
        repeat: true
        onTriggered: {
            if (pastNotices.desktopHolds(40))
                root.cellNoticeRow();
        }
    }
    Timer {
        running: root.waiting === "made ahead"
        interval: 50
        repeat: true
        onTriggered: {
            if (root.historyMade().includes("on:look:f"))
                root.madeAhead();
        }
    }

    // The notices daemon, serving the rows of the notices a case gives.
    NoticesDaemon {
        id: noticesDaemon
    }
    // The to-do daemon, serving History's rows of the looks done with,
    // those the History case's look files hold.
    LooksDaemon {
        id: looksDaemon

        looks: ["d", "e"].map(id => ({ id: id, kind: "page",
            title: `Looked at ${id}`, why: "Because.", how: "opened",
            doneAt: Date.parse(root.lookedAt) }))
    }
    Connections {
        target: pastNotices

        // Desktop's own rows come a frame after the launcher opens, and
        // until then its rows are taken from every notice: a case starting
        // on those had Desktop's own land over the read and make them
        // again, 4 rows for 1, in 3 of 18 gates on a loaded builder. Its
        // telling is a change, so the case waits on it here.
        function onChanged() {
            root.heardNotices();
        }

        function onFoundMore() {
            root.heardFound();
        }

        function onAnswerDropped(came) {
            root.heardDropped(came);
        }

        function onLeftUnanswered() {
            root.heardLeft();
        }
    }
    Timer {
        running: root.waiting !== ""
        interval: 20000
        onTriggered: {
            console.warn(`FAIL never served: ${root.waiting}`);
            Qt.exit(1);
        }
    }

    // Whether the cases held, exiting 1 saying which didn't.
    function tried(cases) {
        try {
            cases();
            return true;
        } catch (error) {
            console.warn(`FAIL ${error.message ?? error}`);
            Qt.exit(1);
            return false;
        }
    }

    // How many times Now said its rows changed.
    property int nowChanged: 0
    // What Now said moved, the last time it said so (Provider.qml's
    // changedWhy).
    property string nowMoved: ""
    // What it said moved each time, in order, since the case set it going
    // cleared them, whether Now had placed its time again by then, since
    // heldHears' change, and whether the row held read otherwise.
    property var nowSaid: []
    // The time Now had placed as heldHears' change was made, so a turn of
    // the real clock, which places it again, is told from a second change
    // of For You's however late it's heard.
    property var heldTimeRow: null
    // What the row held and what it holds read as heldHears' change was
    // made (Provider.qml's lastHeldRow), so a turn is seen to move what's
    // held or not.
    property string heldRowWas: ""
    // And whether it said none of what moved is shown (changedUnseen).
    property bool nowUnseen: false
    // How many times what For You lists from moved (Now.qml's forYouHeard).
    property int forYouHeardTimes: 0

    Connections {
        target: now

        function onForYouHeardChanged() {
            root.forYouHeardTimes += 1;
        }

        function onChanged() {
            root.nowChanged += 1;
            root.nowSaid.push({ why: now.changedWhy, retimed: now.timeRow !== root.heldTimeRow,
                heldMoved: now.lastHeldRow !== root.heldRowWas });
            root.nowMoved = now.changedWhy;
            root.nowUnseen = now.changedUnseen;
        }
    }

    // A look read while its machine was away, said to its session once it's back: by the
    // look as it's heard then and never by the row's old word, held until the node takes
    // it, said again a few times where it doesn't go, and never on his foot (#9078's round).
    function awaySends() {
        const seen = { value: "seen", label: "Just See" };
        const room = (address, title) => ({ address: address, title: title, presence: {
            wants: { kind: "approval", since: "2026-11-08T17:00:00.000Z",
                said: "Look: Read R5",
                asked: "A room posted its review.\nOpen: https://example.com/r5",
                ask: { choices: [seen] } } } });
        const away = one => Object.assign({ reachable: false }, one);
        const reads = () => now.looks.reading.filter(one => one.want !== undefined);
        const sends = from => agents.answered.slice(from)
            .map(one => [one.address, one.fields.value]);
        const tries = () => Object.values(now.looksSeenAway).map(one => one.tries);
        const fresh = () => {
            Sessions.wanting = [];
            Sessions.shownBeyondReach = [];
            now.looksSeenAway = {};
            now.lookAnswers = {};
            agents.puts = true;
            agents.refuses = "";
            agents.untakes = "";
            agents.unheard = false;
            agents.holds = false;
            agents.unheardAt = {};
        };
        const readAway = () => {
            fresh();
            Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
            const one = reads()[0];
            now.answerLook(one, seen);
            Sessions.shownBeyondReach = [];
            return one;
        };
        const once = '[["ROOMC1","seen"]]';

        fresh();
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
        const staleAway = reads()[0];
        Sessions.shownBeyondReach = [];
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const fromStale = agents.answered.length;
        now.answerLook(staleAway, seen);
        expect("one answered from a row made while its machine was away goes at once, it being"
            + " back", JSON.stringify(sends(fromStale)) === once
                && JSON.stringify(now.looksSeenAway) === "{}",
            JSON.stringify([sends(fromStale), now.looksSeenAway]));
        expect("an answer his own Return sends is said a key of his",
            JSON.stringify(agents.answeredHis.slice(-1)) === "[true]",
            JSON.stringify(agents.answeredHis.slice(-1)));
        // One the daemon kept, the node refusing to hand it its session just then (Agents'
        // answerKept's held): owed its session, so the look reads as one that went, taken,
        // and a second press on its row sends nothing. Read as one the node didn't take,
        // its choices came back and each press laid another answer beside the one kept.
        fresh();
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const keptLook = reads()[0];
        agents.keeps = true;
        const fromKept = agents.answered.length;
        now.answerLook(keptLook, seen);
        const keptOnce = [sends(fromKept).length, now.lookAnswers[keptLook.id]?.taken === true,
            now.lookAnswers[keptLook.id]?.failed ?? null];
        now.answerLook(keptLook, seen);
        expect("a look's answer the daemon kept for a session the node couldn't tell reads"
            + " taken, and a second press on its row sends nothing",
            JSON.stringify(keptOnce) === "[1,true,null]" && sends(fromKept).length === 1,
            JSON.stringify([keptOnce, sends(fromKept), now.lookAnswers]));
        // And one read while its machine was away, sent as its session is heard again and
        // kept by the daemon then, the node not yet reaching it: owed no other try.
        const keptBack = readAway();
        const fromBack = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        expect("and one sent back that the daemon kept is taken, and owed no other try",
            JSON.stringify(sends(fromBack)) === once && now.looksBackOwed === false
                && now.lookAnswers[keptBack.id]?.taken === true,
            JSON.stringify([sends(fromBack), now.looksBackOwed, now.lookAnswers]));
        agents.keeps = false;
        fresh();
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const staleHere = reads()[0];
        Sessions.wanting = [];
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
        const fromHere = agents.answered.length;
        now.answerLook(staleHere, seen);
        expect("and one from a row made before its machine went is kept and not sent",
            sends(fromHere).length === 0 && JSON.stringify(tries()) === "[0]"
                && reads().length === 0,
            JSON.stringify([sends(fromHere), now.looksSeenAway, reads().length]));

        fresh();
        const several = room("ROOMC1", "Room C");
        several.presence.wants.ask = { choices: [seen, { value: "no", label: "No" }] };
        Sessions.shownBeyondReach = [away(several)];
        const choosing = now.looks.waiting.find(one => one.want !== undefined) ?? null;
        const fromChoosing = agents.answered.length;
        if (choosing !== null) {
            now.answerLook(choosing, seen);
            now.answerLook(choosing, { value: "no", label: "No" });
        }
        expect("a look with several choices out of reach keeps none of them, seen neither",
            choosing !== null && sends(fromChoosing).length === 0
                && JSON.stringify(now.looksSeenAway) === "{}"
                && now.looks.waiting.some(one => one.id === choosing.id),
            JSON.stringify([choosing?.id ?? null, sends(fromChoosing), now.looksSeenAway]));
        // The row says it only shows; the want, under the same id, came to offer a choice.
        fresh();
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
        const showedOnly = reads()[0];
        Sessions.shownBeyondReach = [away(several)];
        now.answerLook(showedOnly, seen);
        expect("and one whose row only showed, come to offer a choice since, keeps none",
            showedOnly.shows === true && JSON.stringify(now.looksSeenAway) === "{}",
            JSON.stringify([showedOnly.shows, now.looksSeenAway]));

        const asked = readAway();
        const fromAsked = agents.answered.length;
        Sessions.wanting = [several];
        expect("one held whose want came to ask is sent nothing and is on his list again",
            sends(fromAsked).length === 0 && JSON.stringify(now.looksSeenAway) === "{}"
                && now.looks.waiting.some(one => one.id === asked.id),
            JSON.stringify([sends(fromAsked), now.looksSeenAway,
                now.looks.waiting.map(one => one.id)]));

        const quiet = readAway();
        agents.puts = false;
        const fromQuiet = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const owed = [sends(fromQuiet).length, now.looksBackOwed,
            now.lookAnswers[quiet.id]?.failed ?? null];
        agents.puts = true;
        now.looksSeenBack();
        expect("one whose send back failed is owed another try with nothing heard anew, and"
            + " owed none once it went",
            JSON.stringify(owed) === '[1,true,"untaken"]' && sends(fromQuiet).length === 2
                && now.looksBackOwed === false,
            JSON.stringify([owed, sends(fromQuiet), now.looksBackOwed]));
        expect("and neither send back, made at no Return of his, is said a key of his",
            JSON.stringify(agents.answeredHis.slice(-2)) === "[false,false]",
            JSON.stringify(agents.answeredHis.slice(-2)));
        // One the daemon kept, sent back so at no Return of his, says nothing on his foot:
        // kept is said where he pressed, never over what he reads at another time.
        readAway();
        const [fromAwayKept, footAway] = [agents.answered.length, theLauncher.said];
        theLauncher.said = [];
        agents.keeps = true;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        agents.keeps = false;
        const keptAway = [sends(fromAwayKept).length, theLauncher.said];
        theLauncher.said = footAway;
        root.same("one sent back at no Return of his that the daemon kept says nothing on "
            + "his foot", keptAway, [1, []]);

        // Sent with nothing heard of it, it may have arrived, so Agents takes no second
        // answer for a while (answerKept), as its stand-in here does: a try inside that sent
        // nothing and was counted. The send's time is the one lookSent kept, and the while
        // is ended by dating it, and the stand-in's, as long ago as the while is.
        const whileOver = (id, address) => {
            const dated = Object.assign({}, now.lookAnswers[id],
                { at: now.lookAnswers[id].at - agents.heldFor });
            now.lookAnswers = Object.assign({}, now.lookAnswers, { [id]: dated });
            const went = Object.assign({}, agents.unheardAt);
            delete went[address];
            agents.unheardAt = went;
        };
        const goesUnheard = () => {
            agents.holds = true;
            agents.puts = false;
            agents.unheard = true;
        };
        const unheardOf = readAway();
        goesUnheard();
        const fromUnheard = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        now.looksSeenBack();
        const held = [sends(fromUnheard).length, tries(), now.looksBackOwed,
            now.lookAnswers[unheardOf.id]?.failed ?? null];
        agents.unheard = false;
        agents.puts = true;
        whileOver(unheardOf.id, "ROOMC1");
        now.looksSeenBack();
        expect("one sent back with nothing heard of it is tried again only once a second"
            + " answer would go, no try counted before, and goes then",
            JSON.stringify(held) === '[1,[1],true,"dropped"]'
                && sends(fromUnheard).length === 2 && JSON.stringify(tries()) === "[2]"
                && now.looksBackOwed === false,
            JSON.stringify([held, sends(fromUnheard), tries(), now.looksBackOwed]));

        // Its third send unheard too, it isn't given up on while that one may yet arrive.
        const thrice = readAway();
        goesUnheard();
        const fromThrice = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        [2, 3].forEach(() => {
            whileOver(thrice.id, "ROOMC1");
            now.looksSeenBack();
        });
        now.looksSeenBack();
        const thirdHeld = [sends(fromThrice).length, tries(), reads().length];
        whileOver(thrice.id, "ROOMC1");
        now.looksSeenBack();
        expect("three sent back unheard are three sends, the third waited out before it's"
            + " his to read again",
            JSON.stringify(thirdHeld) === "[3,[3],0]" && sends(fromThrice).length === 3
                && JSON.stringify(now.looksSeenAway) === "{}" && reads().length === 1,
            JSON.stringify([thirdHeld, sends(fromThrice), now.looksSeenAway, reads().length]));

        // One held so doesn't keep the next from its try.
        fresh();
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C")),
            away(room("ROOMD1", "Room D"))];
        reads().forEach(each => now.answerLook(each, seen));
        Sessions.shownBeyondReach = [];
        goesUnheard();
        const fromPair = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C"), room("ROOMD1", "Room D")];
        const pairHeld = [sends(fromPair).length, tries()];
        agents.unheard = false;
        agents.puts = true;
        whileOver(Object.keys(now.lookAnswers).find(id => id.includes("ROOMD1")), "ROOMD1");
        now.looksSeenBack();
        expect("of two sent back unheard, the one whose while is over goes, the other held",
            JSON.stringify(pairHeld) === "[2,[1,1]]"
                && JSON.stringify(sends(fromPair).slice(2)) === '[["ROOMD1","seen"]]'
                && JSON.stringify(tries()) === "[1,2]",
            JSON.stringify([pairHeld, sends(fromPair), tries()]));

        const failing = readAway();
        agents.puts = false;
        const fromFailing = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const failedOnce = [sends(fromFailing).length, tries(), reads().length,
            now.lookAnswers[failing.id]?.failed ?? null];
        Sessions.wanting = [room("ROOMC1", "Room C, Said Again")];
        const failedTwice = [sends(fromFailing).length, tries()];
        agents.puts = true;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const takenThen = [sends(fromFailing).length, tries(), reads().length];
        Sessions.wanting = [];
        expect("one the node didn't take on its return stays off his list and is said again as"
            + " its sessions are next heard, until it's taken and its want lowered",
            JSON.stringify([failedOnce, failedTwice, takenThen])
                === '[[1,[1],0,"untaken"],[2,[2]],[3,[3],0]]'
                && JSON.stringify(now.looksSeenAway) === "{}",
            JSON.stringify([failedOnce, failedTwice, takenThen, now.looksSeenAway]));

        const untaken = readAway();
        agents.puts = false;
        const fromUntaken = agents.answered.length;
        for (const title of ["Room C", "Room C, Again", "Room C", "Room C, Again"])
            Sessions.wanting = [room("ROOMC1", title)];
        expect("one the node never takes is said three times, then is his to read again",
            sends(fromUntaken).length === 3 && JSON.stringify(now.looksSeenAway) === "{}"
                && reads().length === 1 && now.lookAnswers[untaken.id]?.failed === "untaken",
            JSON.stringify([sends(fromUntaken), now.looksSeenAway, reads().length,
                now.lookAnswers]));

        const refused = readAway();
        agents.refuses = "a walk is running";
        const saidBefore = JSON.stringify(theLauncher.said);
        const fromRefused = agents.answered.length;
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const refusedOnce = [sends(fromRefused).length, tries(),
            JSON.stringify(theLauncher.said) === saidBefore ? 0 : 1,
            refused.id in now.lookAnswers];
        agents.refuses = "";
        Sessions.wanting = [room("ROOMC1", "Room C, Again")];
        expect("one refused before it went, at no Return of his, says nothing on his foot and"
            + " goes as its sessions are next heard",
            JSON.stringify(refusedOnce) === "[0,[1],0,false]"
                && JSON.stringify(sends(fromRefused)) === once
                && JSON.stringify(tries()) === "[2]" && reads().length === 0,
            JSON.stringify([refusedOnce, sends(fromRefused), now.looksSeenAway]));

        // One that went, which its session refused before the node said it was put: its
        // why comes after the node's answer, so it's told as an act's word is, its choices
        // are back, and no earlier failure of the node's is said over it. One sent since,
        // at no Return of his, is his to read again at once and never said again: each
        // try was a steer its session refused.
        const tookNothing = "Room C took nothing of your answer";
        fresh();
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const pressed = reads()[0];
        now.lookAnswers = { [pressed.id]: { label: "Seen", at: 1, sent: 0,
            failed: "untaken" } };
        agents.untakes = tookNothing;
        const toldAtPress = theLauncher.toldShut.length;
        const saidAtPress = JSON.stringify(theLauncher.said);
        const fromPressed = agents.answered.length;
        now.answerLook(pressed, seen);
        const pressedTold = JSON.stringify(theLauncher.toldShut.slice(toldAtPress));
        expect("an answer its session refused once it went leaves its look his to answer"
            + " again, no earlier failure said, its why told as an act's word is",
            sends(fromPressed).length === 1 && !(pressed.id in now.lookAnswers)
                && pressedTold === JSON.stringify([[[[tookNothing, ""]], true, pressed.id]])
                && JSON.stringify(theLauncher.said) === saidAtPress,
            JSON.stringify([sends(fromPressed), now.lookAnswers, pressedTold,
                theLauncher.said]));
        const untook = readAway();
        agents.untakes = tookNothing;
        const toldAway = theLauncher.toldShut.length;
        const fromUntook = agents.answered.length;
        for (const title of ["Room C", "Room C, Again", "Room C"])
            Sessions.wanting = [room("ROOMC1", title)];
        expect("one sent since that its session refused once it went is said once, then is"
            + " his to read again, with nothing told him",
            JSON.stringify(sends(fromUntook)) === once
                && JSON.stringify(now.looksSeenAway) === "{}" && reads().length === 1
                && !(untook.id in now.lookAnswers) && now.looksBackOwed === false
                && theLauncher.toldShut.length === toldAway,
            JSON.stringify([sends(fromUntook), now.looksSeenAway, reads().length,
                now.lookAnswers, theLauncher.toldShut.slice(toldAway)]));
        agents.untakes = "";

        // One that went, which the node put and its session turned back after: nobody
        // hears that but Agents, and held as taken its look read answered on, a press
        // its session refused looking as one it took.
        fresh();
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const turnedBack = reads()[0];
        const fromTurned = agents.answered.length;
        now.answerLook(turnedBack, seen);
        now.answerLook(turnedBack, seen);
        const heldTaken = [now.lookAnswers[turnedBack.id]?.taken === true,
            sends(fromTurned).length];
        agents.answerTurnedBack("ROOMD1", turnedBack.want.asks);
        agents.answerTurnedBack("ROOMC1", "approval@another");
        const heldStill = turnedBack.id in now.lookAnswers;
        agents.answerTurnedBack("ROOMC1", turnedBack.want.asks);
        const letGo = !(turnedBack.id in now.lookAnswers);
        now.answerLook(turnedBack, seen);
        expect("a look he answered, its answer put, takes no second press while held as"
            + " taken, through another session's and another want's being turned back, and"
            + " is his to answer again once its own session turns that answer back",
            JSON.stringify([heldTaken, heldStill, letGo, sends(fromTurned).length])
                === "[[true,1],true,true,2]",
            JSON.stringify([heldTaken, heldStill, now.lookAnswers, sends(fromTurned)]));

        fresh();
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C")),
            away(room("ROOMD1", "Room D"))];
        for (const one of reads())
            now.answerLook(one, seen);
        const bothOff = [reads().length, tries()];
        const fromBoth = agents.answered.length;
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
        Sessions.wanting = [room("ROOMD1", "Room D")];
        const bothHeld = [tries(), reads().length];
        Sessions.wanting = [];
        const stillHeld = Object.keys(now.looksSeenAway);
        expect("of two read while away, the one whose machine is back is said so, and let go"
            + " as its want is lowered, the other held still",
            JSON.stringify(bothOff) === "[0,[0,0]]"
                && JSON.stringify(sends(fromBoth)) === '[["ROOMD1","seen"]]'
                && JSON.stringify(bothHeld) === "[[0,1],0]"
                && stillHeld.length === 1 && stillHeld[0].includes("ROOMC1")
                && reads().length === 0,
            JSON.stringify([bothOff, sends(fromBoth), bothHeld, stillHeld, reads().length]));

        // A session's second look, raised over its first, is heard under the first's id.
        fresh();
        const second = room("ROOMC1", "Room C");
        second.presence.wants.said = "Look: Read R6";
        second.presence.wants.asked = "A room posted another.\nOpen: https://example.com/r6";
        Sessions.wanting = [room("ROOMC1", "Room C")];
        const first = reads()[0];
        const fromFirst = agents.answered.length;
        now.answerLook(first, seen);
        const firstTaken = [sends(fromFirst).length, now.lookAnswers[first.id]?.taken === true];
        Sessions.wanting = [second];
        const next = reads()[0] ?? null;
        const listedNext = [next?.id === first.id, next?.title ?? null,
            first.id in now.lookAnswers];
        // The first's row, held still on screen, answers nothing of the second, and the
        // foot says why: a Return that did nothing and said nothing read as one unheard.
        const footStale = theLauncher.said;
        theLauncher.said = [];
        now.answerLook(first, seen);
        const staleSent = sends(fromFirst).length;
        const staleSaid = JSON.stringify(theLauncher.said);
        theLauncher.said = footStale;
        expect("a press on the first's row once a second is heard under its id says it was"
            + " shown again",
            staleSaid === JSON.stringify([["it was shown again since, so nothing was sent \u00b7"
                + " it's listed as it now reads", ""]]), staleSaid);
        if (next !== null)
            now.answerLook(next, seen);
        expect("a second look its session raised under the first's id is his to read, his"
            + " answer to the first let go, and is answered from its own row alone",
            JSON.stringify([firstTaken, listedNext, staleSent, sends(fromFirst).length])
                === '[[1,true],[true,"Read R6",false],1,2]',
            JSON.stringify([firstTaken, listedNext, staleSent, sends(fromFirst),
                now.lookAnswers]));
        const heldFirst = readAway();
        const fromHeld = agents.answered.length;
        Sessions.wanting = [second];
        expect("and one read while its machine was away, another raised under its id since,"
            + " is sent nothing and is his to read as the look it now is",
            sends(fromHeld).length === 0 && JSON.stringify(now.looksSeenAway) === "{}"
                && reads().some(one => one.id === heldFirst.id && one.title === "Read R6"),
            JSON.stringify([sends(fromHeld), now.looksSeenAway,
                reads().map(one => one.title)]));
        // The first's row, made while its machine was away and held still on screen, pressed
        // once another is heard under its id: what he read is the first, not that one.
        fresh();
        Sessions.shownBeyondReach = [away(room("ROOMC1", "Room C"))];
        const awayFirst = reads()[0];
        Sessions.shownBeyondReach = [away(second)];
        now.answerLook(awayFirst, seen);
        expect("a row made for one look, pressed while away once another is heard under its id,"
            + " keeps no read of the other, which stays his to read",
            JSON.stringify(now.looksSeenAway) === "{}"
                && reads().some(one => one.id === awayFirst.id && one.title === "Read R6"),
            JSON.stringify([now.looksSeenAway, reads().map(one => one.title)]));
        fresh();
    }

    function run() {
        // The minute the row was placed in may have turned since, as it did
        // on a busy builder (its row said 09:09 as it turned, 2026-11-13), so the one before
        // now says the minute too.
        const time = [Date.now() - 60000, Date.now()].map(at => Qt.formatDateTime(new Date(at),
            "HH:mm"));
        const date = Qt.formatDate(new Date(), "dddd d MMMM yyyy");
        let rows = moment();
        expect("no Today to step into",
            !now.everything().some(row => row.key === "on:today" || row.name === "Today"),
            JSON.stringify(now.everything().map(row => row.name)));
        expect("the time, the date and the location lead Now's own rows, the meeting after them",
            JSON.stringify(names()) === JSON.stringify(["Time", "Date", "Location", "Standup"]),
            JSON.stringify(names()));
        expect("the time and the date are the launcher's own rows for them",
            rows[0].fromLauncher === true && rows[0].is === "answer:time"
                && rows[1].fromLauncher === true && rows[1].is === "answer:today",
            JSON.stringify(rows.slice(0, 2)));
        expect("the time says the minute", time.includes(rows[0].side), rows[0].side);
        expect("the date says the day", rows[1].side === date, rows[1].side);
        expect("and each holds its parts, as it does anywhere",
            rows[0].verbs()[0].name === "Zone" && rows[1].verbs()[0].name === "Week",
            JSON.stringify(rows.slice(0, 2)));
        // Calm, home's Now says nothing at its right (VKCF3Z, bd5cb965).
        expect("nothing said at home while only they are there",
            now.counted() === "" && now.homeSays() === "",
            JSON.stringify([now.counted(), now.homeSays()]));
        expect("the weather isn't asked before the launcher opens", weather.asked === 0,
            weather.asked);
        // The plate holds only the moment: calm it says nothing, as the row
        // does, and what waits is the row's to say (VKCF3Z, 2026-11-09).
        expect("calm, the plate says nothing", (now.placePlate().say ?? "") === "",
            now.placePlate().say);
        const asking = { title: "Answer the ask", minutes: 2 };
        WaitingOnYou.now = [asking];
        WaitingOnYou.foremost = asking;
        expect("what waits is the row's to say, and the plate's no more",
            now.homeSays() !== "" && (now.placePlate().say ?? "") === "",
            JSON.stringify([now.homeSays(), now.placePlate().say]));
        WaitingOnYou.now = [];
        WaitingOnYou.foremost = null;
        // The plate's clock says only what timekeeping said: chrony is asked only while home
        // shows, so a plate read shut, or the moment after opening, has no reading but one
        // kept from a minute before, and said nothing keeps the time while chrony kept it
        // (P9R1KI, 2026-11-15). It's left out until the reader answers, and said once the
        // reader refused.
        const clockSays = () => Array.from(now.placePlate().groups)
            .reduce((all, group) => all.concat(Array.from(group)), [])
            .filter(fact => fact.label === Words.name("on:plate:clock")).map(fact => fact.value);
        expect("unanswered, the plate's clock says nothing of how it's kept",
            clockSays().length === 0, JSON.stringify(clockSays()));
        Timekeeping.refused = true;
        const refusedSays = clockSays();
        Timekeeping.refused = false;
        expect("refused, the plate's clock says nothing keeps the time",
            JSON.stringify(refusedSays) === JSON.stringify(["nothing keeps the time"]),
            JSON.stringify(refusedSays));
        // A step out of home stops chrony being asked, and the reading it
        // left is kept a while rather than dropped there: dropped, the
        // plate of the row left behind was made again inside the step
        // (the keys lab, 2026-11-22). A refusal isn't kept, so a step
        // back asks afresh. Past its time by the wall clock, as after a
        // suspend, a kept reading is let go. The reader's answers go
        // through heard(), which says when the reading was heard; no
        // socket is made, so the sandbox's want of a reader can't answer
        // in its place, and Time stands in so the plate reads the reading.
        const kept = () => JSON.stringify(Timekeeping.reading) === root.keptSaid;
        const sources = theLauncher.sources;
        theLauncher.sources = sources.concat([clocks]);
        Timekeeping.trying = false;
        Timekeeping.watching += 1;
        root.answerTime();
        const keptSays = JSON.stringify(["synchronised"]);
        expect("answered, the plate's clock says how it's kept",
            JSON.stringify(clockSays()) === keptSays, JSON.stringify(clockSays()));
        const clockQualifiers = () => Array.from(now.placePlate().groups)
            .reduce((all, group) => all.concat(Array.from(group)), [])
            .filter(fact => fact.label === Words.name("on:plate:clock"))
            .map(fact => fact.qualifier);
        expect("answered, it says how far off the reading's clock was at its last update",
            JSON.stringify(clockQualifiers()) === JSON.stringify(["\u2212388 \u00b5s"]),
            JSON.stringify(clockQualifiers()));
        Timekeeping.watching -= 1;
        expect("unwatched, the reading is kept", kept(), JSON.stringify(Timekeeping.reading));
        expect("unwatched, the plate still says the kept reading",
            JSON.stringify(clockSays()) === keptSays, JSON.stringify(clockSays()));
        Timekeeping.watching += 1;
        expect("watched again within its time, the reading is still the one kept", kept(),
            JSON.stringify(Timekeeping.reading));
        expect("watched again within its time, the plate says the kept reading",
            JSON.stringify(clockSays()) === keptSays, JSON.stringify(clockSays()));
        Timekeeping.unanswered();
        Timekeeping.watching -= 1;
        Timekeeping.watching += 1;
        expect("a refusal isn't kept past a step out, so a step back doesn't say it",
            !Timekeeping.refused && clockSays().length === 0, JSON.stringify(clockSays()));
        root.answerTime();
        Timekeeping.heardAt = Date.now() - Timekeeping.keptFor;
        Timekeeping.watching -= 1;
        expect("unwatched past its time, the reading is let go",
            Timekeeping.reading === null, JSON.stringify(Timekeeping.reading));
        expect("let go, the plate's clock says nothing of how it's kept",
            clockSays().length === 0, JSON.stringify(clockSays()));
        Timekeeping.watching += 1;
        root.answerTime();
        Timekeeping.watching -= 1;
        Timekeeping.heardAt = Date.now() - Timekeeping.keptFor;
        Timekeeping.watching += 1;
        expect("watched again past its time, as after a suspend, it's let go",
            Timekeeping.reading === null, JSON.stringify(Timekeeping.reading));
        Timekeeping.watching -= 1;
        Timekeeping.trying = true;
        theLauncher.sources = sources;

        // Once it answers, the plate says how far off the clock was at its last update, from
        // the reading's clock as Time's own figures read it: the reading carries an exchange
        // only per server, so reading one at its top said nothing. It's signed, in Time's
        // decimal mark, as Time says it. The time source goes first, so Now finds it before
        // any the harness holds.
        const sourcesBeforeTime = theLauncher.sources;
        const offsetSaid = (lastOffset, point, lastSync = 1793829480000,
            synchronised = lastSync !== null) => {
            theLauncher.sources = [{ settings: { name: "time" }, clockSaid: { point: point },
                kept: { synchronised: synchronised,
                    clock: { lastOffset: lastOffset, lastSync: lastSync }, servers: [] } }]
                .concat(sourcesBeforeTime);
            const said = Array.from(now.placePlate().groups)
                .reduce((all, group) => all.concat(Array.from(group)), [])
                .filter(fact => fact.label === Words.name("on:plate:clock"))
                .map(fact => fact.qualifier);
            theLauncher.sources = sourcesBeforeTime;
            return said;
        };
        const behindSaid = offsetSaid(-0.000388, ".");
        expect("kept, the plate's clock says how far off it was at its last update",
            JSON.stringify(behindSaid) === JSON.stringify(["\u2212388 \u00b5s"]),
            JSON.stringify(behindSaid));
        const commaSaid = offsetSaid(0.0000412, ",");
        expect("and ahead, it says so in Time's decimal mark",
            JSON.stringify(commaSaid) === JSON.stringify(["+41,2 \u00b5s"]),
            JSON.stringify(commaSaid));
        // A clock never yet updated has chrony's 0 for its offset, which isn't one.
        const neverSaid = offsetSaid(0, ".", null);
        expect("never updated, it says no offset",
            JSON.stringify(neverSaid) === JSON.stringify([""]), JSON.stringify(neverSaid));
        // Its last update decides it, not the offset nor whether it's in step: one never
        // updated, with an offset and said in step, says none either.
        const unsyncedSaid = offsetSaid(-0.000388, ".", null, true);
        expect("never updated, it says no offset, whatever its offset",
            JSON.stringify(unsyncedSaid) === JSON.stringify([""]), JSON.stringify(unsyncedSaid));

        // The location says its town, and that the place keeps another zone
        // than the clock, in the colour of what wants a look, and why the
        // clock didn't follow: found only to 26 km, with nothing said of
        // the zone round it, it's wider than the clock follows.
        const location = rows[2];
        expect("the location says its town", location.side === "Kelpwater, Westmark",
            location.side);
        expect("and that the place keeps another zone",
            location.note
                === "keeps America/Toronto \u00b7 not following \u00b7 found within 26 km"
                && location.hue === "strong", `${location.note} ${location.hue}`);
        const inside = location.verbs();
        // In the design's order: its town and country, how it knows and
        // when it was located, setting it by hand, and Copy of its
        // position last; Find It Again only once a place was set by hand.
        expect("inside, its town, country, how it knows, when, setting it by hand, and Copy",
            JSON.stringify(inside.map(row => row.name))
                === JSON.stringify(["Town", "Country", "How It Knows", "Located",
                    "Set It by Hand", "Copy"]),
            JSON.stringify(inside.map(row => [row.name, row.side])));
        expect("its country is the one whereabouts named", inside[1].side === "Canada",
            inside[1].side);
        // Found, naming no daemon; its source is the plate's eyebrow
        // (VKCF3Z, 2026-11-09).
        expect("it knows it found where it is, naming no daemon",
            inside[2].side === "found, within 26 km", inside[2].side);
        // Its plate: what found it, its town, then when, how near, where
        // on a map to no more places than it knows, its country and its
        // zone last as the identifier it is (VKCF3Z, 2026-11-08 and 09).
        const plate = location.thing === true ? location.drawer() : null;
        expect("its plate says Wi-Fi found it, titled by its town",
            plate?.eyebrow === "via Wi-Fi \u00b7 location" && plate?.title === "Kelpwater",
            JSON.stringify(plate));
        expect("its plate's facts, from what moves most, the zone an identifier",
            JSON.stringify(plate.facts.map(fact => [fact.label, fact.identifies]))
                === JSON.stringify([["Located", false], ["Accuracy", false],
                    ["Coordinates", false], ["Country", false], ["Zone", true]]),
            JSON.stringify(plate.facts));
        expect("its plate names what its source can't say",
            plate.body === "Wi-Fi gives no altitude, speed or heading.", plate.body);
        expect("a position within 26 km says a tenth of a degree",
            plate.facts[2].value === "12.3\u00b0 N \u00b7 98.8\u00b0 W"
                && plate.facts[1].value === "within 26 km",
            JSON.stringify(plate.facts));
        // Where the place keeps the clock's own zone, the note says how near
        // it is and the plate leaves Accuracy to it; with no fix once
        // Location has read, it's not found yet (Y2YBTS's review of #2493).
        const clockKept = Location.clockZone;
        const found = Location.here;
        Location.clockZone = found.zone;
        const matching = now.location;
        expect("where the zones match, the note says how near",
            matching.note === "within 26 km" && matching.hue === "voice",
            `${matching.note} ${matching.hue}`);
        expect("and its plate leaves Accuracy to the note",
            JSON.stringify(matching.drawer().facts.map(fact => fact.label))
                === JSON.stringify(["Located", "Coordinates", "Country", "Zone"]),
            JSON.stringify(matching.drawer().facts));
        Location.here = null;
        expect("with no fix, not found yet", now.location.note === "not found yet",
            now.location.note);
        Location.here = found;
        Location.clockZone = clockKept;
        expect("it's found by its name too, Now being its home",
            now.things.some(row => row.key === "on:location"),
            JSON.stringify(now.things.map(row => row.key)));
        expect("nowhere, or a position that isn't one, is no location",
            Location.hereOf({ key: "here:laptop", latitude: null, longitude: null }) === null
                && Location.hereOf({ latitude: "1", longitude: 2 }) === null
                && Location.hereOf(null) === null, "it was read");
        expect("the daemon's record is here in the units the weather reads",
            Location.here?.accuracy === 26000 && Location.here?.when === 1790000000
                && Location.here?.altitude === null && Location.here?.hand === false,
            JSON.stringify(Location.here));
        expect("the clock's zone is the one its link names",
            Location.clockZone === "America/Halifax" && Location.zoneDiffers,
            Location.clockZone);

        expect("a piece borrows its place's row's drawer, and none the place doesn't list",
            now.borrowed({ place: "cameras", key: "camera:front" })?.eyebrow
                === "built in \u00b7 camera"
                && now.borrowed({ place: "cameras", key: "camera:rear" }) === null
                && now.borrowed({ place: "sound", key: "sound:mic" }) === null, "it was drawn");
        expect("and a drawer its place's row holds made",
            now.borrowed({ place: "power", key: "power:energy" })?.eyebrow
                === "held \u00b7 battery", "it wasn't drawn");
        expect("a drawer's clock rests while the launcher is closed", !now.drawing, "it ran");
        // Opened while Now waits its turn to wake, its opening work waits
        // too, and once it wakes it says it opened when the launcher did.
        // A notice told before it wakes runs that work then, so the notice
        // read holds still from the opening; shut before it wakes, it never
        // opened, whichever of Now and the launcher's queue hears the shut
        // first. Each case comes before those its breaking would also fail.
        const shutBefore = Date.now();
        now.asleep = true;
        theLauncher.open = true;
        const keptOpening = now.openingAt;
        expect("opened asleep, Now keeps when it opened and does nothing yet",
            keptOpening >= shutBefore && now.openedAt === Number.POSITIVE_INFINITY,
            JSON.stringify([keptOpening, now.openedAt]));
        // Said a minute back, so the moment kept tells from the wake's.
        now.openingAt = keptOpening - 60000;
        now.asleep = false;
        expect("and woken, it opened when the launcher did",
            now.openedAt === keptOpening - 60000 && now.openingAt === -1,
            JSON.stringify([now.openedAt, keptOpening, now.openingAt]));
        theLauncher.open = false;
        // Its opening work says each part by its own name, each around the
        // work it names and inside the whole, so a stall's list says which
        // part held it: it has opened by the end of its moment, the hour
        // places nothing, the weather is placed once, and the time and the
        // date, stale, are placed only where Now's rows are wanted. Each
        // is said with how many placings were asked by its end; "began"
        // marks what began before the moment did, as the whole must and
        // what follows the launcher's open must not once the parts have run.
        const partsFelt = wanted => {
            theLauncher.wanting = wanted;
            now.timeStale = true;
            theLauncher.placed = 0;
            theLauncher.felt = [];
            theLauncher.spansHeard = true;
            theLauncher.open = true;
            theLauncher.spansHeard = false;
            const felt = theLauncher.felt.filter(span => span.name.startsWith("on "));
            theLauncher.open = false;
            const moment = felt.find(span => span.name === "on opening's moment")?.from ?? -1;
            return JSON.stringify(felt.map(span => `${span.name} ${span.placed}`
                + (span.opened ? "" : " unopened") + (span.from <= moment ? " began" : "")));
        };
        const partsAlways = ["on opening 0 unopened began", "on opening's moment 0 began",
            "on opening's hour 0", "on opening's weather 1"];
        const intoAPlace = partsFelt(false);
        expect("opened into a place, Now's opening says each part around its work, no time placed",
            intoAPlace === JSON.stringify(partsAlways.concat(["on opening 1 began"])), intoAPlace);
        const ontoNow = partsFelt(true);
        expect("opened onto Now's rows, it says the time and the date placed too",
            ontoNow === JSON.stringify(partsAlways.concat(["on placing the time 3",
                "on opening 3 began"])), ontoNow);
        // Come to a turn after it opened, as a kept opening at home may hear
        // it's wanted, the placing is said by the same name.
        theLauncher.wanting = false;
        now.timeStale = true;
        theLauncher.felt = [];
        theLauncher.spansHeard = true;
        now.timePlacedIfStale();
        theLauncher.spansHeard = false;
        expect("the time placed as Now's rows are come to is said by that name",
            JSON.stringify(theLauncher.felt.map(span => span.name))
                === JSON.stringify(["on placing the time"]) && !now.timeStale,
            JSON.stringify([theLauncher.felt.map(span => span.name), now.timeStale]));
        theLauncher.wanting = true;
        // The looks' hour turns as the clock says a minute while the launcher
        // is shut, to the hour of the minute said, so the first opening of an
        // hour finds it turned and splits no look again inside what he feels.
        // The minute said here is this hour's first, and the time is said
        // placed this minute, so the turn asks no placing. An opening reads
        // the moment itself, so its split is held only where this hour stands
        // yet as it opens.
        const hourTold = Math.floor(Date.now() / 3600000);
        const minuteTold = hourTold * 3600000;
        now.timedMinute = now.minuteNow();
        now.looksHour = hourTold - 1;
        now.minuteTurned(minuteTold);
        const hourShut = now.looksHour;
        const splitShut = now.looksSplit;
        theLauncher.open = true;
        const splitOpened = now.looksSplit;
        const hourOpened = now.looksHour;
        expect("a minute said shut turns the looks' hour to its own, so the opening after "
            + "splits none again",
            hourShut === hourTold && (hourOpened !== hourTold || splitOpened === splitShut),
            JSON.stringify([hourTold, hourShut, hourOpened, splitOpened === splitShut]));
        // Open, a minute's turn leaves the hour, so no row moves under his
        // cursor on a minute; it turns as the launcher shuts, so an opening
        // within the minute finds it turned.
        now.looksHour = hourTold - 1;
        now.minuteTurned(minuteTold);
        const hourOpen = now.looksHour;
        theLauncher.open = false;
        expect("open, a minute's turn leaves the looks' hour, and the shut turns it",
            hourOpen === hourTold - 1 && now.looksHour >= hourTold,
            JSON.stringify([hourTold, hourOpen, now.looksHour]));
        // Drawing its first frame from what it kept, the launcher isn't open
        // yet and is shut no more: a minute's turn leaves the hour then too.
        now.looksHour = hourTold - 1;
        theLauncher.opening = true;
        now.minuteTurned(minuteTold);
        const hourKept = now.looksHour;
        theLauncher.opening = false;
        expect("a minute's turn inside a kept opening leaves the looks' hour",
            hourKept === hourTold - 1, JSON.stringify([hourTold, hourKept]));
        // The clock's timer may fire before its minute and says that minute
        // all the same: the hour is the said minute's, not the moment's.
        now.minuteTurned(minuteTold + 3600000);
        const hourEarly = now.looksHour;
        now.hourTurnedShut(Date.now());
        expect("a turn heard before its hour turns the looks' hour to the one it says",
            hourEarly === hourTold + 1 && now.looksHour >= hourTold,
            JSON.stringify([hourTold, hourEarly, now.looksHour]));
        // The day's turn is told to the looks done with as the clock turns
        // a minute shut, so an opening after one heard since midnight
        // walks none of them: each says the moment it was done with
        // (history.rs's side), 1127 of them at home. Here one says a day
        // and one a minute, each marked as said on a day before, as one
        // made yesterday is once midnight passes.
        const done = now.doneLookRows;
        const dayNow = done.saidOn;
        const dayCrossed = () => Qt.formatDate(new Date(), "yyyy-MM-dd") !== dayNow;
        const dayKey = "row:looks-history:day";
        const minuteKey = "row:looks-history:minute";
        const longAgo = "2000-01-01";
        const doneLook = (key, as, order) => ({ key, kind: "row", row: { key, order,
            place: "looks-history", kind: "look", name: key, glyph: "", hue: "muted",
            depth: 0, acts: [], side: [{ said: "opened {time}", at: minuteTold, as }],
            held: { id: key, kind: "page", doneAt: minuteTold } } });
        const saidBefore = key => {
            const made = done.rowAt(key);
            done.clocked[key] = "as it read the day before";
            done.saidOn = longAgo;
            return made;
        };
        done.link.took([doneLook(dayKey, "moment", 1024), doneLook(minuteKey, "ago", 2048)], []);
        const dayMade = saidBefore(dayKey);
        const minuteMade = saidBefore(minuteKey);
        const historyBefore = now.historyKept.rows[""]?.row;
        now.minuteTurned(minuteTold);
        const dayShut = done.saidOn;
        const dayAgain = done.made[dayKey];
        expect("shut, a minute's turn past midnight says the done looks' day again",
            dayShut !== longAgo && dayAgain !== dayMade,
            JSON.stringify([dayShut, dayAgain === dayMade]));
        expect("and makes History again in that turn, the look let go of made with it",
            !!dayAgain && now.historyKept.rows[""]?.row !== historyBefore
            && now.historyKept.rows[""].row.includes(dayAgain), JSON.stringify(historyMade()));
        expect("and leaves one saying a minute for the opening",
            done.made[minuteKey] === minuteMade, "");
        // The opening after finds the day told: it walks none saying a
        // day, and takes the one saying a minute as it did.
        done.clocked[dayKey] = "as it read the day before";
        theLauncher.open = true;
        const dayLeft = done.made[dayKey];
        const minuteAgain = done.rowAt(minuteKey);
        theLauncher.open = false;
        expect("the opening after walks none saying a day and takes the one saying a minute",
            dayLeft === dayAgain && minuteAgain !== minuteMade,
            JSON.stringify([dayLeft === dayAgain, minuteAgain === minuteMade]));
        // The day is the one it is as the turn is heard, whatever minute
        // the clock says: one said two days on walks none.
        now.minuteTurned(minuteTold + 48 * 3600000);
        now.hourTurnedShut(Date.now());
        expect("the day unturned, a minute's turn shut walks none, whatever minute it says",
            dayCrossed() || done.made[dayKey] === dayAgain, "");
        done.clocked[minuteKey] = "as it read the day before";
        done.saidOn = longAgo;
        theLauncher.opening = true;
        now.minuteTurned(minuteTold);
        const dayKept = done.saidOn;
        theLauncher.opening = false;
        expect("inside a kept opening the day is left to the rows' own turn",
            dayKept === longAgo && done.rowAt(dayKey) === dayAgain, dayKept);
        theLauncher.open = true;
        const dayOpened = done.saidOn;
        const walked = [done.rowAt(dayKey) !== dayAgain, done.rowAt(minuteKey) !== minuteAgain];
        done.saidOn = longAgo;
        now.minuteTurned(minuteTold);
        const dayOpen = done.saidOn;
        theLauncher.open = false;
        expect("which the opening is, walking every one that says a time",
            dayOpened !== longAgo && walked.every(one => one),
            JSON.stringify([dayOpened, walked]));
        expect("open, a minute's turn leaves the day", dayOpen === longAgo, dayOpen);
        done.saidOn = dayNow;
        done.link.took([{ key: dayKey, gone: true }, { key: minuteKey, gone: true }], []);
        // An opening and its shut with no notice read since hold the notices
        // as the very list they were, so nothing that reads them (their
        // join to the cells, what's held of each source) runs again for an
        // opening that changed none.
        const noticesShut = now.latelyNotices;
        theLauncher.open = true;
        const noticesOpen = now.latelyNotices;
        theLauncher.open = false;
        expect("an opening with no notice read since holds the notices as the list they were",
            now.openedAt === Number.POSITIVE_INFINITY && noticesOpen === noticesShut
                && now.latelyNotices === noticesShut,
            JSON.stringify([now.openedAt, noticesOpen === noticesShut,
                now.latelyNotices === noticesShut]));
        // A notice read while Now sleeps in an open launcher runs that
        // work then, so the read holds still from the launcher's opening,
        // not from none: Desktop still counts it unread until the launcher
        // shuts, rather than dropping it and taking it back as Now wakes.
        const historyBeforeRead = Notices.history;
        Notices.history = [{ id: 31, at: Date.now() - 1000, app: "Firefox",
            summary: "Read before Now woke", read: false }];
        now.asleep = true;
        theLauncher.open = true;
        const toldOpening = now.openingAt - 60000;
        now.openingAt = toldOpening;
        Notices.history = [Object.assign({}, Notices.history[0],
            { read: true, readHow: "read", readAt: Date.now() })];
        expect("a notice read while Now sleeps in an open launcher opens it, and stays unread",
            now.openedAt === toldOpening && now.openingAt === -1
                && now.unreadNotices.some(notice => notice.id === 31),
            JSON.stringify([now.openedAt, toldOpening, now.openingAt,
                now.unreadNotices.map(notice => notice.id)]));
        theLauncher.open = false;
        Notices.history = historyBeforeRead;
        // Now's rows read what the notices held say (Lately.js's heldSaid),
        // not their lists, which are new at every line the notices daemon
        // sends: one changed in what no row says makes none of Now's rows
        // again, though whoever reads the lists reads it as it is now, and
        // one come makes them again.
        Notices.history = [{ id: 41, at: Date.now() - 1000, app: "Firefox",
            summary: "Held while it's seen", read: false }];
        const rowsHeld = now.all;
        Notices.history = [Object.assign({}, Notices.history[0], { summary: "Said anew" })];
        expect("a notice changed in what no row of Now's says makes none of them again",
            now.all === rowsHeld && now.noticesOf("desktop")[0]?.summary === "Said anew",
            JSON.stringify([now.all === rowsHeld, now.noticesOf("desktop")]));
        Notices.history = Notices.history.concat([{ id: 42, at: Date.now(), app: "Firefox",
            summary: "Come since", read: false }]);
        expect("and one come makes them again", now.all !== rowsHeld
            && now.noticesOf("desktop").length === 2,
            JSON.stringify([now.all === rowsHeld, now.noticesOf("desktop")]));
        // That holds only while a row reads no more of a held notice than
        // heldSaid says of it: its id, when it came and who sent it. Every
        // field asked of one, held or not, is said here. It comes while the rows
        // aren't wanted, so all that reads the history itself has run
        // before they're made, and the rows made once wanted again, their
        // Desktop row stepped into and its drawer drawn, read those three
        // and no other. A row that comes to read another fails here until
        // heldSaid says that field too.
        const fieldsRead = [];
        const fields = { id: 43, at: Date.now(), app: "Firefox", entry: "", summary: "Told",
            body: "", urgency: "normal", read: false, missed: false, held: false };
        const telling = new Proxy(fields, { get: (held, field) => {
                if (typeof field === "string")
                    fieldsRead.push(field);
                return held[field];
            } });
        theLauncher.wanting = false;
        Notices.history = [telling];
        fieldsRead.length = 0;
        theLauncher.wanting = true;
        const desktopHeld = now.all.find(row => row.key === "on:waiting:desktop");
        desktopHeld?.verbs();
        desktopHeld?.drawer();
        // A step into Desktop's list, or into what's on screen, marks nothing: a notice
        // there is read by Return on it, by dd on it or where it lives, never by where he
        // rests, so neither row hands the launcher anything to do as it's stepped into
        // (Launcher.qml's enter; O3RDTN's design of 2026-12-18).
        expect("a step into Desktop's list or the notices on screen marks none seen",
            desktopHeld !== undefined && desktopHeld.stepped === undefined
                && now.onScreenRow().stepped === undefined,
            JSON.stringify([typeof desktopHeld?.stepped, typeof now.onScreenRow().stepped]));
        const readOf = [...new Set(fieldsRead)].sort();
        expect("Now's rows read of a held notice only what heldSaid says of one",
            desktopHeld !== undefined && readOf.includes("id")
            && readOf.every(field => ["app", "at", "id"].includes(field)),
            JSON.stringify([desktopHeld?.key, readOf]));
        Notices.history = historyBeforeRead;
        // The margin's Notices piece says the same while as many wait
        // from the same senders, and its drawer is the one it had: the
        // list of those waiting is new at every line too, and a drawer
        // made again of it moved every reader of the piece, Now's rows
        // among them.
        const missedOne = from => [{ id: 51, app: from ?? "Firefox", summary: "Missed",
            missed: true }];
        Notices.waiting = missedOne();
        Facts.all = [{ entry: { mark: "notices" }, piece: noticesWaiting }];
        const drawerHeld = noticesWaiting.drawer;
        const rowsWaited = now.all;
        const listedWaiting = rowsWaited.some(row => row.key === "on:notices");
        Notices.waiting = missedOne();
        expect("as many waiting at another line, the Notices piece keeps its drawer and Now"
            + " its rows", listedWaiting && typeof drawerHeld === "function"
            && noticesWaiting.drawer === drawerHeld && now.all === rowsWaited,
            JSON.stringify([listedWaiting, typeof drawerHeld,
                noticesWaiting.drawer === drawerHeld, now.all === rowsWaited]));
        // Kept, it still reads who waits as it's opened, not as it was made.
        Notices.waiting = missedOne("Signal");
        const drawnOf = noticesWaiting.drawer === drawerHeld ? drawerHeld().facts : null;
        expect("and the drawer kept, opened, lists who waits now",
            JSON.stringify(drawnOf) === JSON.stringify([{ label: "Signal", value: "1" }]),
            JSON.stringify(drawnOf));
        // Show Them is a key of his named for what it does, so it ends what waits
        // itself, where the step into Desktop's list it leads to ends nothing: its
        // foot says so before he presses, "show, seen", it asks the notices once
        // to count those waiting as shown, and it reads none of them (VV0WMB's
        // ruling of 2026-12-18). Pressed with none waiting it still shows the list.
        Notices.waiting = missedOne().concat(missedOne("Signal"));
        const showThem = now.all.find(row => row.key === "on:notices");
        const [shownBefore, markedBefore] = [Notices.shows, Notices.marked];
        theLauncher.intoAsked = "";
        showThem?.run();
        root.same("Show Them says on the foot that it ends what waits, shows the list and ends "
            + "them once, reading none",
            [showThem?.verbSaid, theLauncher.intoAsked, Notices.shows - shownBefore,
                Notices.marked - markedBefore], ["show, seen", "notices", 1, 0]);
        Notices.waiting = [];
        expect("and none waiting, it has none", noticesWaiting.drawer === null,
            typeof noticesWaiting.drawer);
        Facts.all = [];
        now.asleep = true;
        theLauncher.open = true;
        theLauncher.open = false;
        now.asleep = false;
        expect("shut before Now woke, it never opened",
            now.openedAt === Number.POSITIVE_INFINITY && now.openingAt === -1,
            JSON.stringify([now.openedAt, now.openingAt]));
        // The launcher's queue wakes its sleepers as it shuts, which may come
        // before Now hears the shut, while it still keeps when it opened.
        now.asleep = true;
        theLauncher.open = true;
        theLauncher.open = false;
        now.openingAt = Date.now();
        now.asleep = false;
        expect("woken as the launcher shuts, before Now hears it, it never opened",
            now.openedAt === Number.POSITIVE_INFINITY,
            JSON.stringify([now.openedAt, now.openingAt]));
        now.openingAt = -1;
        theLauncher.open = true;
        now.openedAt = keptOpening;
        expect("and turns while it's open", now.drawing, "it rested");
        expect("opening reads the weather, before the meeting",
            JSON.stringify(names())
                === JSON.stringify(["Time", "Date", "Location", "Weather", "Standup"]),
            JSON.stringify(names()));
        rows = moment();
        expect("the weather says the sky", rows[3].side === "7\u00b0 \u00b7 cloudy", rows[3].side);
        expect("the weather is the launcher's own row for it",
            rows[3].fromLauncher === true && rows[3].is === "answer:weather",
            JSON.stringify(rows[3]));
        const meeting = rows[4];
        expect("the meeting's Return is its own", meeting.verb === "join" && meeting.later === true,
            JSON.stringify(meeting));
        meeting.run();
        expect("Return joins it", calendar.joined, "not joined");

        weather.asking = true;
        weather.answered();
        expect("asking again keeps what it knew", moment()[3].side === "7\u00b0 \u00b7 cloudy",
            moment()[3].side);
        weather.asking = false;
        weather.sky = "9\u00b0 \u00b7 rain";
        weather.answered();
        expect("a forecast heard says the new sky", moment()[3].side === "9\u00b0 \u00b7 rain",
            moment()[3].side);
        expect("the weather's row holds its own parts",
            moment()[3].verbs().map(each => each.name).join() === "Conditions",
            JSON.stringify(moment()[3]));

        calendar.next = null;
        expect("without a meeting, no meeting row",
            JSON.stringify(names()) === JSON.stringify(["Time", "Date", "Location", "Weather"]),
            JSON.stringify(names()));

        // For You's row and the margin's tray say one count, a critical
        // notice unread among it, which home's row names (Y2YBTS,
        // 2026-11-09); its card up, it's the card's to say.
        Notices.history = [{ id: 7, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: false }];
        expect("a critical notice unread is one For You holds to do, as its count says",
            now.waiting.side === "1 to do" && ForYouHolds.count === 1,
            JSON.stringify([now.waiting.side, ForYouHolds.count]));
        expect("and home's row names it", now.homeSays() === "Battery at 5%", now.homeSays());
        // What's pressing leads For You, so Return, Return reaches it: a
        // critical notice comes before a look waiting, never under it
        // (42P0R4, 2026-11-20; Y2YBTS's ruling).
        const beforeLook = now.lookTexts;
        now.lookTexts = { "p.json": JSON.stringify({ v: 1, id: "p", kind: "page",
            at: root.lookedAt, target: "https://example.com", title: "Read P",
            why: "Because.", state: "waiting", session: "" }) };
        const pressing = laid();
        expect("a critical notice unread leads For You, ahead of a look waiting",
            pressing[0]?.forYou?.source === "desktop" && pressing.findIndex(row => row.key
                === "on:waitingOnYou:kind:look") > 0,
            JSON.stringify(pressing.map(row => [row.key, row.forYou?.source ?? ""])));
        const filtered = now.filterable();
        expect("and leads what :filter narrows, as the list does",
            filtered[0]?.forYou?.source === "desktop",
            JSON.stringify(filtered.map(row => [row.key, row.forYou?.source ?? ""])));
        // And lists what the list does in its order, past the first, as
        // the list stands with no heading, which :filter draws none of: two
        // sessions asking are gathered in Agents, so no cell stands
        // among what needs Joel now, and the asks stand where the heaviest
        // weighs (ForYou.js's agentAt): after a to-do overdue he can do now
        // (70), before one that only waits (10), each ask weighing 50 as it
        // blocks its session. Each kind's row stands for those it holds (our
        // council on #5916, F7, 2026-11-20), Agents' cell headings
        // aside, which say whose its rows are and are none of them.
        const standsFor = row => String(row.key).startsWith("on:waitingOnYou:kind:")
            ? Array.from(row.targets()).filter(one => one.heading !== true).map(one => one.key)
            : [row.key];
        const standsForRows = row => String(row.key).startsWith("on:waitingOnYou:kind:")
            ? Array.from(row.targets()).filter(one => one.heading !== true) : [row];
        const askingOf = (address, said) => ({ address, title: `Session ${address}`, presence: {
            session: `s-${address}`, addresses: [], wants: { kind: "question", said } } });
        const signHeld = { title: "Sign in to the bank", minutes: 2 };
        const payHeld = { title: "Pay the bill", minutes: 2, ready: true,
            deadline: new Date(Date.now() - 3600000).toISOString() };
        let drawn = [];
        let narrowed = [];
        try {
            Sessions.wanting = [askingOf("WANTF", "Which?"), askingOf("WANTG", "Where?")];
            WaitingOnYou.now = [signHeld, payHeld];
            WaitingOnYou.foremost = payHeld;
            drawn = Array.from(laid());
            narrowed = Array.from(now.filterable()).map(row => row.key);
        } finally {
            Sessions.wanting = [];
            WaitingOnYou.now = [];
            WaitingOnYou.foremost = null;
        }
        const wholeList = drawn.reduce((keys, row) => keys.concat(standsFor(row)), []);
        const seeded = ["on:waiting:desktop", "on:waiting:want:WANTF", "on:waiting:want:WANTG",
            "on:waiting:item:Sign in to the bank", "on:waiting:item:Pay the bill", "on:look:p"];
        // Each its own, so a failure says which held: the state the order
        // is judged in, what :filter holds, then the order itself.
        const placeOf = key => wholeList.indexOf(key);
        expect("the list it's judged by draws no heading, the asks gathered between the to-dos",
            !drawn.some(row => row.heading) && drawn.some(row => row.key
                === "on:waitingOnYou:kind:agent") && placeOf("on:waiting:item:Pay the bill")
                < placeOf("on:waiting:want:WANTF") && placeOf("on:waiting:want:WANTG")
                < placeOf("on:waiting:item:Sign in to the bank"),
            JSON.stringify(drawn.map(row => [row.key, row.heading === true])));
        expect(":filter holds each row the state makes",
            JSON.stringify([...narrowed].sort()) === JSON.stringify([...seeded].sort()),
            JSON.stringify(narrowed));
        expect("and lists the rest of For You in the list's order",
            JSON.stringify(wholeList) === JSON.stringify(narrowed),
            JSON.stringify([wholeList, narrowed]));
        now.lookTexts = beforeLook;
        // Ahead of a session's question too, in For You and home alike.
        Sessions.wanting = [{ address: "WANTC", title: "Session C", presence: {
            session: "s-c", addresses: [], wants: { kind: "question", said: "Which?" } } }];
        const askFirst = laid().map(row => row.forYou?.source ?? row.key);
        const homeAsked = now.homeSays();
        Sessions.wanting = [];
        expect("a critical notice leads For You and home's row before a session's question",
            askFirst[0] === "desktop" && homeAsked.startsWith("Battery at 5%")
                && homeAsked.includes("1 more"),
            JSON.stringify([askFirst, homeAsked]));
        // What a session asks is said on its row as the agents daemon serves it, never as
        // its presence writes it: Deal With It names the ask by the line the daemon
        // serves, and one it serves no line of, a secret's payload it holds back under
        // another kind here, by its session's name. Ended blocked, so its row holds Deal
        // With It, which one that asks a yes with no answers doesn't.
        const heldLine = "{\"kind\":\"secret-ask\",\"item\":\"op://v/i/f\"}";
        const dealtAs = served => {
            agents.asked = served;
            Sessions.wanting = [{ address: "WANTH", title: "Session H", presence: {
                session: "s-h", addresses: [], wants: { kind: "blocked", said: heldLine } } }];
            const row = laid().reduce((all, one) => all.concat(
                standsForRows(one)), []).find(one => one.key === "on:waiting:want:WANTH");
            const before = Sessions.steered;
            row?.verbs()[0].run();
            const filled = Sessions.steered.slice(before.length)
                .map(one => String(one.fields.text));
            Sessions.steered = before;
            Sessions.wanting = [];
            agents.asked = {};
            return filled.map(text => ["May I push main?", "Session H", "op://"]
                .map(part => text.includes(part)));
        };
        root.same("a session's ask is named by the line the daemon serves, or by its session "
            + "where it serves none, and not by its presence's own line",
            [dealtAs({ WANTH: "May I push main?" }), dealtAs({})],
            [[[true, false, false]], [[false, true, false]]]);
        // Home's row names For You's first, so it names the notice before a
        // thing to do too, its minutes not said beside the notice's name.
        const toSign = { title: "Sign in to the bank", minutes: 2 };
        WaitingOnYou.now = [toSign];
        WaitingOnYou.foremost = toSign;
        const signFirst = laid().map(row => row.forYou?.source ?? row.key);
        const homeFirst = now.homeSays();
        WaitingOnYou.now = [];
        WaitingOnYou.foremost = null;
        expect("a critical notice leads For You and home's row before a thing to do",
            signFirst[0] === "desktop" && homeFirst.startsWith("Battery at 5%")
                && !homeFirst.includes("Sign in") && !homeFirst.includes("2 min")
                && homeFirst.includes("1 more"),
            JSON.stringify([signFirst, homeFirst]));
        // One saying nothing still leads both, home naming the row it
        // leads For You with, never the session or to-do under it.
        Notices.history = [Object.assign({}, Notices.history[0], { summary: "" })];
        WaitingOnYou.now = [toSign];
        WaitingOnYou.foremost = toSign;
        const blankRows = laid();
        const homeBlank = now.homeSays();
        WaitingOnYou.now = [];
        WaitingOnYou.foremost = null;
        expect("a critical notice saying nothing leads home by its row's name",
            blankRows[0]?.forYou?.source === "desktop" && homeBlank !== ""
                && homeBlank.startsWith(blankRows[0].name) && !homeBlank.includes("Sign in"),
            JSON.stringify([blankRows[0]?.name ?? null, homeBlank]));
        Notices.history = [Object.assign({}, Notices.history[0], { summary: "Battery at 5%" })];
        // Read while the launcher is open, its row stays leading For You
        // while it holds another to read, so home names the row, and a
        // session's question is still one more. With none left, the row goes.
        const openedBefore = now.openedAt;
        now.openedAt = Date.now() - 1000;
        Sessions.wanting = [{ address: "WANTR", title: "Session R", presence: {
            session: "s-r", addresses: [], wants: { kind: "question", said: "Which?" } } }];
        Notices.history = [Notices.history[0], { id: 12, at: Date.now(), app: "power",
            summary: "Charging", urgency: "normal", read: false }];
        Notices.history = [Object.assign({}, Notices.history[0], { read: true }),
            Notices.history[1]];
        const readRows = laid();
        const homeRead = now.homeSays();
        Notices.history = [Object.assign({}, Notices.history[0], { read: false })];
        Sessions.wanting = [];
        now.openedAt = openedBefore;
        expect("its notice read while open, home names the row and counts the question",
            readRows[0]?.forYou?.source === "desktop" && homeRead.startsWith(readRows[0].name)
                && homeRead.includes("1 more") && !homeRead.includes("Battery"),
            JSON.stringify([readRows[0]?.name ?? null, homeRead]));
        // With Slack's critical too, home names the notice of whichever row leads.
        Notices.history = [Notices.history[0], { id: 11, at: Date.now(), app: "Slack",
            summary: "Pager", urgency: "critical", read: false }];
        const twoRows = laid();
        const homeTwo = now.homeSays();
        const twoLead = twoRows[0]?.forYou?.source;
        Notices.history = [Notices.history[0]];
        expect("of two sources' critical notices, home names the leading row's",
            (twoLead === "slack" || twoLead === "desktop")
                && homeTwo.startsWith(twoLead === "slack" ? "Pager" : "Battery at 5%"),
            JSON.stringify([twoLead ?? null, homeTwo]));
        Notices.live = { "7": {} };
        expect("its card up, neither counts it",
            now.waitsNow === 0 && ForYouHolds.count === 0 && now.homeSays() === "",
            JSON.stringify([now.waitsNow, ForYouHolds.count, now.homeSays()]));
        Notices.live = {};
        // One a session raised, naming its cell, stands among what needs
        // Joel now under that session (What Needs Me, 42P0R4, 2026-11-19),
        // and is still counted once. It's pi's, as away mode signs it, which
        // Desktop leaves to the session's want; this one wants nothing.
        const raising = { address: "KELP01", title: "Session K",
            presence: { session: "s-k", addresses: ["KELP01", "9F3A2B1C"] } };
        Sessions.running = [raising];
        Notices.history = [{ id: 8, at: Date.now(), app: "pi", summary: "Session K is done",
            urgency: "critical", read: false, cell: "mycelium:cell/9F3A2B1C@heron#notice:8" }];
        const noticed = () => now.forYouBands.now.filter(one => one.kind === "notice");
        const joined = noticed();
        expect("a session's notice stands under it among what needs Joel, counted once",
            now.waiting.side === "1 to do" && ForYouHolds.count === 1 && joined.length === 1
                && now.behind()(joined[0]) === raising,
            JSON.stringify([now.waiting.side, ForYouHolds.count, joined.length,
                joined.map(now.behind()).map(one => one?.address ?? null)]));
        // Said anew as it was, as each notice is when another comes or one
        // is read, For You bands nothing again.
        const bandsJoined = now.forYouBands;
        Notices.history = [Object.assign({}, Notices.history[0]), { id: 9, at: Date.now(),
            app: "Slack", summary: "A message", urgency: "normal", read: false }];
        expect("its notice said anew, another beside it, bands nothing again",
            now.forYouBands === bandsJoined, String(noticed().length));
        // One not critical, as away mode's are, stands there too, and is
        // counted there and in the tray alike, once, as every row among
        // what needs Joel now is (Holding.js's joined).
        const raised = Object.assign({}, Notices.history[0], { urgency: "normal" });
        Notices.history = [raised];
        expect("a notice not critical stands under its session, counted once by both",
            noticed().length === 1 && ForYouHolds.count === 1 && now.waiting.side === "1 to do",
            JSON.stringify([noticed().length, ForYouHolds.count, now.waiting.side]));
        // Beside another program's critical notice, each counts once, and
        // home's row says the one it doesn't name as one more.
        Notices.history = [raised, { id: 7, at: Date.now(), app: "power",
            summary: "Battery at 5%", urgency: "critical", read: false }];
        expect("beside another's critical notice, each counts once",
            ForYouHolds.count === 2 && now.waiting.side === "2 to do"
                && now.homeSays().endsWith("1 more"),
            JSON.stringify([ForYouHolds.count, now.waiting.side, now.homeSays()]));
        // Read while For You is open, it stays where it stood, so no row
        // moves under the cursor, and the list is the one it was.
        Notices.history = [raised];
        const bandsRaised = now.forYouBands;
        Notices.history = [Object.assign({}, raised, { read: true, readHow: "read",
            readAt: Date.now() })];
        expect("read while For You is open, it stays where it stood",
            noticed().length === 1 && now.forYouBands === bandsRaised, String(noticed().length));
        // A low one, as away mode's saying a session rests, asks nothing.
        Notices.history = [Object.assign({}, raised, { urgency: "low" })];
        expect("a low notice stands nowhere and counts nothing",
            noticed().length === 0 && ForYouHolds.count === 0,
            JSON.stringify([noticed().length, ForYouHolds.count]));
        Notices.history = [raised];
        // Once it asks Joel something, its want's row says it, so it leaves,
        // and the want is what's counted, once.
        Sessions.wanting = [Object.assign({}, raising, { presence: Object.assign({},
            raising.presence, { wants: { kind: "question", said: "Which?" } }) })];
        expect("a notice of a session wanting Joel is its want's to say",
            noticed().length === 0 && ForYouHolds.count === 1 && now.waiting.side === "1 to do",
            JSON.stringify([noticed().length, ForYouHolds.count, now.waiting.side]));
        // A critical one too: Desktop lists none of pi's, so it counts as
        // nothing apart from the want.
        Notices.history = [Object.assign({}, raised, { urgency: "critical" })];
        expect("a critical notice of a session wanting Joel is its want's to say too",
            noticed().length === 0 && ForYouHolds.count === 1 && now.waiting.side === "1 to do",
            JSON.stringify([noticed().length, ForYouHolds.count, now.waiting.side]));
        Sessions.wanting = [];
        // Two notices under one session, gathered by cell, read its
        // addresses once: each searched every session anew before, and the
        // headings are gathered again whenever a session moves.
        let addressReads = 0;
        Sessions.running = [{ address: "KELP01", title: "Session K", get presence() {
                addressReads += 1;
                return raising.presence;
            } }];
        Notices.history = [raised, Object.assign({}, raised, { id: 10 })];
        const twoUnder = now.forYouBands.all;
        addressReads = 0;
        const underK = now.cellsOf(twoUnder).find(group => group.cell?.address === "KELP01");
        expect("two notices under a session, gathered by cell, read its addresses once",
            underK?.items.length === 2 && addressReads === 1,
            JSON.stringify([underK?.items.length ?? null, addressReads]));
        // A session come since that answers to the notices' cell ahead of
        // the one they stood under is whose they are at the next gathering,
        // and the headings are heard again for it: nothing of a gathering is
        // kept, and the sessions are read where what gathers is bound
        // (Y2YBTS, 2026-12-05).
        const toldUnderK = now.cellsTold;
        const ahead = { address: "REED02", title: "Session R",
            presence: { session: "s-r", addresses: ["REED02", "9F3A2B1C"] } };
        Sessions.running = [ahead].concat(Sessions.running);
        const underR = now.cellsOf(now.forYouBands.all).find(group => group.cell === ahead);
        expect("a session come since, answering first, is whose the notices are gathered under",
            underR?.items.length === 2 && toldUnderK.includes("Session K")
                && now.cellsTold.includes("Session R") && !now.cellsTold.includes("Session K"),
            JSON.stringify([underR?.items.length ?? null, toldUnderK, now.cellsTold]));
        // A parked session's notices stand under it as a running one's do:
        // what joins them reads both, and so must what gathers them.
        Sessions.running = [];
        Sessions.parked = [ahead];
        const underParked = now.cellsOf(now.forYouBands.all).find(group => group.cell === ahead);
        expect("a parked session's notices are gathered under it",
            underParked?.items.length === 2 && now.cellsTold.includes("Session R"),
            JSON.stringify([underParked?.items.length ?? null, now.cellsTold]));
        // Who reads the notices' history says what each took where it's set
        // inside its daemon's telling while an opening listens (Hearing.js's
        // telling), the join with what it joined over, so a stall keeping a
        // line from notices names who. On a clock that counts its reads, so
        // no time is judged, and none reads it where no opening listens.
        const clockRead = { times: 0 };
        const counting = () => {
            clockRead.times += 1;
            return clockRead.times;
        };
        const toldTo = Hearing.telling("notices", counting, () => {
            Notices.history = [raised];
        });
        const unheard = [clockRead.times, toldTo > 0];
        // What a reader works over says when it was read, on that clock:
        // the session's addresses and a notice's program for the join, the
        // notice's urgency for the holding, so each of those spans is held
        // to have its reader's work inside it and not only to be named. A
        // span begun after its work, or ended before it, would say the
        // join took nothing and leave its time in the line's remainder.
        // The banding and the saying they moved read nothing of a notice
        // themselves: the banding reads the items it last banded, and
        // the saying tells the launcher Now changed, so the first is held
        // by when those were read and the second by when the launcher
        // was told. It's banded as at a moment past any the day's clock
        // gives, so the banding reads what it kept whichever minute this
        // runs in, and no time is judged.
        const workAt = { addresses: [], app: [], urgency: [], banded: [], moved: [] };
        const liftedWas = now.liftedAt;
        const movedHeard = () => workAt.moved.push(clockRead.times);
        Sessions.parked = [{ address: "REED02", title: "Session R", get presence() {
                workAt.addresses.push(clockRead.times);
                return ahead.presence;
            } }];
        const mailed = Object.assign({}, raised, { id: 12 });
        for (const [field, value] of [["app", "mail"], ["urgency", raised.urgency]]) {
            Object.defineProperty(mailed, field, { enumerable: true, get: () => {
                    workAt[field].push(clockRead.times);
                    return value;
                } });
        }
        now.liftedAt = Date.now() + 366 * 86400000;
        Object.defineProperty(now.bandsKept, "items", { configurable: true, get: () => {
                workAt.banded.push(clockRead.times);
                return null;
            }, set: () => undefined });
        now.changed.connect(movedHeard);
        Hearing.listen(true);
        Hearing.telling("notices", counting, () => {
            Notices.history = [raised, Object.assign({}, raised, { id: 11 }), mailed];
        });
        const readerSpans = Hearing.listen(false);
        now.changed.disconnect(movedHeard);
        Object.defineProperty(now.bandsKept, "items", { configurable: true, enumerable: true,
            writable: true, value: null });
        now.liftedAt = liftedWas;
        const spanNames = readerSpans.map(span => span.name);
        const whoRead = spanNames.filter((name, at) => spanNames.indexOf(name) === at).sort();
        const workedIn = (span, at) => at.some(when => span.from <= when && when < span.to);
        // Each span named so, and whether every one of them holds all of
        // the work given. The holding runs again as what the join gave it
        // moves, and Now's rows as each thing they read does, so those
        // may be said more than once; the three counted aren't.
        const spansOf = named => readerSpans.filter(span => span.name.startsWith(named));
        const hold = (named, work) => spansOf(named).every(
            span => work.every(at => workedIn(span, at)));
        const once = ["joining ", "Now's banding ", "Now's saying "].map(
            named => spansOf(named).length);
        expect("Now's readers of the notices' history say what each took of a line, their work"
            + " inside what they say, and read no clock unless an opening listens",
            JSON.stringify(unheard) === "[0,true]" && JSON.stringify(whoRead) === JSON.stringify([
                "For You's holding after a line from notices",
                "Now's banding after a line from notices",
                "Now's critical held after a line from notices",
                "Now's held after a line from notices",
                "Now's rows after a line from notices",
                "Now's saying they moved after a line from notices",
                "joining 2 unread of pi's among 3 kept to 1 held after a line from notices"])
                && JSON.stringify(once) === "[1,1,1]"
                && hold("joining ", [workAt.addresses, workAt.app])
                && hold("For You's ", [workAt.urgency])
                && hold("Now's critical held ", [workAt.urgency])
                && hold("Now's held ", [workAt.app])
                && spansOf("Now's rows ").some(span => workedIn(span, workAt.app))
                && hold("Now's banding ", [workAt.banded])
                && hold("Now's saying ", [workAt.moved]),
            JSON.stringify([unheard, readerSpans, workAt]));
        Sessions.parked = [];
        Sessions.running = [];
        Notices.history = [];

        // For You is asked what it holds as it's stepped into and again as
        // anything in Now changes while it's held, and each look it lists is
        // kept while its file reads the same: made anew each time, 105 of
        // them made 2,535 rows in one opening on Joel's shell (2026-11-09).
        // The first takes a choice of his, so it's one its session can wait on (Now.qml's
        // lookThing): one taking nothing blocks none, whoever of its session wants him.
        const lookAt = (id, title, session, choices) => JSON.stringify({ v: 1, id: id,
            kind: "page", at: root.lookedAt, target: "https://example.com", title: title,
            why: "Because.", state: "waiting", session: session ?? "", choices: choices ?? [] });
        now.lookTexts = { "a.json": lookAt("a", "Read A", "s-a", [{ value: "Keep" }]),
            "b.json": lookAt("b", "Read B"), "c.json": lookAt("c", "Read C") };
        const looked = () => laid().find(row => row.key
            === "on:waitingOnYou:kind:look")?.verbs() ?? [];
        const first = looked();
        expect("For You lists the looks to look at",
            JSON.stringify(first.map(row => row.name))
                === JSON.stringify(["Read A", "Read B", "Read C"]),
            JSON.stringify(first.map(row => row.name)));
        const madeBefore = now.tally.rows;
        const again = looked();
        expect("asked again, it makes none of its looks again",
            again.every((row, at) => row === first[at]),
            JSON.stringify(again.map((row, at) => row === first[at])));
        const madeAgain = now.tally.rows - madeBefore;
        // Banding For You is as many milliseconds as it holds items, and
        // its count, its rows and its filter each banded it afresh.
        const bandedBefore = now.bandsKept.times;
        looked();
        now.filterable();
        expect("asked again with nothing changed, For You bands nothing again",
            now.bandsKept.times === bandedBefore, now.bandsKept.times - bandedBefore);
        // The stream tells every look again as the daemon restarts.
        const looksBefore = now.looks;
        now.looksTold(records(now.lookTexts));
        expect("the looks told again as they stand change nothing", now.looks === looksBefore,
            JSON.stringify(Object.keys(now.lookTexts)));
        now.lookTexts = Object.assign({}, now.lookTexts, { "b.json": lookAt("b", "Read B Now") });
        const changed = looked();
        expect("a look whose file changed is made again, and only it",
            changed[0] === first[0] && changed[1] !== first[1] && changed[1].name
                === "Read B Now" && changed[2] === first[2],
            JSON.stringify(changed.map((row, at) => [row.name, row === first[at]])));
        expect("asking again made nothing, and then only it and To Look At's row holding it",
            madeAgain === 0 && now.tally.rows - madeBefore - madeAgain === 2,
            JSON.stringify([madeAgain, now.tally.rows - madeBefore - madeAgain]));
        // A link to a look walks the rows For You makes down to its own
        // (Launcher.qml's showLook): through Might Interest You and its To
        // Look At while it waits there, through History once it's done
        // with, and nowhere for a look For You doesn't hold.
        const linkedThrough = laid().find(row => row.key
            === "on:waitingOnYou:kind:look");
        const linkedWaiting = now.lookPlace("b");
        expect("a link to a look waiting walks through To Look At to its row",
            linkedThrough !== undefined && JSON.stringify(linkedWaiting) === JSON.stringify({
                trail: ["collection:on", now.waiting.key, "on:waitingOnYou:menu:interest",
                    linkedThrough.key],
                spot: "on:look:b" })
                && linkedThrough.verbs().some(row => row.key === linkedWaiting.spot),
            JSON.stringify([linkedWaiting, linkedThrough?.key]));
        expect("a link to a look For You doesn't hold walks nowhere",
            now.lookPlace("z") === null, JSON.stringify(now.lookPlace("z")));
        // A link followed before the stream told the looks, as just after the
        // shell starts, keeps its look until they're told and then hands it to
        // the launcher to judge, never saying it unheld before it's known; one
        // after they're told keeps none, since lookPlace judged it then. It's
        // driven through the stream's own answered, as the shell drives it,
        // so Now's looksAnswered stays bound to it for every later case, and
        // judged by looksHeard, as a revision of the looks judges it, never
        // by a call the shell doesn't make (#6583's stack round, 64 and 75).
        // The stand-in stream holds no looks, so the looks this file gave
        // Now are kept and given back after.
        const stream = now.lookStream;
        const answeredBefore = stream.answered;
        const textsBefore = now.lookTexts;
        stream.answered = false;
        theLauncher.looksHeard = [];
        now.awaitLook("z");
        now.looksHeard();
        const keptUnheard = [now.lookWaiting, theLauncher.looksHeard.length];
        stream.answered = true;
        now.looksHeard();
        now.lookTexts = textsBefore;
        expect("a link before the looks are told waits on them, and is judged once they are",
            JSON.stringify([keptUnheard, now.lookWaiting, theLauncher.looksHeard])
                === JSON.stringify([["z", 0], "", ["z"]]),
            JSON.stringify([keptUnheard, now.lookWaiting, theLauncher.looksHeard]));
        now.awaitLook("y");
        expect("a link once the looks are told waits on nothing",
            now.lookWaiting === "", now.lookWaiting);
        stream.answered = answeredBefore;
        const linkedTexts = now.lookTexts;
        now.lookTexts = Object.assign({}, linkedTexts, { "h.json": JSON.stringify({ v: 1,
            id: "h", kind: "page", at: root.lookedAt, target: "https://example.com",
            title: "Read H", why: "Because.", state: "resolved",
            resolved: root.lookedAt }) });
        const linkedDone = now.lookPlace("h");
        const linkedHistory = laid().find(row => row.key
            === "on:waiting:history");
        expect("a link to a look done with walks through History to its row",
            linkedHistory !== undefined && JSON.stringify(linkedDone) === JSON.stringify({
                trail: ["collection:on", now.waiting.key, linkedHistory.key],
                spot: "on:look:h" })
                && linkedHistory.verbs().some(row => row.key === linkedDone.spot),
            JSON.stringify([linkedDone, linkedHistory?.verbs().map(row => row.key)]));
        // A look's own file naming a text is no room's copy: Open opens its path,
        // so its drawer never says a copy opens (#9430's round). Only a want gives
        // a look its copy (LookWants.js's opensCopy), and a file is read with none.
        now.lookTexts = Object.assign({}, linkedTexts, { "f.json": JSON.stringify({ v: 1,
            id: "f", kind: "file", at: root.lookedAt, target: "/home/room/notes.md",
            title: "Read F", why: "Because.", state: "waiting", asks: false, text: "x",
            cut: true }) });
        const filed = now.looks.reading.find(one => one.id === "f");
        const filedSaid = (filed === undefined ? [] : now.lookDrawer(filed).facts)
            .map(each => each.value);
        const copies = ["opensCopy", "opensStart"].map(id => now.waitingSaid(id, {}));
        expect("the drawer of a look's own file naming a text promises no copy",
            filed?.text === "x" && copies.every(said => !filedSaid.includes(said)),
            JSON.stringify([filed?.text, filedSaid, copies]));
        now.lookTexts = linkedTexts;
        // A copy that couldn't be written is said where he reads it at once: the
        // launcher asked to stay, for a Return that ran it open, and to open, for
        // an Open run once it had gone. Left for his next opening alone, the press
        // showed nothing and said nothing (#9430's round).
        const unwritten = now.waitingSaid("copyUnwritten", {});
        const stood = [theLauncher.toldShut, theLauncher.hereTold, theLauncher.walkTold,
            theLauncher.open];
        theLauncher.toldShut = [];
        theLauncher.hereTold = 0;
        theLauncher.stayAsked = 0;
        theLauncher.walkTold = [];
        theLauncher.heard = [];
        theLauncher.open = true;
        now.copyUnwritten({ id: "u" });
        const pressedSaid = JSON.stringify([theLauncher.toldShut, theLauncher.stayAsked,
            theLauncher.hereTold, theLauncher.walkTold, theLauncher.heard]);
        expect("a copy that couldn't be written keeps a launcher still up to say so",
            pressedSaid === JSON.stringify([[[[[unwritten, ""]], true, "u"]], 1, 0, [],
                ["stayed"]]), pressedSaid);
        theLauncher.open = false;
        now.copyUnwritten({ id: "u" });
        const lateSaid = JSON.stringify([theLauncher.stayAsked, theLauncher.hereTold,
            theLauncher.heard]);
        expect("and opens one that had shut", lateSaid === JSON.stringify([1, 1,
            ["stayed", "opened"]]), lateSaid);
        // Asked from outside, the walk is told why and nothing stays or opens, as no
        // press of his asked: told nothing, it answered done for a look unopened.
        // Nothing is told for his foot, up or not: a walk's word is its walk's.
        const toldPressed = theLauncher.toldShut.length;
        theLauncher.walking = true;
        theLauncher.open = true;
        now.copyUnwritten({ id: "u" });
        theLauncher.open = false;
        theLauncher.walking = false;
        const walkedSaid = JSON.stringify([theLauncher.stayAsked, theLauncher.hereTold,
            theLauncher.walkTold, theLauncher.heard.slice(2),
            theLauncher.toldShut.length - toldPressed]);
        expect("asked by a walk over a launcher up, the walk alone is told why and no "
            + "launcher stays or opens",
            walkedSaid === JSON.stringify([1, 1, [unwritten], ["walk"], 0]), walkedSaid);
        // His own late Open over a launcher a link opened waits for an opening
        // of his own, that foot left as it stands.
        theLauncher.open = true;
        theLauncher.linkedUp = true;
        theLauncher.toldHis = [];
        now.copyUnwritten({ id: "u" });
        theLauncher.open = false;
        theLauncher.linkedUp = false;
        const linkedSaid = JSON.stringify([theLauncher.stayAsked, theLauncher.hereTold,
            theLauncher.heard.slice(3), theLauncher.toldShut.length - toldPressed,
            theLauncher.toldHis]);
        expect("over a launcher a link opened, his late Open's word waits for his own opening",
            linkedSaid === JSON.stringify([1, 1, ["waits"], 0, ["u"]]), linkedSaid);
        theLauncher.toldHis = [];
        theLauncher.toldShut = stood[0];
        theLauncher.hereTold = stood[1];
        theLauncher.walkTold = stood[2];
        theLauncher.open = stood[3];
        theLauncher.heard = [];
        // A room's look that names its whole file under its quest's folder here has that
        // copied out and opened, a long file whole and a picture at all, where its want
        // carried only the file's start or nothing (LookCopies.js; four pictures a room
        // made were carried home by hand, WCJQSG, 2026-12-11). The copier is stood in:
        // its own doors are modules/looks/look-whole-doors.sh's.
        const wholeAsks = [];
        const copierStood = now.copiesWhole;
        now.copiesWhole = (command, then) => wholeAsks.push({ command, then });
        const wholeQuest = "QEST-20261109-XY9H5C";
        const wholeSum = "ab".repeat(32);
        const wholeWant = (address, look) => ({ address, title: "Room W", presence: {
            quest: wholeQuest, wants: { kind: "approval", since: "2026-11-08T15:00:00.000Z",
                said: `Look: ${look.title}`, asked: "It is long.",
                ask: { look, choices: [{ value: "seen", label: "Seen" }] } } } });
        const wholeNamed = path => ({ quest: wholeQuest, path, sha256: wholeSum });
        const answersStood = now.lookAnswers;
        const wholeStood = [agents.answered, theLauncher.hereTold, theLauncher.stayAsked];
        // What an Open of `look` did once its copy ended as `code`: what the copier was
        // asked, what was opened, whom was answered, what his foot was told and what a
        // walk was, and what its session was told as the machine's own line. One `walked`
        // is asked from outside, and that walk is over by the time its copy ends, as a
        // copy outlasts the act that began it. Each begins with no session told of a
        // file that opened nothing.
        const walkStood = theLauncher.walkTold;
        const wholeOpened = (look, code, walked) => {
            now.lookAnswers = {};
            now.wholeTold = {};
            theLauncher.toldShut = [];
            theLauncher.walkTold = walked === true ? [] : null;
            const [asked, opened, answered] = [wholeAsks.length, Niri.spawned.length,
                agents.answered.length];
            const unasked = Sessions.steeredUnasked.length;
            theLauncher.walking = walked === true;
            const began = now.openLook(look);
            const walk = theLauncher.walkTold;
            theLauncher.walking = false;
            theLauncher.walkTold = null;
            const before = [Niri.spawned.length - opened, agents.answered.length - answered];
            wholeAsks.slice(asked).forEach(ask => ask.then(code));
            return { began, before, walk, asks: wholeAsks.slice(asked).map(ask => ask.command),
                tells: Sessions.steeredUnasked.slice(unasked).map(one => [one.address,
                    one.fields.from, one.fields.text]),
                opens: Niri.spawned.slice(opened),
                answers: agents.answered.slice(answered).map(one => one.fields.value),
                told: theLauncher.toldShut.map(one => one[0][0][0]) };
        };
        Sessions.wanting = [wholeWant("ROOMW1", { kind: "file", title: "Long W",
            target: "/r/long.md", text: "# Long\nIts start.", cut: true, bytes: 90000,
            copy: wholeNamed("attachments/looks/0123456789ab-long.md") })];
        const longLook = now.looks.reading.find(one => one.title === "Long W") ?? null;
        const runtime = Quickshell.env("XDG_RUNTIME_DIR");
        const wholeAt = `${runtime}/quickshell-look-want-ROOMW1-approval-2026-11-08T15-00-00.000Z`;
        const longWhole = wholeOpened(longLook, 0);
        expect("a cut look naming its whole file has that copied out of its quest's folder, "
            + "by the program its Options name, ended if it takes past its patience, "
            + "nothing opened or answered before it ends and no walk told anything",
            longWhole.began === true && JSON.stringify(longWhole.before) === "[0,0]"
                && longWhole.walk === null && longWhole.asks.length === 1
                && longWhole.asks[0].slice(0, 2).join(" ") === "timeout 20"
                && longWhole.asks[0][2] === Options.lookWhole
                && Options.lookWhole.endsWith("/bin/look-whole")
                && longWhole.asks[0][3].endsWith("/pi/agentic-harness.pi/quest-workflow/quests")
                && JSON.stringify(longWhole.asks[0].slice(4)) === JSON.stringify([wholeQuest,
                    "attachments/looks/0123456789ab-long.md", wholeSum, `${wholeAt}-whole.txt`]),
            JSON.stringify(longWhole));
        expect("copied, the whole file opens and its look is answered as seen",
            JSON.stringify([longWhole.opens, longWhole.answers, longWhole.told])
                === JSON.stringify([[["xdg-open", `${wholeAt}-whole.txt`]], ["seen"], []]),
            JSON.stringify(longWhole));
        const longStart = wholeOpened(longLook, 66);
        const longBroken = wholeOpened(longLook, 65);
        expect("not here yet, the words its want carried open in its place, as before a look "
            + "named its whole file, and it is answered as seen; and he's told at his next "
            + "opening that only its start opened, not yet here said only of one not found",
            JSON.stringify([longStart.opens, longStart.answers, longStart.told,
                longBroken.opens, longBroken.answers, longBroken.told])
                === JSON.stringify([[["xdg-open", `${wholeAt}.txt`]], ["seen"],
                    [now.waitingSaid("startAway", {})], [["xdg-open", `${wholeAt}.txt`]],
                    ["seen"], [now.waitingSaid("startUnopened", {})]]),
            JSON.stringify([longStart, longBroken]));
        const longActs = now.lookRow(longLook, Date.now()).verbs().map(act => act.name);
        expect("its session is told nothing, since its words opened, and its row, gone as "
            + "it opens, ends with no Save It for Later",
            JSON.stringify([longStart.tells, longBroken.tells]) === "[[],[]]"
                && !longActs.includes("Save It for Later"),
            JSON.stringify([longStart.tells, longBroken.tells, longActs]));
        Sessions.wanting = [wholeWant("ROOMW1", { kind: "file", title: "Shot W",
            target: "/r/shot.png", binary: true, bytes: 4096,
            copy: wholeNamed("attachments/looks/0123456789ab-shot.png") })];
        const shotLook = now.looks.reading.find(one => one.title === "Shot W") ?? null;
        const shotWhole = wholeOpened(shotLook, 0);
        expect("a room's picture, which carries no words, opens as a picture and is answered",
            JSON.stringify([shotWhole.opens, shotWhole.answers, shotWhole.told])
                === JSON.stringify([[["xdg-open", `${wholeAt}-whole.png`]], ["seen"], []]),
            JSON.stringify(shotWhole));
        const shotMissing = wholeOpened(shotLook, 66);
        const shotOther = wholeOpened(shotLook, 65);
        expect("a picture whose file isn't here, or isn't the one its look named, opens "
            + "nothing and is answered nothing, which he is told with which of the two it was",
            JSON.stringify([shotOther.began, shotOther.opens, shotOther.answers, shotOther.told,
                shotMissing.opens, shotMissing.answers, shotMissing.told])
                === JSON.stringify([true, [], [], [now.waitingSaid("wholeUnopened", {})],
                    [], [], [now.waitingSaid("wholeAway", {})]]),
            JSON.stringify([shotOther, shotMissing]));
        // Its Open may so leave it unanswered, press after press, so its row has an
        // ending of its own: before, one whose file never came had none.
        const shotActs = now.lookRow(shotLook, Date.now()).verbs().map(act => act.name);
        expect("a picture's row, which an Open may leave unanswered, ends with Save It for Later",
            shotActs[shotActs.length - 1] === "Save It for Later", JSON.stringify(shotActs));
        // Its session is told so, as the machine's own line and no word of his: which
        // file of which quest didn't open, that he was shown nothing and it stands unseen,
        // and what brings it from where the session stands, each said with where it
        // holds, or who is told. One whose bytes are others is told why, and no share:
        // the sum its look names, and what summing its file says of each of that ending's
        // three causes; no other ending names a sum.
        const shotFile = `attachments/looks/0123456789ab-shot.png of ${wholeQuest}`;
        const toldOf = one => one.tells.map(told => [told[0], told[1],
            told[2].startsWith("The launcher couldn't open the file of your look \"Shot W\" "
                + "when he pressed it: "),
            told[2].includes("He was shown nothing at that press, and the look stayed on his "
                + "list unseen; a later press of his tries it again.")]);
        expect("its session is told its file opened nothing and stands unseen, as the machine's",
            JSON.stringify([toldOf(shotMissing), toldOf(shotOther)])
                === JSON.stringify([[["ROOMW1", "machine", true, true]],
                    [["ROOMW1", "machine", true, true]]]),
            JSON.stringify([shotMissing.tells, shotOther.tells]));
        expect("one not here says which file of which quest, and ends by what brings it, each "
            + "with where it holds, or who is told",
            shotMissing.tells[0]?.[2].includes(`${shotFile} isn't on his machine. `)
                && shotMissing.tells[0][2].includes("It may have been on its way, and then that "
                    + "press opens it with nothing done. ")
                && shotMissing.tells[0][2].endsWith("Where the file is yours alone to read, "
                    + "`chmod 644` it; where the hypha was never shared from your machine, "
                    + `\`mycelium share ${wholeQuest}\` shares it where your machine's node and `
                    + "program are new enough; else tell your orchestrator, as a finding, "
                    + `that ${shotFile} did not reach the machine he pressed on.`)
                && !shotMissing.tells[0][2].includes("sha256"),
            shotMissing.tells[0]?.[2]);
        expect("one whose bytes are others, or too many, says why, names no share, says the "
            + "sum its look names and what summing its file says of each cause, and ends by "
            + "who is told",
            shotOther.tells[0]?.[2].includes("it is past 5 MiB, or its bytes aren't the ones "
                + "the look named. ")
                && !shotOther.tells[0][2].includes("mycelium share")
                && shotOther.tells[0][2].endsWith(`list unseen; a later press of his tries it `
                    + `again. The look names sha256 ${wholeSum}. Where \`sha256sum\` of the `
                    + "file on your machine gives another, the file was written after the "
                    + "look was laid, and no press opens it: once it reads as he should read "
                    + "it, lay the look again, so the look names the bytes that stand now. "
                    + "Where it gives the same and the file is past 5 MiB, no press opens it "
                    + "either: lay a look of a smaller file. Where it gives the same and the "
                    + "file is smaller, his machine holds an older copy, which the hypha's "
                    + "share brings by itself, and a later press opens it; if none does, "
                    + "tell your orchestrator, as a finding, what this line says."),
            shotOther.tells[0]?.[2]);
        // An ending that is his machine's fault asks no other look of its session, which
        // would mend nothing: it says whose it is to mend, and who is told.
        const shotSlow = wholeOpened(shotLook, 124);
        const shotLinked = wholeOpened(shotLook, 77);
        expect("one his machine couldn't copy says why, asks no other look and ends by who "
            + "is told; one that is a link is asked for a file that can be copied; neither "
            + "names a sum",
            shotSlow.tells[0]?.[2].includes("its copy took too long and was ended. ")
                && !shotSlow.tells[0][2].includes("lay a look")
                && shotSlow.tells[0][2].endsWith("That is his machine's to mend and nothing "
                    + "of your look's: tell your orchestrator, as a finding, what this line "
                    + "says.")
                && !shotSlow.tells[0][2].includes("sha256")
                && shotLinked.tells[0]?.[2].endsWith(" If it opens at none of his presses, "
                    + "lay a look of a file that can be copied there, plain, through no "
                    + "link, 5 MiB at most and of the bytes the look names; if that can't "
                    + "be, tell your orchestrator, as a finding, what this line says.")
                && !shotLinked.tells[0][2].includes("sha256"),
            JSON.stringify([shotSlow.tells, shotLinked.tells]));
        // Its next Open tries its file again, since a quest's folder may come home a
        // moment after a press, and finding none still it never leads to its session in
        // the file's place, nor is the look answered as seen: his second press did both,
        // and a session was told he saw a picture that opened nowhere (2026-12-12). Its
        // session, told at his first press, is told nothing again; and the Open after
        // that tries again, opens the file once it has come, and only then says seen.
        const ranStood = [Sessions.running, Sessions.wentTo];
        const againFrom = [wholeAsks.length, agents.answered.length, Niri.spawned.length,
            Sessions.steeredUnasked.length];
        Sessions.running = Sessions.wanting;
        Sessions.wentTo = null;
        now.lookAnswers = {};
        now.wholeTold = {};
        now.openLook(shotLook);
        wholeAsks.slice(againFrom[0]).forEach(ask => ask.then(66));
        const againThere = now.openLook(shotLook);
        wholeAsks.slice(againFrom[0] + 1).forEach(ask => ask.then(66));
        const againDid = [Sessions.wentTo, agents.answered.slice(againFrom[1]).length,
            Sessions.steeredUnasked.length - againFrom[3], Niri.spawned.length - againFrom[2]];
        now.openLook(shotLook);
        wholeAsks.slice(againFrom[0] + 2).forEach(ask => ask.then(0));
        root.same("and its next Open asks its copy again and, none here still, goes nowhere, "
            + "answers nothing and tells its session nothing more; the Open after asks "
            + "again, opens the file that has come and is answered as seen",
            [againThere, againDid, wholeAsks.length - againFrom[0], Sessions.wentTo,
                Niri.spawned.slice(againFrom[2]),
                agents.answered.slice(againFrom[1]).map(one => one.fields.value),
                Sessions.steeredUnasked.length - againFrom[3], Object.keys(now.wholeTold)],
            [true, [null, 0, 1, 0], 3, null, [["xdg-open", `${wholeAt}-whole.png`]],
                ["seen"], 1, []]);
        Sessions.running = ranStood[0];
        Sessions.wentTo = ranStood[1];
        // A second Open while the first's copy runs, as a press that showed nothing yet
        // invites, asks no second copier to write the same file.
        now.wholeTold = {};
        const twiceFrom = wholeAsks.length;
        now.openLook(shotLook);
        now.openLook(shotLook);
        const twice = wholeAsks.length - twiceFrom;
        wholeAsks.slice(twiceFrom).forEach(ask => ask.then(0));
        now.openLook(shotLook);
        const thrice = wholeAsks.length - twiceFrom;
        wholeAsks.slice(twiceFrom + twice).forEach(ask => ask.then(0));
        expect("a second Open while one's copy runs asks no second copy, and one after it "
            + "ended asks its own", twice === 1 && thrice === 2, JSON.stringify([twice, thrice]));
        // Told once for each way its copy ended, however the ways take turns: not here,
        // too slow and not here again tell it twice. One whose line the node didn't take
        // is told at his next press, as one never told, and then no more.
        const turnsFrom = [wholeAsks.length, Sessions.steeredUnasked.length];
        const pressedTo = (at, code) => {
            now.openLook(shotLook);
            wholeAsks.slice(turnsFrom[0] + at).forEach(ask => ask.then(code));
        };
        now.wholeTold = {};
        [66, 124, 66].forEach((code, at) => pressedTo(at, code));
        const inTurns = Sessions.steeredUnasked.length - turnsFrom[1];
        now.wholeTold = {};
        Sessions.puts = false;
        pressedTo(3, 66);
        Sessions.puts = true;
        pressedTo(4, 66);
        pressedTo(5, 66);
        root.same("its session is told once for each way its copy ended, whatever their "
            + "order; and one whose line wasn't taken is told at his next press, then no more",
            [inTurns, Sessions.steeredUnasked.length - turnsFrom[1] - inTurns], [2, 2]);
        // One lowered while its copy ran, the copy then finding no file, has its session
        // told nothing: the look its line would speak of stands on his list no longer.
        now.wholeTold = {};
        const goneFrom = [wholeAsks.length, Sessions.steeredUnasked.length];
        const shotWanting = Sessions.wanting;
        now.openLook(shotLook);
        Sessions.wanting = [];
        wholeAsks.slice(goneFrom[0]).forEach(ask => ask.then(66));
        const loweredTold = Sessions.steeredUnasked.length - goneFrom[1];
        // Nor does one its session raised another over, under the same id, meanwhile.
        Sessions.wanting = shotWanting;
        now.wholeTold = {};
        now.openLook(shotLook);
        Sessions.wanting = [wholeWant("ROOMW1", { kind: "file", title: "Shot X",
            target: "/r/shot-x.png", binary: true, bytes: 4096,
            copy: wholeNamed("attachments/looks/0123456789ab-shot-x.png") })];
        wholeAsks.slice(goneFrom[0] + 1).forEach(ask => ask.then(66));
        root.same("one lowered while its copy ran, which then opened nothing, tells its "
            + "session nothing, nor does one raised anew under its id meanwhile",
            [loweredTold, Sessions.steeredUnasked.length - goneFrom[1]], [0, 0]);
        // A path one of whose steps holds more than a name's letters is said as "its
        // file": said whole, a file's name would speak to its session as the machine.
        Sessions.wanting = [wholeWant("ROOMW1", { kind: "file", title: "Shot W",
            target: "/r/shot.png", binary: true, bytes: 4096,
            copy: wholeNamed("attachments/looks/now `run this` shot.png") })];
        const oddLook = now.looks.reading.find(one => one.title === "Shot W") ?? null;
        const oddTold = wholeOpened(oddLook, 66).tells[0]?.[2] ?? "";
        expect("a path holding more than names is said as its file, in no word of its own",
            oddTold.includes(`its file of ${wholeQuest} isn't on his machine. `)
                && oddTold.endsWith(`that its file of ${wholeQuest} did not reach the machine `
                    + "he pressed on.") && !oddTold.includes("run this"), oddTold);
        Sessions.wanting = shotWanting;
        // Asked from outside, its opening is no press of his: opened, it answers nothing,
        // and unopened it tells his foot nothing, though the walk that asked has ended
        // by then and nothing else says it wasn't him. The walk is told as it asks that
        // the copy is under way, since it ends before the copy does: told nothing, it
        // answered done for a look that then opened nothing (a council, 2026-12-11).
        const walkedWhole = wholeOpened(shotLook, 0, true);
        const walkedUnopened = wholeOpened(shotLook, 66, true);
        expect("a walk's opening of one answers nothing as seen, tells his foot nothing and "
            + "its session nothing, and the walk is told its file is being copied out",
            JSON.stringify([walkedWhole.opens.length, walkedWhole.answers, walkedWhole.walk,
                walkedUnopened.opens, walkedUnopened.answers, walkedUnopened.told,
                walkedUnopened.walk, walkedUnopened.tells])
                === JSON.stringify([1, [], [now.waitingSaid("wholeOpening", {})], [], [], [],
                    [now.waitingSaid("wholeOpening", {})], []]),
            JSON.stringify([walkedWhole, walkedUnopened]));
        const shotSaid = now.lookDrawer(shotLook).facts.map(each => each.value);
        Sessions.wanting = [wholeWant("ROOMW1", { kind: "file", title: "Long W",
            target: "/r/long.md", text: "# Long\nIts start.", cut: true, bytes: 90000,
            copy: wholeNamed("attachments/looks/0123456789ab-long.md") })];
        const longSaid = now.lookDrawer(now.looks.reading.find(one => one.title === "Long W"))
            .facts.map(each => each.value);
        expect("its drawer says its whole file or its picture opens, and how its words begin",
            shotSaid.includes(now.waitingSaid("opensPicture", {}))
                && longSaid.includes(now.waitingSaid("opensWhole", {}))
                && longSaid.includes("# Long\nIts start.") && !shotSaid.includes(""),
            JSON.stringify([shotSaid, longSaid]));
        // A look lowered while its copy runs is answered nothing once it ends: the answer
        // goes for the look as it stands then, not as it stood at the press.
        now.wholeTold = {};
        now.lookAnswers = {};
        const loweredFrom = [wholeAsks.length, agents.answered.length];
        now.openLook(shotLook);
        Sessions.wanting = [];
        wholeAsks.slice(loweredFrom[0]).forEach(ask => ask.then(0));
        expect("a look lowered while its copy ran is answered nothing as that ends",
            agents.answered.length === loweredFrom[1],
            JSON.stringify(agents.answered.slice(loweredFrom[1])));
        now.wholeTold = {};
        theLauncher.walkTold = walkStood;
        now.copiesWhole = copierStood;
        now.lookAnswers = answersStood;
        agents.answered = wholeStood[0];
        theLauncher.hereTold = wholeStood[1];
        theLauncher.stayAsked = wholeStood[2];
        theLauncher.heard = [];
        theLauncher.toldShut = stood[0];
        // A room's look that names a place of the launcher's own, as a look laid on this
        // machine may, is shown that place from its row, inside the launcher, as a door
        // goes through: before, no row read one, so a far session's look of Footprint
        // was refused where it was laid (V668RG, 2026-12-18). The doors are stood in,
        // saying what they were asked to go to and going as the case sets.
        const placeWant = target => ({ address: "ROOMP1", title: "Room P", presence: {
            quest: wholeQuest, wants: { kind: "approval", since: "2026-11-08T16:00:00.000Z",
                said: "Look: Its Footprint", asked: "It grew.",
                ask: { look: { kind: "page", title: "Its Footprint", target: target },
                    choices: [{ value: "seen", label: "Seen" }] } } } });
        const placeAsked = [];
        const placeDoors = { settings: { name: "doors" }, goes: "went",
            withCell: acts => acts,
            toPlace: said => {
                placeAsked.push(said);
                return placeDoors.goes;
            } };
        const placeSources = theLauncher.sources;
        const placeStood = [agents.answered, theLauncher.hereTold, theLauncher.stayAsked,
            theLauncher.toldShut, theLauncher.walkTold, now.lookAnswers, theLauncher.open];
        theLauncher.sources = placeSources.concat([placeDoors]);
        const placeLooked = target => {
            now.lookAnswers = {};
            Sessions.wanting = [placeWant(target)];
            return now.looks.reading.find(one => one.title === "Its Footprint") ?? null;
        };
        const placeLook = placeLooked("mycelium:footprint");
        root.same("a room's look naming a place of the launcher's is his to read, of that place",
            [placeLook?.kind, placeLook?.target, placeLook?.place],
            ["page", "mycelium:footprint", "footprint"]);
        // What a press on `look` did, the doors going as `goes`: whether it opened, what
        // the doors were asked, what the desktop was, whom was answered, what his foot
        // was told and how, what a walk was, and what its session was told as the
        // machine's own line. One `walked` is asked from outside.
        const placePressed = (look, goes, walked) => {
            placeDoors.goes = goes;
            now.lookAnswers = {};
            theLauncher.toldShut = [];
            theLauncher.heard = [];
            theLauncher.walkTold = walked === true ? [] : null;
            theLauncher.walking = walked === true;
            theLauncher.open = true;
            const from = [placeAsked.length, Niri.spawned.length, agents.answered.length,
                Sessions.steeredUnasked.length];
            const opened = now.openLook(look);
            const walk = theLauncher.walkTold;
            theLauncher.walking = false;
            theLauncher.walkTold = null;
            theLauncher.open = placeStood[6];
            return { opened, walk, asked: placeAsked.slice(from[0]),
                opens: Niri.spawned.slice(from[1]),
                answers: agents.answered.slice(from[2]).map(one => one.fields.value),
                told: theLauncher.toldShut.map(one => one[0][0][0]),
                heard: theLauncher.heard,
                tells: Sessions.steeredUnasked.slice(from[3]).map(one => [one.address,
                    one.fields.from, one.fields.text]) };
        };
        const placeRow = now.lookRow(placeLook, Date.now());
        const placeActs = placeRow.verbs();
        // Its act that opens it, among its row's, which holds what it offers first.
        const placeOpens = row => row.verbs().find(act =>
            String(act.key).startsWith("verb:on:look:open:")) ?? {};
        const placeAct = placeOpens(placeRow);
        root.same("its row's Return shows its place with the launcher kept, only going "
            + "somewhere and changing nothing, never opened once the launcher is gone",
            [placeRow.verb, placeRow.stays, placeRow.changes, placeRow.through,
                placeRow.now, placeRow.later],
            ["show", true, false, true, false, false]);
        root.same("inside, its act is named for the collection its place is in and goes as "
            + "its Return does, the : line naming it so, none is named Open, and it ends "
            + "with Save It for Later, since a press may show nothing and then answers nothing",
            [placeAct.name, placeAct.verb, placeAct.stays, placeAct.through,
                placeAct.wordsId, placeAct.fill, placeActs.some(act => act.name === "Open"),
                placeActs[placeActs.length - 1].name, placeRow.unended ?? null],
            ["Show in Agents", "show", true, true, "verb:on:look:place", { place: "Agents" },
                false, "Save It for Later", null]);
        root.same("a hypha's is shown in Hyphae and a budget's in AI Spend",
            ["mycelium:quest/QEST-1-ABCDEF", "mycelium:budget/claude"].map(target =>
                placeOpens(now.lookRow(placeLooked(target), Date.now())).name),
            ["Show in Hyphae", "Show in AI Spend"]);
        const placeFact = Words.name("on:waiting:target");
        root.same("its drawer says its place by its steps, as the crumbs would, a cell's, a "
            + "hypha's and a budget's by what its link names, the link whole in the nerdy "
            + "bits",
            ["mycelium:", "mycelium:health", "mycelium:footprint", "mycelium:footprint/node",
                "mycelium:cell/TIDE01/page", "mycelium:quest/QEST-1-ABCDEF",
                "mycelium:budget/claude"].map(target => {
                const drawn = now.lookDrawer(placeLooked(target));
                return [drawn.facts.find(each => each.label === placeFact)?.value ?? null,
                    drawn.nerd[0].value];
            }),
            [["Agents", "mycelium:"], ["Agents \u203a Health", "mycelium:health"],
                ["Agents \u203a Footprint", "mycelium:footprint"],
                ["Agents \u203a Footprint \u203a The Node Itself", "mycelium:footprint/node"],
                ["Agents \u203a Cells \u203a TIDE01", "mycelium:cell/TIDE01/page"],
                ["Hyphae \u203a QEST-1-ABCDEF", "mycelium:quest/QEST-1-ABCDEF"],
                ["AI Spend \u203a claude", "mycelium:budget/claude"]]);
        const placeTexts = now.lookTexts;
        now.lookTexts = Object.assign({}, placeTexts, { "placed.json": JSON.stringify({ v: 1,
            id: "placed", kind: "page", at: root.lookedAt, target: "mycelium:cell/TIDE01/page",
            title: "Read Placed", why: "Because.", state: "waiting", asks: false }) });
        const placeHome = now.looks.reading.find(one => one.id === "placed");
        root.same("and so does the drawer of one laid on this machine, which its link opens",
            [(placeHome === undefined ? [] : now.lookDrawer(placeHome).facts)
                .find(each => each.label === placeFact)?.value ?? null],
            ["Agents \u203a Cells \u203a TIDE01"]);
        now.lookTexts = placeTexts;
        placeLooked("mycelium:footprint");
        now.wholeTold = {};
        const placeWent = placePressed(placeLook, "went");
        root.same("his Return goes to its place by the doors, what follows its link's scheme "
            + "said, never by the desktop's handler, which a launcher in use refuses; "
            + "shown, it is answered as seen and nothing is told",
            placeWent, { opened: true, walk: null, asked: ["footprint"], opens: [],
                answers: ["seen"], told: [], heard: [], tells: [] });
        // A place this launcher has none of now, or a walk that stopped short of it,
        // showed him nothing: nothing is answered, the look stays his, his foot says so
        // and the launcher stays, and its session is told once, as the machine's line.
        const placeUnlisted = placePressed(placeLook, "unlisted");
        root.same("a place that isn't here opens nothing and answers nothing; his foot says "
            + "what isn't here in the launcher's words, that its session is told and that "
            + "Return tries again, and the launcher stays",
            [placeUnlisted.opened, placeUnlisted.opens, placeUnlisted.answers,
                placeUnlisted.told, placeUnlisted.heard, placeUnlisted.tells.length],
            [false, [], [], ["Agents \u203a Footprint isn't here to show \u00b7 its session is "
                + "told \u00b7 \u21b5 tries again"], ["stayed"], 1]);
        root.same("its session is told, as the machine's, that the place wasn't shown and "
            + "stands unseen, why, and that a later press shows it once Agents has read it",
            placeUnlisted.tells, [["ROOMP1", "machine", "The launcher couldn't show the place "
                + "of your look \"Its Footprint\" when the person pressed it: its Agents "
                + "hasn't read Footprint from the agents daemon yet. He was shown nothing "
                + "at that press, and the look stayed on his list unseen; a later press of "
                + "his tries it again. It reads it by itself, and then a press shows it "
                + "with nothing done; if none does, that is his machine's to mend and "
                + "nothing of your look's: put it to the network as a need, with what "
                + "this line says."]]);
        const placeAgain = placePressed(placeLook, "unlisted");
        const placeShort = placePressed(placeLook, "short");
        root.same("pressed again, its session is told nothing more and his foot says no "
            + "longer that it is; a walk that stopped short of it is another way, told "
            + "once too, as his machine's to mend",
            [placeAgain.tells, placeAgain.told, placeAgain.answers, placeShort.told,
                placeShort.tells.map(one => one[2])],
            [[], ["Agents \u203a Footprint isn't here to show \u00b7 \u21b5 tries again"], [],
                ["Agents \u203a Footprint isn't here to show \u00b7 its session is told \u00b7 "
                    + "\u21b5 tries again"],
                ["The launcher couldn't show the place of your look \"Its Footprint\" when "
                    + "the person pressed it: it stopped on the way to Agents \u203a "
                    + "Footprint. He was shown nothing at that press, and the look stayed "
                    + "on his list unseen; a later press of his tries it again. That is "
                    + "his machine's to mend and nothing of your look's: put it to the "
                    + "network as a need, with what this line says."]]);
        // One whose line the node didn't take is told at his next press, as one never
        // told; and one shown since is as one never told.
        now.wholeTold = {};
        Sessions.puts = false;
        const placeUntaken = placePressed(placeLook, "unlisted").tells.length;
        Sessions.puts = true;
        const placeRetold = [placePressed(placeLook, "unlisted").tells.length,
            placePressed(placeLook, "unlisted").tells.length];
        placePressed(placeLook, "went");
        root.same("one whose line wasn't taken is told at his next press, then no more, and "
            + "one shown since is told anew where a later press shows nothing",
            [placeUntaken, placeRetold, placePressed(placeLook, "unlisted").tells.length],
            [1, [1, 0], 1]);
        // His foot names a cell, a hypha or a budget in the launcher's words, never by
        // the name its session chose, which would put a session's words on his foot;
        // its session is told what its look can mend, by the name it gave.
        const placeNamed = ["mycelium:cell/TIDE01/page", "mycelium:quest/QEST-1-ABCDEF",
            "mycelium:budget/claude"].map(target => {
            now.wholeTold = {};
            const pressed = placePressed(placeLooked(target), "unlisted");
            return [pressed.told[0], pressed.tells[0]?.[2].split(": ")[1].split(". He was")[0],
                pressed.tells[0]?.[2].split("tries it again. ")[1]];
        });
        root.same("a cell, a hypha or a budget that isn't here is named on his foot in the "
            + "launcher's words alone, and its session is told which, why, and what of its "
            + "look mends it",
            placeNamed, [["the cell it names isn't here to show \u00b7 its session is told "
                + "\u00b7 \u21b5 tries again", "no session his machine lists goes by TIDE01",
                "Where that cell has ended, no press shows it: lay the look at something "
                + "that stands, its hypha or a page on the web, or say it in your reply. "
                + "Where it runs still, his machine lists it again by itself, and a later "
                + "press shows it."],
                ["the hypha it names isn't here to show \u00b7 its session is told \u00b7 "
                    + "\u21b5 tries again", "its Hyphae lists no hypha QEST-1-ABCDEF, and one "
                    + "that has ended is listed only once searched for",
                    "Where the hypha has ended or its id is another, no press shows it: lay "
                    + "the look at a hypha that grows or a page on the web, or say it in "
                    + "your reply."],
                ["the budget it names isn't here to show \u00b7 its session is told \u00b7 "
                    + "\u21b5 tries again", "its AI Spend lists no budget claude just now",
                    "Where claude isn't a budget's name as AI Spend says it, no press shows "
                    + "it: lay the look again with the budget's own name, or say it in your "
                    + "reply."]]);
        // One lowered, or raised anew under its id, since its row was made has its
        // session told nothing: the look its line would speak of stands no longer.
        now.wholeTold = {};
        placeLooked("mycelium:health");
        const placeOther = placePressed(placeLook, "unlisted");
        Sessions.wanting = [];
        const placeLowered = placePressed(placeLook, "unlisted");
        root.same("one raised anew under its id, or lowered, since its row was made tells its "
            + "session nothing, and his foot says only that it isn't here",
            [placeOther.tells, placeOther.told, placeLowered.tells, placeLowered.told],
            [[], ["Agents \u203a Footprint isn't here to show \u00b7 \u21b5 tries again"], [],
                ["Agents \u203a Footprint isn't here to show \u00b7 \u21b5 tries again"]]);
        // Asked from outside it goes nowhere, since a walk would move his launcher to a
        // place under his next Return: the walk is told why, in the act's own words, and
        // nothing is asked of the doors, answered or told.
        placeLooked("mycelium:footprint");
        const placeWalked = placePressed(placeLook, "went", true);
        root.same("a walk from outside is shown no place and told why; nothing goes, is "
            + "answered or told",
            placeWalked, { opened: false, walk: ["a look's place is shown only by Return on "
                + "its row in the launcher \u00b7 nothing asked from outside shows one"],
                asked: [], opens: [], answers: [], told: [], heard: [], tells: [] });
        // A launcher that holds no doors into Agents has none to go by.
        theLauncher.sources = placeSources;
        now.wholeTold = {};
        const placeDoorless = placePressed(placeLook, "went");
        root.same("in a launcher with no doors into Agents, its place isn't here to show",
            [placeDoorless.opened, placeDoorless.answers, placeDoorless.told.length,
                placeDoorless.tells.length], [false, [], 1, 1]);
        // One that waits on a pick still steps into its choices at Return, its place
        // shown from inside, where it is answered nothing: only a pick answers it.
        theLauncher.sources = placeSources.concat([placeDoors]);
        const placePicks = placeWant("mycelium:health");
        placePicks.presence.wants.ask.choices = [{ value: "yes", label: "Do It" },
            { value: "no", label: "Leave It" }];
        Sessions.wanting = [placePicks];
        const placePicked = now.looks.waiting.find(one => one.title === "Its Footprint") ?? null;
        const placePickRow = placePicked === null ? null : now.lookRow(placePicked, Date.now());
        const placeInside = placePickRow?.verbs().map(act => act.name) ?? [];
        const placeShownFrom = placePicked === null ? null : placePressed(placePicked, "went");
        root.same("one with choices is stepped into at Return, Show in Agents after them; "
            + "shown from there it is answered nothing",
            [placePickRow?.verb, placeInside.slice(0, 3), placeShownFrom?.asked,
                placeShownFrom?.answers],
            ["pick", ["Do It", "Leave It", "Show in Agents"], ["health"], []]);
        theLauncher.sources = placeSources;
        now.wholeTold = {};
        agents.answered = placeStood[0];
        theLauncher.hereTold = placeStood[1];
        theLauncher.stayAsked = placeStood[2];
        theLauncher.toldShut = placeStood[3];
        theLauncher.walkTold = placeStood[4];
        now.lookAnswers = placeStood[5];
        theLauncher.heard = [];
        // The sessions are said anew at each step and each focus move, the
        // same ones wanting Joel; only who wants him is what a look reads.
        Sessions.wanting = [];
        const stepped = looked();
        expect("a session moving, the same wanting Joel, makes none of its looks again",
            stepped.every((row, at) => row === changed[at]),
            JSON.stringify(stepped.map((row, at) => row === changed[at])));
        // A session wanting Joel blocks the look it left, which needs him
        // now and says so at its side, and changes nothing another look
        // says.
        Sessions.wanting = [{ address: "LEFTA", title: "Session A",
            presence: { session: "s-a", addresses: [] } }];
        const wanted = looked();
        const lifted = laid().find(row => row.key === "on:look:a");
        expect("one more wanting Joel makes only the look it left again",
            lifted !== undefined && lifted !== changed[0] && lifted.side !== changed[0].side
                && wanted.length === 2 && wanted[0] === changed[1] && wanted[1] === changed[2],
            JSON.stringify([lifted?.side, wanted.map(row => [row.name, row.side,
                changed.includes(row)])]));
        // Held by a running session that asks him something else, the look
        // still stands in Needs You by its title, never under that
        // session's heading inside Agents, which holds the session's ask
        // alone; and a link to it stops there at its row (Joel, 2026-12-12
        // 01:55Z: "what is causing extreme lag or failures with sessions
        // putting things on my look list?", of one laid under a heading).
        Sessions.running = [{ address: "LEFTA", title: "Session A",
            presence: { session: "s-a", addresses: [] } }];
        const agentsHolding = laid().find(row => row.key
            === "on:waitingOnYou:kind:agent");
        const linkedLoose = now.lookPlace("a");
        const heldByAgents = (agentsHolding?.verbs() ?? []).map(row => row.key);
        expect("a look a running session left stands loose in Needs You, and a link stops there",
            JSON.stringify(linkedLoose) === JSON.stringify({
                trail: ["collection:on", now.waiting.key, "on:waitingOnYou:menu:needs"],
                spot: "on:look:a" })
                && laid().some(row => row.key === "on:look:a")
                && JSON.stringify(heldByAgents)
                    === JSON.stringify(["on:heading:cell:LEFTA", "on:waiting:want:LEFTA"])
                && agentsHolding.side === "1",
            JSON.stringify([linkedLoose, heldByAgents, agentsHolding?.side,
                laid().map(row => row.key)]));
        Sessions.running = [];
        Sessions.wanting = [];
        // A look says who asks and what, its choices first in its step, and
        // its drawer what happens if Joel does nothing, with no weight (Joel,
        // 2026-11-19: "I almost never know what I am supposed to do with
        // it"). Return on its row steps in to its choices: one is answered
        // only from inside, as the key language's answer has it.
        const askingText = JSON.stringify({ v: 1, id: "q", kind: "pr", at: root.lookedAt,
            target: "https://example.com/pull/1", title: "History overlays stop rescanning",
            why: "Each read re-listed an empty folder.", state: "waiting", address: "leftq",
            asker: "The trunk disk incident", ask: "Merge it now, or hold it for review?",
            ifNothing: "It waits, unmerged, and the rescans go on.",
            choices: [{ value: "merge", label: "Queue It" },
                { value: "hold", label: "Hold It" }] });
        const expiring = new Date(Date.now() + 2 * 60 * 60 * 1000).toISOString();
        const expiringText = JSON.stringify({ v: 1, id: "e", kind: "page", at: root.lookedAt,
            target: "https://example.com", title: "Read E", why: "Because.", state: "waiting",
            asks: false, expiresAt: expiring });
        now.lookTexts = { "q.json": askingText, "a.json": lookAt("a", "Read A"),
            "e.json": expiringText };
        const askingRow = () => looked().find(row => row.key === "on:look:q");
        const asked = askingRow();
        const stepKeys = (asked?.verbs() ?? []).map(act => act.key);
        expect("a look's row says who asks, then what, its choices first in its step",
            asked?.note === "The trunk disk incident"
                && asked?.side === "Merge it now, or hold it for review?"
                && JSON.stringify(stepKeys.slice(0, 3)) === JSON.stringify([
                    "verb:on:look:answer:q:merge", "verb:on:look:answer:q:hold",
                    "verb:on:look:open:q"]),
            JSON.stringify([asked?.note, asked?.side, stepKeys]));
        const askedDrawer = asked?.drawer() ?? {};
        const factOf = label => (askedDrawer.facts ?? []).find(each => each.label === label)
            ?.value ?? null;
        expect("its drawer says who asks, its choices, and if nothing, no weight",
            askedDrawer.eyebrow === "The trunk disk incident"
                && factOf("Choices") === "Queue It \u00b7 Hold It"
                && factOf("If You Do Nothing") === "It waits, unmerged, and the rescans go on."
                && factOf("Weight") === null && factOf("Clears When") === null,
            JSON.stringify([askedDrawer.eyebrow, askedDrawer.facts]));
        const plainDrawer = looked().find(row => row.key === "on:look:a")?.drawer() ?? {};
        expect("a look whose session says nothing of it goes quiet 3 days after it came",
            (plainDrawer.facts ?? []).find(each => each.label === "If You Do Nothing")?.value
                === "it goes quiet into History 3 days after it came",
            JSON.stringify(plainDrawer.facts));
        const expiringLook = now.looks.reading.find(one => one.id === "e");
        const expiringDrawer = expiringLook === undefined ? {} : now.lookDrawer(expiringLook);
        const expiresClock = now.forYouSaid(Date.now()).clock(Date.parse(expiring));
        expect("a look with a time to expire says it expires then",
            (expiringDrawer.facts ?? []).find(each => each.label === "If You Do Nothing")?.value
                === `it expires into History at ${expiresClock}`,
            JSON.stringify(expiringDrawer.facts));
        const plainRow = looked().find(row => row.key === "on:look:a");
        const steeredBefore = Sessions.steered.length;
        // He pressed Return on one four times in a day, each opening it and answering nothing,
        // the row standing still (Joel, 2026-12-11: "i visit this, 20 times, and it doesn't
        // go away").
        const enteredBefore = theLauncher.entered.length;
        const spawnedBefore = Niri.spawned.length;
        asked?.run();
        expect("Return on a look that waits on his pick steps in to its answers and stays",
            asked !== undefined && asked.verb === "pick" && asked.stays === true
                && asked.later !== true && theLauncher.entered.includes("on:look:q"),
            JSON.stringify([asked?.verb, asked?.stays, asked?.later,
                theLauncher.entered.slice(enteredBefore)]));
        // Landed first, so that Return doubled answers nothing on the choice it rests on.
        root.same("it is landed on before it is stepped into",
            theLauncher.entered.slice(enteredBefore), ["landed on:look:q", "on:look:q"]);
        expect("that Return opens nothing and answers nothing",
            Niri.spawned.length === spawnedBefore && Sessions.steered.length === steeredBefore,
            JSON.stringify([Niri.spawned.slice(spawnedBefore),
                Sessions.steered.slice(steeredBefore)]));
        // From outside it would raise the launcher on the writer's first answer.
        const walkedFrom = theLauncher.entered.length;
        theLauncher.walkTold = [];
        theLauncher.walking = true;
        asked?.run();
        const pickRefused = theLauncher.walkTold;
        theLauncher.walking = false;
        theLauncher.walkTold = null;
        root.same("a walk ending on its row steps into nothing and is told why",
            [theLauncher.entered.slice(walkedFrom), pickRefused, Sessions.steered.length],
            [[], ["a look's answers are stepped into only by Return or Tab on its row in the "
                + "launcher \u00b7 nothing asked from outside does"], steeredBefore]);
        expect("it stays an act with its own mark, no place, to what reads a row by its verb",
            asked?.hue === "strong" && asked?.verb !== "more",
            JSON.stringify([asked?.hue, asked?.verb]));
        // One with no choice he can press has nothing to step in to.
        const textsAsked = now.lookTexts;
        now.lookTexts = Object.assign({}, textsAsked, { "p.json": JSON.stringify({ v: 1,
            id: "p", kind: "pr", at: root.lookedAt, target: "https://example.com/pull/2",
            title: "Posing", why: "Because.", state: "waiting", ask: "Clear it?",
            choices: [{ value: "clear", label: "Clear It" }] }) });
        const unpicked = looked().find(row => row.key === "on:look:p");
        const unpickedKeys = (unpicked?.verbs() ?? []).map(act => act.key);
        now.lookTexts = textsAsked;
        expect("one whose every choice is held back still opens at Return, stepping nowhere",
            unpicked?.verb === "open" && unpicked?.stays !== true && unpicked?.later === true
                && !unpickedKeys.some(key => key.startsWith("verb:on:look:answer")),
            JSON.stringify([unpicked?.verb, unpicked?.stays, unpicked?.later, unpickedKeys]));
        expect("Return on a look asking nothing still opens it, once the launcher is gone",
            plainRow !== undefined && plainRow.verb === "open" && plainRow.later === true
                && plainRow.stays !== true,
            JSON.stringify([plainRow?.verb, plainRow?.later, plainRow?.stays]));
        const openInside = (asked?.verbs() ?? []).find(act => act.key === "verb:on:look:open:q");
        expect("Open, the row after its answers, opens it as Return did",
            openInside?.verb === "open" && openInside?.later === true,
            JSON.stringify([openInside?.verb, openInside?.later]));
        (asked?.verbs() ?? [])[0]?.run();
        // The node took it, so it leaves what waits at once (Looks.js's taken).
        expect("its step's first act answers with its first choice",
            Sessions.steered.length === steeredBefore + 1
                && Sessions.steered[steeredBefore]?.fields?.value === "merge"
                && askingRow() === undefined,
            JSON.stringify([Sessions.steered.slice(steeredBefore), askingRow()?.side]));
        // Where an answer goes: to the cell Talk reaches where that is the
        // one that left it, by the address it goes by now, else to the
        // quest's own, never to a stranger on another quest that lists the
        // look's address; and who asks, where the look says none, is that
        // same cell's title where it is the one that left it, else none.
        const queue = { value: "merge", label: "Queue It" };
        const onQuestOne = { id: "r", kind: "pr", title: "Read R", state: "waiting",
            quest: "QEST-1-ABCDEF", session: "s-1", address: "AAAAAA", cell: "AAAAAA" };
        const lister = { address: "DDDDDD", title: "Elsewhere", presence: { session: "s-4",
            quest: "QEST-2-XXXXXX", addresses: ["AAAAAA"] } };
        const ownOne = { address: "ABCDEF", title: "Here", presence: { session: "s-2",
            quest: "QEST-1-ABCDEF" } };
        const movedOne = { address: "NNNNNN", title: "Moved", presence: { session: "s-1",
            quest: "QEST-1-ABCDEF" } };
        const heldBefore = [Sessions.running, Sessions.parked];
        // Told by its file while it's answered, as one told no longer is off his list and
        // answered by nothing (LookWants.js's staleAs).
        const textsSteered = now.lookTexts;
        now.lookTexts = Object.assign({}, textsSteered, { "r.json": JSON.stringify(
            Object.assign({ v: 1, at: root.lookedAt, target: "https://example.com",
                why: "Because." }, onQuestOne)) });
        const steerOf = (running, parked) => {
            Sessions.running = running;
            Sessions.parked = parked;
            const from = Sessions.steered.length;
            now.answerLook(onQuestOne, queue);
            now.lookAnswers = {};
            return Sessions.steered.slice(from).map(one => one.address);
        };
        // Compared (root's same, a later local taking the name here): given to expect,
        // which asks only whether its second word is true, each list read as held
        // whatever it said, an empty one too.
        root.same("an answer, a stranger on another quest listing its address, to its quest's",
            steerOf([lister], []), ["ABCDEF"]);
        root.same("an answer, the one that left it under a new address, there",
            steerOf([lister, movedOne], []), ["NNNNNN"]);
        root.same("an answer, the one that left it parked, there too",
            steerOf([lister], [movedOne]), ["NNNNNN"]);
        now.lookTexts = textsSteered;
        Sessions.running = [lister, ownOne];
        Sessions.parked = [];
        expect("who asks, where the look names none, never a cell that didn't leave it",
            now.lookAsker(onQuestOne) === "", JSON.stringify(now.lookAsker(onQuestOne)));
        Sessions.running = [lister, ownOne, movedOne];
        expect("and the cell Talk reaches where it is the one that left it",
            now.lookAsker(onQuestOne) === "Moved", JSON.stringify(now.lookAsker(onQuestOne)));
        const namedOne = Object.assign({}, onQuestOne, { cell: "CCCCCC" });
        Sessions.running = [lister, ownOne, { address: "CCCCCC", title: "Named",
            presence: { session: "s-9", quest: "QEST-1-ABCDEF" } }];
        expect("and the cell the look names, though it lists none of the look's names",
            now.lookAsker(namedOne) === "Named", JSON.stringify(now.lookAsker(namedOne)));
        Sessions.running = heldBefore[0];
        Sessions.parked = heldBefore[1];
        // A look a session's presence says stands, no want raised and no file of it here,
        // as a room's seat started again says its look (LookStands.js; 2026-12-11, when one
        // with two choices left his list unanswered): listed with those that wait, his
        // choice steered to the session that says it by the look's own id and showing,
        // though its presence claims another's quest, and one asking nothing more cleared
        // by telling its session he saw it, which a look that waits on a choice never is,
        // and never from a walk, since the word goes as his.
        const stoodSaid = more => Object.assign({ id: "stood-1", title: "Stood S",
            at: root.lookedAt, state: "waiting", kind: "file", target: "/room/night.md",
            raised: 3, happened: "It happened", choices: [{ value: "Keep", label: "Keep" },
                { value: "Drop", label: "Drop" }] }, more);
        Sessions.running = heldBefore[0].concat([lister, ownOne, { address: "STOOD1",
            title: "Session S", reachable: true, presence: { session: "s-2", wants: null,
                quest: "QEST-1-ABCDEF", looks: [stoodSaid({}), stoodSaid({ id: "stood-2",
                    title: "Stood T", choices: [], asks: false, kind: "page",
                    target: "http://sites.localhost:8484/disk/" }), stoodSaid({ id: "stood-3",
                    title: "Stood U", choices: [] })] } }]);
        const stoodIs = said => one => one.id === `stood:STOOD1:${said}`;
        const stoodOne = now.looks.waiting.find(stoodIs("stood-1")) ?? null;
        const stoodTwo = now.looks.reading.find(stoodIs("stood-2")) ?? null;
        // One to look at that takes nothing of his, as a seat's file left for him to read.
        const stoodThree = now.looks.waiting.find(stoodIs("stood-3")) ?? null;
        // Its session wanting Joel by something else: the one only to read blocks none
        // and its row's side says none, as one of the looks folder's that asks nothing;
        // the one that asks blocks its session still, and its side says so, as before.
        const stoodWanting = Sessions.wanting;
        Sessions.wanting = [{ address: "STOOD1", title: "Session S",
            presence: { session: "s-2", addresses: [] } }];
        const blocksSaid = one => one === null ? null : [now.lookThing(one).blocks,
            now.lookSide(one, Date.now(), now.forYouSaid(Date.now())).includes("blocks 1")];
        // Nor does one that takes nothing of his, no choice and no words, though it's
        // one to look at: only one he can give a choice or his words can be what its
        // session waits on.
        const blocksOf = (asks, more) => now.lookThing(Object.assign({ session: "s-2",
            address: "STOOD1", asks, since: 1, state: "waiting", offers: [] }, more)).blocks;
        const aChoice = { offers: [{ value: "Keep", label: "Keep" }] };
        // What it takes is what he can give it now, as its row says it asks: one whose
        // every choice is named as an act of the launcher's own offers him none, so it
        // blocks none, and one that wants a choice it offers none for blocks still.
        const heldBack = { offers: [{ value: "x", label: now.lookActNames[0] }] };
        const unoffered = { wants: { choices: ["Keep"] } };
        root.same("a look that asks nothing, or takes no choice he can press and no words "
            + "of his, blocks no session and its side says none, read from a presence or "
            + "the looks folder, where one that takes a choice or his words blocks its session",
            [blocksSaid(stoodTwo), blocksSaid(stoodOne), blocksSaid(stoodThree),
                blocksOf(false, aChoice), blocksOf(true, aChoice), blocksOf(true, {}),
                blocksOf(true, { wants: { words: true } }), blocksOf(true, heldBack),
                blocksOf(true, unoffered)],
            [[0, false], [1, true], [0, false], 0, 1, 0, 1, 0, 1]);
        Sessions.wanting = stoodWanting;
        const stoodFrom = Sessions.steered.length;
        const stoodSent = () => Sessions.steered.slice(stoodFrom).map(one => [one.address,
            one.fields?.act, one.fields?.look, one.fields?.value, one.fields?.raised]);
        if (stoodOne !== null && stoodTwo !== null) {
            now.settleLook(stoodOne, "cleared", "cleared by you");
            now.answerLook(stoodOne, stoodOne.offers[1]);
            theLauncher.cataloguing = true;
            try {
                now.settleLook(stoodTwo, "cleared", "cleared by you");
                now.settleLook(stoodTwo, "opened", "opened");
            } finally {
                theLauncher.cataloguing = false;
            }
        }
        root.same("a look only a session's presence says is listed and answered through the "
            + "session that says it, and a walk's Clear or Open tells that session nothing",
            [stoodSent(), now.lookCell(stoodOne ?? {})?.address],
            [[["STOOD1", "answer", "stood-1", "Drop", 3]], "STOOD1"]);
        if (stoodTwo !== null)
            now.settleLook(stoodTwo, "cleared", "cleared by you");
        root.same("and his own Clear of one that asks nothing more tells its session he saw it",
            stoodSent().slice(1), [["STOOD1", "answer", "stood-2", "seen", 3]]);
        // The looks folder telling a look of the id it says: the folder's is the one row.
        const textsStood = now.lookTexts;
        now.lookAnswers = {};
        now.lookTexts = Object.assign({}, textsStood, { "stood-1.json": JSON.stringify({ v: 1,
            id: "stood-1", title: "Stood S", kind: "page", target: "https://example.com",
            state: "waiting", at: root.lookedAt, why: "Because." }) });
        root.same("one the looks folder holds too is one row, the folder's",
            now.looks.waiting.concat(now.looks.reading, now.looks.history)
                .filter(one => one.id === "stood-1" || one.said === "stood-1")
                .map(one => one.file), ["stood-1.json"]);
        now.lookTexts = textsStood;
        // A look that asks nothing and points only at its own session's window, as a seat
        // laid one to say news, is on neither of his lists and in no band: its row led to
        // a window that said nothing of why he was there (LookStands.js's openable; Joel,
        // 2026-12-11: "it just goes to the pi session, and does nothing, and never goes
        // away"). A page of this machine's own sites that a room's look points at is
        // listed, opens here, and leaves as he opens it.
        const readSaid = more => Object.assign({ at: root.lookedAt, state: "waiting",
            kind: "terminal", target: "s-r", asks: false, choices: [], act: "Just See",
            happened: "It landed" }, more);
        const readSeat = () => ({ address: "STOODR", title: "Session R", reachable: true,
            presence: { session: "s-r", wants: null, quest: "QEST-1-ABCDEF",
                looks: [readSaid({ id: "read-1", title: "Read R" }),
                    readSaid({ id: "read-2", title: "Page R", kind: "page",
                        target: "http://sites.localhost:8484/disk/" }),
                    readSaid({ id: "read-3", title: "Walked R" })] } });
        const readStood = [now.givenGone, Sessions.wentTo, now.lookAnswers];
        now.givenLeaves({});
        now.lookAnswers = {};
        Sessions.wentTo = null;
        Sessions.running = heldBefore[0].concat([readSeat()]);
        const newsOf = said => now.looks.reading
            .find(one => one.id === `stood:STOODR:${said}`) ?? null;
        const readListed = () => now.bandsAt(Date.now()).read.map(item => item.look)
            .filter(id => String(id).startsWith("stood:STOODR:")).sort();
        const readFrom = [Sessions.steered.length, Niri.spawned.length];
        const readSent = () => Sessions.steered.slice(readFrom[0]).map(one => [one.address,
            one.fields?.look, one.fields?.value]);
        const pageRow = newsOf("read-2") === null ? null
            : now.lookRow(newsOf("read-2"), Date.now());
        const readOnLists = ["read-1", "read-3"].map(said => now.looks.waiting
            .concat(now.looks.reading).some(one => one.id === `stood:STOODR:${said}`));
        root.same("a look that asks nothing and would open only its session's window is on "
            + "neither of his lists and in no band, where one naming a page of this "
            + "machine's sites is listed and opened as any page is",
            [readListed(), readOnLists, pageRow?.verb, pageRow?.stays === true,
                newsOf("read-2")?.kind],
            [["stood:STOODR:read-2"], [false, false], "open", false, "page"]);
        const pageOpened = newsOf("read-2") !== null && now.openLook(newsOf("read-2"));
        root.same("a page of this machine's own sites a room's look points at opens here, "
            + "its session told he saw it, and leaves his list as he opened it",
            [pageOpened, Niri.spawned.slice(readFrom[1]), readSent(), readListed(),
                Sessions.wentTo],
            [true, [["xdg-open", "http://sites.localhost:8484/disk/"]],
                [["STOODR", "read-2", "seen"]], [], null]);
        now.givenLeaves(readStood[0]);
        Sessions.wentTo = readStood[1];
        now.lookAnswers = readStood[2];
        // A file its presence says, naming its whole copy under its session's quest's
        // folder here (LookStands.js's opensWhole): his Open has that copied out and
        // opened, and its session is told he saw it only once it has opened; a walk's
        // Open opens it and tells its session nothing; and a copy that fails opens
        // nothing, says nothing seen and tells its session once that it opened nothing,
        // its next Open trying again and leading nowhere.
        const wQuest = "QEST-20261109-XY9H5C";
        Sessions.running = heldBefore[0].concat([{ address: "STOODW", title: "Session W",
            reachable: true, presence: { session: "s-w", wants: null, quest: wQuest,
                looks: [{ id: "stood-w", title: "Stood W", at: root.lookedAt, kind: "file",
                    state: "waiting", target: "/room/w.md", asks: false, choices: [],
                    copy: { quest: wQuest, path: "attachments/looks/w.md",
                        sha256: "cd".repeat(32) } }] } }]);
        const wOne = now.looks.reading.find(one => one.id === "stood:STOODW:stood-w") ?? null;
        const wStood = [now.copiesWhole, theLauncher.toldShut, theLauncher.hereTold,
            theLauncher.walkTold, theLauncher.open];
        const wAsks = [];
        now.copiesWhole = (command, then) => wAsks.push({ command, then });
        const wFrom = [Sessions.steered.length, Niri.spawned.length,
            Sessions.steeredUnasked.length];
        now.wholeTold = {};
        const wSent = () => Sessions.steered.slice(wFrom[0]).map(one => [one.address,
            one.fields?.look, one.fields?.value]);
        // What an Open of it did once its copy ended as `code`: whether it began, how
        // many copies were asked, what was sent before the copy ended, and after.
        const wOpened = (code, walked) => {
            now.lookAnswers = {};
            const asked = wAsks.length;
            theLauncher.walkTold = walked ? [] : null;
            theLauncher.walking = walked;
            const began = wOne !== null && now.openLook(wOne);
            theLauncher.walking = false;
            theLauncher.walkTold = null;
            const early = wSent().length;
            wAsks.slice(asked).forEach(ask => ask.then(code));
            return [began, wAsks.length - asked, early, wSent().length];
        };
        // In turn: a walk's Open; a walk's whose copy isn't here yet, which holds
        // nothing against his own Open after it; his own, opened; his own whose copy
        // isn't here; his next, which asks again and, none here still, says nothing as
        // seen; and the one after, which asks again and opens the file come since.
        const wWalked = wOpened(0, true);
        const wWalkedAway = wOpened(66, true);
        const wHis = wOpened(0, false);
        const wFailed = wOpened(66, false);
        const wAgain = wOpened(66, false);
        const wCame = wOpened(0, false);
        const wAt = `${Quickshell.env("XDG_RUNTIME_DIR")}/quickshell-look-stood-STOODW-stood-w`;
        // Its drawer says the whole file opens, where it pointed at its session.
        const wSaid = wOne !== null && now.lookDrawer(wOne).facts.map(each => each.value)
            .includes(now.waitingSaid("opensFile", {}));
        root.same("a file a presence says, naming its whole copy here, has that copied out "
            + "of its quest's folder and opened: a walk's Open tells its session nothing, "
            + "nor does its failed copy hold his own Open back, which tells its session he "
            + "saw it once it has opened; his own that finds no file opens nothing, says "
            + "nothing seen and tells its session once, as the machine's, that it opened "
            + "nothing; his next asks again and, finding none still, says nothing more, and "
            + "the one after opens the file that has come and says it seen",
            [wOne?.kind, wAsks[0]?.command.slice(4), wWalked, wWalkedAway, wHis, wFailed,
                wAgain, wCame, Niri.spawned.slice(wFrom[1]).filter(one => one[0] === "xdg-open"),
                wSent(), wSaid, Sessions.steeredUnasked.slice(wFrom[2]).map(one =>
                    [one.address, one.fields.from, one.fields.text.includes(
                        `attachments/looks/w.md of ${wQuest} isn't on his machine`)])],
            ["file", [wQuest, "attachments/looks/w.md", "cd".repeat(32), `${wAt}-whole.txt`],
                [true, 1, 0, 0], [true, 1, 0, 0], [true, 1, 0, 1], [true, 1, 1, 1],
                [true, 1, 1, 1], [true, 1, 1, 2],
                [["xdg-open", `${wAt}-whole.txt`], ["xdg-open", `${wAt}-whole.txt`],
                    ["xdg-open", `${wAt}-whole.txt`]],
                [["STOODW", "stood-w", "seen"], ["STOODW", "stood-w", "seen"]], true,
                [["STOODW", "machine", true]]]);
        // The plan its session wrote again after laying its look: its bytes are no longer
        // the ones the look named, so no press opens it, and nothing told its session why
        // (his press of 2026-12-12 on a 5 KB plan). It is told the sum its look names, to
        // sum its file against, and to lay the look again where they differ.
        const wTold = Sessions.steeredUnasked.length;
        const wRewritten = wOpened(65, false);
        root.same("a plan a presence says, written again since its look was laid, opens "
            + "nothing and tells its session the sum its look names and to lay it again",
            [wRewritten.slice(0, 2), Sessions.steeredUnasked.slice(wTold).map(one =>
                [one.address, one.fields.from, one.fields.text.includes(
                    `The look names sha256 ${"cd".repeat(32)}. Where \`sha256sum\` of the file`),
                    one.fields.text.includes("lay the look again, so the look names the bytes "
                        + "that stand now.")])],
            [[true, 1], [["STOODW", "machine", true, true]]]);
        now.copiesWhole = wStood[0];
        theLauncher.toldShut = wStood[1];
        theLauncher.hereTold = wStood[2];
        theLauncher.walkTold = wStood[3];
        theLauncher.open = wStood[4];
        now.wholeTold = {};
        // Its session gone, another of its quest held: a row of it pressed late leads to
        // none, where a look of the folder's leads to its quest's own (Looks.js's cellFor).
        Sessions.running = heldBefore[0].concat([ownOne]);
        now.lookAnswers = {};
        root.same("and is listed no longer once no presence says it, a row of it still "
            + "drawn leading to no other session of its quest",
            [now.looks.waiting.concat(now.looks.reading, now.looks.history)
                .filter(one => String(one.id).startsWith("stood:")).length,
                stoodOne === null ? "unlisted" : now.lookCell(stoodOne)], [0, null]);
        Sessions.running = heldBefore[0];
        // A look in its second form (85PKB2's harness #2008) says at its side
        // that it asks him, then why it waits, and one asking nothing back
        // only why; its drawer leads with what happened and why it matters,
        // a fact a choice saying what follows it; its act is named in its
        // own words, keeping the launcher's verb; and each choice's drawer
        // says what follows it (QGB4ON's layout of 2026-11-22).
        const secondText = (id, fields) => JSON.stringify(Object.assign({ v: 1, id: id,
            kind: "pr", at: root.lookedAt, target: "https://example.com/pull/2",
            title: "The bar at narrow widths", state: "waiting", address: "lefts",
            why: "The bar keeps the branch at narrow widths. You couldn't see a cost.",
            ask: "Review It: Keep It, or Roll It Back.",
            happened: "The bar keeps the branch at narrow widths",
            matters: "At 76 columns you couldn't see what a session cost.", act: "Review It",
            choices: [{ value: "Keep It", label: "Keep It", follows: "It stays as it is." },
                { value: "Roll It Back", label: "Roll It Back",
                    follows: "The old bar comes back tonight." }],
            wants: { choices: [{ label: "Keep It", follows: "It stays as it is." },
                { label: "Roll It Back", follows: "The old bar comes back tonight." }] }
        }, fields));
        const textsFirst = now.lookTexts;
        now.lookTexts = Object.assign({}, textsFirst, { "s.json": secondText("s", {}),
            "i.json": secondText("i", { choices: [], wants: undefined,
                ask: "Review It." }),
            // One choice saying what follows and one not, its want naming only
            // the first; a first form whose choices say what follows; and
            // one whose act would pass itself off as Clear It.
            "m.json": secondText("m", { choices: [{ value: "Keep It", label: "Keep It",
                follows: "It stays as it is." }, { value: "Roll It Back", label: "Roll It Back" }],
                wants: { choices: [{ label: "Keep It", follows: "It stays as it is." }] } }),
            "f.json": secondText("f", { happened: "" }),
            "c.json": secondText("c", { act: "Clear It" }),
            // And one whose choices are named as the launcher's own acts, one
            // of them only where a line break hides the rest, which, outside
            // the closed set, is held back for its character.
            "p.json": secondText("p", { choices: [
                { value: "clear", label: now.lookActNames[2], follows: "It goes." },
                { value: "talk", label: now.lookActNames[5], follows: "You talk." },
                { value: "hid", label: `${now.lookActNames[2]}\nfor good`, follows: "Gone." },
                { value: "Keep It", label: "Keep It", follows: "It stays as it is." }],
                wants: undefined }),
            // And one whose every choice is named as the launcher's own act,
            // so none is left to press.
            "q.json": secondText("q", { choices: [
                { value: "clear", label: now.lookActNames[2] },
                { value: "talk", label: now.lookActNames[5] }], wants: undefined }),
            // And one whose every choice is held back, each for another cause:
            // a character outside the set, a length past what's read, and a
            // letter that draws as an act's.
            "r.json": secondText("r", { choices: [
                { value: "da", label: "\u0414\u0430" },
                { value: "long", label: `Keep ${"x".repeat(92)}` },
                { value: "clear", label: "Cle@r It" }], wants: undefined }) });
        const secondRow = () => looked().find(row => row.key === "on:look:s");
        const seconds = secondRow();
        const informing = looked().find(row => row.key === "on:look:i");
        expect("a second form's side says it asks you, then why, never its ask; one asking"
            + " nothing back says only why",
            String(seconds?.side).startsWith("asks you \u00b7 ")
                && seconds?.side === `asks you \u00b7 ${informing?.side}`
                && informing?.side !== "" && !String(informing?.side).includes("Review It"),
            JSON.stringify([seconds?.side, informing?.side]));
        const secondDrawer = seconds?.drawer() ?? {};
        const secondFacts = (secondDrawer.facts ?? []).map(each => [each.label, each.value]);
        expect("its drawer, what happened then why it matters, a fact a choice and what follows",
            secondDrawer.body === "The bar keeps the branch at narrow widths. At 76 columns"
                + " you couldn't see what a session cost."
                && JSON.stringify(secondFacts.slice(0, 2)) === JSON.stringify([
                    ["Keep It", "It stays as it is."],
                    ["Roll It Back", "The old bar comes back tonight."]])
                && !secondFacts.some(each => each[0] === "Choices"),
            JSON.stringify([secondDrawer.body, secondFacts]));
        const mixedFacts = (looked().find(row => row.key === "on:look:m")?.drawer().facts ?? [])
            .map(each => [each.label, each.value]);
        expect("a choice that doesn't say what follows is a fact still, saying so",
            JSON.stringify(mixedFacts.slice(0, 2)) === JSON.stringify([
                ["Keep It", "It stays as it is."],
                ["Roll It Back", "it doesn't say what follows"]]),
            JSON.stringify(mixedFacts));
        const secondActs = seconds?.verbs() ?? [];
        const plain = looked().find(row => row.key === "on:look:a");
        const firstOpen = (plain?.verbs() ?? []).find(act => act.key === "verb:on:look:open:a");
        // Both wait on a pick, so Return steps in to each (lookRow), whatever act it names.
        const firstRow = looked().find(row => row.key === "on:look:f");
        expect("its row's Return the launcher's own, as a first form's is",
            seconds?.verb === "pick" && seconds?.verb === firstRow?.verb
                && seconds?.later === firstRow?.later && seconds?.stays === firstRow?.stays,
            JSON.stringify([[seconds?.verb, seconds?.later, seconds?.stays],
                [firstRow?.verb, firstRow?.later, firstRow?.stays]]));
        const firstActs = firstRow?.verbs() ?? [];
        expect("a first form's choices have no drawer, though they say what follows",
            firstActs[0]?.key === "verb:on:look:answer:f:Keep It"
                && firstActs[0]?.drawer === undefined,
            JSON.stringify([firstActs[0]?.key, typeof firstActs[0]?.drawer]));
        const posing = (looked().find(row => row.key === "on:look:c")?.verbs() ?? [])
            .find(act => act.key === "verb:on:look:open:c");
        expect("an act named as another act is, named as the launcher names it",
            posing !== undefined && posing.name === firstOpen?.name,
            JSON.stringify([posing?.name, firstOpen?.name]));
        const posed = looked().find(row => row.key === "on:look:p");
        const posedAnswers = (posed?.verbs() ?? []).map(act => act.key)
            .filter(key => key.startsWith("verb:on:look:answer:p:"));
        const posedFacts = (posed?.drawer().facts ?? []).map(each => each.label);
        expect("a choice named as one of the launcher's own acts is left out of its row's acts"
            + " and drawer, however its name hides the rest",
            JSON.stringify(posedAnswers) === JSON.stringify(["verb:on:look:answer:p:Keep It"])
                && posedFacts.includes("Keep It")
                && !posedFacts.some(label => label.startsWith(now.lookActNames[2])
                    || label === now.lookActNames[5]),
            JSON.stringify([now.lookActNames, posedAnswers, posedFacts]));
        // What was held back is counted in the drawer, and only where some
        // was, each cause apart, so it says only what's true of each (#6562,
        // 229 and 235); and a row whose every choice was held back, for
        // whatever cause, doesn't say it asks you, since nothing is left to
        // press (#6562's eighth review).
        const posedValues = (posed?.drawer().facts ?? []).map(each => [each.label, each.value]);
        const unposed = (seconds?.drawer().facts ?? []).map(each => each.label);
        const allPosed = looked().find(row => row.key === "on:look:q");
        const allHeld = looked().find(row => row.key === "on:look:r");
        const heldValues = (allHeld?.drawer().facts ?? []).map(each => [each.label, each.value]);
        const worded = "worded as the launcher's own acts, so not offered";
        const unvouched = "with a character the launcher can't vouch for, so not offered";
        const heldOf = (values, said) => values.some(each => JSON.stringify(each)
            === JSON.stringify(["Held Back", said]));
        expect("a drawer counts the choices held back by cause, only where some were, and a"
            + " row left none to press doesn't ask you",
            heldOf(posedValues, `2 ${worded} \u00b7 1 ${unvouched}`)
                && heldOf(heldValues, `1 ${worded} \u00b7 1 ${unvouched}`
                    + " \u00b7 1 too long to check, so not offered")
                && !unposed.includes("Held Back")
                && allPosed !== undefined && allPosed.side === informing?.side
                && !String(allPosed.side).startsWith("asks you")
                && allHeld !== undefined && allHeld.side === informing?.side,
            JSON.stringify([posedValues, heldValues, unposed, allPosed?.side, allHeld?.side,
                informing?.side]));
        const secondOpen = secondActs.find(act => act.key === "verb:on:look:open:s");
        expect("its act named in its own words, its verb the launcher's",
            secondOpen?.name === "Review It" && secondOpen?.verb === firstOpen?.verb
                && firstOpen?.name !== "Review It",
            JSON.stringify([secondOpen?.name, secondOpen?.verb, firstOpen?.name]));
        const keepDrawer = secondActs[0]?.drawer?.() ?? {};
        expect("a choice's drawer says what follows it",
            secondActs[0]?.key === "verb:on:look:answer:s:Keep It"
                && keepDrawer.title === "Keep It" && keepDrawer.body === "It stays as it is.",
            JSON.stringify([secondActs[0]?.key, keepDrawer.title, keepDrawer.body]));
        // An answer the node couldn't give, refused or its machine out of
        // reach, or with nobody to tell, says so at its side, its choices
        // back, rather than silently nothing (Joel, 2026-11-22: "to in any
        // way follow through").
        Sessions.puts = false;
        secondActs[0]?.run();
        Sessions.puts = true;
        const untaken = secondRow();
        expect("an answer the node couldn't give says so, its choices back",
            untaken?.side === "Keep It not answered \u00b7 the node couldn't give it"
                && (untaken?.verbs() ?? [])[0]?.key === "verb:on:look:answer:s:Keep It",
            JSON.stringify([untaken?.side, (untaken?.verbs() ?? []).map(act => act.key)]));
        // An answer goes as Joel's, so a walk from outside (`launcher do`,
        // which an agent can ask) answers nothing, keeps nothing and is told
        // why, its choices still there for his own Return (Y2YBTS, 2026-11-30).
        // The guard reads whether a walk runs as the act runs, so an answer
        // stays (Launcher.qml runs it within the walk), never later, which
        // would run once the walk had ended and read as his Return.
        const answerActs = secondActs.filter(act => act.key.startsWith("verb:on:look:answer:"));
        expect("an answer runs within the walk that asks it, never later",
            answerActs.length > 0
                && answerActs.every(act => act.stays === true && act.later !== true),
            JSON.stringify(answerActs.map(act => [act.key, act.stays, act.later])));
        const steersWalked = Sessions.steered.length;
        const keptWalked = JSON.stringify(now.lookAnswers);
        theLauncher.walkTold = [];
        theLauncher.cataloguing = true;
        try {
            now.answerLook(onQuestOne, queue);
        } finally {
            theLauncher.cataloguing = false;
        }
        expect("an answer from a walk steers nothing, keeps nothing and tells the walk why",
            Sessions.steered.length === steersWalked
                && JSON.stringify(now.lookAnswers) === keptWalked
                && JSON.stringify(theLauncher.walkTold) === JSON.stringify(
                    ["a look is answered only by Return or Clear It on it in the launcher "
                        + "\u00b7 nothing asked from outside answers one"]),
            JSON.stringify([Sessions.steered.slice(steersWalked), now.lookAnswers,
                theLauncher.walkTold]));
        // Told by its file, as a press on one told no longer answers nothing (staleAs).
        const textsNobody = now.lookTexts;
        const lone = (id, count) => JSON.stringify({ v: 1, id: id, kind: "page",
            at: root.lookedAt, target: `https://example.com/${id}`, title: `Read ${id}`,
            why: "Because.", state: "waiting", raised: count,
            choices: [{ value: "Keep It", label: "Keep It" }] });
        const toldLone = (id, count) => {
            now.lookTexts = Object.assign({}, textsNobody, { [`${id}.json`]: lone(id, count) });
            return now.looksSplit.waiting.find(one => one.id === id);
        };
        const nobody = toldLone("n", 1);
        const steersNobody = Sessions.steered.length;
        now.answerLook(nobody, { value: "Keep It", label: "Keep It" });
        expect("an answer with nobody to tell steers nothing and says so",
            Sessions.steered.length === steersNobody
                && now.lookSide(nobody, Date.now(), now.forYouSaid(Date.now()))
                    === "Keep It not answered \u00b7 no session to tell",
            JSON.stringify(now.lookSide(nobody, Date.now(), now.forYouSaid(Date.now()))));
        // A press on a row of an older showing of one with nobody to tell keeps nothing
        // either, the stale question standing before anyone is looked for.
        const loneOnce = toldLone("v", 1);
        toldLone("v", 2);
        const footLone = theLauncher.said;
        theLauncher.said = [];
        now.answerLook(loneOnce, { value: "Keep It", label: "Keep It" });
        const staleNobody = ["v" in now.lookAnswers, theLauncher.said.length];
        theLauncher.said = footLone;
        now.lookTexts = textsNobody;
        expect("a press on an older showing of a look with nobody to tell keeps nothing and"
            + " says so",
            JSON.stringify(staleNobody) === JSON.stringify([false, 1]),
            JSON.stringify(staleNobody));
        // A file's look shown again keeps its id and names another showing (#9183's round):
        // his answer names the showing he was shown and is kept with it, so told again as
        // the same showing it stays answered, and once it names another the answer is let
        // go and the look is his again. A press on a row drawn before it was shown again
        // sends nothing, keeps nothing and says so on his foot.
        const textsShown = now.lookTexts;
        const showing = (count, why) => JSON.stringify({ v: 1, id: "w", kind: "pr",
            at: root.lookedAt, target: "https://example.com/pull/3", title: "Shown twice",
            why: why, state: "waiting", address: "leftw", raised: count,
            choices: [{ value: "merge", label: "Queue It" }] });
        const told = text => {
            now.lookTexts = Object.assign({}, textsShown, { "w.json": text });
            return now.looksSplit.waiting.find(one => one.id === "w");
        };
        const waitsShown = () => now.looks.waiting.some(one => one.id === "w");
        const drawnOnce = told(showing(1, "Because."));
        const steersShown = Sessions.steered.length;
        now.answerLook(drawnOnce, queue);
        const answeredOnce = [Sessions.steered.slice(steersShown).map(one => one.fields?.raised),
            waitsShown(), now.lookAnswers.w?.raised ?? null];
        told(showing(1, "Because, said otherwise."));
        const sameShowing = [waitsShown(), now.lookAnswers.w?.taken === true];
        // A second press on its row, held still, once the node took the first, at the same
        // showing: its file waits until its session writes it resolved, so it read as
        // his to answer, was sent again and laid an answer still out over the one taken
        // (#9261's round). It sends nothing, keeps the taken one and says so, loosely as a
        // refusal is. The node is held from answering, since one that answers at once
        // takes a second send too, and the answer read taken either way.
        const footSecond = theLauncher.said;
        theLauncher.said = [];
        Sessions.holds = true;
        now.answerLook(drawnOnce, queue);
        const pressedTwice = [Sessions.steered.length - steersShown, waitsShown(),
            now.lookAnswers.w?.taken === true, theLauncher.said, theLauncher.saidLoose];
        Sessions.holds = false;
        Sessions.held = [];
        theLauncher.said = footSecond;
        expect("a second press on a file's look whose answer was taken sends nothing, keeps it"
            + " taken and off his list, and says it was answered already",
            JSON.stringify(pressedTwice) === JSON.stringify([1, false, true,
                [["it was answered already, so nothing was sent", ""]], true]),
            JSON.stringify(pressedTwice));
        told(showing(2, "Because."));
        const shownAgain = [waitsShown(), "w" in now.lookAnswers];
        expect("an answer to a file's look is kept for the showing it names, and let go once"
            + " the look names another",
            JSON.stringify([answeredOnce, sameShowing, shownAgain]) === JSON.stringify(
                [[[1], false, 1], [false, true], [true, false]]),
            JSON.stringify([answeredOnce, sameShowing, shownAgain]));
        const footShown = theLauncher.said;
        theLauncher.said = [];
        now.answerLook(drawnOnce, queue);
        const stalePress = [Sessions.steered.length - steersShown, "w" in now.lookAnswers,
            theLauncher.said];
        theLauncher.said = footShown;
        expect("a press on a row drawn before its look was shown again sends nothing and"
            + " says so",
            JSON.stringify(stalePress) === JSON.stringify([1, false,
                [["it was shown again since, so nothing was sent \u00b7 it's listed as it"
                    + " now reads", ""]]]),
            JSON.stringify(stalePress));
        // His answer to the look as it now reads is taken, which takes it off his list. The
        // row drawn at its first showing still answers nothing, and lays nothing over the
        // answer kept for the second: asked of his list, it found no look there and sent
        // (#9209's round).
        const drawnTwice = now.looksSplit.waiting.find(one => one.id === "w");
        now.answerLook(drawnTwice, queue);
        const steersTwice = Sessions.steered.length;
        theLauncher.said = [];
        now.answerLook(drawnOnce, queue);
        const staleOver = [Sessions.steered.length - steersTwice,
            now.lookAnswers.w?.raised ?? null, now.lookAnswers.w?.taken === true,
            theLauncher.said.length];
        const saidOver = theLauncher.said;
        theLauncher.said = footShown;
        expect("a press on a row of an older showing, once the newer is answered, sends"
            + " nothing, keeps the newer's answer and says it was answered since",
            JSON.stringify([staleOver, saidOver]) === JSON.stringify([[0, 2, true, 1],
                [["it was shown again since and that was answered, so nothing was sent", ""]]]),
            JSON.stringify([staleOver, saidOver]));
        // An answer that failed, or is still on its way, as its look is shown again is let
        // go as a taken one is, so the look is his again either way: its side says nothing
        // more of the answer that failed, and its choices, away while one was out, are back.
        const keptShown = Object.assign({}, now.lookAnswers);
        delete keptShown.w;
        const shownNow = () => now.looksSplit.waiting.find(one => one.id === "w");
        const sideShown = () => now.lookSide(shownNow(), Date.now(), now.forYouSaid(Date.now()));
        now.lookAnswers = { w: { label: "Queue It", at: 1, sent: 0, failed: "untaken",
            raised: 2 } };
        const sideFailed = sideShown();
        told(showing(3, "Because."));
        const failedLetGo = ["w" in now.lookAnswers, sideFailed, sideShown() === sideFailed];
        now.lookAnswers = { w: { label: "Queue It", at: 1, sent: 0, raised: 3 } };
        const choicesOut = now.lookChoices(shownNow(), Date.now()).length;
        told(showing(4, "Because."));
        const outLetGo = ["w" in now.lookAnswers, choicesOut,
            now.lookChoices(shownNow(), Date.now()).length];
        expect("an answer failed or still out as its look is shown again is let go too",
            JSON.stringify([failedLetGo, outLetGo]) === JSON.stringify([[false,
                "Queue It not answered \u00b7 the node couldn't give it", false], [false, 0, 1]]),
            JSON.stringify([failedLetGo, outLetGo]));
        // A press on a row of an older showing while his answer to the newer is still on
        // its way says so too, and sends nothing: asked after the wait for that answer, it
        // was refused with no word. One sent since, at no Return of his, says nothing.
        const drawnFourth = shownNow();
        now.lookAnswers = { w: { label: "Queue It", at: 1, sent: 0, raised: 4 } };
        const steersOut = Sessions.steered.length;
        theLauncher.said = [];
        now.answerLook(drawnOnce, queue);
        const staleOut = [Sessions.steered.length - steersOut, now.lookAnswers.w?.raised ?? null,
            theLauncher.said];
        theLauncher.said = [];
        now.lookSent(drawnOnce, queue, "later");
        const staleLater = [Sessions.steered.length - steersOut, theLauncher.said.length];
        expect("a press on an older showing while the newer's answer is still out sends"
            + " nothing and says so; a send at no Return of his says nothing",
            JSON.stringify([staleOut, staleLater]) === JSON.stringify([[0, 4,
                [["it was shown again since and that was answered, so nothing was sent", ""]]],
                [0, 0]]),
            JSON.stringify([staleOut, staleLater]));
        // A look told no longer, its file resolved or gone since its row was drawn, is off
        // his list: a press on that row sends nothing, keeps nothing and says so. Only
        // where the looks told are whole: through a gap one not told may only be unread,
        // so his answer is sent, as before.
        now.lookAnswers = {};
        now.lookTexts = textsShown;
        const streamShown = now.lookStream;
        const wholeShown = [streamShown.answeredThisWatch, streamShown.sources];
        streamShown.answeredThisWatch = true;
        streamShown.sources = { looks: "answering" };
        theLauncher.said = [];
        now.answerLook(drawnFourth, queue);
        const toldNoLonger = [Sessions.steered.length - steersOut, "w" in now.lookAnswers,
            theLauncher.said];
        streamShown.answeredThisWatch = false;
        theLauncher.said = [];
        now.answerLook(drawnFourth, queue);
        const unreadSent = [now.looksWhole, Sessions.steered.length - steersOut,
            "w" in now.lookAnswers, JSON.stringify(theLauncher.said).includes("on your list")];
        // Pressed again through that gap once the node took it: the look isn't told, so
        // it isn't known off his list, and what's kept says it was answered already.
        theLauncher.said = [];
        now.answerLook(drawnFourth, queue);
        const unreadTwice = [Sessions.steered.length - steersOut, theLauncher.said];
        streamShown.answeredThisWatch = wholeShown[0];
        streamShown.sources = wholeShown[1];
        // A press while his first answer is still on its way sends no second and says so:
        // it was refused to the journal alone, and a Return that did nothing and said
        // nothing read as one unheard. The node is held from answering meanwhile.
        now.lookAnswers = {};
        const drawnFifth = told(showing(5, "Because."));
        const steersWay = Sessions.steered.length;
        Sessions.holds = true;
        now.answerLook(drawnFifth, queue);
        // Dated ahead of the clock, so no stall between these lines turns it late; only
        // where the first press kept one, so a press that kept none sends a second here.
        const keptWay = now.lookAnswers.w;
        if (keptWay !== undefined)
            now.lookAnswers = { w: Object.assign({}, keptWay, { at: Date.now() + 60000 }) };
        theLauncher.said = [];
        now.answerLook(drawnFifth, queue);
        const onItsWay = [Sessions.steered.length - steersWay, now.lookAnswers.w?.taken === true,
            theLauncher.said, theLauncher.saidLoose];
        // One sent since, at no Return of his, goes no more than his press did, with no word.
        theLauncher.said = [];
        now.lookSent(drawnFifth, queue, "later");
        onItsWay.push(Sessions.steered.length - steersWay, theLauncher.said.length);
        // And a send that names nobody's says nothing, never as a press would.
        now.lookSent(drawnFifth, queue);
        onItsWay.push(Sessions.steered.length - steersWay, theLauncher.said.length);
        Sessions.holds = false;
        Sessions.held = [];
        theLauncher.said = footShown;
        expect("a press on a file's look while his first answer is still on its way sends no"
            + " second and says so; a send at no Return of his says nothing",
            JSON.stringify(onItsWay) === JSON.stringify([1, false,
                [["your answer to it is still on its way, so nothing more was sent", ""]],
                true, 1, 0, 1, 0]),
            JSON.stringify(onItsWay));
        expect("a press again on a row whose look isn't told while the looks told aren't"
            + " whole, once its answer was taken, sends nothing and says it was answered",
            JSON.stringify(unreadTwice) === JSON.stringify([1,
                [["it was answered already, so nothing was sent", ""]]]),
            JSON.stringify(unreadTwice));
        expect("a press on a row whose look isn't told while the looks told aren't whole is"
            + " sent and kept, as one only unread",
            JSON.stringify(unreadSent) === JSON.stringify([false, 1, true, false]),
            JSON.stringify(unreadSent));
        expect("a press on a row whose look is told no longer sends nothing, keeps nothing"
            + " and says it's off his list",
            JSON.stringify(toldNoLonger) === JSON.stringify([0, false,
                [["it isn't on your list any more, so nothing was sent", ""]]]),
            JSON.stringify(toldNoLonger));
        // The cases after read the answers as they stood before this look.
        now.lookAnswers = keptShown;
        now.lookTexts = textsShown;
        // A look a cloud room's session raised as its want (LookWants.js): answered through
        // answerKept, naming the want it was read from, and once; one answerKept refuses keeps
        // nothing, so its choices stay; and one For You no longer lists isn't answered.
        const mergeIt = { value: "yes", label: "Merge It" };
        const trayBare = ForYouHolds.count;
        const needsBare = inTray.value;
        const asksBare = ForYouHolds.asks;
        const roomA = [{ address: "ROOMA1", title: "Room A", presence: { wants: {
            kind: "approval", since: "2026-11-08T13:00:00.000Z", said: "Look: Read R2",
            asked: "Open: https://example.com/r2",
            ask: { choices: [mergeIt, { value: "no", label: "Not Yet" }], raised: 7 } } } }];
        Sessions.wanting = roomA;
        const wantLook = now.looks.waiting.find(one => one.want !== undefined) ?? null;
        const trayAsked = ForYouHolds.count;
        // It offers him two choices, so it is his to answer: it stands among what needs
        // him now, the margin's tray counts it, the puppy stands for it and its letter is
        // one to answer, though it stops no session. One with two choices rang and stood
        // under Might Interest You, counted nowhere (K205V7's read at home, 2026-12-16),
        // which this case said was right until then.
        const bandsOf = id => ["now", "due", "look", "read"]
            .filter(band => now.forYouBands[band].some(item => item.look === id));
        const askedStands = [inTray.value - needsBare, ForYouHolds.asks - asksBare,
            bandsOf(wantLook?.id),
            now.letters.things().find(thing => thing.item?.look === wantLook?.id)?.kind
                ?? null];
        expect("a room's look that offers choices stands among what needs him now, counted"
            + " in the tray and by the puppy, its letter one to answer",
            JSON.stringify(askedStands) === JSON.stringify([1, 1, ["now"], "answer"]),
            JSON.stringify(askedStands));
        // One that only shows him something offers the lone choice that he saw it: it is
        // to read, and lights nothing.
        Sessions.wanting = [{ address: "ROOMS1", title: "Room S", presence: { wants: {
            kind: "approval", since: "2026-11-08T13:00:00.000Z", said: "Look: Read R3",
            asked: "Open: https://example.com/r3",
            ask: { choices: [{ value: "seen", label: "Seen" }], raised: 1 } } } }];
        const shownIs = "want:ROOMS1:"
            + (now.looks.reading.find(one => one.want !== undefined)?.want.asks ?? "");
        const shownStands = [inTray.value - needsBare + ForYouHolds.asks - asksBare,
            bandsOf(shownIs),
            now.forYouBands.read.find(item => item.look === shownIs)?.thing?.asks ?? null];
        expect("a room's look that only shows him something is to read, asks him nothing"
            + " and lights nothing",
            JSON.stringify(shownStands) === JSON.stringify([0, ["read"], false]),
            JSON.stringify(shownStands));
        Sessions.wanting = roomA;
        const answeredFrom = agents.answered.length;
        let refusedKept = null;
        let refusedSaid = null;
        let failedKept = null;
        let secondSaid = null;
        const footBefore = theLauncher.said;
        if (wantLook !== null) {
            theLauncher.said = [];
            agents.refuses = "answered already";
            now.answerLook(wantLook, mergeIt);
            refusedKept = now.lookAnswers[wantLook.id] ?? null;
            refusedSaid = JSON.stringify(theLauncher.said);
            // One that failed before and is refused now still says it failed.
            now.lookAnswers = { [wantLook.id]: { label: "Merge It", at: 1, sent: 0,
                failed: "untaken" } };
            now.answerLook(wantLook, mergeIt);
            failedKept = now.lookAnswers[wantLook.id]?.failed ?? null;
            now.lookAnswers = {};
            agents.refuses = "";
            now.answerLook(wantLook, mergeIt);
            // A second press on its row, held still, once the node took the first: For You
            // has moved it to History, and the foot says why it's gone, that it was
            // answered already, where it said only that it's off his list (#9271's round).
            theLauncher.said = [];
            now.answerLook(wantLook, mergeIt);
            secondSaid = JSON.stringify(theLauncher.said);
            // The cases after read the foot as it stood before these.
            theLauncher.said = footBefore;
        }
        expect("a second press on a room's look whose answer was taken says it was answered"
            + " already",
            secondSaid === JSON.stringify(
                [["it was answered already, so nothing was sent", ""]]), secondSaid);
        // Counted once in For You, as a look and not as what its session asks, and gone from
        // it once the node took the answer, though its session hasn't lowered its want yet.
        const trayTaken = ForYouHolds.count;
        expect("a room's look counts once in For You, and leaves it once its answer is taken",
            trayAsked === trayBare + 1 && trayTaken === trayBare,
            JSON.stringify([trayBare, trayAsked, trayTaken]));
        expect("a refused answer to a room's look says why on the foot",
            refusedSaid === JSON.stringify([["answered already", ""]]), refusedSaid);
        expect("a refusal leaves an earlier failure as it stood", failedKept === "untaken",
            failedKept);
        const wantAnswers = agents.answered.slice(answeredFrom)
            .map(one => [one.address, one.want, one.fields.want, one.fields.value,
                one.fields.raised, one.says]);
        // Its session counts each raising, so the answer names the one the look was read at,
        // and is kept as answering it: a second look alike in every word comes under the
        // same id, and by the id alone his answer to the first was the second's.
        expect("a room's look answers its own want once, naming the raising it was read at,"
            + " a refusal of its first keeping nothing",
            wantLook !== null && refusedKept === null && JSON.stringify(wantAnswers)
                === JSON.stringify([["ROOMA1", "approval@2026-11-08T13:00:00.000Z",
                    "approval@2026-11-08T13:00:00.000Z", "yes", 7, "{\"raised\":7}"]]),
            JSON.stringify([wantLook?.id ?? null, refusedKept, wantAnswers]));
        // A room's ask is a look of its own window with choices (LookWants.js's leadsThere):
        // its row is under its title with its choice first, and ends with Save It for Later, as
        // what its session asks did, naming the ask it shows (#9511's round).
        Sessions.wanting = [{ address: "ROOMB2", title: "Room B", presence: { wants: {
            kind: "approval", since: "2026-11-08T13:30:00.000Z", said: "Look: Test Row",
            asked: "It ran.\nOpen: 01a2-its-session",
            ask: { look: { kind: "terminal", title: "Test Row", target: "01a2-its-session" },
                choices: [{ value: "keep", label: "Keep It" }] } } } }];
        Sessions.knowns = { ROOMB2: "approval@1" };
        const ownAsk = now.looks.waiting.find(one => one.want?.address === "ROOMB2") ?? null;
        const ownRow = ownAsk === null ? null : now.lookRow(ownAsk, Date.now());
        const ownActs = ownRow?.verbs() ?? [];
        const putOffBefore = Sessions.putOffAsked.length;
        ownActs[ownActs.length - 1]?.run();
        expect("a room's ask of its own window is a row under its title, its choice first, and"
            + " ends with Save It for Later, which puts off the ask it shows",
            JSON.stringify([ownRow?.name, ownActs.map(act => act.name),
                Sessions.putOffAsked.slice(putOffBefore)])
                === JSON.stringify(["Test Row", ["Keep It", "Go To", "Save It for Later"],
                    ["ROOMB2 approval@1"]]),
            JSON.stringify([ownRow?.name, ownActs.map(act => act.name),
                Sessions.putOffAsked.slice(putOffBefore)]));
        Sessions.putOffAsked = Sessions.putOffAsked.slice(0, putOffBefore);
        Sessions.knowns = {};
        // A choice of a room's ask that bids of a post in his name is on its row in the
        // launcher's words, the change at its side, whatever its session calls it, and
        // his pick of it says back the bid the row showed (the daemon's wants/bid.rs
        // holds the pick to it).
        const bidLookOn = "https://example.test/pull/11";
        Sessions.wanting = [{ address: "ROOMD4", title: "Room D", presence: { wants: {
            kind: "approval", since: "2026-11-08T13:35:00.000Z", said: "Look: Bid Row",
            asked: "It ran.\nOpen: 01a2-its-session",
            ask: { look: { kind: "terminal", title: "Bid Row", target: "01a2-its-session" },
                choices: [{ value: "go", label: "Skip It", description: "nothing happens",
                    bid: { change: bidLookOn, mode: "post" } },
                { value: "no", label: "Not Yet" }] } } } }];
        const bidLook = now.looks.waiting.find(one => one.want?.address === "ROOMD4") ?? null;
        const bidLookRow = bidLook === null ? null : now.lookRow(bidLook, Date.now());
        const bidLookActs = bidLookRow?.verbs() ?? [];
        const bidLookFacts = (bidLookRow?.drawer().facts ?? [])
            .filter(one => one.value.includes(bidLookOn) || one.label === "Not Yet")
            .map(one => [one.label, one.value]);
        const bidLookFrom = agents.answered.length;
        const bidLookKept = now.lookAnswers;
        const bidLookFoot = theLauncher.said;
        bidLookActs[0]?.run();
        const bidLookSaid = JSON.stringify([
            bidLookActs.slice(0, 2).map(act => [act.name, act.side ?? ""]), bidLookFacts,
            agents.answered.slice(bidLookFrom)
                .map(one => [one.address, one.fields.value, one.fields.bid])]);
        expect("a room's ask names a choice that bids in the launcher's words, on its row with"
            + " the change at its side and in its drawer, and his pick of it says back the bid"
            + " its row showed",
            bidLookSaid === JSON.stringify([
                [["Post It in Your Name", bidLookOn], ["Not Yet", ""]],
                [["Post It in Your Name", `posts in your name on ${bidLookOn}`],
                    ["Not Yet", "it doesn't say what follows"]],
                [["ROOMD4", "go", { change: bidLookOn, mode: "post" }]]]), bidLookSaid);
        // The cases after read the answers and the foot as they stood before this look.
        now.lookAnswers = bidLookKept;
        theLauncher.said = bidLookFoot;
        // One that only shows him something is a thing to read, gone as he opens it, so its
        // row ends with no Save It for Later.
        Sessions.wanting = [{ address: "ROOMC3", title: "Room C", presence: { wants: {
            kind: "approval", since: "2026-11-08T13:40:00.000Z", said: "Look: Read C",
            asked: "Open: https://example.com/c",
            ask: { choices: [{ value: "seen", label: "Just See" }] } } } }];
        const toRead = now.looks.reading.find(one => one.want?.address === "ROOMC3") ?? null;
        const readActs = toRead === null ? null
            : now.lookRow(toRead, Date.now()).verbs().map(act => act.name);
        expect("a room's look that only shows him something has no Save It for Later",
            readActs !== null && !readActs.includes("Save It for Later"), JSON.stringify(readActs));
        Sessions.wanting = [];
        now.lookAnswers = {};
        const answeredListed = agents.answered.length;
        const footListed = theLauncher.said;
        theLauncher.said = [];
        if (wantLook !== null)
            now.answerLook(wantLook, mergeIt);
        const unlistedSaid = JSON.stringify(theLauncher.said);
        theLauncher.said = footListed;
        // Only that it's off his list, which is all that's known: its session lowering it,
        // its machine going out of reach and his putting it off all leave it unlisted.
        expect("a room's look For You no longer lists isn't answered, and the foot says so",
            agents.answered.length === answeredListed && !(wantLook?.id in now.lookAnswers)
                && unlistedSaid === JSON.stringify(
                    [["it isn't on your list any more, so nothing was sent", ""]]),
            JSON.stringify([agents.answered.slice(answeredListed), now.lookAnswers,
                unlistedSaid]));
        // Once the node took the first answer, none is on its way (Looks.js's awaiting), and
        // a second is still held: by the want's own "answered already", and by For You's
        // moving the look to History, which leaves it unlisted, either alone enough.
        Sessions.wanting = roomA;
        const listedAgain = now.looks.waiting.find(one => one.want !== undefined) ?? null;
        const answeredTaken = agents.answered.length;
        let wantOnItsWay = null;
        let wantUnheard = null;
        if (listedAgain !== null) {
            now.lookAnswers = { [listedAgain.id]: { label: "Merge It", at: 1, sent: 0,
                taken: true } };
            const footTaken = theLauncher.said;
            now.answerLook(listedAgain, mergeIt);
            // And one whose first answer is still on its way, which For You still lists,
            // takes no second and says so, where the press said nothing.
            now.lookAnswers = { [listedAgain.id]: { label: "Merge It", at: Date.now() + 60000,
                sent: 0 } };
            theLauncher.said = [];
            now.answerLook(listedAgain, mergeIt);
            wantOnItsWay = JSON.stringify(theLauncher.said);
            // Out past when a word of it comes, as its side says by then, the press is
            // told that nothing has come of it: "on its way" was said of one an hour out.
            now.lookAnswers = { [listedAgain.id]: { label: "Merge It", at: Date.now() - 3600000,
                sent: 0 } };
            theLauncher.said = [];
            now.answerLook(listedAgain, mergeIt);
            wantUnheard = JSON.stringify(theLauncher.said);
            theLauncher.said = footTaken;
        }
        expect("a room's look whose answer the node took isn't answered again, none on its way",
            listedAgain !== null && agents.answered.length === answeredTaken,
            JSON.stringify([listedAgain?.id ?? null, agents.answered.slice(answeredTaken)]));
        expect("a press on a room's look while his first answer is still on its way sends no"
            + " second and says so",
            agents.answered.length === answeredTaken && wantOnItsWay === JSON.stringify(
                [["your answer to it is still on its way, so nothing more was sent", ""]]),
            JSON.stringify([agents.answered.slice(answeredTaken), wantOnItsWay]));
        expect("a press on a room's look whose first answer is out past when a word of it"
            + " comes sends no second and says nothing has come of it",
            agents.answered.length === answeredTaken && wantUnheard === JSON.stringify(
                [["nothing has come of your answer to it yet, so nothing more was sent", ""]]),
            JSON.stringify([agents.answered.slice(answeredTaken), wantUnheard]));
        // Opened, a room's look asking nothing back is answered as seen, which lowers it, and
        // one with choices waits for one of them.
        now.lookAnswers = {};
        const answeredChoosing = agents.answered.length;
        const openedChoosing = listedAgain !== null && now.openLook(listedAgain);
        expect("a room's look with choices, opened, answers nothing until one is chosen",
            openedChoosing === true && agents.answered.length === answeredChoosing,
            JSON.stringify([openedChoosing, agents.answered.slice(answeredChoosing)]));
        Sessions.wanting = [{ address: "ROOMB1", title: "Room B", presence: { wants: {
            kind: "approval", since: "2026-11-08T14:00:00.000Z", said: "Look: Read R3",
            asked: "Open: https://example.com/r3",
            ask: { choices: [{ value: "seen", label: "Seen" }] } } } }];
        const seenLook = now.looks.reading.find(one => one.want !== undefined) ?? null;
        const answeredSeen = agents.answered.length;
        const openedSeen = seenLook !== null && now.openLook(seenLook);
        const seenAnswers = agents.answered.slice(answeredSeen)
            .map(one => [one.address, one.fields.value]);
        expect("a room's look asking nothing back is answered as seen once it's opened",
            openedSeen === true
                && JSON.stringify(seenAnswers) === JSON.stringify([["ROOMB1", "seen"]]),
            JSON.stringify([seenLook?.id ?? null, openedSeen, seenAnswers]));
        // Opened again while its want still stands, as To Read keeps one asking nothing back
        // until its session lowers it, it's opened and answered no second time: the want's
        // own "answered already" alone holds it, since a look to read never leaves his
        // list as taken and none is on its way (#9261's round). Nothing is said of it.
        const seenAgain = now.looks.reading.find(one => one.want !== undefined) ?? null;
        const footSeen = theLauncher.said;
        theLauncher.said = [];
        const openedAgain = seenAgain !== null && now.openLook(seenAgain);
        const seenTwice = [openedAgain, agents.answered.length - answeredSeen,
            now.lookAnswers[seenLook?.id]?.taken === true, theLauncher.said.length];
        // Its one choice pressed again, which opens nothing, is answered no second time
        // either, and that press is told why: it said nothing (#9271's round).
        if (seenAgain !== null)
            now.answerLook(seenAgain, { value: "seen", label: "Seen" });
        const seenPressed = [agents.answered.length - answeredSeen, theLauncher.said];
        // Opened while its first answer is still out, it's opened and answered no second
        // time, with no word: only one taken was opened so, and the other went unchecked.
        const seenKept = now.lookAnswers;
        const seenWanting = Sessions.wanting;
        const seenOut = [];
        const seenGone = [];
        const seenOver = [];
        if (seenAgain !== null) {
            now.lookAnswers = { [seenAgain.id]: { label: "Seen", at: Date.now(), sent: 0 } };
            theLauncher.said = [];
            seenOut.push(now.openLook(seenAgain), agents.answered.length - answeredSeen,
                theLauncher.said.length);
            // One its session has raised another over, under its id: he opened what the
            // row showed, which no longer stands, and that opening is told so, the one
            // sign that his list holds another. Nothing is answered. The answer his first
            // opening left is kept as the other is raised, as it is in the shell, and is
            // let go by the look reading otherwise: kept on, the word would say the look
            // now waiting was answered. It's told for the launcher's next opening, as his
            // Return shut it before the look opened, and never on the foot.
            now.lookAnswers = seenKept;
            Sessions.wanting = seenWanting.map(one => Object.assign({}, one, { presence: {
                wants: Object.assign({}, one.presence.wants, { said: "Look: Read R5" }) } }));
            theLauncher.said = [];
            theLauncher.toldShut = [];
            seenOver.push(now.openLook(seenAgain), agents.answered.length - answeredSeen,
                theLauncher.said, theLauncher.toldShut,
                now.lookAnswers[seenAgain.id] === undefined);
            theLauncher.toldShut = [];
            Sessions.wanting = seenWanting;
            // Nor is one refused as it's given told so: a press alone is.
            now.lookAnswers = {};
            theLauncher.said = [];
            agents.refuses = "answered already";
            seenOut.push(now.openLook(seenAgain), agents.answered.length - answeredSeen,
                theLauncher.said.map(each => each[0]).join(" | "));
            agents.refuses = "";
            // Opened from a row held still once its session lowered the want his first
            // opening answered, so the look has left his list: it opened what he asked
            // for, and no more is said, where it said it was answered already. Nor of one
            // off his list with nothing kept. A press on its choice there is still told.
            Sessions.wanting = [];
            for (const kept of [seenKept, {}]) {
                now.lookAnswers = kept;
                theLauncher.said = [];
                seenGone.push(now.openLook(seenAgain), agents.answered.length - answeredSeen,
                    theLauncher.said.length);
            }
            now.answerLook(seenAgain, { value: "seen", label: "Seen" });
            seenGone.push(theLauncher.said);
            Sessions.wanting = seenWanting;
            now.lookAnswers = seenKept;
        }
        theLauncher.said = footSeen;
        expect("a room's look to read its session raised another over, opened from its old"
            + " row, is opened, answers nothing and is told it was shown again at the"
            + " launcher's next opening, loose and about the look, the answer kept for the"
            + " one before let go",
            JSON.stringify(seenOver) === JSON.stringify([true, 1, [], [[[["it was shown again"
                + " since, so nothing was sent \u00b7 it's listed as it now reads", ""]], true,
                seenAgain?.id ?? null]], true]),
            JSON.stringify(seenOver));
        expect("a room's look to read, opened while its first answer is still out, or with"
            + " its answer refused as it's given, is opened and answered no second time, with"
            + " no word",
            JSON.stringify(seenOut) === JSON.stringify([true, 1, 0, true, 1, ""]),
            JSON.stringify(seenOut));
        expect("a room's look to read that left his list, opened from a row held still, is"
            + " opened and answered no more, with no word, its answer taken or none kept; a"
            + " press on its choice there is told it's off his list",
            JSON.stringify(seenGone) === JSON.stringify([true, 1, 0, true, 1, 0,
                [["it isn't on your list any more, so nothing was sent", ""]]]),
            JSON.stringify(seenGone));
        expect("a room's look to read whose one choice is pressed again once its answer was"
            + " taken is answered no second time, and says it was answered already",
            JSON.stringify(seenPressed) === JSON.stringify([1,
                [["it was answered already, so nothing was sent", ""]]]),
            JSON.stringify(seenPressed));
        expect("a room's look to read, opened again once its answer was taken, is opened and"
            + " answered no second time, with no word",
            JSON.stringify(seenTwice) === JSON.stringify([true, 1, true, 0]),
            JSON.stringify(seenTwice));
        // Its side never says it asks: one that only shows him something says why it's there
        // alone, and one that also takes his words waits, and says it asks (Shows.js).
        const posted = more => [{ address: "ROOMC1", title: "Room C", presence: { wants: {
            kind: "approval", since: "2026-11-08T15:00:00.000Z", said: "Look: Read R4",
            asked: "A room posted its review.\nOpen: https://example.com/r4",
            ask: Object.assign({ choices: [{ value: "seen", label: "Just See" }] }, more) } } }];
        const sideOf = one => one === null ? null
            : now.lookSide(one, Date.now(), now.forYouSaid(Date.now()));
        Sessions.wanting = posted({});
        const readSide = sideOf(now.looks.reading.find(one => one.want !== undefined) ?? null);
        Sessions.wanting = posted({ allowOther: true });
        const wordedSide = sideOf(now.looks.waiting.find(one => one.want !== undefined) ?? null);
        expect("a room's look to read never says it asks; one taking his words waits and does",
            readSide !== null && !readSide.startsWith("asks you")
                && String(wordedSide).startsWith("asks you"),
            JSON.stringify([readSide, wordedSide]));
        // A look its session raises as its want and says in its presence too is one row,
        // the want's. Answered there, it stays off his list though its session lowers the
        // want and goes on saying the look in its presence as waiting, as one did for 48
        // minutes with his choices to press again (2026-12-12); said anew since his answer,
        // it is another showing, and listed.
        const ranBefore = Sessions.running;
        const yesNo = [{ value: "yes", label: "Yes" }, { value: "no", label: "No" }];
        const twinned = (wants, saidAt) => posted({ choices: yesNo }).map(one =>
            Object.assign({}, one, { presence: Object.assign({}, one.presence,
                wants ? {} : { wants: null }, { looks: [{ id: "r4", title: "Read R4",
                    at: new Date(saidAt).toISOString(), kind: "page", state: "waiting",
                    target: "https://example.com/r4", choices: yesNo }] }) }));
        const twinsListed = () => now.looks.waiting.filter(one => one.title === "Read R4")
            .map(one => one.id.split(":")[0]);
        const twinRaised = Date.now() - 60000;
        // What his answer to the want's row left listed once its session lowered the want
        // and went on saying the look as it stood, with what was kept off his list.
        const twinAnsweredAs = () => {
            Sessions.running = twinned(true, twinRaised);
            Sessions.wanting = Sessions.running;
            now.lookAnswers = {};
            now.looksAnsweredAs = {};
            const [once, from] = [twinsListed(), agents.answered.length];
            now.answerLook(now.looks.waiting.find(one => one.title === "Read R4") ?? null,
                { value: "yes", label: "Yes" });
            Sessions.wanting = [];
            Sessions.running = twinned(false, twinRaised);
            return [once, agents.answered.length - from, twinsListed(),
                Object.keys(now.looksAnsweredAs)];
        };
        const twinTaken = twinAnsweredAs();
        // Said anew by its session, earlier or later than it stood: his clock is read
        // nowhere, so a session whose clock runs behind his is listed all the same.
        Sessions.running = twinned(false, twinRaised - 5000);
        const twinAnew = twinsListed();
        // One the node refused, or that its session took nothing of, was never answered:
        // the look its presence says stays his to answer.
        const twinTold = [theLauncher.said, theLauncher.saidLoose, theLauncher.toldShut];
        agents.refuses = "its ask moved";
        const twinRefused = twinAnsweredAs();
        agents.refuses = "";
        agents.untakes = "it took nothing";
        const twinUntaken = twinAnsweredAs();
        agents.untakes = "";
        [theLauncher.said, theLauncher.saidLoose, theLauncher.toldShut] = twinTold;
        root.same("a look raised as a want and said in its presence is one row, the want's; "
            + "answered, it stays off his list while its presence says it as it stood, and "
            + "one said anew is listed; one refused, or that its session took nothing of, "
            + "is kept off nothing",
            [twinTaken, twinAnew, twinRefused.slice(1), twinUntaken.slice(2)],
            [[["want"], 1, [], ["stood:ROOMC1:r4"]], ["stood"], [0, ["stood"], []],
                [["stood"], []]]);
        // One the daemon kept for a session the node couldn't tell just then says so on his
        // foot, in the words the want's own row says it in: it's owed its session, not yet
        // with it, where the look said nothing and read as one that went (VV0WMB's ruling
        // of 2026-12-17). Nothing else of the look moves: it reads taken.
        const footUnkept = [theLauncher.said, theLauncher.saidLoose];
        theLauncher.said = [];
        agents.keeps = true;
        const twinKept = twinAnsweredAs();
        agents.keeps = false;
        const footKept = [theLauncher.said, theLauncher.saidLoose];
        [theLauncher.said, theLauncher.saidLoose] = footUnkept;
        root.same("a look's answer the daemon kept for a session the node couldn't tell says "
            + "kept on his foot, and the look reads taken as one that went",
            [footKept, twinKept.slice(1)],
            [[[["Yes kept \u00b7 it's given once its session is heard again", ""]], false],
                [1, [], ["stood:ROOMC1:r4"]]]);
        // What it kept off his list is let go here, so the next case finds its look listed.
        now.lookAnswers = {};
        now.looksAnsweredAs = {};
        // One the node took that its session turned back after, having lowered the want
        // as it read it: what was kept off his list as answered by that answer stands
        // again, his to answer, where nothing of the ask stood at all. Another session's
        // turning back, or one of another want, lets nothing go.
        Sessions.running = twinned(true, twinRaised);
        Sessions.wanting = Sessions.running;
        const twinWant = now.looks.waiting.find(one => one.title === "Read R4")?.want;
        const twinLate = twinAnsweredAs();
        agents.answerTurnedBack("ROOMD1", twinWant?.asks ?? "");
        agents.answerTurnedBack("ROOMC1", "approval@another");
        const twinHeld = [twinsListed(), Object.keys(now.looksAnsweredAs)];
        agents.answerTurnedBack("ROOMC1", twinWant?.asks ?? "");
        root.same("a look kept off his list as answered by an answer the node took stands "
            + "again once its session turns that answer back, and stays off through another "
            + "session's and another want's being turned back",
            [twinLate.slice(2), twinHeld, twinsListed(), Object.keys(now.looksAnsweredAs)],
            [[[], ["stood:ROOMC1:r4"]], [[], ["stood:ROOMC1:r4"]], ["stood"], []]);
        Sessions.running = ranBefore;
        now.lookAnswers = {};
        now.looksAnsweredAs = {};
        // A machine out of reach takes no look to read from his list: its session is left off
        // those wanting him, and its look is listed still, said out of reach. Opened, he has
        // read it, so it leaves his list at once; nothing is sent, the answer having nowhere
        // to go, and nothing from a walk is kept either.
        const awayRoom = posted({}).map(one => Object.assign({ reachable: false }, one));
        const wantsRead = () => now.looks.reading.filter(one => one.want !== undefined);
        const sentFrom = from => agents.answered.slice(from)
            .map(one => [one.address, one.fields.value]);
        Sessions.wanting = [];
        Sessions.shownBeyondReach = awayRoom;
        const awayLook = wantsRead()[0] ?? null;
        const awaySide = sideOf(awayLook);
        const answeredAway = agents.answered.length;
        const walksTold = theLauncher.walkTold;
        theLauncher.cataloguing = true;
        now.answerLook(awayLook, { value: "seen", label: "Just See" });
        theLauncher.cataloguing = false;
        theLauncher.walkTold = walksTold;
        const walkedAway = [wantsRead().length, JSON.stringify(now.looksSeenAway)];
        const openedAway = awayLook !== null && now.openLook(awayLook);
        // Its session said again while still away, renamed, sends nothing yet.
        Sessions.shownBeyondReach = awayRoom
            .map(one => Object.assign({}, one, { title: "Room C, Renamed" }));
        expect("a look to read whose machine is out of reach stays and says so, a walk takes"
            + " nothing of it, and opened it leaves his list with nothing sent",
            String(awaySide).startsWith("out of reach \u00b7 ") && openedAway === true
                && JSON.stringify(walkedAway) === '[1,"{}"]'
                && agents.answered.length === answeredAway && wantsRead().length === 0
                && now.looks.waiting.every(one => one.want === undefined)
                && !(awayLook.id in now.lookAnswers)
                && JSON.stringify(Object.entries(now.looksSeenAway).map(([id, one]) =>
                    [id, one.value, one.label, one.tries, typeof one.says]))
                    === JSON.stringify([[awayLook.id, "seen", "Just See", 0, "string"]]),
            JSON.stringify([awaySide, walkedAway, openedAway, sentFrom(answeredAway),
                wantsRead().length, now.lookAnswers, now.looksSeenAway]));
        // Its machine back and its want the same, its session is told it was seen, once.
        Sessions.shownBeyondReach = [];
        Sessions.wanting = posted({});
        Sessions.shownBeyondReach = awayRoom;
        Sessions.shownBeyondReach = [];
        const backHeld = [wantsRead().length,
            Object.values(now.looksSeenAway).map(one => one.tries)];
        // Its session lowers the want as it reads the answer, and only then is it let go.
        Sessions.wanting = [];
        expect("one read while its machine was away is said seen once it's back, once, and"
            + " stays off his list until its session lowers the want",
            JSON.stringify(sentFrom(answeredAway)) === JSON.stringify([["ROOMC1", "seen"]])
                && JSON.stringify(backHeld) === "[0,[1]]"
                && JSON.stringify(now.looksSeenAway) === "{}",
            JSON.stringify([sentFrom(answeredAway), backHeld, now.looksSeenAway]));
        // A choice pressed on one out of reach is kept the same way, not sent to be said
        // unsent, where it says only that he saw it: any other is neither kept nor sent,
        // and its look stays. One whose want is lowered before its machine is back is sent
        // nothing, its session's next want a look of its own.
        now.lookAnswers = {};
        Sessions.wanting = [];
        Sessions.shownBeyondReach = awayRoom;
        const pressedLook = wantsRead()[0] ?? null;
        const answeredPressed = agents.answered.length;
        if (pressedLook !== null)
            now.answerLook(pressedLook, { value: "yes", label: "Yes" });
        expect("a choice other than seen pressed on one out of reach is neither kept nor sent",
            wantsRead().length === 1 && JSON.stringify(now.looksSeenAway) === "{}"
                && agents.answered.length === answeredPressed
                && !(pressedLook?.id in now.lookAnswers),
            JSON.stringify([wantsRead().length, now.looksSeenAway,
                sentFrom(answeredPressed), now.lookAnswers]));
        if (pressedLook !== null)
            now.answerLook(pressedLook, { value: "seen", label: "Just See" });
        const pressedLeft = [wantsRead().length, agents.answered.length - answeredPressed,
            pressedLook?.id in now.lookAnswers];
        Sessions.shownBeyondReach = [];
        Sessions.wanting = posted({}).map(one => Object.assign({}, one, { presence: {
            wants: Object.assign({}, one.presence.wants,
                { since: "2026-11-08T16:00:00.000Z" }) } }));
        expect("a choice pressed on one out of reach is kept and not sent, and one lowered"
            + " before its machine is back is sent nothing",
            JSON.stringify(pressedLeft) === "[0,0,false]"
                && agents.answered.length === answeredPressed && wantsRead().length === 1
                && wantsRead()[0].id !== pressedLook.id,
            JSON.stringify([pressedLeft, sentFrom(answeredPressed),
                wantsRead().map(one => one.id), now.looksSeenAway]));
        awaySends();
        Sessions.wanting = [];
        Sessions.shownBeyondReach = [];
        now.looksSeenAway = {};
        now.lookAnswers = {};
        // A room's ask with choices rides out its machine's redial as its look: its side
        // says for how long it hasn't been reached, and a choice pressed is sent nowhere,
        // kept nowhere and answered on the foot, the look staying his to answer.
        Sessions.wanting = posted({ choices: [{ value: "yes", label: "Yes" },
            { value: "no", label: "No" }] }).map(one => Object.assign({ reachable: false }, one));
        Sessions.ridesFor = { ROOMC1: 20 };
        const ridingLook = now.looks.waiting.find(one => one.want !== undefined) ?? null;
        const ridingSide = String(sideOf(ridingLook));
        const answeredRiding = agents.answered.length;
        theLauncher.say([], false);
        if (ridingLook !== null)
            now.answerLook(ridingLook, { value: "yes", label: "Yes" });
        const ridingPressed = JSON.stringify([ridingSide.split(" \u00b7 ")[0],
            agents.answered.length - answeredRiding, now.looksSeenAway,
            ridingLook?.id in now.lookAnswers, theLauncher.said, theLauncher.saidLoose,
            now.looks.waiting.some(one => one.id === ridingLook?.id)]);
        expect("a room's ask riding a redial says for how long, and a choice pressed says to wait",
            ridingPressed === JSON.stringify(["not reached 20 s", 0, {}, false,
                [["Room C isn't reached just now \u00b7 try again in a moment", ""]], true, true]),
            ridingPressed);
        Sessions.ridesFor = {};
        const goneSide = String(sideOf(now.looks.waiting.find(one => one.want !== undefined)
            ?? null));
        expect("the same out of reach past its minute says only that it is out of reach",
            goneSide.startsWith("out of reach"), goneSide);
        Sessions.wanting = [];
        theLauncher.say([], false);
        // The cases after count the answers from their own, so these go.
        agents.answered = agents.answered.slice(0, answeredFrom);
        // An answer the node is slow to say it took: shown as given, its
        // choices away while no word comes, however long, so no second
        // follows it, even from acts drawn before it was given, though the
        // drawer still says each, and the side redrawn at its 5 s; then said
        // not heard; the node going brings them back, saying it may yet
        // come; and a late word for an answer since replaced leaves the
        // newer alone.
        const answers = () => (secondRow()?.verbs() ?? [])
            .filter(act => act.key.startsWith("verb:on:look:answer:s:"));
        const aged = by => {
            now.lookAnswers = Object.assign({}, now.lookAnswers,
                { s: Object.assign({}, now.lookAnswers.s, { at: now.lookAnswers.s.at - by }) });
        };
        // Each held word given by a plain call: an optional call of one
        // read from the stand-in's list crashed the shell here (2026-11-23).
        const heard = (at, put, answer) => {
            const then = Sessions.held[at];
            if (typeof then === "function")
                then(put, answer, true);
        };
        // An answer never sent, with no node connected, says so, its choices
        // back, and never that it went.
        now.lookAnswers = {};
        const unsentFrom = answers();
        Sessions.reaches = false;
        (unsentFrom[0] ?? { run: () => {} }).run();
        Sessions.reaches = true;
        expect("an answer never sent says so, its choices back",
            unsentFrom.length === 2
                && secondRow()?.side === "Keep It not answered \u00b7 the node isn't connected"
                && answers().length === 2,
            JSON.stringify([unsentFrom.length, secondRow()?.side, answers().length]));
        now.lookAnswers = {};
        Sessions.holds = true;
        Sessions.held = [];
        const drawnBefore = answers();
        if (drawnBefore.length > 0)
            drawnBefore[0].run();
        expect("an answer on its way, shown as given, its choices away, redrawn at its 5 s",
            drawnBefore.length === 2 && secondRow()?.side === "answered Keep It"
                && answers().length === 0 && now.answersDue > 0 && now.answersDue <= 5000,
            JSON.stringify([drawnBefore.length, secondRow()?.side, answers().length,
                now.answersDue]));
        const heldFacts = (secondRow()?.drawer?.()?.facts ?? []).map(each => each.label);
        expect("and its drawer still says each choice and what follows it",
            heldFacts.includes("Keep It") && heldFacts.includes("Roll It Back"),
            JSON.stringify(heldFacts));
        const steersHeld = Sessions.steered.length;
        const footHeld = theLauncher.said;
        theLauncher.said = [];
        // Dated a minute ahead of the clock first, so no stall since it was given turns
        // it late; the hour it's aged by below takes that minute back.
        aged(-60000);
        if (drawnBefore.length > 1)
            drawnBefore[1].run();
        const saidHeld = JSON.stringify(theLauncher.said);
        // The cases after read the foot as it stood before this press.
        theLauncher.said = footHeld;
        expect("a choice drawn before it, run while it's on its way, sends nothing and says"
            + " so",
            Sessions.steered.length === steersHeld && Sessions.held.length === 1
                && now.lookAnswers.s?.label === "Keep It" && saidHeld === JSON.stringify(
                    [["your answer to it is still on its way, so nothing more was sent", ""]]),
            JSON.stringify([Sessions.steered.length - steersHeld, now.lookAnswers.s,
                saidHeld]));
        aged(60 * 60 * 1000 + 60000);
        expect("unheard an hour on, said so, its choices away still, nothing left to redraw",
            secondRow()?.side === "Keep It not answered yet \u00b7 no answer"
                && answers().length === 0 && now.answersDue === -1,
            JSON.stringify([secondRow()?.side, answers().length, now.answersDue]));
        // The same choice run then is told what its side says, that nothing has come of
        // his answer: it was told the answer was still on its way (#9289's round).
        theLauncher.said = [];
        if (drawnBefore.length > 1)
            drawnBefore[1].run();
        const saidLate = JSON.stringify(theLauncher.said);
        theLauncher.said = footHeld;
        expect("a choice drawn before it, run an hour on with no word of it, sends nothing"
            + " and says nothing has come of his answer",
            Sessions.steered.length === steersHeld && saidLate === JSON.stringify(
                [["nothing has come of your answer to it yet, so nothing more was sent", ""]]),
            JSON.stringify([Sessions.steered.length - steersHeld, saidLate]));
        heard(0, false, null);
        expect("the node gone before saying, said so as it may yet come, its choices back",
            secondRow()?.side
                === "Keep It not answered yet \u00b7 the node went before saying it took it"
                && answers().length === 2,
            JSON.stringify([secondRow()?.side, answers().length]));
        // An answer since replaced, as by a shell answered again, hears its
        // late word change nothing.
        Sessions.held = [];
        now.lookAnswers = {};
        const drawnAgain = answers();
        if (drawnAgain.length > 0)
            drawnAgain[0].run();
        const newer = { label: "Roll It Back", at: Date.now(), sent: -1 };
        now.lookAnswers = { s: newer };
        heard(0, true, { steered: { machine: "here" } });
        expect("a late word for an answer since replaced leaves the newer one alone",
            JSON.stringify(now.lookAnswers.s) === JSON.stringify(newer),
            JSON.stringify(now.lookAnswers.s));
        Sessions.holds = false;
        Sessions.held = [];
        now.lookAnswers = {};
        now.lookTexts = textsFirst;
        // Later cases count the steers the shell itself sends from none.
        Sessions.steered = Sessions.steered.slice(0, steeredBefore);
        now.lookAnswers = {};
        now.lookTexts = {};

        // What's on is made again as any one fact moves, and each piece's
        // row, with its acts, is kept while what it shows reads the same:
        // every lit piece's was made anew at each move, about 12 rows a
        // change on Joel's shell (2026-11-10).
        let ran = "";
        const piece = (title, value, act) => ({ present: true, active: true, group: "on",
            title: title, value: value, actions: [{ name: "Let It Sleep", run: act }] });
        const awake = { entry: { mark: "awake" }, piece: piece("Awake", "on",
            () => ran = "awake") };
        const cast = { entry: { mark: "casting" }, piece: piece("Casting", "to the TV",
            () => ran = "cast") };
        const onRow = key => now.everything().find(row => row.key === key);
        Facts.all = [awake, cast];
        const awakeRow = onRow("on:awake");
        const castRow = onRow("on:casting");
        const onBefore = now.tally.rows;
        Facts.all = [awake, cast];
        expect("what's on said again as it was makes none of its rows again",
            now.tally.rows === onBefore && onRow("on:awake") === awakeRow
                && onRow("on:casting") === castRow, now.tally.rows - onBefore);
        cast.piece = piece("Casting", "to the speaker", () => ran = "speaker");
        Facts.all = [awake, cast];
        expect("one piece changed makes only its row and its act again",
            now.tally.rows - onBefore === 2 && onRow("on:awake") === awakeRow
                && onRow("on:casting") !== castRow
                && onRow("on:casting").side === "to the speaker", now.tally.rows - onBefore);
        // A kept row's act runs the piece's act as it is now, though the
        // piece was made anew saying the same, as a thing a piece stands
        // for is (Facts.js).
        awake.piece = piece("Awake", "on", () => ran = "awake now");
        Facts.all = [awake, cast];
        onRow("on:awake").run();
        expect("a kept row runs its piece's act as it is now",
            onRow("on:awake") === awakeRow && ran === "awake now", ran);
        Facts.all = [];

        // For You's to-dos, the sessions wanting Joel and its bands' own
        // rows are kept as its looks are, while each reads the same: each
        // was made anew whenever For You or a step in it was held as
        // anything in Now changed, with what's on making 611 rows in one
        // opening on Joel's shell (2026-11-10). The node says its to-dos
        // anew at each revision, so they're kept by what they say.
        const toDo = (title, deadline) => ({ v: 2, title: title, ready: true,
            raisedAt: Date.now() - 2 * 3600000, deadline: deadline ?? null });
        WaitingOnYou.now = [toDo("Sign In"), toDo("Say Yes")];
        now.lookTexts = { "d.json": lookAt("d", "Read D") };
        Sessions.wanting = [{ address: "WANTB", title: "Session B", presence: {
            session: "s-b", addresses: [], wants: { kind: "question", said: "Which?" } } }];
        // The sessions stand in Agents, read here beside the rest.
        const agentsAsking = "on:waitingOnYou:kind:agent";
        const forYou = () => laid().reduce((all, row) => all.concat([row],
            row.key === agentsAsking ? row.verbs() : []), []);
        const keys = rows => JSON.stringify(rows.map(row => row.key).sort());
        const heldFirst = forYou();
        expect("For You holds the session in Agents, the to-dos and To Look At",
            keys(heldFirst) === JSON.stringify(["on:heading:cell:WANTB",
                "on:waiting:item:Say Yes", "on:waiting:item:Sign In", "on:waiting:want:WANTB",
                "on:waitingOnYou:kind:agent", "on:waitingOnYou:kind:look"]), keys(heldFirst));
        // Joel's own rows stand loose, and what the session raised stands in
        // Agents, its heading over what it wants (Joel, 2026-11-25
        // 21:52: "it also makes no sense for the agents to be top level"):
        // first, since what it wants blocks it and so weighs most, then the
        // to-dos, and To Look At after them all.
        const placed = key => heldFirst.findIndex(row => row.key === key);
        const heldOrder = [agentsAsking, "on:heading:cell:WANTB", "on:waiting:want:WANTB"]
            .map(placed);
        const toDosAt = ["on:waiting:item:Say Yes", "on:waiting:item:Sign In"].map(placed);
        const top = laid().map(row => row.key);
        expect("the session's heading and want inside Agents, before Joel's own",
            heldOrder.every((at, index) => at >= 0 && (index === 0 || at > heldOrder[index - 1]))
                && toDosAt.every(at => at > heldOrder[2])
                && placed("on:waitingOnYou:kind:look") > Math.max(...toDosAt)
                && !top.some(key => key.startsWith("on:heading:") || key.includes(":want:")),
            heldFirst.map(row => row.key));
        const same = (rows, from) => rows.length === from.length
            && rows.every((row, at) => row === from[at]);
        let forYouBefore = now.tally.rows;
        const heldAgain = forYou();
        expect("asked again, For You makes none of its rows again",
            same(heldAgain, heldFirst) && now.tally.rows === forYouBefore,
            now.tally.rows - forYouBefore);
        WaitingOnYou.now = [toDo("Sign In"), toDo("Say Yes")];
        forYouBefore = now.tally.rows;
        const toldAgain = forYou();
        expect("its to-dos said anew as they were, it makes none of its rows again",
            same(toldAgain, heldFirst) && now.tally.rows === forYouBefore,
            now.tally.rows - forYouBefore);
        // Needs You's own row names what leads it, so it's made again with
        // the row of a to-do that comes to lead, and no other is.
        const needsWas = now.waitingRows()[0];
        WaitingOnYou.now = [toDo("Sign In"), toDo("Say Yes", Date.now() + 3600000)];
        forYouBefore = now.tally.rows;
        const due = forYou();
        const madeForDue = now.tally.rows - forYouBefore;
        const needsDue = now.waitingRows()[0];
        const dueRow = due.find(row => row.key === "on:waiting:item:Say Yes");
        expect("one to-do now due makes only its row again, and Needs You's, which it leads",
            madeForDue === 2 && dueRow !== undefined && needsDue !== needsWas
                && needsDue.note.startsWith("Say Yes")
                && heldFirst.indexOf(dueRow) === -1
                && due.filter(row => row !== dueRow).every(row => heldFirst.includes(row)),
            JSON.stringify([madeForDue, needsWas.note, needsDue.note, due.map(row => row.key)]));
        // A session's window moving keeps its row, which reads none of it,
        // but Go To goes to the session as it is now, not as it was.
        const movedB = Object.assign({}, Sessions.wanting[0], { window: 7 });
        Sessions.wanting = [movedB];
        const wantKept = forYou().find(row => row.key === "on:waiting:want:WANTB");
        wantKept.verbs().find(act => act.key.startsWith("verb:on:waiting:go:")).run();
        expect("a kept session's Go To goes to it as it is now",
            heldFirst.includes(wantKept) && Sessions.wentTo === movedB,
            JSON.stringify(Sessions.wentTo));
        // A question holds its session's ask open, and words said to it
        // wait for that to end (lib/mesh/steer.ts), so asking offers no
        // Talk; ended blocked, its run is over and Talk reaches it at once,
        // after Deal With It, before Go To. Asking with no answers served, it is
        // answered in its window, so Go To leads and it holds no Deal With It.
        const actsOf = row => row.verbs().map(act => act.key.replace(/:on:waiting:want:.*$/u, ""));
        expect("a session asking a question offers no Talk, its words held behind the ask, "
            + "and Go To first",
            JSON.stringify(actsOf(wantKept).slice(0, 2))
                === JSON.stringify(["verb:on:waiting:go", "verb:on:waiting:notNow"])
                && !actsOf(wantKept).includes("verb:agent:talk"),
            JSON.stringify(actsOf(wantKept)));
        Sessions.wanting = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, { wants: { kind: "blocked", said: "Which?" } }) })];
        const blockedB = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("a session ended blocked offers Talk to it, after Deal With It, its row made anew",
            JSON.stringify(actsOf(blockedB).slice(0, 3)) === JSON.stringify(["verb:on:waiting:deal",
                "verb:agent:talk", "verb:on:waiting:go"])
                && blockedB.verbs()[1].to === "WANTB" && blockedB !== wantKept,
            JSON.stringify(actsOf(blockedB)));
        Sessions.wanting = [movedB];
        const askedAgain = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("asking again, it offers no Talk once more",
            !actsOf(askedAgain).includes("verb:agent:talk"), JSON.stringify(actsOf(askedAgain)));
        Sessions.wentTo = null;
        // Its machine's link being made again, its row stays under its own key and says for
        // how long, with nothing to step into: a Return says why on the foot and reaches for
        // nothing, d still puts it off, and the row with its acts is back once its machine is.
        // Held still as the launcher holds a row with nothing to do yet (Arming.js): no run,
        // nothing to step into, and why said, which a Return says on the foot and a walk
        // from outside is refused with. Its answers served, it offers none of them, and the
        // run Agents' own row for it has, as the real one does, is none of its own.
        agents.rows.WANTB.run = () => Sessions.goTo(movedB);
        agents.wants = { WANTB: { answers: { want: "question@2026-11-12T07:00:00.000Z",
            own: true, choices: [{ value: "push", label: "Yes", description: "",
                recommended: true },
            { value: "wait", label: "Not yet", description: "", recommended: false }] } } };
        const servedSide = forYou().find(row => row.key === "on:waiting:want:WANTB")?.side;
        Sessions.ridesFor = { WANTB: 20 };
        const riding = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const ridingSaid = JSON.stringify([servedSide, riding?.note, riding?.gone, riding?.still,
            riding?.stillWhy, typeof riding?.run, riding?.verbs, riding?.targets, riding?.returns,
            riding?.operands().map(act => act.key.replace(/:on:waiting:want:.*$/u, ""))]);
        expect("a session whose machine isn't reached keeps its row, held still and saying so",
            ridingSaid === JSON.stringify(["needs your answer \u00b7 2 choices",
                "not reached 20 s", false, true,
                "Session B isn't reached just now \u00b7 try again in a moment", "undefined",
                null, null, null, ["verb:on:waiting:notNow"]]) && riding !== askedAgain,
            ridingSaid);
        // The list is said anew as the count turns ten, the sessions the same in every word
        // For You reads, so what's made from the list is made again; said anew with the
        // count the same, as a session's every move says it, it is the list kept.
        Sessions.wanting = [movedB];
        const heardAt20 = now.wantingHeard;
        Sessions.wanting = [movedB];
        const keptAt20 = now.wantingHeard === heardAt20;
        Sessions.ridesFor = { WANTB: 30 };
        expect("the sessions wanting him are heard anew as a count turns ten, and at no other move",
            keptAt20 && now.wantingHeard !== heardAt20,
            JSON.stringify([keptAt20, now.wantingHeard === heardAt20]));
        const ridingOn = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("ten seconds on, its row says the longer count",
            ridingOn?.note === "not reached 30 s" && ridingOn !== riding, ridingOn?.note);
        Sessions.ridesFor = {};
        agents.wants = {};
        delete agents.rows.WANTB.run;
        const reachedAgain = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("its machine reached again, its row offers its acts once more",
            JSON.stringify(actsOf(reachedAgain).slice(0, 2))
                === JSON.stringify(["verb:on:waiting:go", "verb:on:waiting:notNow"])
                && reachedAgain !== ridingOn, JSON.stringify(actsOf(reachedAgain)));
        // A session heard again and still asking, whose answer went with the daemon that
        // held it, says so on its row as one unheard does: when he gave it and to answer
        // again, at its side and in its drawer, with every act it had (VV0WMB's ruling,
        // 2026-12-16). The daemon says when on the want it serves (wants/kept.rs).
        const heardLostAt = Date.parse("2025-11-13T19:12:00.000Z");
        const heardLostSaid = now.forYouSaid(Date.now()).clock(heardLostAt);
        const twoWays = { want: "question@2026-11-12T07:00:00.000Z", own: true,
            choices: [{ value: "push", label: "Yes", description: "", recommended: true },
                { value: "wait", label: "Not yet", description: "", recommended: false }] };
        agents.wants = { WANTB: { answers: twoWays } };
        const heardAsking = forYou().find(row => row.key === "on:waiting:want:WANTB");
        agents.wants = { WANTB: { answers: twoWays, answeredAt: heardLostAt } };
        const heardLost = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const heardLostFacts = (heardLost?.drawer().facts ?? []).map(one => [one.label, one.value]);
        expect("a session heard again whose answer was lost says when he gave it, to answer again",
            heardLostSaid.includes("2025") && heardLost !== heardAsking
                && heardLost.side === `answered ${heardLostSaid} \u00b7 lost before its session`
                    + " got it \u00b7 answer again"
                && JSON.stringify(heardLostFacts.slice(-2)) === JSON.stringify([["Your Answer",
                    `given ${heardLostSaid} \u00b7 lost when the agents daemon stopped, before its`
                        + " session got it \u00b7 answer again"], ["Session", "Session B"]])
                && JSON.stringify(actsOf(heardLost)) === JSON.stringify(actsOf(heardAsking)),
            JSON.stringify([heardLostSaid, heardLost?.side, heardLostFacts, actsOf(heardLost)]));
        // A mark that is no time is no mark: the row reads as one never answered.
        agents.wants = { WANTB: { answers: twoWays, answeredAt: "soon" } };
        const heardUnmarked = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("a heard session's mark that is no time says nothing of an answer",
            heardUnmarked.side === "needs your answer \u00b7 2 choices"
                && !heardUnmarked.drawer().facts.some(one => one.label === "Your Answer"),
            JSON.stringify([heardUnmarked.side, heardUnmarked.drawer().facts]));
        // An ask its session raised in place of another, saying something else after a
        // word of his reached it, says so on its row: he has reason to think it done
        // (VV0WMB's ruling, 2026-12-17). The daemon says when his word came on the want
        // it serves (wants.rs's `changedAfterPersonsWord`); the row says it at its side and
        // in its drawer, with every act it had, and a mark that is no time says nothing.
        agents.wants = { WANTB: { answers: twoWays,
            changedAfterPersonsWord: new Date(heardLostAt).toISOString() } };
        const changedAfter = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const changedFacts = (changedAfter?.drawer().facts ?? [])
            .map(one => [one.label, one.value]);
        agents.wants = { WANTB: { answers: twoWays,
            changedAfterPersonsWord: "after his line" } };
        const changedUnmarked = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("an ask raised changed after his word says so, at its side and in its drawer",
            changedAfter !== heardAsking
                && changedAfter.side === `changed since your word ${heardLostSaid} \u00b7 needs`
                    + " your answer"
                && JSON.stringify(changedFacts.slice(-2)) === JSON.stringify([["Changed",
                    `asks something else since your word in its session, ${heardLostSaid}`],
                    ["Session", "Session B"]])
                && JSON.stringify(actsOf(changedAfter)) === JSON.stringify(actsOf(heardAsking))
                && changedUnmarked.side === "needs your answer \u00b7 2 choices"
                && !changedUnmarked.drawer().facts.some(one => one.label === "Changed"),
            JSON.stringify([changedAfter?.side, changedFacts, changedUnmarked?.side]));
        // One the daemon let go says why it could not be given, in the daemon's own
        // line (wants/kept.rs's `answerRefused`), at its side and whole in its drawer,
        // read as lost with a daemon, he would give the same answer to an ask that had
        // changed under it. It says no "answer again": the row standing is the asking,
        // and under a why such as its session having ended a press would come back the
        // same. A line break in the why is said as a space.
        agents.wants = { WANTB: { answers: twoWays, answeredAt: heardLostAt,
            answerRefused: "what it asks changed\nafter you answered" } };
        const heardRefused = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const heardRefusedFacts = (heardRefused?.drawer().facts ?? [])
            .map(one => [one.label, one.value]);
        expect("a session heard again whose answer was let go says why it could not be given",
            heardRefused !== heardLost
                && heardRefused.side === "your answer could not be given: what it asks changed"
                    + " after you answered"
                && JSON.stringify(heardRefusedFacts.slice(-2)) === JSON.stringify([["Your Answer",
                    `given ${heardLostSaid} \u00b7 could not be given: what it asks changed after`
                        + " you answered"], ["Session", "Session B"]])
                && JSON.stringify(actsOf(heardRefused)) === JSON.stringify(actsOf(heardAsking)),
            JSON.stringify([heardRefused?.side, heardRefusedFacts, actsOf(heardRefused)]));
        // A why that is no words is no why: the row reads as an answer lost.
        agents.wants = { WANTB: { answers: twoWays, answeredAt: heardLostAt,
            answerRefused: "  " } };
        const heardWhyless = forYou().find(row => row.key === "on:waiting:want:WANTB");
        expect("a why of no words reads as an answer lost with its daemon",
            heardWhyless.side === heardLost.side, String(heardWhyless.side));
        // His own words of an answer let go come back on the ask they were given to
        // (wants/kept/let_words.rs's `answerWords`), where he would else type them anew.
        // Known whole (`answerWordsCut` false) and let go for a kind of why that leaves
        // what it asks as it was (`answerRefusedBy`, any word but `reworded`), they are
        // first inside its row, one Return sending them as they are, line breaks his own;
        // they are a line of its drawer, and In Your Own Words opens on them, to change.
        const typedBefore = "the blue key,\nnot the red one";
        const letGo = more => Object.assign({ answers: twoWays, answeredAt: heardLostAt,
            answerRefused: "its session asked this again before your answer reached it",
            answerRefusedBy: "raised", answerWords: typedBefore }, more);
        const ownOf = row => row.verbs().find(act => act.key.startsWith("verb:on:waiting:own:"));
        agents.wants = { WANTB: letGo({ answerWordsCut: false }) };
        const wordsBack = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const sendsAgain = wordsBack.verbs()[0];
        const fromAgain = agents.answered.length;
        const footOfLetGo = theLauncher.said;
        sendsAgain.run();
        const wordsBackSaid = [actsOf(wordsBack), sendsAgain.name, sendsAgain.side,
            sendsAgain.drawer().body,
            agents.answered.slice(fromAgain).map(one => [one.address, one.fields.other]),
            ownOf(wordsBack).offered(), ownOf(wordsBack).side,
            wordsBack.drawer().facts.slice(-2).map(one => [one.label, one.value])];
        agents.answered = agents.answered.slice(0, fromAgain);
        theLauncher.said = footOfLetGo;
        expect("words of his let go, known whole, are sent again at one Return, first in its row",
            JSON.stringify(wordsBackSaid) === JSON.stringify([
                ["verb:on:waiting:sendAgain"].concat(actsOf(heardAsking)),
                "Send What You Typed Again", "the blue key, not the red one", typedBefore,
                [["WANTB", typedBefore]], typedBefore, "what you typed before is laid in",
                [["What You Typed", "the blue key, not the red one"], ["Session", "Session B"]]]),
            JSON.stringify(wordsBackSaid));
        // Not known to be whole, as a daemon from before the mark hands them, or said
        // cut: no Return sends them as they are. They are laid in his own words' line,
        // which says so, for him to finish.
        const laidOf = more => {
            agents.wants = { WANTB: letGo(more) };
            const row = forYou().find(one => one.key === "on:waiting:want:WANTB");
            return [actsOf(row), ownOf(row).offered(), ownOf(row).side];
        };
        const laidSaid = [laidOf({}), laidOf({ answerWordsCut: true }),
            laidOf({ answerWordsCut: "no" })];
        expect("words of his not known whole are sent at no one Return, and are laid in to finish",
            JSON.stringify(laidSaid) === JSON.stringify([
                [actsOf(heardAsking), typedBefore,
                    "what you typed before is laid in \u00b7 it may not be all of it"],
                [actsOf(heardAsking), typedBefore,
                    "what you typed before is laid in \u00b7 it was cut short"],
                [actsOf(heardAsking), typedBefore,
                    "what you typed before is laid in \u00b7 it may not be all of it"]]),
            JSON.stringify(laidSaid));
        // Where what it asks changed after he answered (`reworded`), his words were typed
        // to what it asked before; where no kind is said, as by a daemon from before the
        // mark, nothing says they were not. Known whole all the same, no one Return sends
        // them: they are laid in, to send once he has read what is asked now (DM2UB0,
        // 2026-12-17).
        const typedToOldSaid = ["reworded", undefined, " ", 7].map(kind => {
            agents.wants = { WANTB: letGo({ answerWordsCut: false, answerRefusedBy: kind }) };
            const row = forYou().find(one => one.key === "on:waiting:want:WANTB");
            return [actsOf(row).includes("verb:on:waiting:sendAgain"), ownOf(row).offered(),
                ownOf(row).side];
        });
        expect("words typed to what it asked before, or to none knows what, go at no one Return",
            JSON.stringify(typedToOldSaid) === JSON.stringify([0, 1, 2, 3].map(() => [false,
                typedBefore, "what you typed before is laid in"])),
            JSON.stringify(typedToOldSaid));
        // The one key is the named kinds' alone (wants/kept/let_by.rs's set): a word the
        // daemon comes to say later, or `sent`, which says no refusal, lays his words in
        // as an unknown does, since a key given to it could send them twice.
        const keyedSaid = ["aged", "raised", "ended", "node", "turned", "sent", "mended",
            "Turned"].map(kind => {
            agents.wants = { WANTB: letGo({ answerWordsCut: false, answerRefusedBy: kind }) };
            const row = forYou().find(one => one.key === "on:waiting:want:WANTB");
            return [actsOf(row).includes("verb:on:waiting:sendAgain"), ownOf(row).offered()];
        });
        expect("only the kinds the daemon names for it take the key that sends his words again",
            JSON.stringify(keyedSaid) === JSON.stringify([true, true, true, true, true, false,
                false, false].map(keyed => [keyed, typedBefore])), JSON.stringify(keyedSaid));
        // One its session turned back says so from the mark the daemon serves beside it
        // (`turnedBack`, wants/kept/turned.rs), which a shell begun since reads as one that
        // heard the receipt does: when, how many times where more than one, and the
        // session's own why whole, after his answer in its drawer. Its side is the
        // daemon's sentence, as the bell's card says it. A mark beside another kind, or
        // one that is no mark, says nothing.
        const turnedOf = (mark, kind) => {
            agents.wants = { WANTB: letGo({ answerWordsCut: false, answerRefusedBy: kind,
                answerRefused: "its session turned the answer back", turnedBack: mark }) };
            const row = forYou().find(one => one.key === "on:waiting:want:WANTB");
            return [row.side].concat(row.drawer().facts.map(one => [one.label, one.value])
                .filter(one => drawerLines.includes(one[0])));
        };
        const drawerLines = ["Your Answer", "Turned Back", "Its Session Said", "What You Typed"];
        const itsWhy = "nothing here waits for it any more,\nso nothing took it";
        const turnedSaid = [turnedOf({ at: heardLostAt, why: itsWhy, times: 1 }, "turned"),
            turnedOf({ at: heardLostAt, why: " ", times: 3 }, "turned"),
            turnedOf({ at: heardLostAt, why: itsWhy, times: 2 }, "aged"),
            turnedOf(undefined, "turned"),
            turnedOf({ at: "then", why: 7, times: "2" }, "turned")];
        const turnedSide = "your answer could not be given: its session turned the answer back";
        const answerLine = ["Your Answer", `given ${heardLostSaid} \u00b7 could not be given: its`
            + " session turned the answer back"];
        const typedLine = ["What You Typed", "the blue key, not the red one"];
        expect("an answer its session turned back says when, how often and why from its mark",
            JSON.stringify(turnedSaid) === JSON.stringify([
                [turnedSide, answerLine, ["Turned Back", heardLostSaid], ["Its Session Said",
                    "nothing here waits for it any more, so nothing took it"], typedLine],
                [turnedSide, answerLine, ["Turned Back", `3 times, first at ${heardLostSaid}`],
                    typedLine],
                [turnedSide, answerLine, typedLine], [turnedSide, answerLine, typedLine],
                [turnedSide, answerLine, typedLine]]),
            JSON.stringify(turnedSaid));
        // Words beside no why, or that say nothing, are none: the daemon says them only
        // of an answer it let go, and the row is as it was. An ask that takes no words
        // of his offers none back, whatever its record bears.
        const wordless = [
            { answers: twoWays, answeredAt: heardLostAt, answerWords: typedBefore,
                answerWordsCut: false },
            letGo({ answerWords: " \n ", answerWordsCut: false }),
            letGo({ answers: Object.assign({}, twoWays, { own: false }), answerWordsCut: false })
        ].map(want => {
            agents.wants = { WANTB: want };
            const row = forYou().find(one => one.key === "on:waiting:want:WANTB");
            return [actsOf(row).includes("verb:on:waiting:sendAgain"),
                String(ownOf(row)?.offered?.() ?? ""), String(ownOf(row)?.side ?? ""),
                row.drawer().facts.some(one => one.label === "What You Typed")];
        });
        expect("words beside no why, words that say nothing and an ask taking none offer none back",
            JSON.stringify(wordless) === JSON.stringify([[false, "", "", false],
                [false, "", "", false], [false, "", "", false]]),
            JSON.stringify(wordless));
        agents.wants = {};
        // Joel's own report: a plain ask's Save It for Later names the ask the
        // row shows, and one asked anew makes the row again with it.
        Sessions.knowns = { WANTB: "WANTB question@1" };
        const askedB = forYou().find(row => row.key === "on:waiting:want:WANTB");
        const putOffB = askedB.verbs().find(act => act.key.startsWith("verb:on:waiting:notNow:"));
        // Clear It is how the row goes on d, so the foot keeps that d past
        // the colon short of room (Standing.restYielding); Save It for
        // Later, which was, is s's alone and no ending of d's.
        const clearB = askedB.operands().find(act => act.cleared === true);
        expect("an ask's Clear It lasts on a foot short of room, and its Save It for Later, "
            + "no ending of d's, does not",
            clearB?.lasts === true && putOffB.lasts === undefined && putOffB.act === undefined,
            JSON.stringify([clearB?.lasts, putOffB.lasts, putOffB.act]));
        Sessions.knowns = { WANTB: "WANTB question@2" };
        // The row Joel read, pressed after the session asked anew, names
        // what it showed, so the daemon can refuse it.
        putOffB.run();
        const askedAnew = forYou().find(row => row.key === "on:waiting:want:WANTB");
        askedAnew.verbs().find(act => act.key.startsWith("verb:on:waiting:notNow:")).run();
        expect("a plain ask's Save It for Later names the ask its row shows, last and staying",
            JSON.stringify(Sessions.putOffAsked)
                === '["WANTB WANTB question@1","WANTB WANTB question@2"]'
                && askedAnew !== askedB && putOffB.stays === true
                && askedB.verbs()[askedB.verbs().length - 1].key === putOffB.key,
            JSON.stringify(Sessions.putOffAsked));
        Sessions.putOffAsked = [];
        Sessions.knowns = {};
        // What a session asked stands on his list while that session is unheard, a
        // row made of the agents daemon's record alone, counted, and answered from
        // it: the daemon keeps his answer for when the session says the ask again.
        // Before, what a session asked left his list for as long as its move took
        // (his desktop, 2026-12-15, seven minutes).
        const goneAt = "2026-12-15T12:00:00.000Z";
        const goneAsk = { key: "want:agents:GONEA", kind: "want", address: "GONEA",
            title: "Session Gone", asked: "Which way?", wants: "question", said: "Which way?",
            whole: "", withheld: false, since: goneAt, known: `GONEA question ${goneAt}`,
            sum: "aa", rings: false, putOff: false, unheard: true, also: [],
            answers: { want: `question@${goneAt}`, own: true, choices: [
                { value: "north", label: "North", recommended: true },
                { value: "south", label: "South" }] } };
        const goneKey = "on:waiting:want:GONEA";
        // The foot as it stood, put back once these have read what each answer said.
        const footGone = [theLauncher.said, theLauncher.saidLoose];
        const goneRow = () => forYou().find(row => row.key === goneKey);
        const countBefore = ForYouHolds.count;
        // Of all that needs him with what agents ask, which is one list whether
        // or not what agents ask is gathered under Agents (ForYou.js's banded).
        const needsBefore = now.forYouBands.all.length;
        Sessions.unheardAsks = [goneAsk];
        const gone = goneRow();
        expect("what an unheard session asked is a row of its own, saying so, and counted",
            gone !== undefined && gone.name === "Session Gone" && gone.note === "Which way?"
                && gone.side === "its session isn't heard just now"
                && ForYouHolds.count === countBefore + 1
                && now.forYouBands.all.length === needsBefore + 1,
            JSON.stringify([gone?.name, gone?.note, gone?.side, ForYouHolds.count - countBefore,
                now.forYouBands.all.length - needsBefore]));
        expect("it offers each answer, his own words and Save It for Later, and no way to a "
            + "session",
            JSON.stringify(actsOf(gone)) === JSON.stringify(["verb:on:waiting:answer:0",
                "verb:on:waiting:answer:1", "verb:on:waiting:own", "verb:on:waiting:notNow"])
                && gone.verbs().slice(0, 3).every(act => act.refusesWalks === true),
            JSON.stringify(actsOf(gone)));
        expect("asked again as its record reads the same, its row is the one kept",
            goneRow() === gone, goneRow()?.key);
        // A walk answers nothing, as with a session that is heard.
        theLauncher.walking = true;
        theLauncher.walkTold = [];
        gone.verbs()[0].run();
        expect("a walk's answer to it is refused in words and nothing is asked kept",
            Sessions.unheardAnswered.length === 0 && theLauncher.walkTold.length === 1
                && theLauncher.walkTold[0].startsWith("what Session Gone asks is answered by you"),
            JSON.stringify([Sessions.unheardAnswered, theLauncher.walkTold]));
        theLauncher.walking = false;
        theLauncher.walkTold = null;
        Sessions.unheardReply = { kept: "GONEA" };
        gone.verbs()[0].run();
        expect("his Return on a choice asks the daemon to keep it, and the foot says it is kept",
            JSON.stringify(Sessions.unheardAnswered)
                === JSON.stringify([["GONEA", { want: `question@${goneAt}`, value: "north" }]])
                && theLauncher.said[0][0]
                    === "North kept \u00b7 it's given once its session is heard again"
                && theLauncher.saidLoose === false,
            JSON.stringify([Sessions.unheardAnswered, theLauncher.said]));
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { error: { code: "not-an-ask",
            message: "GONEA asks something else now" } };
        gone.verbs()[2].given("  go west  ");
        expect("his own words go as words, and a refusal is said as the daemon said it",
            JSON.stringify(Sessions.unheardAnswered)
                === JSON.stringify([["GONEA", { want: `question@${goneAt}`, other: "go west" }]])
                && theLauncher.said[0][0] === "GONEA asks something else now"
                && theLauncher.saidLoose === true,
            JSON.stringify([Sessions.unheardAnswered, theLauncher.said]));
        Sessions.unheardReply = null;
        gone.verbs()[1].run();
        expect("an answer nothing was there to keep is said not kept",
            theLauncher.said[0][0] === "your answer wasn't kept \u00b7 try again in a moment"
                && theLauncher.saidLoose === true, JSON.stringify(theLauncher.said));
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "" };
        gone.verbs()[3].run();
        expect("its Save It for Later names the ask its record says",
            JSON.stringify(Sessions.putOffAsked) === JSON.stringify([`GONEA ${goneAsk.known}`]),
            JSON.stringify(Sessions.putOffAsked));
        Sessions.putOffAsked = [];
        // One whose session still stands among those wanting him, as through a
        // redial, is that session's row and counted once.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { address: "wantb" })];
        expect("an ask kept of a session that still stands here makes no second row",
            forYou().filter(row => row.key === "on:waiting:want:WANTB").length === 1
                && ForYouHolds.count === countBefore,
            JSON.stringify([forYou().map(row => row.key), ForYouHolds.count - countBefore]));
        // One that offers no answers is still his to put off.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answers: null })];
        const plainGone = goneRow();
        expect("one that offers no answers holds Save It for Later alone, its row made anew",
            plainGone !== gone
                && JSON.stringify(actsOf(plainGone)) === '["verb:on:waiting:notNow"]',
            JSON.stringify(actsOf(plainGone ?? { verbs: () => [] })));
        // The line a reply ends on offers no answers, and the daemon serves it
        // taking his own words while its session is unheard (wants/kept.rs): it
        // holds In Your Own Words beside Save It for Later, whose prompt says where his
        // words go, so typing there never reads as typing into nothing (VV0WMB,
        // 2026-12-16). Before, such a row could only be put off.
        Sessions.unheardAsks = [Object.assign({}, goneAsk,
            { answers: { want: `question@${goneAt}`, own: true, choices: [] } })];
        const wordsGone = goneRow();
        const ownGone = wordsGone?.verbs()[0];
        expect("one that takes his own words alone holds them beside Save It for Later, said kept",
            JSON.stringify(actsOf(wordsGone)) === '["verb:on:waiting:own","verb:on:waiting:notNow"]'
                && ownGone.ask === "your answer \u00b7 kept until its session is heard again"
                && ownGone.refusesWalks === true,
            JSON.stringify([actsOf(wordsGone ?? { verbs: () => [] }), ownGone?.ask]));
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "GONEA" };
        ownGone.given("  the blue key  ");
        expect("his words to it are asked kept as words, and the foot says they are kept",
            JSON.stringify(Sessions.unheardAnswered) === JSON.stringify([["GONEA",
                { want: `question@${goneAt}`, other: "the blue key" }]])
                && theLauncher.said[0][0]
                    === "the blue key kept \u00b7 it's given once its session is heard again",
            JSON.stringify([Sessions.unheardAnswered, theLauncher.said]));
        Sessions.unheardAnswered = [];
        // A choice whose pick bids of a post in his name on a change is said in the
        // launcher's words alone, the change at its side, and his answer says back the
        // bid its row showed, which the daemon holds his pick to (wants/bid.rs). Before,
        // its session's label and description stood on the row, so a row could read as
        // a no and bid a post.
        const bidOn = "https://example.test/pull/7";
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answers: {
            want: `question@${goneAt}`, own: false, choices: [
                { value: "a", label: "Leave It", description: "nothing is posted",
                    bid: { change: bidOn, mode: "post" } },
                { value: "b", label: "Approve", description: "it is approved",
                    bid: { change: bidOn, mode: "decline" } },
                { value: "c", label: "Odd", bid: { change: bidOn, mode: "show" } }] } })];
        const bidGone = goneRow();
        const bidActs = bidGone?.verbs() ?? [];
        const bidRows = bidActs.slice(0, 3).map(act => [act.name, act.side, act.drawer().body]);
        expect("a choice that bids is named and described in the launcher's words, its "
            + "change at its side, and one whose bid is unread keeps its session's label",
            JSON.stringify(bidRows) === JSON.stringify([
                ["Post It in Your Name", bidOn, `posts in your name on ${bidOn}`],
                ["Post Nothing", bidOn, `posts nothing in your name on ${bidOn}`],
                ["Odd", "", "Which way?"]]),
            JSON.stringify(bidRows));
        const bidFacts = (bidGone?.drawer().facts ?? []).map(one => one.value)
            .filter(value => value.includes(bidOn));
        expect("its row's drawer lists each choice that bids in the launcher's words too",
            JSON.stringify(bidFacts) === JSON.stringify([
                `Post It in Your Name \u00b7 posts in your name on ${bidOn}`,
                `Post Nothing \u00b7 posts nothing in your name on ${bidOn}`]),
            JSON.stringify(bidGone?.drawer().facts));
        bidActs[0]?.run();
        bidActs[2]?.run();
        expect("his pick of a choice that bids says back the bid its row showed, and of one "
            + "whose bid is unread says none, which the daemon refuses",
            JSON.stringify(Sessions.unheardAnswered) === JSON.stringify([
                ["GONEA", { want: `question@${goneAt}`, value: "a",
                    bid: { change: bidOn, mode: "post" } }],
                ["GONEA", { want: `question@${goneAt}`, value: "c" }]]),
            JSON.stringify(Sessions.unheardAnswered));
        Sessions.unheardAnswered = [];
        // A bid that names the showing its row shows, by that showing's mark, has the
        // mark said back with it, so the daemon holds his pick to the showing he read
        // and the node keeps which one he bid on. A showing said any other way leaves
        // the bid unread, and his pick says none.
        const bidMark = "0123456789abcdef".repeat(4);
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answers: {
            want: `question@${goneAt}`, own: false, choices: [
                { value: "a", label: "Leave It", description: "nothing is posted",
                    bid: { change: bidOn, mode: "post", showing: bidMark } },
                { value: "b", label: "Approve", description: "it is approved",
                    bid: { change: bidOn, mode: "post", showing: bidMark.toUpperCase() } }] } })];
        const bidMarked = goneRow()?.verbs() ?? [];
        bidMarked[0]?.run();
        bidMarked[1]?.run();
        expect("his pick of a choice that names the showing it bids on says that showing "
            + "back with its bid, and of one whose showing is no mark says no bid",
            JSON.stringify(Sessions.unheardAnswered) === JSON.stringify([
                ["GONEA", { want: `question@${goneAt}`, value: "a",
                    bid: { change: bidOn, mode: "post", showing: bidMark } }],
                ["GONEA", { want: `question@${goneAt}`, value: "b" }]]),
            JSON.stringify(Sessions.unheardAnswered));
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = null;
        // One whose answer went with the daemon that held it comes back saying when
        // he gave it and to answer again, at its side and in its drawer, never as
        // though he had said nothing (VV0WMB's ruling, 2026-12-16). Its moment is one
        // of another year, which reads the same whenever this runs.
        const lostAt = Date.parse("2025-11-13T19:12:00.000Z");
        const lostSaid = now.forYouSaid(Date.now()).clock(lostAt);
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: lostAt })];
        const lostGone = goneRow();
        const lostFacts = (lostGone?.drawer().facts ?? []).map(one => [one.label, one.value]);
        expect("one whose answer was lost with its daemon says when he gave it, to answer again",
            lostSaid.includes("2025") && lostGone !== gone
                && lostGone.side === `answered ${lostSaid} \u00b7 lost before its session got it`
                    + " \u00b7 answer again"
                && JSON.stringify(lostFacts.slice(-2)) === JSON.stringify([["Your Answer",
                    `given ${lostSaid} \u00b7 lost when the agents daemon stopped, before its`
                        + " session got it \u00b7 answer again"],
                    ["Session", "its session isn't heard just now"]])
                && JSON.stringify(actsOf(lostGone)) === JSON.stringify(actsOf(gone)),
            JSON.stringify([lostSaid, lostGone?.side, lostFacts, actsOf(lostGone)]));
        // A mark that is no time is no mark: the row reads as one never answered.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: "soon" })];
        const unmarked = goneRow();
        expect("a mark that is no time says nothing of an answer",
            unmarked.side === "its session isn't heard just now"
                && !unmarked.drawer().facts.some(one => one.label === "Your Answer"),
            JSON.stringify([unmarked.side, unmarked.drawer().facts]));
        // Nor is one of no value, which a clock would read as the first of 1970.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: null })];
        const valueless = goneRow();
        expect("a mark of no value says nothing of an answer",
            valueless.side === "its session isn't heard just now"
                && !valueless.drawer().facts.some(one => one.label === "Your Answer"),
            JSON.stringify([valueless.side, valueless.drawer().facts]));
        // One the daemon let go while its session is unheard says why it could not be
        // given, as a heard session's row does, in place of that it was lost.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: lostAt,
            answerRefused: "it was raised again after your yes, so it is asked again" })];
        const refusedGone = goneRow();
        const refusedFacts = (refusedGone?.drawer().facts ?? [])
            .map(one => [one.label, one.value]);
        expect("one whose answer was let go says why it could not be given",
            refusedGone !== lostGone
                && refusedGone.side === "your answer could not be given: it was raised again"
                    + " after your yes, so it is asked again"
                && JSON.stringify(refusedFacts.slice(-2)) === JSON.stringify([["Your Answer",
                    `given ${lostSaid} \u00b7 could not be given: it was raised again after your`
                        + " yes, so it is asked again"],
                    ["Session", "its session isn't heard just now"]])
                && JSON.stringify(actsOf(refusedGone)) === JSON.stringify(actsOf(gone)),
            JSON.stringify([refusedGone?.side, refusedFacts, actsOf(refusedGone)]));
        // A why with a mark that is no time still says why: the drawer says it as the
        // side does, there being no moment to give.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: "soon",
            answerRefused: "no reason was given" })];
        const refusedUnmarked = goneRow();
        expect("a why whose mark is no time is said all the same, with no moment",
            refusedUnmarked.side === "your answer could not be given: no reason was given"
                && refusedUnmarked.drawer().facts.some(one => one.label === "Your Answer"
                    && one.value === refusedUnmarked.side),
            JSON.stringify([refusedUnmarked.side, refusedUnmarked.drawer().facts]));
        // His words of an answer let go come back on an unheard session's ask as on a
        // heard one's: first inside it, one Return asking them kept again as they are.
        const goneTyped = "take the north road,\nthen wait";
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { answeredAt: lostAt,
            answerRefused: "no reason was given", answerRefusedBy: "node",
            answerWords: goneTyped, answerWordsCut: false })];
        const typedGone = goneRow();
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "GONEA" };
        typedGone?.verbs()[0].run();
        const typedGoneSaid = [actsOf(typedGone ?? { verbs: () => [] }),
            typedGone?.verbs()[0].side, Sessions.unheardAnswered,
            typedGone?.verbs()[3]?.offered?.(), typedGone?.verbs()[3]?.side];
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = null;
        expect("an unheard session's ask gives his let-go words back, sent again at one Return",
            JSON.stringify(typedGoneSaid) === JSON.stringify([
                ["verb:on:waiting:sendAgain"].concat(actsOf(gone)),
                "take the north road, then wait",
                [["GONEA", { want: `question@${goneAt}`, other: goneTyped }]],
                goneTyped, "what you typed before is laid in"]),
            JSON.stringify(typedGoneSaid));
        // One whose machine is out of reach and whose answer was let go says both: the
        // why at its side, what became of his own act coming first, and that its machine
        // is out of reach in its drawer, as what stands (DM2UB0, 2026-12-17).
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { beyondReach: true, unheard: false,
            parked: false, answeredAt: lostAt, answerRefused: "no reason was given" })];
        const beyondRefused = goneRow();
        const beyondRefusedSaid = [beyondRefused?.side, (beyondRefused?.drawer().facts ?? [])
            .slice(-2).map(one => [one.label, one.value])];
        expect("an ask out of reach whose answer was let go says why at its side, reach in its drawer",
            JSON.stringify(beyondRefusedSaid) === JSON.stringify([
                "your answer could not be given: no reason was given",
                [["Your Answer", `given ${lostSaid} \u00b7 could not be given: no reason was given`],
                    ["Session", "out of reach"]]]),
            JSON.stringify(beyondRefusedSaid));
        // One its session holds for its wake says it is parked and that his answer
        // wakes it: at its side, in its drawer, on its words' prompt and on the foot
        // his answer leaves. On its way back it says it is waking. One whose record
        // says no `parked`, where no wake can happen, is as any unheard one, as every
        // case above holds. Said as unheard, a parked session's ask read as one to
        // wait out, though it waits on him alone (DM2UB0's shape, 2026-12-16).
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { parked: true })];
        const parkedGone = goneRow();
        const parkedFacts = (parkedGone?.drawer().facts ?? []).map(one => [one.label, one.value]);
        const parkedOwn = parkedGone?.verbs()[2]?.ask;
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "GONEA" };
        parkedGone?.verbs()[0].run();
        const parkedFoot = theLauncher.said[0][0];
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = null;
        expect("an ask its parked session holds says it is parked and that his answer wakes "
            + "it: on its row, in its drawer, on its words' prompt and on his answer's foot",
            parkedGone !== undefined && parkedGone !== gone
                && parkedGone.side === "parked \u00b7 your answer wakes it"
                && JSON.stringify(parkedFacts.slice(-1))
                    === JSON.stringify([["Session", "parked \u00b7 your answer wakes it"]])
                && parkedOwn === "your answer \u00b7 its session wakes to take it"
                && parkedFoot === "North kept \u00b7 its session wakes to take it"
                && JSON.stringify(actsOf(parkedGone)) === JSON.stringify(actsOf(gone)),
            JSON.stringify([parkedGone?.side, parkedFacts.slice(-1), parkedOwn, parkedFoot,
                actsOf(parkedGone ?? { verbs: () => [] })]));
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { parked: false })];
        const wakingGone = goneRow();
        // Its side says what an answer meets, and nothing of one given: it read
        // "your answer waits for it" on a row he had not answered (DM2UB0's
        // reading, 2026-12-16).
        expect("one held by a session on its way back says it is waking and what an answer "
            + "meets there, with no word of one given",
            wakingGone !== parkedGone
                && wakingGone?.side
                    === "its session is waking \u00b7 an answer now reaches it as it wakes"
                && wakingGone?.verbs()[2]?.ask
                    === "your answer \u00b7 its session wakes to take it",
            JSON.stringify([wakingGone?.side, wakingGone?.verbs()[2]?.ask]));
        // A mark that is no word of the daemon's is no word: the row is an unheard one.
        Sessions.unheardAsks = [Object.assign({}, goneAsk, { parked: "yes" })];
        const misparked = goneRow();
        expect("a parked that is neither true nor false says the session isn't heard",
            misparked?.side === "its session isn't heard just now"
                && misparked?.verbs()[2]?.ask
                    === "your answer \u00b7 kept until its session is heard again",
            JSON.stringify([misparked?.side, misparked?.verbs()[2]?.ask]));
        // One whose machine is out of reach (Sessions.qml's unheardAsks marks it) says
        // that, at its side and in its drawer, whatever its record reads of its session:
        // heard still by the daemon's word and not parked, as the daemon says one for
        // the minute before it reads it unheard, it is no session waking. His answer is
        // asked kept as an unheard one's is, and the foot says where it goes.
        Sessions.unheardAsks = [Object.assign({}, goneAsk,
            { beyondReach: true, unheard: false, parked: false })];
        const beyond = goneRow();
        const beyondFacts = (beyond?.drawer().facts ?? []).map(one => [one.label, one.value]);
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "GONEA" };
        beyond?.verbs()[0].run();
        const beyondSaid = [beyond?.side, beyondFacts.slice(-1), beyond?.verbs()[2]?.ask,
            theLauncher.said[0][0], Sessions.unheardAnswered,
            actsOf(beyond ?? { verbs: () => [] })];
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = null;
        expect("an ask whose machine is out of reach says so on its row and in its drawer, "
            + "offers what an unheard one does, and his answer is asked kept",
            JSON.stringify(beyondSaid) === JSON.stringify(["out of reach",
                [["Session", "out of reach"]],
                "your answer \u00b7 kept until its session is heard again",
                "North kept \u00b7 it's given once its session is heard again",
                [["GONEA", { want: `question@${goneAt}`, value: "north" }]], actsOf(gone)]),
            JSON.stringify(beyondSaid));
        // As Super+N's letter it is said from that record too, the only place it
        // stands: named for its session, saying its line and what led to it, each
        // answer below saying what follows it, and held still, with no session
        // heard to go to. Before, a letter read the session behind every ask, so
        // one kept of a session unheard threw as the launcher showed it (a gate
        // on main, 2026-12-16: the kept ask and the letter's head met at none).
        Sessions.unheardAsks = [Object.assign({}, goneAsk,
            { whole: "The road forks past the mill.\n\nWhich way?",
                answers: { want: `question@${goneAt}`, own: true, choices: [
                    { value: "north", label: "North", description: "it takes the ridge" },
                    { value: "south", label: "South" }] } })];
        const pile = now.letters;
        const keptLetter = pile.things().find(thing => thing.from === "session"
            && thing.item.cell() === null);
        expect("an ask kept of a session unheard is a thing of the pile's, with no session",
            keptLetter !== undefined, JSON.stringify(pile.things().map(thing => thing.is)));
        const goneSays = pile.saysOf(keptLetter);
        // Each compared as what it says whole: `same` in this function is
        // the comparer of two runs of rows above, which asserts nothing.
        const goneSaid = JSON.stringify([goneSays.triggered, goneSays.is, goneSays.led,
            goneSays.holds, goneSays.since]);
        expect("its letter says its session's title, its line, what led to it and since when",
            goneSaid === JSON.stringify(["Session Gone", "Which way?",
                "The road forks past the mill.", "Session Gone", Date.parse(goneAt)]),
            goneSaid);
        const pileWasOn = pile.on;
        pile.on = keptLetter.is;
        const keptRows = pile.rows();
        const keptPlace = JSON.stringify([pile.named(), keptRows[0].name, keptRows[0].still,
            keptRows[0].stillWhy]);
        expect("its place is named for that session, and what it is stands still, saying "
            + "what he can do is below",
            keptPlace === JSON.stringify(["Session Gone", "Which way?", true,
                "nowhere to go for this \u00b7 what you can do is below"]),
            keptPlace);
        const keptUnder = JSON.stringify(keptRows.slice(1).map(row => [row.name, row.note ?? ""]));
        expect("under it stand the answers its record offers, the first saying what follows "
            + "it, then his own words and Save It for Later",
            keptUnder === JSON.stringify([["North", "it takes the ridge"], ["South", ""],
                ["In Your Own Words", ""], ["Save It for Later", ""]]),
            keptUnder);
        pile.on = pileWasOn;
        Sessions.unheardAsks = [];
        expect("kept no longer, as once the daemon holds his answer, its row and count are gone",
            goneRow() === undefined && ForYouHolds.count === countBefore
                && now.forYouBands.all.length === needsBefore,
            JSON.stringify([goneRow()?.key, ForYouHolds.count - countBefore]));
        // His own words to a session not heard that the agents daemon refuses for naming a
        // want replaced left his field at their Return, and the daemon keeps none of them:
        // they were lost. The shell keeps them beside the address, the foot says where,
        // and the row of the ask that replaced theirs says them as an answer let go is
        // said, its own-words line opening on them under a note that they were typed for
        // its earlier request, with no row that sends them as they are (DM2UB0, Y2YBTS and
        // VV0WMB, 2026-12-18).
        const nextAt = "2026-12-15T12:20:00.000Z";
        const askedAt = at => Object.assign({}, goneAsk, { said: "Which way now?",
            asked: "Which way now?", since: at, known: `GONEA question ${at}`,
            answers: { want: `question@${at}`, own: true, choices: [] } });
        const nextAsk = askedAt(nextAt);
        const typedOf = row => row.drawer().facts.filter(one => one.label === "What You Typed")
            .map(one => one.value);
        const refusedReplaced = { error: { code: "not-an-ask",
            message: "GONEA asks something else now", refusedBy: "replaced" } };
        // Compared as JSON, as the file's own `same` is, which a list's `same` hides here.
        const saidSame = (what, said, meant) => root.same(what, said, meant);
        const unheardSide = "its session isn't heard just now";
        const notGiven = "your answer could not be given: GONEA asks something else now";
        Sessions.unheardAsks = [goneAsk];
        const typedOn = ownOf(goneRow());
        // Its ask is replaced, and the one in its place served to this shell, before his
        // Return on the line he opened for the first.
        Sessions.unheardAsks = [nextAsk];
        Sessions.knowns = { GONEA: nextAsk.known };
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = refusedReplaced;
        typedOn.given("take the ridge");
        const keptOn = goneRow();
        saidSame("his words refused unheard for a want replaced are kept, the foot saying where, "
            + "and the row of the ask that replaced theirs says them and lays them in",
            [theLauncher.said[0][0], theLauncher.saidLoose, keptOn.side, typedOf(keptOn),
                ownOf(keptOn).offered(), ownOf(keptOn).side, actsOf(keptOn)],
            ["your words are kept on its row in For You \u00b7 GONEA asks something else now",
                true, notGiven, ["take the ridge"], "take the ridge",
                "what you typed for its earlier request is laid in",
                ["verb:on:waiting:own", "verb:on:waiting:notNow"]]);
        // His next answer to that session lets them go, whatever comes of it.
        Sessions.unheardReply = { kept: "GONEA" };
        ownOf(keptOn).given("take the ridge");
        saidSame("his next answer to it lets them go",
            [goneRow().side, typedOf(goneRow()), ownOf(goneRow()).offered === undefined],
            [unheardSide, [], true]);
        // Where the ask that replaced theirs isn't served to this shell yet, no row says
        // them, so the foot points at none: it says they wait for its next request, and
        // that ask's row says them once it comes, and no ask after it.
        Sessions.unheardAsks = [goneAsk];
        Sessions.knowns = { GONEA: goneAsk.known };
        Sessions.unheardReply = refusedReplaced;
        ownOf(goneRow()).given("or the shore");
        saidSame("not served yet, the foot says they wait for it and the old ask's row says none",
            [theLauncher.said[0][0], goneRow().side, typedOf(goneRow())],
            ["your words are kept for its next request \u00b7 GONEA asks something else now",
                unheardSide, []]);
        // That row never said them, so no answer of his on it drops them: a pick there,
        // refused as it will be, leaves them kept, and words typed there again are kept
        // with them, the earlier above the later on lines of their own (DM2UB0 and
        // MJ1XJC, 2026-12-18). Before, any answer to that address let them go unshown.
        goneRow().verbs()[0].run();
        ownOf(goneRow()).given("by the cliff path");
        const bothTyped = "or the shore\nby the cliff path";
        saidSame("a pick on a row that never said them drops none, and words typed there "
            + "again are kept with them",
            [theLauncher.said[0][0], goneRow().side, typedOf(goneRow())],
            ["your words are kept for its next request \u00b7 GONEA asks something else now",
                unheardSide, []]);
        Sessions.unheardAsks = [nextAsk];
        saidSame("the row of the ask that replaced theirs says them all once it is served",
            [goneRow().side, typedOf(goneRow()), ownOf(goneRow()).offered()],
            [notGiven, ["or the shore by the cliff path"], bothTyped]);
        // Where that ask takes no words of his own, no line opens on them, and its drawer
        // says them still.
        Sessions.unheardAsks = [Object.assign({}, nextAsk, { answers: {
            want: `question@${nextAt}`, own: false,
            choices: [{ value: "north", label: "North" }] } })];
        saidSame("an ask that takes no words of his own says what he typed in its drawer still",
            [goneRow().side, typedOf(goneRow()), actsOf(goneRow())],
            [notGiven, ["or the shore by the cliff path"],
                ["verb:on:waiting:answer:0", "verb:on:waiting:notNow"]]);
        Sessions.unheardAsks = [askedAt("2026-12-15T13:00:00.000Z")];
        saidSame("an ask the session raises after that one says none of them",
            [goneRow().side, typedOf(goneRow()), ownOf(goneRow()).offered === undefined],
            [unheardSide, [], true]);
        // Kept among his drafts by a shell before this one, they are said the same.
        theLauncher.draftTexts = Object.assign({}, theLauncher.draftTexts, {
            "refused-unheard:KEPTB": JSON.stringify({ words: "by the weir",
                why: "KEPTB asks something else now", at: Date.parse(nextAt),
                typedTo: "KEPTB question 1", on: "KEPTB question 2" }) });
        Sessions.unheardAsks = [Object.assign({}, nextAsk,
            { address: "KEPTB", known: "KEPTB question 2" })];
        const keptBefore = forYou().find(row => row.key === "on:waiting:want:KEPTB");
        saidSame("words a shell before this one kept among his drafts are said on that row",
            [keptBefore.side, typedOf(keptBefore), ownOf(keptBefore).offered()],
            ["your answer could not be given: KEPTB asks something else now", ["by the weir"],
                "by the weir"]);
        Sessions.unheardAsks = [];
        // Its session heard again by the time it asks anew, that ask's row says them the
        // same, and no ask after it.
        now.refusedNow("WANTB", { words: "past the bar", why: "WANTB asks something else now",
            at: Date.parse(nextAt), typedTo: "WANTB question@1", on: null });
        agents.wants = { WANTB: { answers: twoWays } };
        const heardRow = known => {
            Sessions.knowns = { WANTB: known };
            return forYou().find(one => one.key === "on:waiting:want:WANTB");
        };
        const heardSays = known => {
            const row = heardRow(known);
            return [row.side, typedOf(row), String(ownOf(row)?.offered?.() ?? "")];
        };
        // His answer on the row of the ask they were typed to, which never said them,
        // drops none of them.
        const answeredWas = [agents.answered, agents.answeredHis, agents.unheardAt];
        ownOf(heardRow("WANTB question@1")).given("to the lee");
        saidSame("heard again, the row of the ask that replaced theirs says them, and no other",
            [heardSays("WANTB question@1")[2], heardSays("WANTB question@2"),
                heardSays("WANTB question@3")[2]],
            ["", ["your answer could not be given: WANTB asks something else now",
                ["past the bar"], "past the bar"], ""]);
        ownOf(heardRow("WANTB question@2")).given("past the bar");
        saidSame("his answer on the row that says them, laid in before him, lets them go",
            typedOf(heardRow("WANTB question@2")), []);
        [agents.answered, agents.answeredHis, agents.unheardAt] = answeredWas;
        now.refusedNow("WANTB", null);
        agents.wants = {};
        Sessions.knowns = {};
        Sessions.unheardAnswered = [];
        Sessions.unheardReply = { kept: "" };
        [theLauncher.said, theLauncher.saidLoose] = footGone;
        // A question its session asks again says when it was first asked (the
        // harness's firstSince): For You weighs it from then, whether the daemon
        // keeps it unheard, its session is heard, or it stands beside that
        // session's first, and names it by its new start still.
        const firstAskedAt = "2026-12-12T03:00:00.000Z";
        const askedAgainAt = "2026-12-12T03:50:00.000Z";
        const againAsk = { address: "AGAIN", title: "Again", wants: "question",
            known: "AGAIN question@3", said: "Which tide?", answers: null,
            since: askedAgainAt, firstSince: firstAskedAt };
        const againWeighed = () => JSON.stringify(now.forYouItems
            .filter(item => String(item.is).startsWith("want:AGAIN:"))
            .map(item => [item.is, item.thing.since]));
        const againMeant = JSON.stringify(
            [[`want:AGAIN:question:${askedAgainAt}`, firstAskedAt]]);
        const wantingWas = Sessions.wanting;
        Sessions.unheardAsks = [againAsk];
        expect("an ask kept unheard that was asked again is weighed from its first asking",
            againWeighed() === againMeant, againWeighed());
        Sessions.unheardAsks = [];
        Sessions.wanting = [{ address: "AGAIN", title: "Again", presence: { wants: {
            kind: "question", said: "Which tide?", since: askedAgainAt,
            firstSince: firstAskedAt } } }];
        expect("a heard session's ask that was asked again is weighed from its first asking",
            againWeighed() === againMeant, againWeighed());
        Sessions.wanting = wantingWas;
        const besideWas = [Sessions.running, Sessions.beside];
        Sessions.running = [{ address: "AGAIN", title: "Again", presence: {} }];
        Sessions.beside = { AGAIN: [Object.assign({ beside: true }, againAsk)] };
        expect("an ask beside its session's first that was asked again is weighed from then",
            againWeighed() === againMeant, againWeighed());
        [Sessions.running, Sessions.beside] = besideWas;
        // A session's move asks each session once what it asks beside its first: For
        // You's rows of them and its count of them read one list, where each asked every
        // session itself, so twice at each move of any, 29 of the 99 ms that ten moves
        // among 170 sessions took in the keys lab (2026-12-16).
        const movedWas = [Sessions.running, Sessions.parked];
        Sessions.parked = [];
        Sessions.running = [{ address: "MOVEA", title: "Move A", presence: {} }];
        const askedFrom = Sessions.throughAsked.times;
        Sessions.running = [{ address: "MOVEA", title: "Move A", presence: {} },
            { address: "MOVEB", title: "Move B", presence: {} }];
        const askedIn = Sessions.throughAsked.times - askedFrom;
        [Sessions.running, Sessions.parked] = movedWas;
        expect("a session's move asks each session once what it asks beside its first",
            askedIn === 2, `${askedIn} asks of 2 sessions`);
        // What a session asks beside its first is a row of its own under its session's
        // heading, saying that ask's line, and its acts name that ask alone: a session
        // that asked a question while another ask of its own stood rang for it and
        // listed it nowhere (Y2YBTS's council on the bell, 2026-12-12).
        const besideAt = "2026-12-12T04:00:00.000Z";
        const besideKey = `on:waiting:want:WANTB:approval@${besideAt}`;
        const pushIt = { beside: true, known: "WANTB approval@2", wants: "approval",
            since: besideAt, said: "Push it?", rings: true };
        Sessions.running = [movedB];
        Sessions.beside = { WANTB: [pushIt] };
        // Its first ask has a name of its own as the row is made, which the row's Put
        // It Off must not say.
        Sessions.knowns = { WANTB: "WANTB question@1" };
        const withBeside = forYou();
        const besideRow = withBeside.find(row => row.key === besideKey);
        const cellAt = key => withBeside.findIndex(row => row.key === key);
        expect("what a session asks beside its first is a row of its own under its heading",
            besideRow !== undefined && besideRow.note === "Push it?"
                && cellAt("on:heading:cell:WANTB") >= 0
                && cellAt("on:heading:cell:WANTB") < cellAt("on:waiting:want:WANTB")
                && cellAt(besideKey) > cellAt("on:heading:cell:WANTB")
                && withBeside.filter(row => row.key.startsWith("on:heading:cell:")).length === 1,
            JSON.stringify([withBeside.map(row => row.key), besideRow?.note]));
        expect("it offers Deal With It, Go To and Save It for Later, and no answers",
            JSON.stringify(actsOf(besideRow ?? { verbs: () => [] }).map(key =>
                key.replace(/:on:waiting:want:.*$/u, "")))
                === JSON.stringify(["verb:on:waiting:deal", "verb:on:waiting:go",
                    "verb:on:waiting:notNow"]),
            JSON.stringify(actsOf(besideRow ?? { verbs: () => [] })));
        const besideSteers = Sessions.steered.length;
        besideRow?.verbs().find(act => act.key.startsWith("verb:on:waiting:deal:")).run();
        besideRow?.verbs().find(act => act.key.startsWith("verb:on:waiting:notNow:")).run();
        const besideDid = [Sessions.steered.slice(besideSteers).map(one =>
            [one.address, String(one.fields.text).includes("Push it?")]), Sessions.putOffAsked];
        expect("its Deal With It names that ask, and its Save It for Later puts off that ask alone",
            JSON.stringify(besideDid) === '[[["WANTB",true]],["WANTB WANTB approval@2"]]',
            JSON.stringify(besideDid));
        Sessions.steered = Sessions.steered.slice(0, besideSteers);
        Sessions.putOffAsked = [];
        // Its machine's link being made again, its row keeps its place under its own key,
        // held still and saying for how long, its Save It for Later still naming that ask alone;
        // the row went with the link and came back with it, the cursor losing it. It is
        // among what stands through a redial, and none he can act on from here.
        Sessions.beside = {};
        Sessions.through = { WANTB: [pushIt] };
        Sessions.besideRides = { "WANTB approval@2": 20 };
        const besideRiding = forYou().find(row => row.key === besideKey);
        const besideRode = JSON.stringify([besideRiding?.note, besideRiding?.still,
            besideRiding?.stillWhy, typeof besideRiding?.run, besideRiding?.verbs,
            besideRiding?.operands().map(act => act.key)]);
        besideRiding?.operands()[0].run();
        const rodeOff = JSON.stringify(Sessions.putOffAsked);
        Sessions.putOffAsked = [];
        const ridesAt20 = now.besideAsks;
        Sessions.besideRides = { "WANTB approval@2": 30 };
        const ridesAt30 = now.besideAsks;
        const besideOn = forYou().find(row => row.key === besideKey);
        Sessions.besideRides = {};
        Sessions.through = {};
        const rideGone = forYou().some(row => row.key === besideKey);
        Sessions.beside = { WANTB: [pushIt] };
        const rideBack = forYou().find(row => row.key === besideKey);
        expect("a thing asked beside a first keeps its row while its machine isn't reached, "
            + "held still under its own key, its Save It for Later naming that ask",
            besideRode === JSON.stringify(["Push it? \u00b7 not reached 20 s", true,
                "Session B isn't reached just now \u00b7 try again in a moment", "undefined",
                null, [`verb:on:waiting:notNow:${besideKey}`]])
                && rodeOff === '["WANTB WANTB approval@2"]',
            JSON.stringify([besideRode, rodeOff]));
        expect("ten seconds on its row says the longer count, and its machine reached again "
            + "it says its ask and offers its acts once more",
            besideOn?.note === "Push it? \u00b7 not reached 30 s" && besideOn !== besideRiding
                && !rideGone
                && rideBack?.note === "Push it?" && rideBack !== besideOn
                && actsOf(rideBack ?? { verbs: () => [] }).length === 3,
            JSON.stringify([besideOn?.note, rideBack?.note,
                actsOf(rideBack ?? { verbs: () => [] })]));
        // A held For You makes its rows again only as a list it reads is said anew, so
        // the list of what is asked beside says the count: the row said its first ten
        // seconds for the whole minute where its session's first rode nothing.
        root.same("the list of what is asked beside is said anew as its count turns",
            [ridesAt30 !== ridesAt20, ridesAt20.map(each => each.one.seconds),
                ridesAt30.map(each => each.one.seconds)], [true, [20], [30]]);
        // Where the daemon serves answers of it, its row gives them first, each naming
        // that ask's own want and held to what that ask says, never its session's first:
        // the row gave none, so a session he could reach by answers alone had no row.
        const pushAnswers = { want: "want-push", raised: 7, own: false, choices: [
            { value: "yes", label: "Push", recommended: true }, { value: "no", label: "Hold" }] };
        Sessions.beside = { WANTB: [Object.assign({}, pushIt,
            { answers: pushAnswers, whole: "Push it?\n\nTo main." })] };
        const answersRow = forYou().find(row => row.key === besideKey);
        const answersFrom = agents.answered.length;
        const answersFoot = theLauncher.said;
        answersRow?.verbs().find(act => act.key.startsWith("verb:on:waiting:answer:0:"))?.run();
        answersRow?.verbs().find(act => act.key.startsWith("verb:on:waiting:notNow:"))?.run();
        root.same("with answers served its row gives them, each to that ask's own want and "
            + "what it says, says its line and whole question, and puts off that ask alone",
            [answersRow?.note, actsOf(answersRow ?? { verbs: () => [] }),
                agents.answered.slice(answersFrom).map(one =>
                    [one.address, one.fields, one.want, one.says, one.beside]),
                Sessions.putOffAsked, answersRow?.drawer().body],
            ["Push it?", ["verb:on:waiting:answer:0", "verb:on:waiting:answer:1",
                "verb:on:waiting:deal", "verb:on:waiting:go", "verb:on:waiting:notNow"],
                [["WANTB", { want: "want-push", raised: 7, value: "yes" }, "want-push",
                    "{\"raised\":7}", "Push it?"]],
                ["WANTB WANTB approval@2"], "Push it?\n\nTo main."]);
        agents.answered = agents.answered.slice(0, answersFrom);
        theLauncher.said = answersFoot;
        // A choice of it that bids of a post in his name is said in the launcher's words
        // there too, whatever its session calls it, and his answer to a session that is
        // heard says back the bid its row showed (wants/bid.rs holds his pick to it).
        const bidHeard = "https://example.test/pull/9";
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { whole: "Bid it?", answers: {
            want: "want-push", raised: 7, own: false, choices: [{ value: "yes", label: "Hold",
                description: "nothing goes", bid: { change: bidHeard, mode: "post" } }] } })] };
        const bidsRow = forYou().find(row => row.key === besideKey);
        const bidsAct = bidsRow?.verbs().find(act =>
            act.key.startsWith("verb:on:waiting:answer:0:"));
        bidsAct?.run();
        root.same("a heard session's choice that bids is said in the launcher's words, in its "
            + "row and its drawer, and his answer says back the bid its row showed",
            [bidsAct?.name, bidsAct?.side,
                (bidsRow?.drawer().facts ?? []).map(one => one.value)
                    .filter(value => value.includes(bidHeard)),
                agents.answered.slice(answersFrom).map(one => one.fields)],
            ["Post It in Your Name", bidHeard,
                [`Post It in Your Name \u00b7 posts in your name on ${bidHeard}`],
                [{ want: "want-push", raised: 7, value: "yes",
                    bid: { change: bidHeard, mode: "post" } }]]);
        agents.answered = agents.answered.slice(0, answersFrom);
        theLauncher.said = answersFoot;
        // One he reaches by its answers alone, its machine with no window here, has that
        // row too, where it had none while the row gave no answers; and its whole question
        // said anew under the same name, its row is made again.
        Sessions.running = [Object.assign({}, movedB, { here: false, window: null })];
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { answers: pushAnswers })] };
        const farRow = forYou().find(row => row.key === besideKey);
        Sessions.beside = { WANTB: [Object.assign({}, pushIt,
            { answers: pushAnswers, whole: "Push it?\n\nNow." })] };
        const farAnew = forYou().find(row => row.key === besideKey);
        root.same("a session reached by its answers alone has the row with its answers, made "
            + "again as its whole question is said anew",
            [actsOf(farRow ?? { verbs: () => [] }).slice(0, 2), farAnew !== farRow,
                farAnew?.drawer().body],
            [["verb:on:waiting:answer:0", "verb:on:waiting:answer:1"], true,
                "Push it?\n\nNow."]);
        Sessions.running = [movedB];
        Sessions.beside = { WANTB: [pushIt] };
        Sessions.putOffAsked = [];
        Sessions.knowns = {};
        Sessions.wentTo = null;
        // Said again as it was, its row is the one kept; saying another line, made again.
        const besidePlain = forYou().find(row => row.key === besideKey);
        Sessions.beside = { WANTB: [Object.assign({}, pushIt)] };
        const besideAgain = forYou().find(row => row.key === besideKey);
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { said: "Push it now?" })] };
        const besideAnew = forYou().find(row => row.key === besideKey);
        expect("said again as it was its row is kept, and saying another line it is made again",
            besidePlain !== undefined && besideAgain === besidePlain
                && besideAnew !== besidePlain && besideAnew?.note === "Push it now?",
            JSON.stringify([besideAgain === besidePlain, besideAnew?.note]));
        // Gone from his list its row is let go, and back saying the same it is made anew,
        // as its session's first is: kept on, each ask ever laid beside held its row,
        // and its session as it was then, for as long as the shell ran.
        Sessions.beside = {};
        forYou();
        const besideHeld = Object.keys(now.besidesKept.rows);
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { said: "Push it now?" })] };
        const besideBack = forYou().find(row => row.key === besideKey);
        expect("gone from his list its row is let go, and back it is made anew",
            besideHeld.length === 0 && besideBack !== undefined && besideBack !== besideAnew,
            JSON.stringify([besideHeld, besideBack === besideAnew]));
        // Its first ask put off, or one that only shows him something, its session is
        // among those wanting him no longer, and what it asks beside stands all the same.
        Sessions.beside = { WANTB: [pushIt] };
        const wantedThen = Sessions.wanting;
        Sessions.wanting = [];
        const alone = forYou().map(row => row.key).filter(key => key.includes("WANTB"));
        expect("its first ask off his list, what it asks beside it stands there still",
            JSON.stringify(alone) === JSON.stringify(["on:heading:cell:WANTB", besideKey]),
            JSON.stringify(alone));
        // Each count he reads counts that row as the list does: what needs him now, which
        // his bar says, what For You's head says, and what For You's own row is marked by
        // (WCJQSG, 2026-12-12: the tray and the head say the list's count). It is somebody
        // waiting on his answer too, which the puppy on the ledge stands for
        // (ForYouHolds.asks).
        const countedWith = [now.needsNow, now.toDoCount, now.waitsNow, ForYouHolds.asks];
        Sessions.beside = {};
        const countedBare = [now.needsNow, now.toDoCount, now.waitsNow, ForYouHolds.asks];
        Sessions.beside = { WANTB: [pushIt] };
        root.same("the row for what stands beside counts as one in what needs him now, at "
            + "For You's head, in what For You holds and in who waits on his answer",
            countedWith.map((count, at) => count - countedBare[at]), [1, 1, 1, 1]);
        // Where it leads what needs him, home's line says the kind of ask it is, not the
        // kind its session leads with.
        Sessions.wantedAs = { approval: "needs your yes" };
        const besideToDos = WaitingOnYou.now;
        WaitingOnYou.now = [];
        root.same("home's line says a thing asked beside by its own kind of ask",
            now.homeSays(), "Session B needs your yes");
        Sessions.wantedAs = {};
        Sessions.wanting = wantedThen;
        WaitingOnYou.now = besideToDos;
        // A look laid beside that its session lists among its looks is its own row among
        // the looks, so none is made of it here; one it lists nowhere keeps this row.
        const drawing = { wanting: [{ kind: "approval", since: besideAt,
            ask: { look: { title: "A Drawing", target: "/quests/q/a.png" } } }] };
        const besideKeys = () => forYou().map(row => row.key)
            .filter(key => key.startsWith("on:waiting:want:WANTB:"));
        Sessions.running = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, drawing, { looks: [{ target: "/quests/q/a.png" }] }) })];
        const laysLook = besideKeys();
        Sessions.running = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, drawing, { looks: [{ target: "/quests/q/other.png" }] }) })];
        const laysUnlisted = besideKeys();
        // Such a one rides its machine's redial held still as any does, weighed as the
        // daemon serves it and not as the copy For You keeps, whose answers are taken out:
        // reached by its answers alone, its row stood offering Deal With It to a machine
        // no link reached.
        Sessions.through = { WANTB: [Object.assign({}, pushIt, { answers: pushAnswers })] };
        Sessions.besideRides = { "WANTB approval@2": 20 };
        const unlistedRides = forYou().find(row => row.key === besideKey);
        const unlistedRode = [unlistedRides?.still, unlistedRides?.note,
            typeof unlistedRides?.run];
        Sessions.through = {};
        Sessions.besideRides = {};
        // Answers served of such a look are not given from its row, which opens nothing:
        // one given there would say he saw what he was never shown.
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { answers: pushAnswers })] };
        const unlistedActs = actsOf(forYou().find(row => row.key === besideKey)
            ?? { verbs: () => [] });
        Sessions.beside = { WANTB: [pushIt] };
        // The one its presence leads with by now is its first's row, the daemon's record
        // trailing the presence for a moment.
        Sessions.running = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, { wants: { kind: "approval", since: besideAt } }) })];
        const leadsNow = besideKeys();
        Sessions.running = [movedB];
        Sessions.beside = { WANTB: [Object.assign({}, pushIt, { beside: false })] };
        const itsFirst = besideKeys();
        Sessions.beside = {};
        const noneBeside = besideKeys();
        expect("a look listed among its looks, the ask it now leads with, the first ask "
            + "itself and nothing beside make no such row, and a look listed nowhere keeps it",
            JSON.stringify([laysLook, leadsNow, itsFirst, noneBeside, laysUnlisted])
                === JSON.stringify([[], [], [], [], [besideKey]]),
            JSON.stringify([laysLook, leadsNow, itsFirst, noneBeside, laysUnlisted]));
        root.same("a look listed nowhere keeps its row with none of its answers", unlistedActs,
            ["verb:on:waiting:deal", "verb:on:waiting:go", "verb:on:waiting:notNow"]);
        root.same("a look listed nowhere rides its machine's redial held still", unlistedRode,
            [true, "Push it? \u00b7 not reached 20 s", "undefined"]);
        // A look raised beside what its session leads with that reads as a look by its want
        // (LookWants.js) stands among his looks, where it rang for nothing and stood in no
        // list, and so makes no row here; its session's first keeps its own. One that only
        // shows him something stands while its session asks it and he hasn't put it off
        // (Sessions.asksStanding), in his reach or not; asked no more, it is no look.
        const pageBeside = { wanting: [{ kind: "approval", since: besideAt, said: "Look: A Page",
            ask: { look: { kind: "page", title: "A Page", target: "https://example.com/a" },
                choices: [{ value: "seen", label: "Just See" }] } }] };
        Sessions.running = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, pageBeside) })];
        Sessions.beside = { WANTB: [pushIt] };
        Sessions.asksStanding = { WANTB: [pushIt] };
        const pageLooks = () => now.looks.reading.concat(now.looks.waiting)
            .filter(one => one.want?.address === "WANTB").map(one => [one.id, one.besides]);
        const drawsLook = [besideKeys(), pageLooks(),
            forYou().some(row => row.key === "on:waiting:want:WANTB")];
        // It only shows him something, so dd clears it as it clears a session's ask, its
        // session told (DM2UB0's terms, 2026-12-18), where it said that only opening it
        // ends it.
        const pageShown = now.looks.reading.concat(now.looks.waiting)
            .find(one => one.want?.address === "WANTB") ?? null;
        const pageLaid = pageShown === null ? null : now.lookRow(pageShown, Date.now());
        const pageClears = pageLaid === null ? [] : [pageLaid.unended ?? "",
            pageLaid.verbs().filter(act => act.cleared === true)
                .map(act => [act.name, act.act, act.tells])];
        // What it clears is the look's own want, by the name its session asks it under;
        // and one raised so that neither only shows nor offers a choice is the yes it
        // was raised as, which dd clears none of.
        Sessions.clearsAsked = [];
        for (const act of (pageLaid?.verbs() ?? []).filter(one => one.cleared === true))
            act.run();
        const pageAsked = Sessions.clearsAsked;
        Sessions.clearsAsked = [];
        const pageBare = pageShown === null ? null
            : now.lookRow(Object.assign({}, pageShown, { shows: false }), Date.now());
        const pageHeld = pageBare === null ? [] : [pageBare.unended,
            pageBare.verbs().filter(act => act.cleared === true).length];
        // Its machine out of reach and no word of its session moved, it is heard out of
        // reach all the same: read then, that he saw it is kept and nothing is sent, where
        // heard as it stood in reach its "seen" went out to a machine no link reached.
        const pageNear = Sessions.running;
        Sessions.running = [Object.assign({}, pageNear[0], { reachable: false })];
        const pageAway = now.looks.reading.concat(now.looks.waiting)
            .find(one => one.want?.address === "WANTB") ?? null;
        const pageSeen = now.looksSeenAway;
        const pageKept = now.lookAnswers;
        const pageSent = agents.answered.length;
        // It rides nothing, whatever the thing the daemon serves for it would: it says
        // out of reach, as a look to read that a session leads with does.
        Sessions.through = { WANTB: [pushIt] };
        Sessions.besideRides = { "WANTB approval@2": 20 };
        const pageSide = pageAway === null ? ""
            : now.lookSide(pageAway, Date.now(), now.forYouSaid(Date.now())).split(" \u00b7 ")[0];
        Sessions.through = {};
        Sessions.besideRides = {};
        if (pageAway !== null)
            now.answerLook(pageAway, { value: "seen", label: "Just See" });
        const pageRead = [pageSide, pageAway?.unreached, agents.answered.length - pageSent,
            Object.keys(now.looksSeenAway)];
        // Its machine back and nothing else of its session moved, its session is told it
        // was seen, once, by the look's own ask and title.
        Sessions.running = pageNear;
        const pageBack = agents.answered.slice(pageSent)
            .map(one => [one.address, one.fields.want, one.fields.value, one.beside]);
        agents.answered = agents.answered.slice(0, pageSent);
        now.lookAnswers = pageKept;
        now.looksSeenAway = pageSeen;
        Sessions.beside = {};
        const readsFar = pageLooks();
        Sessions.asksStanding = {};
        const noLook = pageLooks();
        // One offering choices of its own waits on him, so it is a look only while he can
        // act on it from here (Sessions.standingHere), For You counts it as the look it is,
        // and its Save It for Later names the ask it came in, never its session's first, as an
        // answer given on it does.
        const pageAsks = Object.assign({}, pageBeside.wanting[0], { ask: Object.assign({},
            pageBeside.wanting[0].ask, { choices: [{ value: "keep", label: "Keep It" },
                { value: "drop", label: "Drop It" }] }) });
        Sessions.running = [Object.assign({}, movedB, { presence: Object.assign({},
            movedB.presence, { wanting: [pageAsks] }) })];
        Sessions.asksStanding = { WANTB: [pushIt] };
        const asksFar = pageLooks();
        // Nor is it a row in Agents for the minute of a redial: it had none before its
        // link dropped, and one it can't be answered from came and went with the redial.
        Sessions.through = { WANTB: [pushIt] };
        Sessions.besideRides = { "WANTB approval@2": 20 };
        const asksRide = besideKeys();
        // It stands among his looks for that minute, though, as it did before the link
        // dropped, saying for how long its machine hasn't been reached by the count of
        // its own ask, which its first's answers say nothing of; an answer pressed then
        // is sent nowhere and says why on the foot. Its ride over, it is no look.
        const asksNear = Sessions.running;
        Sessions.running = [Object.assign({}, asksNear[0], { reachable: false })];
        Sessions.ridesFor = { WANTB: 40 };
        const rideLook = now.looks.waiting.find(one => one.want?.address === "WANTB") ?? null;
        const rideFoot = [theLauncher.said, theLauncher.saidLoose];
        const rideFrom = agents.answered.length;
        const rideKept = now.lookAnswers;
        theLauncher.said = [];
        if (rideLook !== null)
            now.answerLook(rideLook, { value: "keep", label: "Keep It" });
        const ridesLook = [pageLooks(), rideLook === null ? ""
            : now.lookSide(rideLook, Date.now(), now.forYouSaid(Date.now())).split(" \u00b7 ")[0],
            theLauncher.said, agents.answered.length - rideFrom,
            now.lookAnswers === rideKept, besideKeys()];
        now.lookAnswers = rideKept;
        theLauncher.said = rideFoot[0];
        theLauncher.saidLoose = rideFoot[1];
        // For You counts it meanwhile, and its Save It for Later names the ask it came in, never
        // its session's first.
        const rideCounts = ForYouHolds.holds.looks.map(one => one.id)
            .filter(id => id.startsWith("want:WANTB:"));
        Sessions.knowns = { WANTB: "WANTB question@1" };
        const rideActs = rideLook === null ? [] : now.lookRow(rideLook, Date.now()).verbs();
        const rideOffFrom = Sessions.putOffAsked.length;
        rideActs[rideActs.length - 1]?.run();
        const rideOff = [rideCounts, Sessions.putOffAsked.slice(rideOffFrom)];
        Sessions.putOffAsked = Sessions.putOffAsked.slice(0, rideOffFrom);
        Sessions.knowns = {};
        // Its first lowered since, the look leads its session under the same id: a press
        // on the row drawn while it stood beside says why on the foot all the same, its
        // session found as the look is heard now.
        const rideKeep = { value: "keep", label: "Keep It" };
        const rideWanting = Sessions.wanting;
        const rideRunning = Sessions.running;
        Sessions.running = [];
        Sessions.wanting = [Object.assign({}, rideRunning[0], { presence: Object.assign({},
            rideRunning[0].presence, { wants: pageAsks, wanting: [pageAsks] }) })];
        theLauncher.said = [];
        if (rideLook !== null)
            now.answerLook(rideLook, rideKeep);
        const rideLeads = [theLauncher.said, agents.answered.length - rideFrom];
        Sessions.wanting = rideWanting;
        Sessions.running = rideRunning;
        const ledAt20 = now.ledHeard;
        // Its count turned with no session moved, it is heard anew, so what's made from
        // the looks is made again.
        Sessions.besideRides = { "WANTB approval@2": 30 };
        const rideAgain = now.looks.waiting.find(one => one.want?.address === "WANTB") ?? null;
        const rideTurned = [now.ledHeard !== ledAt20 && rideAgain !== null
            && rideAgain !== rideLook, rideAgain === null ? ""
            : now.lookSide(rideAgain, Date.now(), now.forYouSaid(Date.now()))
                .split(" \u00b7 ")[0]];
        // Its minute just over and the lists not yet weighed again, it stands still: a
        // press then says the same, where it did nothing and said nothing.
        Sessions.besideRides = {};
        theLauncher.said = [];
        const rideLast = now.looks.waiting.find(one => one.want?.address === "WANTB") ?? null;
        if (rideLast !== null)
            now.answerLook(rideLast, rideKeep);
        const rideEnds = [theLauncher.said, agents.answered.length - rideFrom];
        theLauncher.said = rideFoot[0];
        theLauncher.saidLoose = rideFoot[1];
        Sessions.through = {};
        Sessions.ridesFor = {};
        const rideOver = pageLooks();
        Sessions.running = asksNear;
        Sessions.beside = { WANTB: [pushIt] };
        const countsLook = ForYouHolds.holds.looks.map(one => one.id)
            .filter(id => id.startsWith("want:WANTB:"));
        Sessions.knowns = { WANTB: "WANTB question@1" };
        const askedLook = now.looks.waiting.find(one => one.want?.address === "WANTB") ?? null;
        const askedActs = askedLook === null ? [] : now.lookRow(askedLook, Date.now()).verbs();
        const offBefore = Sessions.putOffAsked.length;
        askedActs[askedActs.length - 1]?.run();
        const offBeside = Sessions.putOffAsked.slice(offBefore);
        Sessions.putOffAsked = Sessions.putOffAsked.slice(0, offBefore);
        const keptFrom = agents.answered.length;
        const keptAnswers = now.lookAnswers;
        const keptFoot = theLauncher.said;
        if (askedLook !== null)
            now.answerLook(askedLook, { value: "keep", label: "Keep It" });
        const keptBeside = agents.answered.slice(keptFrom)
            .map(one => [one.address, one.fields.want, one.fields.value, one.beside]);
        agents.answered = agents.answered.slice(0, keptFrom);
        now.lookAnswers = keptAnswers;
        theLauncher.said = keptFoot;
        Sessions.knowns = {};
        Sessions.beside = {};
        Sessions.asksStanding = {};
        const besideId = `want:WANTB:approval@${besideAt}`;
        root.same("a look raised beside a first that reads as a look stands among his looks, "
            + "its first's row with it, and makes no row beside; one that only shows stays "
            + "his out of reach; asked no more, it is no look",
            [drawsLook, readsFar, noLook], [[[], [[besideId, true]], true], [[besideId, true]],
                []]);
        root.same("a look raised beside a first with choices of its own is no look out of his "
            + "reach, is counted among what For You holds, and is put off and answered by its "
            + "own name", [asksFar, countsLook, offBeside, keptBeside], [[], [besideId],
                ["WANTB WANTB approval@2"], [["WANTB", `approval@${besideAt}`, "keep", "A Page"]]]);
        root.same("such a look out of his reach is no row in Agents while its machine's link "
            + "is made again", asksRide, []);
        root.same("and stands among his looks for that minute, saying for how long by its own "
            + "ask's count, answered nowhere and saying why, and no longer",
            [ridesLook, rideTurned, rideOver], [[[[besideId, true]], "not reached 20 s",
                [["Session B isn't reached just now \u00b7 try again in a moment", ""]],
                0, true, []], [true, "not reached 30 s"], []]);
        root.same("a press on its row drawn beside a first, the look leading since, and one as "
            + "its minute ends before the lists are weighed again, each say why and send nothing",
            [rideLeads, rideEnds], [[[["Session B isn't reached just now \u00b7 try again in a "
                + "moment", ""]], 0], [[["Session B isn't reached just now \u00b7 try again in "
                + "a moment", ""]], 0]]);
        root.same("and is counted among what For You holds and put off by its own name "
            + "meanwhile", rideOff, [[besideId], ["WANTB WANTB approval@2"]]);
        root.same("a look to read raised beside a first, its machine out of reach and nothing "
            + "of its session moved, says so, riding nothing, and is kept as seen when read, "
            + "with nothing sent", pageRead,
            ["out of reach", true, 0, [`want:WANTB:approval@${besideAt}`]]);
        root.same("dd on a look its session raised only to show him something clears it, "
            + "its session told as the launcher closes", pageClears,
            ["", [["Clear It", "ending", "cleared \u00b7 its session is told as this closes "
                + "\u00b7 u brings it back"]]]);
        root.same("what it clears is that look's own want, and one that neither only shows "
            + "nor offers a choice is cleared by no dd, its window alone answering it",
            [pageAsked, pageHeld], [["WANTB WANTB approval@2"], ["guard", 0]]);
        root.same("and its machine back, its session is told it was seen, once, by the look's "
            + "own ask", pageBack, [["WANTB", `approval@${besideAt}`, "seen", "A Page"]]);
        Sessions.running = [];
        // Two asking stand together in Agents, never loose among the
        // to-dos (Joel, 2026-11-18 10:18), ahead of them, since each blocks
        // its session, in the hue of what it holds and counting them, as one
        // alone does too (cellsHeaded). Inside, each ask stands under its
        // session's heading, which says whose it is and counts for nothing.
        WaitingOnYou.now = [toDo("Sign In"), toDo("Say Yes")];
        Sessions.wanting = Sessions.wanting.concat([{ address: "WANTC", title: "Session W",
            presence: { session: "s-w", addresses: [], wants: { kind: "question",
                said: "Which?" } } }]);
        const led = laid();
        const gathered = (led[0]?.verbs?.() ?? []).filter(row => row.heading !== true);
        const headed = (led[0]?.verbs?.() ?? []).filter(row => row.heading === true);
        expect("two asking lead For You in Agents, in its hue, counted",
            led[0]?.key === agentsAsking && gathered.length === 2 && headed.length === 2
                && led.every(row => !row.key.startsWith("on:waiting:want:"))
                && led[0].hue === (gathered[0].hue ?? "") && led[0].hue !== "muted"
                && led[0].side === "2",
            JSON.stringify(led.map(row => `${row.key} ${row.hue} ${row.side}`)));
        // A to-do whose identity reads as a want's (a quest named want, an
        // id that's a session's address) keeps a row of its own beside it.
        WaitingOnYou.now = [toDo("want:WANTC")];
        const clashing = forYou().map(row => row.key)
            .filter(key => key.endsWith("want:WANTC"));
        expect("a to-do named as a want is, beside it, a row of its own",
            JSON.stringify(clashing.sort())
                === JSON.stringify(["on:waiting:item:want:WANTC", "on:waiting:want:WANTC"]),
            JSON.stringify(clashing));
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        now.lookTexts = {};
        cellsHeaded(forYou, toDo, lookAt);
        ownToDoLeads(forYou);
        farToDoStands(forYou);
        answersInPlace(forYou);
        nextLetterOpens(toDo);
        answeredLetterGoes();
        answeredAskStandsUncounted(forYou);
        letterHeadFits();
        everyAskHasAWayOut(forYou, toDo);
        heldKindRowsListAnew(lookAt);
        rowsHoldingRowsGoOut(forYou, toDo, lookAt);
        clearedAskStaysOut();
        standingSessionShows(forYou);
        answerThatReachedNobodyIsRead(toDo);
        changedThingsShowAgain(toDo, lookAt);
        trayLightsForWhatNeedsHim(toDo, lookAt);
        forYouIsFiveMenus(toDo, lookAt);
        forYouHoldsFourKinds(toDo, lookAt);
        forYouKeepsLater(toDo);
        latelyRowGoesOut(toDo);
        reopenRowGoesOut(toDo);
        clearSaysWhyNot(toDo);
        ddClearsWhatIsNoAsk(toDo, lookAt);
        doneKept(toDo);
        historyAddsUp(toDo);
        shut(piece, toDo);
        remakesWhatChanged(toDo);
    }

    // A to-do a session on another machine says (WaitingOnYou.qml's afar)
    // is a row as one of this machine's is, and differs in three things.
    // It offers Mark It Done only where the to-do daemon gave it a done
    // to ask, since a session that gives no address and name has nobody a
    // done could be told to, and keeps Save It for Later either way. It blocks
    // no session here, its quest and owner being its session's own words.
    // And a word of his the daemon refused, which no press mends, is said
    // on the launcher's next opening, its row standing again.
    function farToDoStands(forYou) {
        const ask = act => ({ ask: "act", act, item: "QEST-E:sign-afar", of: "FARAWY/Far",
            said: "1 x" });
        const afar = done => ({ v: 2, title: "Sign Afar", quest: "QEST-E", from: "ACTED",
            ready: true, raisedAt: Date.now(), far: { key: "to-do:QEST-E:sign-afar",
                of: "FARAWY/Far", done: false, putOff: false, owed: null,
                asks: { done: done ? ask("done") : null, notNow: ask("notNow") } } });
        const wanting = { address: "ACTED", title: "Session E", presence: { session: "s-e",
            owns: ["QEST-E"], quest: "QEST-E", addresses: ["ACTED"],
            wants: { kind: "action", said: "Sign it" } } };
        const stood = [WaitingOnYou.now, Sessions.running, Sessions.wanting,
            WaitingOnYou.sessionOf];
        Sessions.running = [wanting];
        Sessions.wanting = [wanting];
        WaitingOnYou.sessionOf = {};
        const settles = () => forYou().find(row => row.key === "on:waiting:item:Sign Afar")
            ?.verbs().map(act => act.name)
            .filter(name => name === "Mark It Done" || name === "Save It for Later") ?? null;
        WaitingOnYou.now = [afar(true)];
        const named = settles();
        WaitingOnYou.now = [afar(false)];
        const unnamed = settles();
        expect("a to-do said on another machine offers Done only where the daemon gave one",
            JSON.stringify([named, unnamed])
                === JSON.stringify([["Mark It Done", "Save It for Later"], ["Save It for Later"]]),
            JSON.stringify([named, unnamed]));
        const home = Object.assign({}, afar(true));
        delete home.far;
        const blocks = [now.itemThing(home).blocks, now.itemThing(afar(true)).blocks];
        expect("it blocks no session here, where this machine's own of that quest blocks one",
            JSON.stringify(blocks) === "[1,0]", JSON.stringify(blocks));
        const toldBefore = theLauncher.toldShut.length;
        WaitingOnYou.unkept(afar(true), "done");
        const told = theLauncher.toldShut.slice(toldBefore).map(one => one[0][0][1]);
        expect("his word the to-do daemon refused is said on the launcher's next opening",
            JSON.stringify(told) === JSON.stringify([now.waitingSaid("unkept", {})])
                && told[0] !== "",
            JSON.stringify(told));
        [WaitingOnYou.now, Sessions.running, Sessions.wanting, WaitingOnYou.sessionOf] = stood;
    }

    // What needs Joel now stands under the cell behind each (What Needs Me,
    // 2026-11-18): what a session wants under that session's heading, the
    // look it left loose by its own title, and each heading saying its cell as Agents'
    // row for it does, its name and how the agents daemon says it stands.
    // Every cell's heading and rows stand inside Agents, and Joel's
    // own to-dos loose at For You's top under no heading (Joel, 2026-11-25
    // 21:52: "it also makes no sense for the agents to be top level").
    // A session whose want is an action asks it as one of its own to-dos:
    // that to-do leads its cell, under its heading, and a look it left
    // long before stands loose by its own title, under no heading; its
    // standing moving is heard though it asks nothing as an agent.
    function ownToDoLeads(forYou) {
        const acted = { address: "ACTED", title: "Session E", presence: { session: "s-e",
            owns: ["QEST-E"], quest: "QEST-E", addresses: ["ACTED"],
            wants: { kind: "action", said: "Sign it" } } };
        Sessions.running = [acted];
        Sessions.wanting = [acted];
        agents.rows.ACTED = { key: "agent:ACTED", name: "Session E", side: "",
            doing: "listening" };
        const form = { v: 2, title: "Sign The Form", quest: "QEST-E", ready: false,
            raisedAt: Date.now() };
        WaitingOnYou.sessionOf = { "Sign The Form": acted };
        WaitingOnYou.now = [form];
        now.lookTexts = { "e.json": JSON.stringify({ v: 1, id: "e", kind: "page",
            at: new Date(Date.now() - 7 * 3600000).toISOString(),
            target: "https://example.com", title: "Read E", why: "Because.",
            state: "waiting", session: "s-e", choices: [{ value: "Keep" }] }) };
        const shown = () => forYou().map(row => [row.key, row.heading === true ? row.name : ""]);
        const read = shown();
        expect("a session's own to-do it asks leads its cell, under its heading",
            JSON.stringify(read) === JSON.stringify([["on:look:e", ""],
                ["on:waitingOnYou:kind:agent", ""],
                ["on:heading:cell:ACTED", "Session E \u00b7 listening"],
                ["on:waiting:item:Sign The Form", ""]]),
            JSON.stringify(read));
        // Inside, Talk to its session follows dealing with it there, so
        // what's working on it is reached from it (42P0R4, 2026-11-19); one
        // done in a window of its own leads with going there.
        const formKey = "on:waiting:item:Sign The Form";
        const actsOf = () => forYou().find(row => row.key === formKey).verbs()
            .slice(0, 3).map(act => [act.name, act.to ?? ""]);
        const formActs = actsOf();
        expect("a session's to-do offers Talk to it after Deal With It, then Go To",
            JSON.stringify(formActs) === JSON.stringify(
                [["Deal With It", ""], ["talk", "ACTED"], ["Go To", ""]]),
            JSON.stringify(formActs));
        // In a launcher that holds the doors into Agents, its cell's page
        // is offered ahead of Talk. The doors are stood in.
        const formSources = theLauncher.sources;
        theLauncher.sources = formSources.concat([{ settings: { name: "doors" },
            withCell: (acts, address, name) =>
                acts.concat([{ name: `Its Cell ${address} ${name}` }]) }]);
        const formCelled = forYou().find(row => row.key === formKey).verbs()
            .slice(0, 4).map(act => act.name);
        theLauncher.sources = formSources;
        expect("a session's to-do leads to its cell's page, after Deal With It",
            JSON.stringify(formCelled) === JSON.stringify(
                ["Deal With It", "Its Cell ACTED Session E", "talk", "Go To"]),
            JSON.stringify(formCelled));
        // Its quest's act stands for the quest, so it says it's a thing and
        // shows the quest's drawer; with no quest listed, none. A quest's
        // row is as Quests makes it: a name, its summary as its whole
        // words, and no drawer of its own, the launcher making one of
        // those two. Stood in with a drawer no quest's row holds, the case
        // passed while the act showed none for any real quest.
        const questAct = () => forYou().find(row => row.key === formKey).verbs()
            .find(act => act.key.startsWith("verb:on:waiting:quest:")) ?? null;
        expect("a to-do whose quest isn't listed offers no act for it", questAct() === null,
            JSON.stringify(questAct()?.key));
        const questRow = { key: "quest:QEST-E", name: "Quest E", thing: true,
            reads: "What the quest is about." };
        quests.rows = [questRow];
        const opens = questAct();
        const opened = [opens?.thing, opens?.side, opens?.drawer?.()];
        expect("a to-do's quest act is a thing showing the drawer made of its quest's row",
            JSON.stringify(opened) === JSON.stringify([true, "Quest E", { title: "Quest E",
                body: "What the quest is about.", picture: "", across: 0, down: 0 }]),
            JSON.stringify(opened));
        const plate = { title: "Quest E", facts: [{ label: "Kind", value: "quest" }] };
        quests.rows = [Object.assign({ drawer: () => plate }, questRow)];
        expect("and the drawer its quest's row holds, where it holds one",
            questAct()?.drawer?.() === plate, JSON.stringify(questAct()?.drawer?.()));
        const enteredBefore = theLauncher.entered.length;
        opens?.run();
        expect("Return on it steps into the quest's row",
            JSON.stringify(theLauncher.entered.slice(enteredBefore))
                === JSON.stringify(["quest:QEST-E"]),
            JSON.stringify(theLauncher.entered.slice(enteredBefore)));
        quests.rows = [];
        WaitingOnYou.now = [Object.assign({}, form, { window: "forms" })];
        const ownActs = actsOf();
        expect("one done in a window of its own leads with Go To, then Deal With It and Talk",
            JSON.stringify(ownActs) === JSON.stringify(
                [["Go To", ""], ["Deal With It", ""], ["talk", "ACTED"]]),
            JSON.stringify(ownActs));
        WaitingOnYou.now = [form];
        // While it asks a question or a yes, no row offers Talk to it, the
        // look it left included: its words would wait for the answer they
        // were meant to shape.
        const talksOf = key => forYou().find(row => row.key === key)?.verbs()
            .filter(act => act.name === "talk").length;
        const talksActing = [talksOf("on:waiting:item:Sign The Form"), talksOf("on:look:e")];
        const asked = Object.assign({}, acted, { presence: Object.assign({}, acted.presence,
            { wants: { kind: "question", said: "Which?" } }) });
        Sessions.running = [asked];
        Sessions.wanting = [asked];
        WaitingOnYou.sessionOf = { "Sign The Form": asked };
        // Its want, asked of Agents, stands as a row of its own.
        const talksAll = () => [talksOf("on:waiting:item:Sign The Form"), talksOf("on:look:e"),
            talksOf("on:waiting:want:ACTED")];
        const talksAsking = talksAll();
        // One whose yes only shows him a look to read holds no ask open, so
        // his words reach it as a talk: its rows offer Talk (Shows.js).
        const showing = Object.assign({}, acted, { presence: Object.assign({},
            acted.presence, { wants: { kind: "approval", said: "Look: A review",
                ask: { choices: [{ value: "seen", label: "Just See" }] } } }) });
        Sessions.running = [showing];
        Sessions.wanting = [showing];
        WaitingOnYou.sessionOf = { "Sign The Form": showing };
        const talksShown = [talksOf("on:waiting:item:Sign The Form"), talksOf("on:look:e")];
        expect("a session whose yes only shows a look to read is offered Talk on its rows",
            JSON.stringify(talksShown) === "[1,1]", JSON.stringify(talksShown));
        const approved = Object.assign({}, acted, { presence: Object.assign({},
            acted.presence, { wants: { kind: "approval", said: "May I?" } }) });
        Sessions.running = [approved];
        Sessions.wanting = [approved];
        WaitingOnYou.sessionOf = { "Sign The Form": approved };
        const talksYes = talksAll();
        // Parked, it runs no ask: woken, it reads its inbox as it starts,
        // so Talk reaches it, waking it as Agents' own row does.
        Sessions.running = [];
        Sessions.parked = [approved];
        const talksParked = talksAll();
        Sessions.parked = [];
        expect("no row offers Talk to a session while it asks or wants a yes, but parked",
            JSON.stringify([talksActing, talksAsking, talksYes, talksParked])
                === "[[1,1],[0,0,0],[0,0,0],[1,1,1]]",
            JSON.stringify([talksActing, talksAsking, talksYes, talksParked]));
        // With Agents not there to talk through, its to-do offers no Talk,
        // rather than one that goes nowhere, and keeps its own acts; its
        // want has no row, the row being Agents' (forYouItems).
        const blocked = Object.assign({}, acted, { presence: Object.assign({},
            acted.presence, { wants: { kind: "blocked", said: "Stuck" } }) });
        Sessions.running = [blocked];
        Sessions.wanting = [blocked];
        WaitingOnYou.sessionOf = { "Sign The Form": blocked };
        const withAgents = talksAll();
        const sources = theLauncher.sources;
        theLauncher.sources = sources.filter(one => one !== agents);
        const namesOf = key => forYou().find(row => row.key === key)?.verbs()
            .map(act => act.name) ?? null;
        const without = [namesOf("on:waiting:item:Sign The Form"),
            namesOf("on:waiting:want:ACTED")];
        theLauncher.sources = sources;
        expect("with Agents gone, its to-do offers no Talk, keeping its own acts, and no want row",
            JSON.stringify([withAgents, without]) === JSON.stringify([[1, 1, 1],
                [["Deal With It", "Go To", "Mark It Done", "Save It for Later", "Clear It"],
                    null]]),
            JSON.stringify([withAgents, without]));
        // Its look offers Talk and then Go To where it has a window, and only
        // Go To while it asks, among the look's own Open and Clear.
        const lookActs = () => forYou().find(row => row.key === "on:look:e").verbs()
            .map(act => act.key)
            .filter(key => key === "verb:agent:talk" || key.startsWith("verb:on:waiting:go:"));
        const windowed = session => Object.assign({}, session, { window: 3 });
        Sessions.running = [windowed(acted)];
        Sessions.wanting = [windowed(acted)];
        const actingLook = lookActs();
        Sessions.running = [windowed(asked)];
        Sessions.wanting = [windowed(asked)];
        const askingLook = lookActs();
        expect("a look offers Talk to its windowed cell, then Go To, and only Go To as it asks",
            JSON.stringify([actingLook, askingLook]) === JSON.stringify([
                ["verb:agent:talk", "verb:on:waiting:go:on:look:e"],
                ["verb:on:waiting:go:on:look:e"]]),
            JSON.stringify([actingLook, askingLook]));
        // A look done with, as the to-do daemon serves it to History and
        // held in no file of the shell's, leads to its cell as well, by
        // the cell its row names alone: Open, then Talk, then Go To. One
        // written before looks named their cell still leads to the session
        // that left it, on its quest; one whose cell has ended with no
        // answer for it keeps Open only. What holds an unnamed one to its
        // quest (Looks.js's cellFor) is the two cases with a session on
        // another quest that merely lists its name: served, and made by the
        // shell.
        const historyActs = held => now.lookServed({ held: Object.assign({ id: "h",
            kind: "page", title: "Read H", target: "https://example.com", state: "opened" },
            held) }, "row:looks-history:h").verbs().map(act => act.key)
            .filter(key => key === "verb:agent:talk" || key.startsWith("verb:on:waiting:go:")
                || key.startsWith("verb:on:look:open:"));
        Sessions.running = [windowed(acted)];
        Sessions.wanting = [windowed(acted)];
        const servedActs = historyActs({ cell: "ACTED" });
        expect("a look done with offers Open, then Talk to its cell and Go To, from History",
            JSON.stringify(servedActs) === JSON.stringify(["verb:on:look:open:h",
                "verb:agent:talk", "verb:on:waiting:go:on:look:h"]),
            JSON.stringify(servedActs));
        // A terminal look's Open in History goes by the name its waiting row
        // gave it, the one Explain It is told (Now.qml's cellActs).
        const servedOpen = now.lookServed({ held: { id: "r", kind: "terminal",
            title: "Read R", target: "", state: "opened", happened: "It ran.",
            act: "Review It", cell: "ACTED" } }, "row:looks-history:r").verbs()
            .find(act => act.key === "verb:on:look:open:r");
        expect("a terminal look's Open in History goes by its own words, as its row did",
            servedOpen !== undefined && servedOpen.name === "Review It",
            JSON.stringify(servedOpen?.name));
        const unnamedActs = historyActs({ session: "s-old", address: "ACTED", quest: "QEST-E" });
        expect("a look done with naming no cell leads to the session that left it",
            JSON.stringify(unnamedActs) === JSON.stringify(["verb:on:look:open:h",
                "verb:agent:talk", "verb:on:waiting:go:on:look:h"]),
            JSON.stringify(unnamedActs));
        Sessions.running = [windowed(Object.assign({}, acted, { presence: Object.assign({},
            acted.presence, { addresses: ["ACTED", "GONEGO"] }) }))];
        // In a launcher that holds the doors into Agents, a look hands its
        // acts through them with the cell behind it and the verb its Open
        // says, so its step holds Its Cell after Open, and never among
        // the choices a row that waits on a pick rests on; from History
        // too. The doors are stood in, naming what they were told.
        const doored = { settings: { name: "doors" }, withCell: (acts, address, name, verb) =>
            acts.concat([{ key: `cell:${address}:${name}:${verb}` }]) };
        const cellOf = row => row.verbs().map(act => act.key)
            .filter(key => key.startsWith("cell:")).join();
        theLauncher.sources = sources.concat([doored]);
        const waitingLook = forYou().find(row => row.key === "on:look:e");
        const waitingCell = cellOf(waitingLook);
        const servedLook = now.lookServed({ held: { id: "h", kind: "page", title: "Read H",
            target: "https://example.com", state: "opened", cell: "ACTED" } },
            "row:looks-history:h");
        const servedCell = cellOf(servedLook);
        const afterOpen = waitingLook.verbs().map(act => act.key);
        expect("a look's row leads to its cell's page, by the doors, waiting and in History",
            waitingCell === "cell:ACTED:Session E:open" && servedCell === waitingCell
            && afterOpen.indexOf(waitingCell) > afterOpen.indexOf("verb:on:look:open:e"),
            JSON.stringify([waitingCell, waitingLook.verb, servedCell, servedLook.verb,
                afterOpen]));
        const cellless = cellOf(now.lookServed({ held: { id: "h", kind: "page", title: "Read H",
            target: "https://example.com", state: "opened", session: "s-old", address: "GONEGO",
            quest: "QEST-G", cell: null } }, "row:looks-history:h"));
        theLauncher.sources = sources;
        expect("one with no cell held for it is handed through no door", cellless === "", cellless);
        const listedActs = historyActs({ session: "s-old", address: "GONEGO", quest: "QEST-G",
            cell: null });
        expect("a look done with naming no cell, never one on another quest listing it",
            JSON.stringify(listedActs) === JSON.stringify(["verb:on:look:open:h"]),
            JSON.stringify(listedActs));
        // A terminal look's Open is its only way to its cell, so it is held
        // the same way.
        Sessions.wentTo = null;
        now.lookServed({ held: { id: "t", kind: "terminal", title: "Read T", target: "",
            state: "opened", session: "s-old", address: "GONEGO", quest: "QEST-G",
            cell: null } }, "row:looks-history:t").run();
        expect("a terminal look done with naming no cell opens no session listing it",
            Sessions.wentTo === null, JSON.stringify(Sessions.wentTo?.address ?? null));
        Sessions.wentTo = null;
        // Go on a terminal look whose session is gone opens nothing, settles
        // nothing and says so in the launcher's words for a session gone
        // (goneSaid, told as toldThat tells). Who hears it is the launcher's
        // one rule (its toldGone): each state it may stand in is run below,
        // a look's Open run late finding it shut and a want's finding it up.
        const wasUp = theLauncher.open;
        const textsGone = now.lookTexts;
        const goneLook = { id: "g", file: "g.json", kind: "terminal", title: "Read G",
            target: "", state: "waiting", session: "s-gone", address: "GONEGG",
            quest: "QEST-G", cell: "GONEGG" };
        now.lookTexts = Object.assign({}, textsGone, { "g.json": JSON.stringify(goneLook) });
        const textGone = now.lookTexts["g.json"];
        const stoodBefore = [theLauncher.told, theLauncher.walkTold, theLauncher.stayAsked];
        // What opening `look` did over a launcher standing as `stands` names: whether it
        // opened, what the foot was told, what a walk was, how often the launcher was
        // asked to stay and to open, and who its one rule says heard. A walk has a
        // list of what it was told, `toldAlready` or none yet; a press of his has
        // no list, as the launcher has none with no walk running.
        const openedOver = (look, stands, toldAlready) => {
            theLauncher.open = stands.includes("open");
            theLauncher.opening = stands.includes("opening");
            theLauncher.talkUp = stands.includes("talk");
            theLauncher.walking = stands.includes("walked");
            theLauncher.walkedLate = stands.includes("late");
            theLauncher.linkedUp = stands.includes("linked");
            theLauncher.toldHis = [];
            theLauncher.told = [];
            theLauncher.walkTold = stands.includes("walked") ? toldAlready ?? [] : null;
            theLauncher.stayAsked = 0;
            theLauncher.hereTold = 0;
            theLauncher.heard = [];
            const opened = now.openLook(look);
            const did = JSON.stringify([opened, theLauncher.told, theLauncher.walkTold,
                theLauncher.stayAsked, theLauncher.hereTold, theLauncher.heard]);
            for (const flag of ["open", "opening", "talkUp", "walking", "walkedLate", "linkedUp"])
                theLauncher[flag] = false;
            return did;
        };
        const ended = [{ what: "gone:false", why: "why:false" }];
        const did = (...rest) => JSON.stringify([false].concat(rest));
        Sessions.wentTo = null;
        const goneShut = openedOver(goneLook, []);
        expect("Go on a gone session opens nothing, and the launcher, shut, opens to say so",
            goneShut === did(ended, null, 0, 1, ["opened"]) && Sessions.wentTo === null,
            JSON.stringify([goneShut, Sessions.wentTo?.address ?? null]));
        expect("and leaves its look waiting as it was",
            now.lookTexts["g.json"] === textGone && now.looksSettling["g.json"] === undefined,
            JSON.stringify([now.lookTexts["g.json"], now.looksSettling["g.json"] ?? null]));
        // A page's look opened by a walk from outside opens before him and is left
        // as it stood: its file would say he opened it, with when, of a press no
        // key of his made. His own Return on the same look settles it as opened.
        const pageLook = { id: "w", file: "w.json", kind: "page", title: "Read W",
            target: "https://example.com/w", state: "waiting" };
        now.lookTexts = Object.assign({}, now.lookTexts, { "w.json": JSON.stringify(pageLook) });
        const pageStood = now.lookTexts["w.json"];
        const pagesBefore = Niri.spawned.length;
        openedOver(pageLook, ["walked"]);
        const walkedPage = [Niri.spawned.length - pagesBefore,
            now.lookTexts["w.json"] === pageStood, now.looksSettling["w.json"]?.state ?? null];
        openedOver(pageLook, []);
        const hisPage = now.looksSettling["w.json"]?.state ?? null;
        delete now.looksSettling["w.json"];
        expect("a walk's Open of a page's look opens it and settles nothing; his own settles it",
            JSON.stringify([walkedPage, hisPage]) === JSON.stringify([[1, true, null], "opened"]),
            JSON.stringify([walkedPage, hisPage]));
        // A want look's Open runs with the launcher still up: its foot is told and the
        // launcher asked to stay, where the Return shut it on a press that showed
        // nothing and said nothing (Y2YBTS's finding, #9446's round). One still
        // drawing its first frame has his keys already, so it stays the same.
        const goneUp = openedOver(goneLook, ["open"]);
        expect("Go on a gone session over a launcher still up tells its foot and keeps it",
            goneUp === did(ended, null, 1, 0, ["stayed"]), goneUp);
        const goneOpening = openedOver(goneLook, ["opening"]);
        expect("and over one still opening the same",
            goneOpening === did(ended, null, 1, 0, ["stayed"]), goneOpening);
        // Over his talk line alone nothing opens over what he types and nothing
        // stays: the word waits for his next opening.
        const goneTalk = openedOver(goneLook, ["talk"]);
        const keptTalk = JSON.stringify(theLauncher.toldHis);
        expect("over a talk line alone nothing opens or stays, the word kept for his opening",
            goneTalk === did([], null, 0, 0, ["waits"]) && keptTalk === '["gone:false"]',
            JSON.stringify([goneTalk, keptTalk]));
        // Over a launcher a link opened, no key of his taken since, the same:
        // that foot stands, open or still opening (Y2YBTS's ruling,
        // 2026-12-10 [0410d3a1]).
        for (const up of ["open", "opening"]) {
            const goneLinked = openedOver(goneLook, [up, "linked"]);
            const keptLinked = JSON.stringify(theLauncher.toldHis);
            expect(`over a launcher a link opened, ${up}, the word is kept for his own opening`,
                goneLinked === did([], null, 0, 0, ["waits"]) && keptLinked === '["gone:false"]',
                JSON.stringify([goneLinked, keptLinked]));
        }
        // A walk from outside is told why, once, whatever is up, and nothing stays or
        // opens: told only where the launcher was open, a walk over his talk line
        // was answered done for a look that opened nothing (#9452's round). Nothing
        // is told for his foot, up or not: a walk's word is its walk's alone.
        for (const stands of [[], ["open"], ["opening"], ["talk"], ["open", "linked"]]) {
            const walked = openedOver(goneLook, stands.concat(["walked"]));
            expect(`a walk over a gone look alone is told why, once, the launcher `
                + `${stands.join(" and ") || "shut"}`,
                walked === did([], ["why:false"], 0, 0, ["walk"])
                    && theLauncher.toldHis.length === 0, walked);
        }
        // One run once its walk had answered tells the journal alone, and says so.
        const goneLate = openedOver(goneLook, ["walked", "late", "open"]);
        expect("a walked act run late over a launcher he has up says its walk had answered "
            + "already, and nothing to him",
            goneLate === did([], ["why:false"], 0, 0, ["late"]), goneLate);
        // Words that say no why still refuse a walk, by the word itself: an empty
        // why reads as done.
        theLauncher.whyless = true;
        const goneWhyless = openedOver(goneLook, ["walked"]);
        theLauncher.whyless = false;
        expect("a walk is told the word itself where the words say no why",
            goneWhyless === did([], ["gone:false"], 0, 0, ["walk"]), goneWhyless);
        // His own press's word says no why as the words stand, where he hears it.
        theLauncher.whyless = true;
        const pressedWhyless = openedOver(goneLook, ["open"]);
        theLauncher.whyless = false;
        expect("his own press is told the word with no why where the words say none",
            pressedWhyless === did([{ what: "gone:false", why: "" }], null, 1, 0, ["stayed"]),
            pressedWhyless);
        // Go on one whose session is held but can't be gone to, as one on another machine
        // no holder keeps, leaves it waiting, since nothing opened. Its why is said by
        // Agents' refusedGoing, which the Sessions here stands in for and tells nobody;
        // the launcher opens to say it (KP0L6A, 2026-11-24 [00902e94]), or stays where
        // it's up, and over his talk line does neither.
        const farLook = { id: "x", file: "x.json", kind: "terminal", title: "Read X",
            target: "", state: "waiting", cell: "ACTED" };
        now.lookTexts = Object.assign({}, now.lookTexts, { "x.json": JSON.stringify(farLook) });
        const textFar = now.lookTexts["x.json"];
        Sessions.wentTo = null;
        Sessions.goes = false;
        const farShut = openedOver(farLook, []);
        expect("Go on a session it can't go to opens nothing, and the launcher to say why",
            farShut === did([], null, 0, 1, ["opened"]) && Sessions.wentTo?.address === "ACTED",
            JSON.stringify([farShut, Sessions.wentTo?.address ?? null]));
        expect("and leaves its look waiting as it was",
            now.lookTexts["x.json"] === textFar && now.looksSettling["x.json"] === undefined,
            JSON.stringify([now.lookTexts["x.json"], now.looksSettling["x.json"] ?? null]));
        const farUp = openedOver(farLook, ["open"]);
        expect("Go on a session it can't go to keeps a launcher still up",
            farUp === did([], null, 1, 0, ["stayed"]), farUp);
        const farTalk = openedOver(farLook, ["talk"]);
        expect("and over a talk line alone opens and keeps nothing",
            farTalk === did([], null, 0, 0, ["waits"]), farTalk);
        // Agents opens the launcher to say a press's refusal, before Now asks
        // who hears: it then stays, as one opening does.
        Sessions.refuses = () => {
            theLauncher.opening = true;
        };
        const farOpened = openedOver(farLook, []);
        expect("Go on one it can't go to, Agents opening the launcher to say why, stays",
            farOpened === did([], null, 1, 0, ["stayed"]), farOpened);
        // Asked from outside, as a program's walk runs it, it's no press of his: the
        // launcher neither opens over what he types in nor stays, whatever is up, and
        // the walk is told why. Agents tells it, and where it holds its word back,
        // as for a wake refused at once, or tells it late, Now tells it its own:
        // told nothing, the walk answered done for a look that opened nothing.
        const notGone = "its session couldn't be gone to, so nothing opened";
        for (const stands of [[], ["open"], ["talk"]]) {
            Sessions.refuses = null;
            const untold = openedOver(farLook, stands.concat(["walked"]));
            expect(`a walk over one it can't go to, told nothing by Agents, is told why, the `
                + `launcher ${stands[0] ?? "shut"}`,
                untold === did([], [notGone], 0, 0, ["walk"]), untold);
            Sessions.refuses = () => theLauncher.walkRefused("as Agents said");
            const walked = openedOver(farLook, stands.concat(["walked"]));
            expect(`and one Agents told is told once, the launcher ${stands[0] ?? "shut"}`,
                walked === did([], ["as Agents said"], 0, 0, []), walked);
        }
        Sessions.refuses = () => theLauncher.walkRefused("");
        const toldLate = openedOver(farLook, ["walked"]);
        expect("a walk Agents told no why is told Now's",
            toldLate === did([], ["", notGone], 0, 0, ["walk"]), toldLate);
        // What the walk was told before the going was asked is no word of
        // this going's: read whole, an earlier refusal passed for Agents'
        // and the walk was told nothing of the look (#9472's round).
        Sessions.refuses = null;
        const toldEarlier = openedOver(farLook, ["walked"], ["earlier"]);
        expect("a walk told of another act before, and nothing by Agents, is told Now's why",
            toldEarlier === did([], ["earlier", notGone], 0, 0, ["walk"]), toldEarlier);
        Sessions.refuses = () => theLauncher.walkRefused("as Agents said");
        const toldBoth = openedOver(farLook, ["walked"], ["earlier"]);
        expect("and one Agents told then is told once more, by Agents alone",
            toldBoth === did([], ["earlier", "as Agents said"], 0, 0, []), toldBoth);
        // One run once its walk had answered: where Agents told nothing the
        // walk's list still takes Now's why, for the journal, and where
        // Agents told it Now asks nobody more.
        Sessions.refuses = null;
        const farLate = openedOver(farLook, ["walked", "late"]);
        expect("a walked act run late that Agents told nothing is told Now's why, said late",
            farLate === did([], [notGone], 0, 0, ["late"]), farLate);
        Sessions.refuses = () => theLauncher.walkRefused("as Agents said");
        const farLateTold = openedOver(farLook, ["walked", "late"]);
        expect("and one Agents told then is told once, by Agents alone",
            farLateTold === did([], ["as Agents said"], 0, 0, []), farLateTold);
        Sessions.refuses = null;
        Sessions.goes = true;
        Sessions.wentTo = null;
        now.lookTexts = textsGone;
        theLauncher.told = [];
        now.lookServed({ held: { id: "q", kind: "terminal", title: "Read Q", target: "",
            state: "quiet", session: "s-gone", address: "GONEQQ", quest: "QEST-Q",
            cell: "GONEQQ" } }, "row:looks-history:q").run();
        expect("a served quiet terminal look whose session is gone opens nothing and says so",
            Sessions.wentTo === null && JSON.stringify(theLauncher.told) === JSON.stringify(ended),
            JSON.stringify([Sessions.wentTo?.address ?? null, theLauncher.told]));
        // One whose session is still held, on another quest now, says it has
        // moved on, not that it has ended.
        const runningBefore = Sessions.running;
        Sessions.running = [{ address: "GONEQQ", title: "Elsewhere",
            presence: { session: "s-gone", quest: "QEST-OTHER" } }];
        theLauncher.told = [];
        now.lookServed({ held: { id: "q", kind: "terminal", title: "Read Q", target: "",
            state: "quiet", session: "s-gone", address: "GONEQQ", quest: "QEST-Q",
            cell: "GONEQQ" } }, "row:looks-history:q").run();
        expect("one whose session works on another quest now says it moved on, not gone",
            Sessions.wentTo === null && JSON.stringify(theLauncher.told)
                === JSON.stringify([{ what: "gone:true", why: "why:true" }]),
            JSON.stringify([Sessions.wentTo?.address ?? null, theLauncher.told]));
        Sessions.running = runningBefore;
        theLauncher.told = stoodBefore[0];
        theLauncher.walkTold = stoodBefore[1];
        theLauncher.stayAsked = stoodBefore[2];
        theLauncher.hereTold = 0;
        theLauncher.heard = [];
        theLauncher.open = wasUp;
        Sessions.wentTo = null;
        // As the shell makes one itself, the daemon not serving it.
        const textsBefore = now.lookTexts;
        const apartActs = address => {
            now.lookTexts = { "o.json": JSON.stringify({ v: 1, id: "o", kind: "page",
                at: root.lookedAt, resolvedAt: root.lookedAt, target: "https://example.com",
                title: "Read O", why: "Because.", state: "opened", session: "s-old",
                address: address, quest: address === "ACTED" ? "QEST-E" : "QEST-G" }) };
            const row = now.historyRows().find(each => each.key === "on:look:o");
            return row === undefined ? null : row.verbs().map(act => act.key)
                .filter(key => key === "verb:agent:talk" || key.startsWith("verb:on:waiting:go:")
                    || key.startsWith("verb:on:look:open:"));
        };
        const apartListed = apartActs("GONEGO");
        const apartLeft = apartActs("ACTED");
        now.lookTexts = textsBefore;
        expect("a look done with the shell makes itself, never one on another quest listing it",
            JSON.stringify(apartListed) === JSON.stringify(["verb:on:look:open:o"]),
            JSON.stringify(apartListed));
        expect("and leads to the session that left it, by its address",
            JSON.stringify(apartLeft) === JSON.stringify(["verb:on:look:open:o",
                "verb:agent:talk", "verb:on:waiting:go:on:look:o"]),
            JSON.stringify(apartLeft));
        const endedActs = historyActs({ cell: "GONEGO", address: "GONEGO", quest: "QEST-G" });
        expect("a look done with whose cell has ended offers Open alone, never its lister",
            JSON.stringify(endedActs) === JSON.stringify(["verb:on:look:open:h"]),
            JSON.stringify(endedActs));
        Sessions.running = [acted];
        Sessions.wanting = [acted];
        WaitingOnYou.sessionOf = { "Sign The Form": acted };
        const heardBefore = root.forYouHeardTimes;
        agents.rows.ACTED.doing = "working";
        agents.remade += 1;
        const working = shown();
        expect("its standing moving is heard, though it asks nothing as an agent",
            root.forYouHeardTimes > heardBefore
                && JSON.stringify(working[2]) === JSON.stringify(
                    ["on:heading:cell:ACTED", "Session E \u00b7 working"]),
            JSON.stringify([root.forYouHeardTimes - heardBefore, working]));
        const heardWorking = root.forYouHeardTimes;
        agents.remade += 1;
        shown();
        expect("its standing said again as it was leaves For You alone",
            root.forYouHeardTimes === heardWorking,
            String(root.forYouHeardTimes - heardWorking));
        Sessions.running = [];
        Sessions.wanting = [];
        delete agents.rows.ACTED;
        WaitingOnYou.sessionOf = {};
        WaitingOnYou.now = [];
        now.lookTexts = {};
    }

    function cellsHeaded(forYou, toDo, lookAt) {
        const left = { address: "LEFTC", title: "Session C", presence: { session: "s-c",
            addresses: [], wants: { kind: "question", said: "Which?" } } };
        Sessions.running = [left];
        Sessions.wanting = [left];
        agents.rows.LEFTC = { key: "agent:LEFTC", name: "Session C", side: "",
            doing: "needs you" };
        WaitingOnYou.now = [toDo("Sign In")];
        // The look takes a choice of his, so its session can wait on it (Now.qml's lookThing).
        now.lookTexts = { "c.json": lookAt("c", "Read C", "s-c", [{ value: "Keep" }]) };
        const shown = () => forYou().map(row => [row.key, row.heading === true ? row.name : ""]);
        // What stands at For You's own top, read apart from what Agents
        // holds, since forYou() lays both out as one list: the look its
        // session left by its own title, Agents, and his own to-do.
        const ownTop = ["on:look:c", "on:waitingOnYou:kind:agent", "on:waiting:item:Sign In"];
        const top = () => JSON.stringify(laid().map(row => row.key));
        const read = shown();
        expect("no session's heading or ask stands at For You's top: Agents among his own, and "
            + "the look a session left, by its own title",
            top() === JSON.stringify(ownTop), top());
        // Home's row leads with what For You's top does, laid out by the one grouping.
        expect("and home's row names that look, the first of what needs him",
            now.homeSays() === "Read C \u00b7 2 more", now.homeSays());
        // What its session asks stands in Agents under its heading, alone:
        // the look it left is under no heading, where he didn't find one
        // (2026-12-12), and Joel's own to-do is loose after, under none.
        expect("a look a session left stands loose, and Agents holds what its session asks",
            JSON.stringify(read) === JSON.stringify([["on:look:c", ""],
                ["on:waitingOnYou:kind:agent", ""],
                ["on:heading:cell:LEFTC", "Session C \u00b7 needs you"],
                ["on:waiting:want:LEFTC", ""], ["on:waiting:item:Sign In", ""]])
                && laid().find(row => row.key === "on:waitingOnYou:kind:agent")
                    ?.side === "1",
            JSON.stringify(read));
        // One that takes nothing of his stays with the looks while its session asks him
        // something else, as three left To Look At for their seat's row (2026-12-11).
        now.lookTexts = { "c.json": lookAt("c", "Read C", "s-c") };
        const unlifted = [shown().map(row => row[0]), top()];
        expect("a look that takes nothing of his stands with the looks, under no cell's "
            + "heading, though its session asks him",
            !unlifted[0].includes("on:look:c")
                && unlifted[1].includes("on:waitingOnYou:kind:look"),
            JSON.stringify(unlifted));
        now.lookTexts = { "c.json": lookAt("c", "Read C", "s-c", [{ value: "Keep" }]) };
        // Two asking stand in Agents, each under its own heading over
        // what it asks, and no ask stands loose.
        const asking = { address: "WANTD", title: "Session D", presence: { session: "s-d",
            addresses: [], wants: { kind: "question", said: "Which?" } } };
        Sessions.running = [left, asking];
        Sessions.wanting = [left, asking];
        const gathered = shown();
        expect("two asking stand in Agents, each under its heading",
            JSON.stringify(gathered) === JSON.stringify([["on:look:c", ""],
                ["on:waitingOnYou:kind:agent", ""],
                ["on:heading:cell:LEFTC", "Session C \u00b7 needs you"],
                ["on:waiting:want:LEFTC", ""],
                ["on:heading:cell:WANTD", "Session D"], ["on:waiting:want:WANTD", ""],
                ["on:waiting:item:Sign In", ""]]),
            JSON.stringify(gathered));
        expect("and with two asking, still none but Agents among his own",
            top() === JSON.stringify(ownTop), top());
        // The second cell's standing moving is heard too, so no heading
        // goes on saying how its cell stood, however many stand in Agents.
        agents.rows.WANTD = { key: "agent:WANTD", name: "Session D", side: "",
            doing: "listening" };
        agents.remade += 1;
        shown();
        const heardBeforeD = root.forYouHeardTimes;
        agents.rows.WANTD.doing = "working";
        agents.remade += 1;
        const movedD = shown();
        const headingD = movedD.find(row => row[0] === "on:heading:cell:WANTD");
        expect("a second cell's standing moving alone is heard, and its heading says it",
            root.forYouHeardTimes > heardBeforeD
                && JSON.stringify(headingD) === JSON.stringify(
                    ["on:heading:cell:WANTD", "Session D \u00b7 working"]),
            JSON.stringify([root.forYouHeardTimes - heardBeforeD, movedD]));
        delete agents.rows.WANTD;
        agents.remade += 1;
        // A cell's standing moving alone, what it asks and left as they
        // were: For You hears it, so a heading held never goes on saying
        // how its cell stood before. It still asks, since a look whose
        // session wants nothing stands with the looks, under no heading.
        Sessions.running = [left];
        Sessions.wanting = [left];
        agents.rows.LEFTC.doing = "listening";
        agents.remade += 1;
        const listening = shown();
        const heardBefore = root.forYouHeardTimes;
        agents.rows.LEFTC.doing = "working";
        agents.remade += 1;
        const working = shown();
        expect("a cell's standing moving alone is heard, and its heading says it",
            root.forYouHeardTimes > heardBefore
                && listening[2][0] === "on:heading:cell:LEFTC"
                && listening[2][1] === "Session C \u00b7 listening"
                && JSON.stringify(working.slice(2, 4)) === JSON.stringify([
                    ["on:heading:cell:LEFTC", "Session C \u00b7 working"],
                    ["on:waiting:want:LEFTC", ""]]),
            JSON.stringify([root.forYouHeardTimes - heardBefore, listening, working]));
        // What the daemon serves of an ask reaching the shell after the session's own word
        // of it, as its answers did on a builder (2026-12-11: a level held went on showing
        // the ask before, its drawer already saying the new one): For You hears that alone,
        // the session's presence as it was, so a row held says what is asked now.
        const asksOf = () => forYou().find(row => row.key === "on:waiting:want:LEFTC")?.side;
        const heardUnserved = root.forYouHeardTimes;
        agents.wants = { LEFTC: { answers: { want: "question@2026-12-11T07:00:00.000Z",
            own: false, choices: [{ value: "a", label: "This", description: "",
                recommended: true },
            { value: "b", label: "That", description: "", recommended: false }] } } };
        const servedSide = asksOf();
        expect("an ask's answers served after its session said it are heard alone, and its "
            + "row says them",
            root.forYouHeardTimes > heardUnserved
                && servedSide === "needs your answer \u00b7 2 choices",
            JSON.stringify([root.forYouHeardTimes - heardUnserved, servedSide]));
        const heardServed = root.forYouHeardTimes;
        agents.wants = { LEFTC: agents.wants.LEFTC };
        agents.remade += 1;
        asksOf();
        expect("what's served of it said again as it was leaves For You alone",
            root.forYouHeardTimes === heardServed,
            String(root.forYouHeardTimes - heardServed));
        // Its row's place among the sessions moving alone, as every session turning
        // before it moves it, is no change to what it asks.
        agents.rows.LEFTC = Object.assign({}, agents.rows.LEFTC, { order: 7 });
        agents.remade += 1;
        asksOf();
        expect("its row's order moving alone leaves For You alone",
            root.forYouHeardTimes === heardServed,
            String(root.forYouHeardTimes - heardServed));
        agents.wants = {};
        Sessions.running = [];
        Sessions.wanting = [];
        delete agents.rows.LEFTC;
        WaitingOnYou.now = [];
        now.lookTexts = {};
    }

    // History's done rows, the to-dos Joel said were done, what a piece
    // finished and what a source gave that's done, are each kept while
    // what it's made of is the same: any change History heard made every
    // one anew, 10 to-dos' rows about every 4 minutes on Joel's shell
    // with the launcher shut (RCTRF8, 2026-11-15).
    function doneKept(toDo) {
        const hour = 3600000;
        const at = Date.now();
        // Each said as the node keeps it, so said anew it reads the same:
        // toDo stamps when it was raised by the clock as it's called.
        const signed = toDo("Signed In");
        const yes = toDo("Said Yes");
        const anew = one => Object.assign({}, one);
        WaitingOnYou.asked = [signed, yes];
        WaitingOnYou.settled = { done: { "Signed In": at - hour, "Said Yes": at - 2 * hour } };
        const mail = finished => ({ entry: { mark: "mail" }, piece: { present: true,
            active: true, group: "on", title: "mail", value: "", lately: "mail", came: [],
            actions: [], finished: finished } });
        const lunch = { subject: "Lunch", done: { how: "read", at: at - hour / 2 } };
        Facts.all = [mail([lunch])];
        agents.forYou = [{ row: { key: "agent:merged", name: "Merged" },
            done: { how: "merged", at: at - 3 * hour } }];
        const done = () => now.historyRows().filter(row => row.key.startsWith("on:waiting:done:")
            || row.key.startsWith("on:waiting:came:") || row.key === "agent:merged");
        const first = done();
        expect("History holds the to-dos done, what Mail finished and what Agents gave done",
            JSON.stringify(first.map(row => row.key)) === JSON.stringify([
                `on:waiting:came:mail:${at - hour / 2}`, "on:waiting:done:Signed In",
                "on:waiting:done:Said Yes", "agent:merged"]),
            JSON.stringify(first.map(row => row.key)));
        // The node says its to-dos anew at each revision, and one more
        // waits now, so History is made again, but none of its done rows.
        let before = now.tally.rows;
        WaitingOnYou.asked = [anew(signed), anew(yes), toDo("Sign Up")];
        const again = done();
        const remade = again.filter(row => !first.includes(row)).map(row => row.key);
        expect("History made again keeps every done row that reads the same",
            remade.length === 0 && again.length === first.length && now.tally.rows === before,
            JSON.stringify([now.tally.rows - before, remade]));
        // One said done at another time makes only its own row again.
        before = now.tally.rows;
        WaitingOnYou.settled = { done: { "Signed In": at - hour, "Said Yes": at - 4 * hour } };
        const moved = done().filter(row => !first.includes(row)).map(row => row.key);
        expect("a to-do said done at another time makes only its row again",
            JSON.stringify(moved) === JSON.stringify(["on:waiting:done:Said Yes"])
                && now.tally.rows - before === 1,
            JSON.stringify([now.tally.rows - before, moved]));
        WaitingOnYou.asked = [];
        WaitingOnYou.settled = {};
        Facts.all = [];
        agents.forYou = [];
        farDone(toDo);
    }

    // A to-do a session on another machine says leaves For You the moment
    // he says done, and stays away however long that session takes: so
    // History's done row is where he reads whether his done reached it,
    // as the to-do daemon's record says it stands, that first at its
    // side, and counted among the to-dos done (DM2UB0, 2026-12-18).
    function farDone(toDo) {
        const at = Date.now();
        const far = (title, stands, ago) => Object.assign(toDo(title), {
            far: { done: true, answered: { at: at - ago * 60000, stands: stands } } });
        WaitingOnYou.afarDone = [far("Ended", "resting", 4), far("Adrift", "owed", 3),
            far("Handed", "handed", 2), far("Taken", "", 1)];
        const rows = now.historyRows().filter(row => row.key.startsWith("on:waiting:done:"));
        const plain = rows.find(row => row.name === "Taken")?.side ?? "";
        // Each side ends on when he said it, as the clock says that.
        const said = "done by you";
        const led = side => side.slice(0, side.indexOf(said) + said.length);
        same("History holds each far to-do he said done, the newest first, saying where his"
            + " done stands before that he said it and when",
            rows.map(row => [row.name, led(row.side)]),
            [["Taken", said],
                ["Handed", `handed to its session, which has said nothing of it \u00b7 ${said}`],
                ["Adrift", `kept, its session is out of reach \u00b7 ${said}`],
                ["Ended", `kept for its hypha's next session \u00b7 ${said}`]]);
        expect("and counts them among the to-dos done, each saying when",
            now.resolvedCount === 4 && plain.startsWith(`${said} `) && plain.length > said.length + 1,
            JSON.stringify([now.resolvedCount, plain]));
        // One the folder holds too, as a session carried to another
        // machine leaves it, is the folder's: one row for one to-do.
        WaitingOnYou.asked = [toDo("Taken")];
        WaitingOnYou.settled = { done: { "Taken": at - 4 * 60000 } };
        const both = now.historyRows().filter(row => row.key === "on:waiting:done:Taken");
        expect("a far to-do the folder holds too has the folder's done row alone",
            both.length === 1 && now.resolvedCount === 4,
            JSON.stringify([both.length, now.resolvedCount]));
        WaitingOnYou.asked = [];
        WaitingOnYou.settled = {};
        WaitingOnYou.afarDone = [];
    }

    // History's drawer says what its row's count is made of, a fact for
    // each source, so it adds up to that count with every term of
    // resolvedCount held at once: a look done with, the to-dos Joel said
    // were done, what Mail and Slack finished and what a source gave done.
    // Counted while only the notices were there, its sum missed four of
    // the five terms, and a count shown under another source's name
    // passed (#7188's review, finding 5). A done row that names no source
    // is counted too, under its own word, last: dropped as named nothing,
    // the drawer said one fewer than its row.
    function historyAddsUp(toDo) {
        const at = Date.now();
        const hour = 3600000;
        WaitingOnYou.asked = [toDo("Signed In"), toDo("Said Yes")];
        WaitingOnYou.settled = { done: { "Signed In": at - hour, "Said Yes": at - 2 * hour } };
        now.lookTexts = { "h.json": JSON.stringify({ v: 1, id: "h", kind: "page",
            at: root.lookedAt, resolvedAt: root.lookedAt, target: "https://example.com",
            title: "Looked at h", why: "Because.", state: "opened" }) };
        const finishing = (lately, finished) => ({ entry: { mark: lately }, piece: {
            present: true, active: true, group: "on", title: lately, value: "",
            lately: lately, came: [], actions: [], finished: finished } });
        const read = { how: "read", at: at - hour / 2 };
        Facts.all = [finishing("mail", [{ subject: "Lunch", done: read }]),
            finishing("slack", [{ who: "Ana", done: read }, { who: "Bo", done: read }])];
        const merged = { how: "merged", at: at - 3 * hour };
        agents.forYou = [
            { row: { key: "agent:asked", name: "Asked", forYou: { source: "sessions" } },
                done: merged },
            { row: { key: "agent:merged", name: "Merged" }, done: merged },
            { row: { key: "agent:landed", name: "Landed" }, done: merged }
        ];
        const facts = (now.historyRow?.drawer()?.facts ?? [])
            .map(one => [one.label, Number(one.value)]);
        same("History's drawer counts each source under its own name", facts, [
            ["To-Dos", 2], ["Looks", 1], ["Mail", 1], ["Slack", 2], ["Sessions", 1],
            ["Elsewhere", 2]]);
        const sum = facts.reduce((all, one) => all + one[1], 0);
        expect("History's drawer adds up to its row's count, every term held",
            now.resolvedCount === 9 && sum === now.resolvedCount,
            JSON.stringify([sum, now.resolvedCount]));
        WaitingOnYou.asked = [];
        WaitingOnYou.settled = {};
        now.lookTexts = {};
        Facts.all = [];
        agents.forYou = [];
    }

    // With the launcher shut, a piece moving, a to-do coming, one for
    // later, a session wanting Joel and here moving make none of Now's
    // rows, nor does a pick asking every collection what it holds
    // (Launcher.qml's knowing): what's on, the location, For You, Later
    // and History were each made again, 199 in four minutes on Joel's
    // shell (YQZGPC, 2026-11-10). The tray's count and home's row say it
    // all the same. Wanted again, they're made once, as they stand.
    function shut(piece, toDo) {
        const tv = { entry: { mark: "casting" }, piece: piece("Casting", "to the TV", () => {}) };
        Facts.all = [tv];
        const castRow = () => now.everything().find(row => row.key === "on:casting");
        expect("wanted, what's on is listed", castRow()?.side === "to the TV",
            JSON.stringify(castRow()));
        const place = now.location.side;
        theLauncher.wanting = false;
        const before = now.tally.rows;
        Facts.all = [{ entry: tv.entry, piece: piece("Casting", "to the speaker", () => {}) }];
        WaitingOnYou.now = [toDo("Sign In")];
        WaitingOnYou.later = [toDo("Renew It")];
        Sessions.wanting = [{ address: "WANTC", title: "Session C", presence: {
            session: "s-c", addresses: [], wants: { kind: "question", said: "Which?" } } }];
        const here = Location.here;
        Location.here = Object.assign({}, here, { place: "Saltmarsh, Westmark" });
        const held = now.everything().concat(now.things);
        expect("shut, what moves makes none of Now's rows",
            now.tally.rows === before && castRow()?.side === "to the TV"
            && now.location.side === place,
            `${now.tally.rows - before} made, ${held.length} held`);
        expect("and For You's count and home's row say what waits",
            ForYouHolds.count === 2 && now.homeSays() === "Session C needs you \u00b7 1 more",
            JSON.stringify([ForYouHolds.count, now.homeSays()]));
        const placedShut = theLauncher.placed;
        const minuteShut = now.timedMinute;
        theLauncher.wanting = true;
        now.retimeIfStale();
        // An opening retimes already, unless the real clock turned a minute.
        const turned = now.timedMinute !== minuteShut;
        expect("wanted again, the time is placed again only if a minute turned",
            theLauncher.placed - placedShut === (turned ? 2 : 0),
            `${theLauncher.placed - placedShut} placed, a minute turned: ${turned}`);
        const laterSide = now.waitingRows()[3].side;
        const made = now.tally.rows;
        expect("wanted again, they're made as they stand",
            made > before && castRow()?.side === "to the speaker"
            && now.location.side === "Saltmarsh, Westmark"
            && now.waiting.side === "2 to do" && laterSide === "1",
            JSON.stringify([made - before, castRow()?.side, now.location.side,
                now.waiting.side, laterSide]));
        now.everything();
        expect("and once", now.tally.rows === made, now.tally.rows - made);
        // His own to-do, its deadline passed, outweighs a session's ask, so
        // home names it, as For You leads with it (#6777's sixth review,
        // F55); a light one leaves the session leading, as above.
        WaitingOnYou.now = [toDo("Pay It", new Date(Date.now() - 3600000).toISOString())];
        expect("his own heavier than a session's ask, home names his own",
            now.homeSays() === "Pay It \u00b7 1 more", now.homeSays());
        // And time alone brings a to-do level with the ask, and his own
        // leads a tie (ForYouCells.js's leading): home reads the bands at
        // its own minute, as its rows do, not those kept since its items
        // changed (#6777's seventh review, F75). Sign In, raised two hours
        // ago, weighs at most 50 (ForYou.js's WAITED_MOST), the ask's
        // weight here, once it has waited about twelve more; this ask has
        // no `since`, so it never ages past it (#7014's review, F1 and F15).
        WaitingOnYou.now = [toDo("Sign In")];
        const later = Date.now() + 16 * 3600000;
        expect("time alone bringing his own level with the ask, home names it then",
            now.homeSays() === "Session C needs you \u00b7 1 more"
                && now.homeSays(later) === "Sign In \u00b7 1 more",
            JSON.stringify([now.homeSays(), now.homeSays(later)]));
        // And reading home later leaves the bands kept for this minute,
        // which For You's rows share (#7014's review, F4 and F7). Home is
        // read now first, so the minute kept is this one, whatever read came
        // before.
        now.homeSays();
        const keptMinute = now.bandsKept.minute;
        const keptTimes = now.bandsKept.times;
        now.homeSays(later);
        expect("a read later keeps the bands kept for now",
            now.bandsKept.minute === keptMinute && now.bandsKept.times === keptTimes,
            JSON.stringify([keptMinute, now.bandsKept.minute, keptTimes, now.bandsKept.times]));
        // But time alone moves none into what needs him: a look whose due
        // comes within the day is his to read today, in Important, with
        // nobody stuck, so home neither names it nor counts it as needing
        // him, and says it among those to look at still, as For You's own
        // row does (VV0WMB, 2026-12-15; ForYou.js's bandBy). Three looks
        // Agents gives stand in To Look At now. Sixteen hours on, Read A,
        // due in 30 hours, and Read B, due in 34, are due within the day;
        // Read C, due in 60, isn't.
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        const lookIn = (name, hours, since) => ({ row: { key: `agent:look:${name}`, name: name,
            forYou: { kind: "look", source: "sessions" } }, thing: { kind: "look",
            due: Date.now() + hours * 3600000, since: since ?? null } });
        agents.forYou = [lookIn("Read A", 30, Date.now() - 3 * 3600000), lookIn("Read B", 34),
            lookIn("Read C", 60)];
        expect("looks coming due within the day, home says them to look at now and then",
            now.homeSays() === "3 to look at" && now.homeSays(later) === "3 to look at",
            JSON.stringify([now.homeSays(), now.homeSays(later)]));
        // A to-do of his needs him at both clocks, and the looks come due
        // are none of how many more do.
        WaitingOnYou.now = [toDo("Sign In")];
        expect("looks coming due under his to-do, home counts none of them more",
            now.homeSays() === "Sign In" && now.homeSays(later) === "Sign In",
            JSON.stringify([now.homeSays(), now.homeSays(later)]));
        // So too read at an earlier clock: Read D, due in 10 hours, is due
        // within the day now; sixteen hours before, it was due in 26 and
        // stood in To Look At beside Read C, and home says the two alike.
        WaitingOnYou.now = [];
        agents.forYou = [lookIn("Read D", 10), lookIn("Read C", 60)];
        const earlier = Date.now() - 16 * 3600000;
        expect("a look come due since, home says to look at now as it did before",
            now.homeSays() === "2 to look at" && now.homeSays(earlier) === "2 to look at",
            JSON.stringify([now.homeSays(), now.homeSays(earlier)]));
        agents.forYou = [];
        Location.here = here;
        Facts.all = [];
        WaitingOnYou.now = [];
        WaitingOnYou.later = [];
        Sessions.wanting = [];
    }

    // For You is asked what it holds again at each change in Now while it's
    // held, and each asking made its Lately rows anew, Mail's and Slack's
    // with their acts and Desktop's, and its own row at any count, a
    // session's every move among them: 7 rows an asking on a For You of two
    // pieces and the desktop's notices, a notice arriving or nothing
    // changed alike (2026-11-10). Now only a row a change names is made
    // again, and a session's move that changes nothing For You reads, as
    // its `told` says, reaches none of its rows.
    // A session asking one question with its answers given is answered
    // from For You (VKCF3Z, 2026-11-12): its row says it needs his answer
    // and how many it offers, inside are the answers, the recommended
    // first, then Deal With It set apart and In Your Own Words, then Put
    // It Off apart, and an answer's Return asks the agents daemon to answer
    // it at once, which finds the want and steers it (wants.rs, proven
    // there). So does a yes asked of him, once the daemon serves its Yes
    // and No (WCJQSG, 2026-11-16).
    function answersInPlace(forYou) {
        const since = "2026-11-12T07:00:00Z";
        Sessions.wanting = [{ address: "WANTE", title: "Session E", presence: {
            session: "s-e", addresses: ["WANTE"], wants: { kind: "question", since: since,
                said: "Push the branch?" } } }];
        // As the daemon serves them: the one it recommends first.
        agents.wants = { WANTE: { answers: { want: "question@2026-11-12T07:00:00.000Z",
            own: true, choices: [{ value: "push", label: "Yes, push it",
                description: "Its checks passed at its head.", recommended: true },
            { value: "wait", label: "Not yet", description: "", recommended: false }] } } };
        Sessions.knowns = { WANTE: "WANTE question@1" };
        // Its line as the daemon's row serves it, which its drawer says he was asked.
        agents.asked = { WANTE: "Push the branch?" };
        const row = forYou().find(one => one.key === "on:waiting:want:WANTE");
        expect("a want with answers says how many",
            row?.side === "needs your answer \u00b7 2 choices", JSON.stringify(row?.side));
        const drawer = row.drawer();
        expect("its drawer holds the question and each answer",
            JSON.stringify(drawer.facts.map(one => [one.label, one.value]))
                === JSON.stringify([["You Were Asked", "Push the branch?"],
                    ["Recommended", "Yes, push it \u00b7 Its checks passed at its head."],
                    ["Choice", "Not yet"], ["Session", "Session E"]]),
            JSON.stringify(drawer.facts));
        const inside = row.verbs();
        // No Talk: its ask is open, so words said to it would wait for
        // the answer they were meant to shape.
        expect("inside, the recommended answer first, then Deal With It apart, Go To the "
            + "session, Save It for Later last",
            JSON.stringify(inside.map(one => [one.name, one.side ?? "", !!one.gap]))
                === JSON.stringify([["Yes, push it", "recommended", false],
                    ["Not yet", "", false], ["Deal With It", "", true],
                    ["In Your Own Words", "", false],
                    ["Go To", "Session E", false],
                    ["Save It for Later", "until it asks something new", true]]),
            JSON.stringify(inside.map(one => [one.name, one.side, one.gap])));
        expect("an answer copies its words and its drawer leads with what it means",
            inside[0].copies === "Yes, push it"
                && inside[0].drawer().body === "Its checks passed at its head."
                && inside[1].drawer().body === "Push the branch?",
            JSON.stringify([inside[0].copies, inside[0].drawer(), inside[1].drawer()]));
        // Where the want says more than its short line, the drawer says it
        // whole as its body, its lines kept, and not its short line again.
        const short = agents.wants;
        const wholly = "Push the branch?\n\n- Yes: its checks passed\n  - at its head\n- No";
        agents.wants = { WANTE: Object.assign({}, short.WANTE, { whole: wholly }) };
        const wholeDrawer = row.drawer();
        expect("a whole question is its drawer's body, said once, its choices kept",
            wholeDrawer.body === wholly
                && JSON.stringify(wholeDrawer.facts.map(one => one.label))
                    === JSON.stringify(["Recommended", "Choice", "Session"])
                && inside[1].drawer().body === wholly,
            JSON.stringify([wholeDrawer, inside[1].drawer()]));
        agents.wants = short;
        // An answer the node couldn't put says nothing of being answered,
        // since the session never heard it.
        agents.puts = false;
        inside[0].run();
        expect("an answer never put isn't said to be answered",
            agents.answered.length === 1 && theLauncher.said.length === 0,
            JSON.stringify([agents.answered, theLauncher.said]));
        // One nothing said of may have arrived, so the foot says so, not answered.
        agents.unheard = true;
        inside[0].run();
        expect("an answer nothing said of says it may not have arrived",
            agents.answered.length === 2 && !theLauncher.saidLoose
                && JSON.stringify(theLauncher.said) === JSON.stringify([[
                    "Session E may not have your answer: nothing said whether it arrived", ""]]),
            JSON.stringify([agents.answered, theLauncher.said, theLauncher.saidLoose]));
        agents.unheard = false;
        theLauncher.said = [];
        // One the daemon kept, the node refusing to hand it on while its machine was out of
        // reach, says kept on the foot: not answered, which its session hasn't heard, and
        // not refused, which sent him to answer again a row that had left his list.
        agents.keeps = true;
        inside[0].run();
        expect("an answer the daemon kept for a session the node couldn't tell says kept",
            agents.answered.length === 3 && !theLauncher.saidLoose
                && JSON.stringify(theLauncher.said) === JSON.stringify([[
                    "Yes, push it kept \u00b7 it's given once its session is heard again", ""]]),
            JSON.stringify([agents.answered, theLauncher.said, theLauncher.saidLoose]));
        agents.keeps = false;
        agents.answered = agents.answered.slice(0, 1);
        theLauncher.said = [];
        // Refused by answerKept, a second to an ask he answered, it says why on the foot.
        agents.refuses = "Wanting has your answer already";
        inside[0].run();
        expect("a choice answerKept refuses sends nothing and says why on the foot",
            agents.answered.length === 1 && theLauncher.saidLoose
                && JSON.stringify(theLauncher.said)
                    === JSON.stringify([["Wanting has your answer already", ""]]),
            JSON.stringify([agents.answered, theLauncher.said, theLauncher.saidLoose]));
        agents.refuses = "";
        theLauncher.said = [];
        // One that went and its session refused before the node spoke: its why comes
        // after the node's answer, when the launcher may have shut, so it's told as an
        // act's word is and never said outright, where shut it was lost.
        agents.untakes = "Session E took nothing of your answer: gone";
        const toldUntaken = theLauncher.toldShut.length;
        inside[0].run();
        const untakenTold = theLauncher.toldShut.slice(toldUntaken);
        expect("a choice its session refused once it went is told as an act's word is, kept"
            + " for the launcher's next opening where it has shut, and never said outright",
            agents.answered.length === 2 && theLauncher.said.length === 0
                && JSON.stringify(untakenTold) === JSON.stringify(
                    [[[["Session E took nothing of your answer: gone", ""]], true, "WANTE"]]),
            JSON.stringify([agents.answered.length, theLauncher.said, untakenTold]));
        agents.untakes = "";
        agents.answered = agents.answered.slice(0, 1);
        agents.puts = true;
        inside[0].run();
        const answered = agents.answered[1] ?? {};
        // Naming the want its row was made from, so the node refuses it once the session asks
        // something else, as it refuses a Talk's answer (wants.rs's answer_of).
        expect("its Return asks the daemon to answer the want shown, and once put the foot says so",
            agents.answered.length === 2 && answered.address === "WANTE"
                && JSON.stringify(answered.fields) === JSON.stringify({
                    want: "question@2026-11-12T07:00:00.000Z", value: "push" })
                && JSON.stringify(theLauncher.said) === JSON.stringify([["answered Yes, push it",
                    ""]]),
            JSON.stringify([agents.answered, theLauncher.said]));
        // Kept among the session's answers by its label, as a Talk's is, so a Talk opened after
        // shows it and sends no second (Agents.qml's answerKept).
        expect("it asks Agents to keep it among the answers, by its label, to the want shown",
            answered.label === "Yes, push it"
                && answered.want === "question@2026-11-12T07:00:00.000Z",
            JSON.stringify(answered));
        // With what its want said as the row was made (TalkAnswers.js's asksOf: its line, its
        // whole, the values it offers), so Agents refuses it once the session asks its next
        // under the same id, which a row held still on screen never showed him.
        expect("and hands Agents what its want said as the row was made",
            answered.says === JSON.stringify(["", "", ["push", "wait"]]),
            JSON.stringify(answered.says ?? null));
        expect("the shell steers nothing itself", Sessions.steered.length === 0,
            JSON.stringify(Sessions.steered));
        inside[3].given("after lunch");
        expect("his own words go as words, to the want shown",
            JSON.stringify(agents.answered[2]?.fields) === JSON.stringify({
                want: "question@2026-11-12T07:00:00.000Z", other: "after lunch" }),
            JSON.stringify(agents.answered[2]));
        const named = name => inside.find(one => one.name === name);
        Sessions.wentTo = null;
        named("Go To").run();
        expect("Go To goes to the session that asked, answering nothing and filling nothing",
            Sessions.wentTo?.address === "WANTE" && agents.answered.length === 3
                && Sessions.steered.length === 0,
            JSON.stringify([Sessions.wentTo?.address ?? null, agents.answered.length,
                Sessions.steered]));
        Sessions.wentTo = null;
        named("Save It for Later").run();
        expect("Save It for Later asks the daemon to put off its session's want, staying open",
            JSON.stringify(Sessions.putOffAsked) === '["WANTE WANTE question@1"]'
                && named("Save It for Later").stays === true,
            JSON.stringify(Sessions.putOffAsked));
        Sessions.putOffAsked = [];
        // Parked, it runs no ask, and woken it reads its inbox as it
        // starts, so Talk to it stands just before Go To (talkTo).
        Sessions.parked = [Sessions.wanting[0]];
        const parkedRow = forYou().find(one => one.key === "on:waiting:want:WANTE");
        const parkedVerbs = parkedRow.verbs();
        const parkedActs = parkedVerbs.map(one => one.name);
        parkedVerbs[parkedActs.indexOf("Go To")].run();
        const parkedWoke = Sessions.woke?.address ?? null;
        Sessions.parked = [];
        Sessions.wentTo = null;
        Sessions.woke = null;
        expect("parked, its answers offer Talk to it just before Go To, which wakes it",
            parkedRow.side === "needs your answer \u00b7 2 choices" && parkedActs.includes("talk")
                && parkedActs.indexOf("talk") === parkedActs.indexOf("Go To") - 1
                && parkedVerbs[parkedActs.indexOf("talk")].to === "WANTE"
                && parkedWoke === "WANTE",
            JSON.stringify([parkedActs, parkedVerbs[parkedActs.indexOf("talk")].to, parkedWoke]));
        Sessions.knowns = {};
        // A yes asked of him, as the harness's approval gate asks it once
        // its want carries Yes and No, is answered in its row the same way.
        Sessions.wanting = [{ address: "WANTF", title: "Session F", presence: {
            session: "s-f", addresses: [], wants: { kind: "approval", since: since,
                said: "Run enable_a_backend_of_tools" } } }];
        agents.wants = { WANTF: { answers: { want: "approval@2026-11-12T07:00:00.000Z",
            own: false, choices: [{ value: "yes", label: "Yes", description: "",
                recommended: false }, { value: "no", label: "No", description: "",
                recommended: false }] } } };
        const approval = forYou().find(one => one.key === "on:waiting:want:WANTF");
        const asked = approval?.verbs() ?? [];
        expect("a yes asked with its choices says so, and holds them, Deal With It, Go To "
            + "and Save It for Later",
            approval?.side === "needs your answer \u00b7 2 choices"
                && JSON.stringify(asked.map(one => one.name))
                    === '["Yes","No","Deal With It","Go To","Save It for Later"]',
            JSON.stringify([approval?.side, asked.map(one => one.name)]));
        // In a launcher that holds the doors into Agents, what a session
        // asks leads to its cell's page too: Its Cell after Deal With It,
        // never among the answers Return rests on, with its answers and
        // without. The doors are stood in, naming what they were told.
        const undoored = theLauncher.sources;
        theLauncher.sources = undoored.concat([{ settings: { name: "doors" },
            withCell: (acts, address, name) =>
                acts.concat([{ name: `Its Cell ${address} ${name}` }]) }]);
        const wantNames = () => (forYou().find(one => one.key === "on:waiting:want:WANTF")
            ?.verbs() ?? []).map(one => one.name);
        const answering = wantNames();
        const answersHeld = agents.wants;
        agents.wants = {};
        const unanswering = wantNames();
        agents.wants = answersHeld;
        theLauncher.sources = undoored;
        expect("what a session asks leads to its cell's page, after Deal With It, or after Go "
            + "To where it serves no answers",
            JSON.stringify([answering, unanswering]) === JSON.stringify([
                ["Yes", "No", "Deal With It", "Its Cell WANTF Session F", "Go To",
                    "Save It for Later"],
                ["Go To", "Its Cell WANTF Session F", "Save It for Later"]]),
            JSON.stringify([answering, unanswering]));
        // One of a session this machine only hears of, which its want says by the machine
        // it lives on, gives what crosses to it and nothing else: the choices it shows,
        // Go To and Save It for Later, with no Deal With It and no Talk, each a steer the node
        // refuses for such a session. One that serves no choice is answered in its window
        // whatever it asks, a question that ended blocked among them, which says nothing
        // of an answer. Its pick names the want and the raising its row showed.
        agents.wants = { WANTF: Object.assign({ relayedFrom: "kestrel" }, answersHeld.WANTF, {
            answers: Object.assign({ raised: 4 }, answersHeld.WANTF.answers) }) };
        const farRow = forYou().find(one => one.key === "on:waiting:want:WANTF");
        const farFrom = agents.answered.length;
        const farFoot = theLauncher.said;
        farRow?.verbs()[0]?.run();
        const farPicked = agents.answered.slice(farFrom).map(one => [one.address, one.fields]);
        agents.answered = agents.answered.slice(0, farFrom);
        theLauncher.said = farFoot;
        agents.wants = { WANTF: { relayedFrom: "kestrel", answers: null } };
        Sessions.knowns = { WANTF: "WANTF approval@1" };
        const farWindow = forYou().find(one => one.key === "on:waiting:want:WANTF");
        const blockedF = Sessions.wanting;
        Sessions.wanting = [Object.assign({}, blockedF[0], { presence: Object.assign({},
            blockedF[0].presence, { wants: { kind: "blocked", since: since,
                said: "Waiting on the tide" } }) })];
        const farBlocked = forYou().find(one => one.key === "on:waiting:want:WANTF");
        // dd clears neither, nothing said from here reaching its machine, and each row
        // says so; the same one ended blocked on this machine is cleared.
        const clearing = row => [row?.unended, row?.unendedVerb,
            (row?.operands() ?? []).some(one => one.cleared === true)];
        const farClears = [clearing(farWindow), clearing(farBlocked)];
        agents.wants = {};
        const nearBlocked = forYou().find(one => one.key === "on:waiting:want:WANTF");
        farClears.push(clearing(nearBlocked));
        Sessions.knowns = {};
        Sessions.wanting = blockedF;
        agents.wants = answersHeld;
        const namesOf = row => (row?.verbs() ?? []).map(one => one.name);
        root.same("a row from another machine gives its choices, Go To and Save It for Later "
            + "alone, "
            + "its pick naming the raising it showed; with no choice it is answered in its "
            + "window, and one ended blocked there says nothing of an answer",
            [farRow?.side, namesOf(farRow), farPicked,
                [farWindow?.side, farWindow?.verb, namesOf(farWindow)],
                [farBlocked?.side === nearBlocked?.side, farBlocked?.verb, namesOf(farBlocked)],
                namesOf(nearBlocked)],
            ["needs your answer \u00b7 2 choices", ["Yes", "No", "Go To", "Save It for Later"],
                [["WANTF", { want: "approval@2026-11-12T07:00:00.000Z", raised: 4,
                    value: "yes" }]],
                ["needs your answer \u00b7 in its window", "go to", ["Go To", "Save It for Later"]],
                [true, "go to", ["Go To", "Save It for Later"]],
                ["Deal With It", "talk", "Go To", "Save It for Later"]]);
        root.same("dd on an ask of a session this machine only hears of clears nothing, "
            + "asked there or ended blocked, its row saying a clear can't reach its "
            + "machine yet; the one ended blocked here is cleared", farClears,
            [["stub", "go to", false], ["stub", "go to", false], [undefined, undefined, true]]);
        // A yes asked with no answers served, as a guard's panel asks it, is settled in its
        // session's window alone, which takes no answer from outside it: the row says so,
        // its Return goes there, and it holds no Deal With It, which laid a line under a
        // panel that can't show it (VV0WMB's ruling of 2026-12-17). One Return could open
        // no window for stays, and is counted as an ask he could reach by no road.
        agents.wants = {};
        const panelRow = () => forYou().find(one => one.key === "on:waiting:want:WANTF");
        const panelled = [panelRow()?.side, panelRow()?.verb, panelRow()?.verbSaid,
            panelRow()?.stays === true,
            (panelRow()?.verbs() ?? []).map(one => one.name)];
        panelRow()?.run();
        const panelWent = [Sessions.wentTo?.address ?? null, now.asksUnreached];
        Sessions.goes = false;
        panelRow()?.run();
        Sessions.goes = true;
        const panelUnreached = [now.asksUnreached, panelRow() !== undefined];
        Sessions.wentTo = null;
        // Parked, it runs no panel: its row is the one it had, Deal With It first.
        Sessions.parked = [Object.assign({}, Sessions.wanting[0], { presence: Object.assign({},
            Sessions.wanting[0].presence, { addresses: ["WANTF"] }) })];
        const panelParked = [panelRow()?.side === panelled[0],
            (panelRow()?.verbs() ?? []).map(one => one.name)[0]];
        Sessions.parked = [];
        agents.wants = answersHeld;
        root.same("a yes asked with no answers says it's answered in its window, its Return "
            + "goes there, said whole on the foot, one it could open no window for is counted "
            + "and stays, and parked it is the row it was",
            [panelled, panelWent, panelUnreached, panelParked],
            [["needs your answer \u00b7 in its window", "go to", "go to it", false,
                ["Go To", "Save It for Later"]],
                ["WANTF", 0], [1, true], [false, "Deal With It"]]);
        asked[0]?.run();
        expect("its Yes asks the daemon to answer it",
            agents.answered[3]?.address === "WANTF"
                && JSON.stringify(agents.answered[3]?.fields) === JSON.stringify({
                    want: "approval@2026-11-12T07:00:00.000Z", value: "yes" }),
            JSON.stringify(agents.answered[3]));
        // Its session counting each raising (the harness's `ask.raised`, passed on by
        // wants.rs), the answer names the one its row was made from, for the session to
        // hold against the one standing as it arrives.
        agents.wants = { WANTF: { answers: Object.assign({}, agents.wants.WANTF.answers,
            { raised: 1796800000007 }) } };
        (forYou().find(one => one.key === "on:waiting:want:WANTF")?.verbs() ?? [])[0]?.run();
        expect("an answer to a want whose session counts its raisings names the one shown",
            JSON.stringify(agents.answered[4]?.fields) === JSON.stringify({
                want: "approval@2026-11-12T07:00:00.000Z", raised: 1796800000007,
                value: "yes" })
                && agents.answered[4]?.says === '{"raised":1796800000007}',
            JSON.stringify(agents.answered[4]));
        agents.answered = [];
        agents.wants = {};
        agents.asked = {};
        theLauncher.said = [];
        Sessions.wanting = [];
    }

    // Super+N opens the next thing that needs him as a letter, a place of the
    // launcher's whose rows are the thing's own under one saying what it is
    // (launcher/LetterPile.qml; Joel, 2026-12-14: "i love the ability for me to
    // actually go through that backlog going one at a time"). What opens next,
    // and in what order, is Letters.js's (tests/letters.qml); these hold what
    // Now hands it and what the place then says and does.
    function nextLetterOpens(toDo) {
        const pile = now.letters;
        const stood = [theLauncher.open, theLauncher.held, Facts.all, WaitingOnYou.now,
            Sessions.wanting];
        const wants = (address, title, since, said) => ({ address: address, title: title,
            presence: { session: `s-${address}`, addresses: [address],
                wants: { kind: "question", since: since, said: said } } });
        const led = "Eleven of March's receipts name two trips.\n\nWhich trip does one count "
            + "in?\n\nI stopped at the first.";
        // What follows the second answer, too long for a row to say after a name.
        const bothLead = "it counts in both totals, which doubles March's spend in the "
            + "summary until the split is mended";
        Sessions.wanting = [wants("WANTG", "Receipts Filed by Trip", "2026-11-12T07:10:00Z",
            "Which trip does one count in?"),
            wants("WANTH", "Session H", "2026-11-12T07:00:00Z", "Which?")];
        agents.wants = { WANTG: { whole: led, answers: { want: "question@1", own: true,
            choices: [{ value: "first", label: "The First Trip",
                description: "it counts in that trip alone", recommended: true },
            { value: "both", label: "Both Trips", description: bothLead,
                recommended: false }] } } };
        agents.asked = { WANTG: "Which trip does one count in?", WANTH: "Which?" };
        WaitingOnYou.now = [toDo("Sign In")];
        let ran = "";
        const wanting = (mark, fields) => ({ entry: { mark: mark }, piece: Object.assign({
            present: true, active: true, wants: true, group: "on", value: "", context: "",
            message: "", summary: "", hint: "", hue: "machine", actions: [] }, fields) });
        const unplugged = "left unplugged, the machine stops before the battery is empty";
        Facts.all = [wanting("battery", { now: true, title: "Battery", hint: "5% left",
            context: "drawing 9.1 W",
            letter: { does: "plug in to keep going", unless: unplugged },
            actions: [{ name: "Save Power", stays: true, run: () => ran = "saved" }] }),
            wanting("meeting", { waited: true, hue: "person", title: "Design Review",
                hint: "Design Review now", context: "10:00 to 10:30",
                message: "10:00 to 10:30",
                letter: { began: Date.now() - 120000, by: "Ana Lima and Tomas Reyes" },
                actions: [{ name: "Join", run: () => ran = "joined" },
                    { name: "Open in Calendar", run: () => ran = "opened" }] }),
            wanting("call", { now: true, hue: "person", title: "Ana Lima" }),
            wanting("invited", { waited: true, hue: "person", title: "Standup" }),
            wanting("low", { title: "Disks" })];
        // A piece's acts as a letter lists them are the very rows its own row holds.
        const said = rows => rows.map(row => [row.key, row.name, row.hue, row.stays, row.into]);
        same("a piece's acts read the same listed by a letter as held by its own row",
            said(now.acts(Facts.all[1])), said(now.made(Facts.all[1]).verbs()));
        // Super+N's chord, which a letter's place says opens the next.
        Shortcuts.actions = [{ opens: "next", chord: [{ text: "Super" }, { text: "N" }] }];
        now.made(Facts.all[0]).run();
        same("and one with a single act runs it by its own row's Return, as a letter's row does",
            [ran, now.acts(Facts.all[0]).length, now.made(Facts.all[0]).verbs], ["saved", 1, null]);
        ran = "";
        const froms = () => pile.things().map(thing => `${thing.kind} ${thing.from}`);
        same("the pile holds what sessions ask, oldest first, then what only he can do, what "
            + "people wait on leading the machine's own: a to-do, a meeting begun, a battery "
            + "about to go, never a person's call, a piece people wait on that says no "
            + "letter of its own, nor one that only wants him", froms(),
            ["answer session", "answer session", "do todo", "do meeting", "do machine"]);
        theLauncher.open = false;
        theLauncher.ledOn = [];
        pile.open();
        const place = pile.place;
        // As the launcher stands once it has gone into the place.
        theLauncher.open = true;
        theLauncher.held = [{ row: place }];
        const first = place.verbs();
        same("Super+N opens the oldest ask's letter, in normal, inside Needs You",
            [theLauncher.ledOn, now.leadsTo("next").map(row => row.key), place.name],
            [[["next", true]], [now.waiting.key, now.needsYouKey, "on:waiting:next"],
                "Session H"]);
        same("the path says where it is among those waiting, in the room the head keeps "
            + "for what a place asks, and the foot the key that opens the one after",
            [place.ask, place.footKey(), place.standing],
            ["\u00b7 1 of 5", ["Super+N", "next"], undefined]);
        same("its cursor lands on what it is, never on an act",
            first.map(row => theLauncher.landsOn(row)), [true, false]);
        same("what it is says its line alone, with no number, no drawer and nothing after "
            + "it, since its head says the rest",
            [first[0].name, first[0].note, first[0].unnumbered, first[0].drawer()],
            ["Which?", "", true, null]);
        const head = place.letter();
        expect("its head says since when with how long ago, and that its own work waits "
            + "where what it holds up is only the session its path names",
            head.stands === "holds up its own work" && head.when.split(" \u00b7 ").length === 2
                && head.when.endsWith(" d ago"),
            JSON.stringify(head));
        same("an ask saying no more than its line says plainly its session left that out",
            [head.led, head.left], ["", "Session H didn't say what led to this"]);
        same("under it stand the ask's own rows, as For You holds them, but for the one "
            + "that is its way in",
            first.slice(1).map(row => row.name), ["Save It for Later"]);
        Sessions.wentTo = null;
        first[0].returns.run();
        same("Return on what it is is Go To, whole, and goes to its session",
            [Sessions.wentTo?.address ?? null, first[0].returns.name, agents.answered.length],
            ["WANTH", "Go To", 0]);
        Sessions.wentTo = null;
        // ]b steps to the one beside, which opens in the same place; the one left lies.
        place.beside(1);
        const second = place.verbs();
        same("]b opens the letter beside it, its place the same row named anew",
            [theLauncher.ledOn.length, pile.place === place, place.name, place.ask],
            [2, true, "Receipts Filed by Trip", "\u00b7 2 of 5"]);
        same("one saying what led to it says so in its head, and each answer what follows: "
            + "a note that stands on its row off the cursor too, and its drawer, which the "
            + "launcher shows only where the row couldn't say the note whole; its other "
            + "acts alone may go below the fold of a card too short for them all, which "
            + "the launcher lays by its head",
            [second[0].name, place.letter().led, place.letter().left,
                second.slice(1, 3).map(row => [row.name, row.side, row.note, row.noteStands,
                    row.thing, row.drawer()]),
                second.slice(3).map(row => [row.name, row.noteStands === true]),
                second.map(row => row.below === true),
                place.letter().lays([{ tall: 48, below: false }, { tall: 48, below: true }],
                    { lines: 5, more: 1, pad: 24, pitch: 24, least: 3 },
                    { home: 96, most: 216 })],
            ["Which trip does one count in?",
                "Eleven of March's receipts name two trips. I stopped at the first.", "",
                [["The First Trip", "recommended", "it counts in that trip alone", true, true,
                    { title: "The First Trip", body: "it counts in that trip alone",
                        prose: true }],
                    ["Both Trips", "", bothLead, true, true,
                        { title: "Both Trips", body: bothLead, prose: true }]],
                [["Deal With It", false], ["In Your Own Words", false],
                    ["Save It for Later", false]],
                [false, false, false, true, true, true], { tall: 216, lines: 5, rows: 1 }]);
        // The head says whether it had to cut what led to it, and only then does the
        // row saying what it is hold a drawer, those words whole in their paragraphs.
        const uncut = second[0].drawer();
        place.letter().cuts(true);
        const cutShort = place.verbs()[0].drawer();
        place.letter().cuts(false);
        same("what it is holds a drawer only where its head cut what led to it, saying "
            + "that whole",
            [uncut, cutShort, place.verbs()[0].drawer()],
            [null, { title: "Which trip does one count in?",
                body: "Eleven of March's receipts name two trips.\n\nI stopped at the first.",
                prose: true }, null]);
        // What a want carries apart, what led to it and what it holds up, is said in
        // place of what its whole question and its session's name would say.
        const whole = agents.wants;
        agents.wants = { WANTG: Object.assign({}, whole.WANTG, { parts: {
            ledTo: "Eleven name two trips.", holdsUp: "March's other 140 receipts" } }) };
        same("a want that says what led to it and what it holds up apart is read there",
            [place.letter().led, place.letter().stands],
            ["Eleven name two trips.", "holds up March's other 140 receipts"]);
        // The options its parts list are its rows where it serves answers; one that
        // serves none says them, and the one it would choose, under what led to it.
        const listed = { ledTo: "Eleven name two trips.",
            options: "the first trip; both trips", recommended: "the first trip" };
        agents.wants = { WANTG: Object.assign({}, whole.WANTG, { parts: listed }) };
        const served = place.letter().led;
        agents.wants = { WANTG: { parts: listed } };
        same("an ask serving no answers says its options and the one it would choose under "
            + "what led to it, each on a line of its own; one serving them says them as its "
            + "rows alone",
            [served, place.letter().led],
            ["Eleven name two trips.", "Eleven name two trips.\nI'd choose: the first trip.\n"
                + "Options:\nThe first trip\nBoth trips"]);
        // One that lists no answer, takes his own words and says the one it would
        // choose has that choice to agree to, first under what it is.
        agents.wants = { WANTG: { parts: listed,
            answers: { want: "question@1", choices: [], own: true } } };
        const agreeing = place.verbs();
        const sent = agents.answered.length;
        theLauncher.said = [];
        agreeing[1].run();
        same("an ask that lists no answer, takes his words and says the one it would choose "
            + "has that to agree to, first under what it is, the choice said after its "
            + "name and so not over the options too; Return on it sends his yes with that "
            + "choice as his own words, and the foot says so; its other acts may go below "
            + "the fold, and For You's row says it takes his words, never a count of none",
            [place.letter().led, agreeing.map(row => [row.name, row.below === true]),
                [agreeing[1].note, agreeing[1].noteStands, agreeing[1].side ?? ""],
                agents.answered.slice(sent).map(one => [one.address, one.fields, one.label]),
                theLauncher.said, pile.own(pile.current()).side],
            ["Eleven name two trips.\nOptions:\nThe first trip\nBoth trips",
                [["Which trip does one count in?", false], ["Go With Its Choice", false],
                ["Deal With It", true], ["In Your Own Words", true], ["Save It for Later", true]],
                ["the first trip", true, ""],
                [["WANTG", { want: "question@1",
                    other: "Yes, go with your choice: the first trip." },
                    "Go With Its Choice"]],
                [["answered Go With Its Choice", ""]],
                "needs your answer \u00b7 in your own words"]);
        agents.answered = agents.answered.slice(0, sent);
        theLauncher.said = [];
        agents.wants = whole;
        second[0].returns.run();
        same("Return on what it is answers nothing, though an answer is recommended",
            [Sessions.wentTo?.address ?? null, agents.answered.length], ["WANTG", 0]);
        Sessions.wentTo = null;
        // Super+N again, on a letter it opened, goes on to the one after, and the foot
        // lets go of what the key before said, which was about the letter left.
        theLauncher.said = [["\u21b5", "again acts here"]];
        pile.next();
        same("Super+N again on a letter opens the one after, the one left lying, the foot "
            + "saying its keys again",
            [pile.goesOn(), place.name, place.ask, theLauncher.ledOn.length, theLauncher.said],
            [true, "Sign In", "\u00b7 3 of 5", 3, []]);
        // Shut, the pile is let go; stepped into by the launcher's own row for Super+N,
        // which opens the place by its name, its first letter is taken as opened.
        theLauncher.open = false;
        const letGo = [pile.on, pile.held.length, pile.through];
        theLauncher.open = true;
        place.stepped();
        same("shut, the pile is let go, and stepped into by its name it's counted afresh "
            + "from its first, which Super+N goes on from",
            [letGo, place.name, place.ask, pile.goesOn(), theLauncher.ledOn.length],
            [["", 0, ""], "Session H", "\u00b7 1 of 5", true, 3]);
        theLauncher.said = [];
        place.beside(-1);
        same("[b at the pile's first says so on the foot, opening nothing",
            [place.name, theLauncher.ledOn.length, theLauncher.said],
            ["Session H", 3, [["nothing waits before this", ""]]]);
        pile.followed();
        same("what stands changing leaves a letter that still stands where it is, and "
            + "holds no Return",
            [place.name, theLauncher.ledOn.length, theLauncher.unchosenTold],
            ["Session H", 3, 0]);
        // Its ask answered, the letter leaves what stands and is counted no more, and the
        // next opens by itself; a newcomer joins at the pile's end.
        Sessions.wanting = [Sessions.wanting[0], wants("WANTI", "Session I",
            "2026-11-12T06:00:00Z", "Now?")];
        pile.followed();
        same("a letter done with is counted no more and the next opens, a newcomer at the "
            + "pile's end though older; it opened by no key of his, so the launcher is told "
            + "to hold the Return pressed next",
            [place.name, place.ask, theLauncher.ledOn.length, theLauncher.unchosenTold],
            ["Receipts Filed by Trip", "\u00b7 1 of 5", 4, 1]);
        place.beside(1);
        const signIn = place.verbs();
        same("a thing to do with nowhere to go says what it is, held still, over its acts",
            [place.name, signIn.map(row => row.name), signIn[0].still],
            ["Sign In", ["Sign In", "Mark It Done", "Save It for Later", "Clear It"], true]);
        // A meeting's Return goes to its call, and it says when it began and who is in it,
        // never its own name again.
        place.beside(1);
        const meeting = place.verbs();
        meeting[0].returns.run();
        const met = place.letter();
        same("a meeting begun goes to its call by Return on what it is, its head saying "
            + "who is in it and when it began, and never its hours over that",
            [place.name, meeting.map(row => row.name), ran, meeting[0].note, met.stands,
                met.when.startsWith("began ") && met.when.endsWith(" \u00b7 2 min ago"),
                met.led],
            ["Design Review", ["Design Review now", "Open in Calendar"], "joined", "",
                "with Ana Lima and Tomas Reyes", true, ""]);
        // The machine's own goes into no place, so its Return is held still and says why.
        place.beside(1);
        const machine = place.verbs();
        same("the machine's own, after what people wait on, says what to do after its line "
            + "and what happens otherwise in its head, naming nobody it holds up",
            [place.name, machine.map(row => row.name), machine[0].note, place.letter()],
            ["Battery", ["5% left", "Save Power"], "plug in to keep going",
                { led: unplugged, left: "", stands: "", when: "", hung: [false],
                    apart: [false], keeps: 0 }]);
        same("Return on it held still, saying what he can do is below",
            [machine[0].still, machine[0].stillWhy],
            [true, "nowhere to go for this \u00b7 what you can do is below"]);
        const saving = Facts.all;
        Facts.all = [wanting("battery", { now: true, title: "Battery", hint: "5% left",
            context: "plug in to keep going" })].concat(saving.slice(1));
        same("and with no act at all, as a battery saving power already, says only that",
            place.verbs().map(row => [row.name, row.note, row.still, row.stillWhy]),
            [["5% left", "", true, "nothing to press for this"]]);
        Facts.all = saving;
        // The last letter says no key for a next, and ]b there says so.
        pile.next();
        theLauncher.said = [];
        place.beside(1);
        same("the last letter says no key for a next, and ]b there says so on the foot",
            [place.name, place.ask, place.footKey(), theLauncher.said],
            ["Session I", "\u00b7 5 of 5", null, [["nothing waits after this", ""]]]);
        // A thing come while the last is open is the one after it. One that opens where
        // it came from, as a look its session waits on him for does, opens on its row
        // where For You holds it, inside Needs You, and Super+N goes on from there to a
        // letter come after it, so it never ends the walk.
        now.lookTexts = { "n.json": JSON.stringify({ v: 1, id: "n", kind: "page",
            at: root.lookedAt, target: "https://example.com", title: "Read N",
            why: "Because.", state: "waiting", session: "s-WANTI",
            choices: [{ value: "Keep" }] }) };
        const came = [place.footKey(), pile.things().filter(thing => thing.from === "look")
            .map(thing => thing.kind)];
        pile.next();
        const needs = now.waitingRows()[0];
        theLauncher.held = [{ row: now.waiting }, { row: needs }];
        const inForYou = [theLauncher.ledOn.slice(-1),
            (now.leadsTo("needsYou") ?? []).map(row => row.key),
            needs.verbs().filter(row => theLauncher.landsOn(row)).map(row => row.name),
            pile.goesOn()];
        Sessions.wanting = Sessions.wanting.concat([wants("WANTJ", "Session J",
            "2026-11-12T05:00:00Z", "Then?")]);
        pile.next();
        theLauncher.held = [{ row: place }];
        same("one come while the last is open is the next; a thing that's no letter opens "
            + "on its row inside Needs You, and Super+N goes on from it to the letter after",
            [came, inForYou, theLauncher.ledOn.slice(-1), place.name, place.ask],
            [[["Super+N", "next"], ["answer"]], [[["needsYou", true]],
                [now.waiting.key, "on:waitingOnYou:menu:needs"], ["Read N"], true],
                [["next", true]], "Session J", "\u00b7 7 of 7"]);
        // Past the last, Super+N opens For You and says so, and there it closes.
        theLauncher.said = [];
        pile.next();
        theLauncher.held = [{ row: now.waiting }];
        same("Super+N past the last opens For You, the foot saying so, where Super+N "
            + "again closes",
            [theLauncher.ledOn.slice(-1), theLauncher.said, pile.goesOn(), pile.shown()],
            [[["forYou", true]], [["that was the last of them", ""]], false, true]);
        pile.open();
        // With none left, For You opens and the foot says so; but never from under him
        // where he has stepped out of the letter.
        Sessions.wanting = [];
        WaitingOnYou.now = [];
        Facts.all = [];
        now.lookTexts = {};
        theLauncher.said = [];
        // His own Super+N, ]b and [b since told the launcher nothing: he chose those.
        const before = [theLauncher.ledOn.length, theLauncher.unchosenTold];
        pile.followed();
        const elsewhere = [theLauncher.ledOn.length - before[0],
            theLauncher.unchosenTold - before[1]];
        theLauncher.held = [{ row: place }];
        pile.followed();
        theLauncher.held = [{ row: now.waiting }];
        same("a letter leaving while he's elsewhere opens nothing and holds no Return; the "
            + "last one done with, For You opens and the foot says nothing more needs him, "
            + "where Super+N closes, and that opening holds the Return pressed next as the "
            + "one before did, his own steps between holding none",
            [elsewhere, theLauncher.ledOn.slice(-1), theLauncher.said, pile.goesOn(),
                pile.shown(), before[1], theLauncher.unchosenTold],
            [[0, 0], [["forYou", true]], [["nothing more needs you", ""]], false, true, 1, 2]);
        [theLauncher.open, theLauncher.held, Facts.all, WaitingOnYou.now,
            Sessions.wanting] = stood;
        theLauncher.said = [];
        theLauncher.ledOn = [];
        theLauncher.unchosenTold = 0;
        agents.wants = {};
        agents.asked = {};
        Shortcuts.actions = [];
    }

    // A session's ask leaves the pile once the node has put his answer to it, its session
    // asking it still, and the next letter opens (E6N55C, 2026-12-16: "at the node's word
    // that his answer is in the session's inbox, not at his Return"); it's back where its
    // session took nothing of that answer or asks something else.
    function answeredLetterGoes() {
        const pile = now.letters;
        const stood = [theLauncher.open, theLauncher.held, Sessions.wanting];
        const wants = (address, title, since, said) => ({ address: address, title: title,
            presence: { session: `s-${address}`, addresses: [address],
                wants: { kind: "question", since: since, said: said } } });
        const yes = id => ({ answers: { want: id, own: true,
            choices: [{ value: "yes", label: "Yes", description: "", recommended: true }] } });
        Sessions.wanting = [wants("WANTG", "Receipts Filed by Trip", "2026-11-12T07:10:00Z",
            "Which trip?"), wants("WANTH", "Session H", "2026-11-12T07:00:00Z", "Push it?")];
        agents.wants = { WANTG: yes("question@1"), WANTH: yes("question@2") };
        agents.asked = { WANTG: "Which trip?", WANTH: "Push it?" };
        Shortcuts.actions = [{ opens: "next", chord: [{ text: "Super" }, { text: "N" }] }];
        theLauncher.open = false;
        theLauncher.ledOn = [];
        theLauncher.unchosenTold = 0;
        pile.open();
        const place = pile.place;
        theLauncher.open = true;
        theLauncher.held = [{ row: place }];
        const his = fields => ({ WANTH: [Object.assign({ want: "question@2",
            at: "2026-11-12T07:20:00.000Z", words: "Yes" }, fields)] });
        const standing = () => [pile.things().length, place.name, place.ask,
            theLauncher.unchosenTold];
        const opened = standing();
        agents.answeredTo = his({ stage: "sent" });
        pile.followed();
        const sent = standing();
        agents.answeredTo = his({ stage: "failed", why: "its node is out of reach" });
        pile.followed();
        const failed = standing();
        agents.answeredTo = his({ stage: "answered" });
        pile.followed();
        same("an ask he has answered stays his letter while the answer is only sent or failed "
            + "to go, and leaves the pile once the node has put it, though its session asks "
            + "still: the next letter opens, counted without it, and the Return pressed "
            + "next is held",
            [opened, sent, failed, standing()],
            [[2, "Session H", "\u00b7 1 of 2", 0], [2, "Session H", "\u00b7 1 of 2", 0],
                [2, "Session H", "\u00b7 1 of 2", 0],
                [1, "Receipts Filed by Trip", "\u00b7 1 of 1", 1]]);
        agents.answeredTo = his({ stage: "answered", untaken: true });
        pile.followed();
        const untaken = standing();
        pile.next();
        const back = [place.name, place.ask];
        agents.answeredTo = his({ stage: "answered", says: "what it asked before" });
        same("it's back, at the pile's end, where its session said it took nothing of his "
            + "answer, the letter he's on left as it is; and an answer to what the session "
            + "asked before under the same name answers nothing it asks now",
            [untaken, back, pile.things().length],
            [[2, "Receipts Filed by Trip", "\u00b7 1 of 1", 1],
                ["Session H", "\u00b7 2 of 2"], 2]);
        Sessions.wanting = Sessions.wanting.slice(1);
        theLauncher.held = [{ row: place }];
        theLauncher.said = [["answered Yes", ""]];
        agents.answeredTo = his({ stage: "answered" });
        pile.followed();
        const last = [pile.things().length, theLauncher.ledOn.slice(-1), theLauncher.said];
        theLauncher.held = [{ row: place }];
        agents.answeredTo = {};
        pile.open();
        Sessions.wanting = [];
        pile.followed();
        same("the last letter leaving because he answered it, For You opens and the foot "
            + "keeps what he did, since For You lists that ask until its session takes his "
            + "answer; it says nothing more needs him only where the ask is gone",
            [last, theLauncher.ledOn.slice(-1), theLauncher.said],
            [[0, [["forYou", true]], [["answered Yes", ""]]], [["forYou", true]],
                [["nothing more needs you", ""]]]);
        Sessions.wanting = [wants("WANTG", "Receipts Filed by Trip", "2026-11-12T07:10:00Z",
            "Which trip?"), wants("WANTH", "Session H", "2026-11-12T07:00:00Z", "Push it?")];
        agents.answeredTo = his({ stage: "answered", talk: "answer-1-0" });
        const put = [pile.things().length, pile.answered("WANTH"), pile.answered("WANTG")];
        agents.rowsKind.held["talks:agents:WANTH"] = { receipts: [
            { id: "answer-1-0", stage: "taken", why: "" }] };
        agents.talksMoves += 1;
        const heard = [pile.things().length, typeof pile.took["answer-1-0"]];
        pile.took = { "answer-1-0": Date.now() - 60000 };
        same("an ask whose answer its session has taken stays out of the pile for the hold "
            + "after that's first heard, stamped as the receipt comes, and is his again "
            + "past it where its session asks the same still: asked again as it was, it "
            + "is never kept out by the answer it took",
            [put, heard, pile.things().length, pile.answered("WANTH")],
            [[1, true, false], [1, "number"], 2, false]);
        const againSays = () => (pile.saysOf(pile.things()
            .filter(thing => thing.from === "session")
            .find(thing => thing.item.cell().address === "WANTH")).labelled ?? [])
            .map(line => line.said);
        const again = againSays();
        const keptThen = agents.answeredTo;
        agents.answeredTo = {};
        const unsaid = againSays();
        agents.answeredTo = keptThen;
        same("the letter that returns so says under what led to it that he answered it, "
            + "what and when, and that it asks again (E6N55C, 2026-12-16: a card saying "
            + "nothing of that \"will read to him as a card that ignored him\"); with no "
            + "answer kept, as after the shell started again, it says nothing of one",
            [again.length, /^You answered Yes, .*\d\d:\d\d \u00b7 it asks again\.$/
                .test(again[0] ?? ""), unsaid], [1, true, []]);
        agents.wants = Object.assign({}, agents.wants, { WANTG: Object.assign(
            yes("question@1"), { writtenTo: "2026-11-12T07:21:00Z" }) });
        const written = [pile.things().length, pile.answered("WANTG")];
        agents.wants = Object.assign({}, agents.wants, { WANTG: yes("question@1") });
        same("an ask whose want says he has written to it, as a line typed in its "
            + "session's window with no answer kept here, is none of the pile while it "
            + "says so, and is back as it says so no more",
            [written, pile.things().length, pile.answered("WANTG")], [[1, true], 2, false]);
        pile.holds.stop();
        pile.took = {};
        delete agents.rowsKind.held["talks:agents:WANTH"];
        [theLauncher.open, theLauncher.held, Sessions.wanting] = stood;
        theLauncher.said = [];
        theLauncher.ledOn = [];
        theLauncher.unchosenTold = 0;
        agents.answeredTo = {};
        agents.wants = {};
        agents.asked = {};
        Shortcuts.actions = [];
    }

    // For You's row for an ask he has answered, the node having put his answer, says so
    // and that its session is yet to take it, and the ask is counted no more in what needs
    // him, at For You's head or in who waits on his answer, by the test the pile leaves it
    // on (E6N55C, 2026-12-16: "his count is one number everywhere, so Needs You must not
    // list one more than the pile for those seconds"); one only sent, or one its session
    // took nothing of, is counted and says what it takes as before.
    function answeredAskStandsUncounted(forYou) {
        const stood = Sessions.wanting;
        const counts = () => [now.needsNow, now.toDoCount, ForYouHolds.asks];
        Sessions.wanting = [];
        const bare = counts();
        Sessions.wanting = [{ address: "WANTH", title: "Session H",
            presence: { session: "s-WANTH", addresses: ["WANTH"],
                wants: { kind: "question", since: "2026-11-12T07:00:00Z", said: "Push it?" } } }];
        agents.wants = { WANTH: { answers: { want: "question@2", own: true,
            choices: [{ value: "yes", label: "Yes", description: "", recommended: true }] } } };
        agents.asked = { WANTH: "Push it?" };
        const his = fields => ({ WANTH: [Object.assign({ want: "question@2",
            at: "2026-11-12T07:20:00.000Z", words: "Yes" }, fields)] });
        const says = () => counts().map((count, at) => count - bare[at]).concat(
            [forYou().find(row => row.key === "on:waiting:want:WANTH")?.side ?? "no row"]);
        const asking = says();
        agents.answeredTo = his({ stage: "sent" });
        const sent = says();
        agents.answeredTo = his({ stage: "answered" });
        const put = says();
        agents.answeredTo = his({ stage: "answered", untaken: true });
        same("an ask he has answered is counted and says what it takes while his answer is "
            + "only sent; once the node has put it the row stands, saying it is answered "
            + "and waits for its session, counted in nothing that needs him; and it is "
            + "counted again where its session took nothing of his answer",
            [asking, sent, put, says()],
            [[1, 1, 1, "needs your answer \u00b7 1 choice"],
                [1, 1, 1, "needs your answer \u00b7 1 choice"],
                [0, 0, 0, "answered \u00b7 waiting for its session"],
                [1, 1, 1, "needs your answer \u00b7 1 choice"]]);
        Sessions.wanting = stood;
        agents.answeredTo = {};
        agents.wants = {};
        agents.asked = {};
    }

    // A letter's head as it's laid (launcher/Letter.qml): what led to it in three lines
    // at the most, cut at a whole word where it runs past them, giving its lines back
    // where its rows leave less room, and saying to the pile that gave it its words
    // whether it cut them (E6N55C, 2026-12-16: "three lines, cut at a whole word"; "the
    // block gives a line back before a row is hidden").
    function letterHeadFits() {
        const pitch = Theme.level.words.pitch;
        const apart = Theme.space.rung.apart;
        const long = Array.from({ length: 12 }, (_, at) =>
            `Eleven of the March receipts name two trips, part ${at + 1}.`).join(" ");
        const told = [];
        const says = led => ({ led: led, left: "", stands: "holds up March's receipts",
            when: "11:48 \u00b7 12 min ago", cuts: was => told.push(was) });
        letterHead.says = says(long);
        const shown = letterHead.drawn.led;
        const kept = shown.slice(0, -1);
        const whole = letterHead.wholeLines;
        expect("what led to a letter stands in three lines where its card gives it no "
            + "more, cut at a whole word with an ellipsis after it, over the line saying "
            + "how it stands, and says how many lines it takes whole",
            letterHead.drawn.lines === 3 && letterHead.drawn.cut && shown.endsWith("\u2026")
                && long.startsWith(`${kept} `) && letterHead.tall === 2 * apart + 4 * pitch
                && letterHead.drawn.stands === "holds up March's receipts" && whole > 5,
            JSON.stringify([letterHead.drawn, letterHead.tall, whole]));
        same("and what its card is laid by: those lines, the one under them, the room over "
            + "and under them all, a line's pitch and the three it's never cut under",
            letterHead.sized,
            { lines: whole, more: 1, pad: 2 * apart, pitch: pitch, least: 3 });
        letterHead.most = 5;
        const more = [letterHead.drawn.lines, letterHead.tall, letterHead.drawn.cut,
            letterHead.wholeLines];
        letterHead.most = whole;
        same("given more lines it fills them, and all it takes it says whole, the lines "
            + "it takes whole the same whatever it's given",
            [more, letterHead.drawn.led, letterHead.drawn.lines, letterHead.drawn.cut,
                letterHead.tall, letterHead.wholeLines],
            [[5, 2 * apart + 6 * pitch, true, whole], long, whole, false,
                2 * apart + (whole + 1) * pitch, whole]);
        letterHead.most = 3;
        letterHead.says = says("Eleven name two trips.");
        same("words that fit are said whole, and the pile is told each time whether they "
            + "were cut",
            [letterHead.drawn.led, letterHead.drawn.cut, letterHead.tall, told.slice(-1),
                told.includes(true)],
            ["Eleven name two trips.", false, 2 * apart + 2 * pitch, [false], true]);
        const listed = "Eleven name two trips.\nI'd choose: the first trip.\nOptions:\n"
            + `${long.slice(0, 150)};`;
        letterHead.most = 12;
        letterHead.says = Object.assign(says(listed),
            { hung: [false, false, false, true], apart: [false, true, true, false] });
        const lines = letterHead.drawn.lines;
        const stood = [letterHead.drawn.led, letterHead.drawn.cut, lines > 4, letterHead.tall,
            letterHead.sized.pad, letterHead.wholeLines];
        letterHead.most = 1;
        same("lines its source begins each start a line, those standing apart half a line "
            + "under the one before; cut above them, it takes no half line",
            [stood, letterHead.drawn.lines, letterHead.drawn.cut, letterHead.tall],
            [[listed, false, true, 4 * apart + (lines + 1) * pitch, 4 * apart, lines], 1, true,
                2 * apart + 2 * pitch]);
        letterHead.most = 3;
        const asksAgain = "You answered The First Trip, 11:50 \u00b7 it asks again.";
        letterHead.says = Object.assign(says(`${long}\n${asksAgain}`),
            { hung: [false, false], apart: [false, true], keeps: 1 });
        const over = letterHead.drawn.led.split("\n");
        same("the last lines its source says it keeps are never cut: what led to it is cut "
            + "over them, and the kept line stands under what's left, half a line apart",
            [letterHead.drawn.lines, letterHead.drawn.cut, over.length,
                over[0].endsWith("\u2026") && long.startsWith(`${over[0].slice(0, -1)} `),
                over[1], letterHead.tall],
            [3, true, 2, true, asksAgain, 3 * apart + 4 * pitch]);
        letterHead.says = null;
        same("and with no letter it takes no room", letterHead.tall, 0);
    }

    // A kind's row the launcher holds lists what its kind holds now. The
    // launcher keeps the row it holds while what For You's rows say reads
    // the same (changedTo), and a kind's row says a name and a count, so as
    // many leaving as came left it a row listing those gone (Y2YBTS's run
    // on niri, 2026-12-10: To Read listed two looks three seconds after the
    // node held two others).
    function heldKindRowsListAnew(lookAt) {
        const asks = (address, since) => ({ address: address, title: `Session ${address}`,
            presence: { session: `s-${address}`, addresses: [], wants: { kind: "question",
                since: since, said: "Which?" } } });
        const pair = (one, other) => [asks(one, "2026-12-06T07:00:00Z"),
            asks(other, "2026-12-06T07:01:00Z")];
        const looks = (one, other) => ({ [`${one}.json`]: lookAt(one, `Read ${one}`),
            [`${other}.json`]: lookAt(other, `Read ${other}`) });
        const top = key => laid().find(row => row.key === key) ?? null;
        const names = rows => Array.from(rows).filter(row => row.heading !== true)
            .map(row => row.name);
        const stood = [theLauncher.open, theLauncher.held];
        // Each kind's row as the launcher holds it under `steps`, then as
        // many looks and asks left as came and Now told, as a change in
        // what For You lists from tells it: what each row held lists, by
        // its targets, its verbs and its drawer, and how often Now said it
        // had changed, which is what would have the launcher take new rows.
        const swappedUnder = steps => {
            now.lookTexts = looks("a", "b");
            Sessions.wanting = pair("OUTA", "OUTB");
            theLauncher.open = true;
            theLauncher.held = steps;
            now.changedTo(now.everything());
            const held = ["look", "agent"].map(kind => top(`on:waitingOnYou:kind:${kind}`));
            root.nowChanged = 0;
            // What leads each stays, since the menu holding a kind's row
            // names its lead and would say it had changed with another.
            now.lookTexts = looks("a", "d");
            Sessions.wanting = pair("OUTA", "SWPB");
            now.forYouMoved();
            return JSON.stringify([root.nowChanged].concat(held.map(row => [names(row.targets()),
                names(row.verbs()), row.drawer().facts[0].value])));
        };
        const came = JSON.stringify([0,
            [["Read a", "Read d"], ["Read a", "Read d"], "Read a"],
            [["Session OUTA", "Session SWPB"], ["Session OUTA", "Session SWPB"], "Session OUTA"]]);
        const underNow = swappedUnder([{ row: { from: now, key: "on" } },
            { row: { key: "on:waitingOnYou" } }]);
        expect("each kind's row held as many left as came lists those that came, none said changed",
            underNow === came, underNow);
        // Found by its name from home, For You's row is the first step the
        // launcher holds, and it says no source for it (Launcher.qml's
        // fromTop), so no step held is Now's own: laid as a step of Now's
        // own keyed as For You, a shape the launcher never makes, this
        // passed while on niri nothing Now heard there was listed again
        // (SJG6VB's run, 2026-12-18).
        const leading = swappedUnder([{ row: { key: "on:waitingOnYou" } }]);
        expect("so too with For You the first step held, as found by name from home",
            leading === came, leading);
        // A kind left holding nothing: the row held lists nothing, never
        // what it held last. For You's rows read otherwise by it, a look
        // fewer, so Now says it changed, found by name as under its own
        // rows, which is what has the launcher take them: once, by the
        // asking, For You's own row reading a look fewer here too, where
        // Now's rows are made whether or not the launcher wants them.
        const emptied = top("on:waitingOnYou:kind:look");
        root.nowChanged = 0;
        now.lookTexts = {};
        now.forYouMoved();
        expect("a kind's row held as its last look left lists nothing",
            emptied.targets().length === 0, JSON.stringify(names(emptied.targets())));
        same("and in a For You found by name Now says once that it changed",
            root.nowChanged, 1);
        // Its step held as its last look leaves, the kind's row is offered
        // still, holding nothing, so the launcher leaves the step rather
        // than keep it as it was (Held.js's remade); once it has, For You
        // lists the row no longer. So too in a For You found by its name
        // from home, where the launcher holds For You's row as the first
        // step, saying no source for it: asked of the steps under Now's
        // own rows alone, the one look in To Look At cleared there stayed
        // as it was, the foot saying it was cleared (a run on niri,
        // 2026-12-18).
        const kindKey = "on:waitingOnYou:kind:look";
        const leftUnder = above => {
            now.lookTexts = { "a.json": lookAt("a", "Read a") };
            theLauncher.held = above.concat([{ row: { key: kindKey } }]);
            laid();
            now.lookTexts = {};
            const folded = top(kindKey);
            const offered = [folded !== null, folded?.verbs().length, now.foldsLeft.any];
            theLauncher.held = above;
            return offered.concat([top(kindKey) === null]);
        };
        const underOwn = leftUnder([{ row: { from: now, key: "on" } },
            { row: { key: "on:waitingOnYou" } }]);
        const byName = leftUnder([{ row: { key: "on:waitingOnYou" } }]);
        same("a kind's row held as its last look left is offered holding nothing, and once "
            + "its step is left For You lists it no longer, under Now's own rows and in a "
            + "For You found by its name",
            [underOwn, byName], [[true, 0, true, true], [true, 0, true, true]]);
        Sessions.wanting = [];
        theLauncher.open = stood[0];
        theLauncher.held = stood[1];
        laid();
    }

    // A row of For You's that holds rows of one kind goes on d as any row
    // there does (Joel, 2026-12-06: every row at the top is removable in
    // one key and stays gone): To Look At says Clear It alone among what
    // d reads, which takes the row out with nothing it holds ended, and
    // what it holds off every count, since a count he can't clear demands
    // him as the row did (Y2YBTS, 2026-12-06). At each step For You's
    // rows, its own counts, its row's side and the tray's count say one
    // number. It's out while it holds nothing that wasn't there, and back
    // whole on u, or as a link leads through it.
    // Agents, which holds what sessions ask him, is a menu to d: it says
    // no ending and the foot says so in a menu's words, since each ask
    // is cleared by itself and its session told (O3RDTN's design,
    // 2026-12-18). The asks its record kept, from when its d took out
    // what it held, are handed over as the shell starts to be carried
    // into Later as saved, and what else it kept stays out.
    function rowsHoldingRowsGoOut(forYou, toDo, lookAt) {
        const asks = (address, since) => ({ address: address, title: `Session ${address}`,
            presence: { session: `s-${address}`, addresses: [], wants: { kind: "question",
                since: since, said: "Which?" } } });
        const three = [asks("OUTA", "2026-12-06T07:00:00Z"), asks("OUTB", "2026-12-06T07:01:00Z"),
            asks("OUTC", "2026-12-06T07:02:00Z")];
        WaitingOnYou.now = [toDo("Sign In")];
        Sessions.wanting = three;
        const looks = { "a.json": lookAt("a", "Read A"), "b.json": lookAt("b", "Read B") };
        now.lookTexts = looks;
        const top = key => laid().find(row => row.key === key) ?? null;
        const agentsKey = "on:waitingOnYou:kind:agent";
        const looksKey = "on:waitingOnYou:kind:look";
        const agentsRow = () => top(agentsKey);
        const looksRow = () => top(looksKey);
        // How many need him now by For You's rows, by its own count and by
        // the tray's without what waits to be looked at; then those
        // to look at by the row, by the count; and the side of its row.
        const says = () => {
            const rows = forYou().filter(row => ["do", "agent"].includes(row.forYou?.kind));
            return [rows.length, now.toDoCount, ForYouHolds.count - now.toLookAtCount,
                looksRow()?.verbs().length ?? 0, now.toLookAtCount, now.waiting.side];
        };
        const steps = [says()];
        // The margin's in-tray beside them: its count and whether it's lit.
        const trayAt = () => [inTray.value, inTray.active, inTray.wants];
        const tray = [trayAt()];
        // What d reads of Agents is made with none of the rows it holds:
        // the foot reads a nested row's operands at every move onto it,
        // so they stay plain fields.
        const madeBefore = now.tally.rows;
        const agentsEnds = agentsRow().operands();
        const madeFor = now.tally.rows - madeBefore;
        expect("d's foot reads what Agents says for d, making none of the rows it holds",
            madeFor <= 1, madeFor);
        const clear = row => row.operands().find(act => act.act === "ending");
        root.same("Agents says no ending for d, the foot saying it is a menu, and To Look At "
            + "says Clear It alone, with a way back for u",
            [agentsEnds.length, Clears.said([now.waiting, now.waitingRows()[0]], [agentsRow()],
                row => rowEnds(row), Words.field.operators ?? {}),
                looksRow().operands().map(act => `${act.name} ${typeof act.undo}`)],
            [0, "dd clears an entry, not a menu \u00b7 \u21b5 in", ["Clear It function"]]);
        // The foot keeps its d past the colon, short of room (Standing.restYielding).
        expect("and To Look At's d lasts on a foot short of room",
            clear(looksRow()).lasts === true, clear(looksRow()).lasts);
        // The asks Agents' record kept are handed over to be carried, as
        // the shell starts, and leave the record: a to-do a session left
        // that it kept stays out, and a record of asks alone is kept no
        // more. No ask is out for being named there.
        const sessionsWere = WaitingOnYou.sessionOf;
        WaitingOnYou.sessionOf = { "Sign In": three[0] };
        const heldNames = ["cleared 1796540400000 want:OUTA:question:2026-12-06T07:00:00Z",
            "visited want:OUTB:question:2026-12-06T07:01:00Z", "item:Sign In"];
        Sessions.carried = [];
        now.givenLeaves({ [agentsKey]: JSON.stringify(heldNames) });
        now.heldCarried();
        const carried = [Sessions.carried, JSON.parse(now.givenGone[agentsKey] ?? "null"),
            says().slice(0, 3)];
        now.givenLeaves({ [agentsKey]: JSON.stringify(heldNames.slice(0, 2)) });
        now.heldCarried();
        carried.push(agentsKey in now.givenGone, says().slice(0, 3));
        root.same("the asks Agents' record kept are handed over to be carried into those "
            + "saved and leave it, a to-do it kept staying out; a record of asks alone is "
            + "kept no more", carried,
            [[heldNames], ["item:Sign In"], [3, 3, 3], false, [4, 4, 4]]);
        WaitingOnYou.sessionOf = sessionsWere;
        Sessions.carried = [];
        now.givenLeaves({});
        clear(looksRow()).run();
        steps.push(says());
        tray.push(trayAt());
        // Out, the bands asked again are the ones made, not made anew at
        // each asking: its count, its rows and its filter each ask.
        const clock = Date.now();
        expect("with To Look At out, the bands asked again are the same, made once",
            now.bandsAt(clock) === now.bandsAt(clock), "its bands were made again");
        // A link to a look it holds leads through it, so puts that look
        // back, the other staying out; a third that comes shows alone.
        const linked = now.lookPlace("a")?.trail ?? [];
        steps.push(says().concat([linked[linked.length - 1]]));
        clear(looksRow()).run();
        now.lookTexts = Object.assign({}, looks, { "c.json": lookAt("c", "Read C") });
        steps.push(says());
        const wanted = [[4, 4, 4, 2, 2, "4 to do \u00b7 2 to look at"],
            [4, 4, 4, 0, 0, "4 to do"],
            [4, 4, 4, 1, 1, "4 to do \u00b7 1 to look at", looksKey],
            [4, 4, 4, 1, 1, "4 to do \u00b7 1 to look at"]];
        expect("a row holding rows taken out with d leaves every count; a link through it "
            + "puts back what it leads to, and it's back holding only what wasn't there",
            JSON.stringify(steps) === JSON.stringify(wanted), JSON.stringify(steps));
        // The tray counts none of the looks, which only wait: the to-do
        // and the three asks with To Look At in or out, then none.
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        tray.push(trayAt());
        expect("the margin's in-tray says how many need him now and lights only while any do",
            JSON.stringify(tray) === JSON.stringify([["4", true, true], ["4", true, true],
                ["0", false, false]]), JSON.stringify(tray));
        // Two d's undone, the newest first: each u gives back what its own
        // d took, and after both the row is whole and no record is left.
        now.givenLeaves({});
        now.lookTexts = looks;
        const first = clear(looksRow());
        first.run();
        now.lookTexts = Object.assign({}, looks, { "c.json": lookAt("c", "Read C") });
        const second = clear(looksRow());
        second.run();
        const undone = [now.toLookAtCount];
        second.undo();
        undone.push(now.toLookAtCount);
        first.undo();
        undone.push(now.toLookAtCount, looksKey in now.givenGone);
        expect("two d's on a row undone newest first each give back their own",
            JSON.stringify(undone) === "[0,1,3,false]", JSON.stringify(undone));
        // A look he took out with To Look At ends: its name is kept no
        // more, so the same look pointed at again is back alone. Only
        // once it has stood unlisted half a minute of whole reads, by the
        // case's own clock: the to-do daemon started again answers the
        // watch with no looks before it has read their folder, a daemon
        // gone leaves the looks of the watch before, and a file replaced
        // is gone for an instant. The daemon says its source by its word
        // alone. A whole read listing none has ended every look.
        now.givenLeaves({});
        Sessions.wanting = [];
        const two = { "a.json": lookAt("a", "Read A"), "b.json": lookAt("b", "Read B") };
        const lone = { "b.json": two["b.json"] };
        now.lookTexts = two;
        clear(looksRow()).run();
        const [stream, clockWas] = [now.lookStream, now.keysClock];
        const [toldBefore, sourcesBefore] = [stream.answeredThisWatch, stream.sources];
        let at = 1000;
        now.keysClock = () => at;
        // The looks are told as `texts` and the let-go asked, twice, so
        // many seconds apart; then both looks stand again.
        const unlistedFor = (texts, seconds) => {
            now.lookTexts = texts;
            now.heldLetGo();
            at += seconds * 1000;
            now.heldLetGo();
            now.lookTexts = two;
            return now.toLookAtCount;
        };
        stream.answeredThisWatch = true;
        stream.sources = { looks: "absent" };
        const ends = [now.looksWhole, unlistedFor({}, 60), unlistedFor(lone, 60)];
        stream.sources = { looks: "answering" };
        ends.push(now.looksWhole, unlistedFor(lone, 29.999));
        now.heldLetGo();
        ends.push(unlistedFor(lone, 30));
        stream.answeredThisWatch = false;
        ends.push(now.looksWhole, unlistedFor({}, 60));
        stream.answeredThisWatch = true;
        ends.push(unlistedFor({}, 60));
        expect("a look taken out is back when pointed at again once it stood unlisted half "
            + "a minute of whole reads, the other out still, and both once a whole read "
            + "lists none; none is back for a daemon that hasn't read its looks, whatever "
            + "it lists, one gone since, or a shorter while",
            JSON.stringify(ends) === "[false,0,0,true,0,1,false,1,2]", JSON.stringify(ends));
        // The looks listed are the daemon's files that wait, those only
        // to read among them, and one whose answer the node took, which
        // waits in its file until its session writes it resolved: neither
        // ends for being out of To Look At.
        const toRead = JSON.stringify(Object.assign(JSON.parse(lookAt("r", "Read R")),
            { asks: false }));
        now.lookTexts = { "a.json": two["a.json"], "r.json": toRead };
        now.lookAnswers = { a: { label: "Keep It", at: 1, taken: true } };
        const bare = name => name.split(" ~")[0];
        const listedOf = [now.toLookAtCount, (now.heldListed()["look:"] ?? []).map(bare).sort(),
            (now.heldListed()["look:"] ?? []).every(name => name.includes(" ~"))];
        now.lookAnswers = {};
        expect("a look only to read, and one answered whose file still waits, are listed "
            + "for the let-go, each by its id and a stamp of what it says",
            JSON.stringify(listedOf) === "[0,[\"look:a\",\"look:r\"],true]",
            JSON.stringify(listedOf));
        // A look ends the same with one of Lately's rows out too, whose
        // let-go reads what the notices hold after it.
        now.heldAbsent = {};
        now.givenLeaves({});
        now.lookTexts = two;
        clear(looksRow()).run();
        now.givenLeaves(Object.assign({}, now.givenGone,
            { "on:waitingOnYou:lately:desktop": JSON.stringify(["notice:gone"]) }));
        const beside = [unlistedFor(lone, 30), "on:waitingOnYou:lately:desktop" in now.givenGone];
        expect("a look taken out ends with one of Lately's rows out as well, that row out "
            + "still",
            JSON.stringify(beside) === "[1,true]", JSON.stringify(beside));
        // The to-dos are listed only where the node's watch was answered
        // whole and serves one: the node says no word of having read.
        WaitingOnYou.asked = [toDo("Sign In")];
        const itemsListed = () => now.heldListed()["item:"]?.map(bare) ?? null;
        const listedTo = [itemsListed()];
        WaitingOnYou.heardNow = true;
        listedTo.push(itemsListed());
        listedTo.push(now.heldListed()["item:"].every(name => name.includes(" ~")));
        WaitingOnYou.asked = [];
        listedTo.push(itemsListed());
        expect("the to-dos are listed for the let-go only on a whole read of theirs that "
            + "serves one, each by who it is and a stamp of what it says",
            JSON.stringify(listedTo) === "[null,[\"item:Sign In\"],true,null]",
            JSON.stringify(listedTo));
        WaitingOnYou.heardNow = false;
        WaitingOnYou.asked = [];
        stream.answeredThisWatch = toldBefore;
        stream.sources = sourcesBefore;
        now.keysClock = clockWas;
        now.heldAbsent = {};
        now.givenLeaves({});
        now.lookTexts = {};
        WaitingOnYou.now = [];
        Sessions.wanting = [];
    }

    // A thing he took out with its row is back once it says something
    // else: a row he takes out stays gone until the thing itself changes
    // in a way that matters (Joel, 2026-12-06), and a look pointed at
    // again with other words keeps its id and its time, as a to-do said
    // anew keeps its own, so held to the id alone it stayed out whatever
    // it then said. Saying what it did again, it's out again: that is
    // what he cleared. A record kept before names said what their things
    // say keeps each out whatever it says, and takes what it says at the
    // first whole read of its source, a change after that being one. At
    // each step For You's counts and the tray's say one number.
    function changedThingsShowAgain(toDo, lookAt) {
        const top = key => laid().find(row => row.key === key) ?? null;
        const clear = row => row.operands().find(act => act.act === "ending");
        const toLook = "on:waitingOnYou:kind:look";
        const says = () => [now.toDoCount, now.toLookAtCount, ForYouHolds.count];
        const texts = { "a.json": lookAt("a", "Read A"), "b.json": lookAt("b", "Read B") };
        const reworded = title => Object.assign({}, texts, { "a.json": lookAt("a", title) });
        now.givenLeaves({});
        now.lookTexts = texts;
        const looked = [says()];
        clear(top(toLook)).run();
        looked.push(says());
        now.lookTexts = reworded("Read A Again");
        looked.push(says().concat([top(toLook)?.verbs().length ?? 0]));
        now.lookTexts = texts;
        looked.push(says());
        expect("a look taken out is back alone once it says something else under its id, "
            + "and out again saying what it did",
            JSON.stringify(looked) === "[[0,2,2],[0,0,0],[0,1,1,1],[0,0,0]]",
            JSON.stringify(looked));
        // A to-do a session left, which Agents' row kept as he took it
        // out while its d took out what it held: one kept before names
        // were stamped, which the daemon found ready though its owner
        // wrote that it isn't: For You weighs a
        // copy saying ready, its source lists the owner's record, and
        // the two name it alike, so it stays out at the first whole read
        // and is back only once it says something else.
        const agents = "on:waitingOnYou:kind:agent";
        const asking = { address: "STAMPA", title: "Session A", presence: { session: "s-stamp",
            addresses: [], wants: { kind: "question", since: "2026-12-06T07:00:00Z",
                said: "Which?" } } };
        const sessionsWere = WaitingOnYou.sessionOf;
        const [askedWas, heardWas] = [WaitingOnYou.asked, WaitingOnYou.heardNow];
        now.lookTexts = {};
        WaitingOnYou.sessionOf = { "Sign In": asking };
        Sessions.wanting = [];
        now.givenLeaves({ [agents]: JSON.stringify(["item:Sign In"]) });
        WaitingOnYou.now = [Object.assign(toDo("Sign In"), { ready: true })];
        WaitingOnYou.asked = [Object.assign(toDo("Sign In"), { ready: false })];
        const found = [says()];
        WaitingOnYou.heardNow = true;
        now.heldLetGo();
        const itemNames = JSON.parse(now.givenGone[agents] ?? "[]");
        found.push(says().concat([itemNames.length, itemNames.every(
            name => name.includes(" ~"))]));
        WaitingOnYou.now = [Object.assign(toDo("Sign In"), { ready: true,
            why: "Before Friday." })];
        found.push(says());
        expect("a to-do kept out before names said what it says, found ready where its "
            + "owner wrote it isn't, stays out at the first whole read of the to-dos and "
            + "is back once it says something else",
            JSON.stringify(found) === "[[0,0,0],[0,0,0,1,true],[1,0,1]]", JSON.stringify(found));
        WaitingOnYou.asked = askedWas;
        WaitingOnYou.heardNow = heardWas;
        now.heldAbsent = {};
        now.givenLeaves({});
        WaitingOnYou.now = [];
        WaitingOnYou.sessionOf = sessionsWere;
        Sessions.wanting = [];
        // A record kept before names were stamped: each look out whatever
        // it says, until its source is read whole.
        const stream = now.lookStream;
        const [toldBefore, sourcesBefore] = [stream.answeredThisWatch, stream.sources];
        stream.answeredThisWatch = false;
        now.givenLeaves({ [toLook]: JSON.stringify(["look:a", "look:b"]) });
        now.lookTexts = texts;
        const kept = [says()];
        now.lookTexts = reworded("Read A Again");
        now.heldLetGo();
        kept.push(says());
        stream.answeredThisWatch = true;
        stream.sources = { looks: "answering" };
        now.heldLetGo();
        const names = JSON.parse(now.givenGone[toLook] ?? "[]");
        kept.push(says().concat([names.length, names.every(name => name.includes(" ~"))]));
        now.lookTexts = reworded("Read A Thrice");
        kept.push(says());
        expect("a look kept out before names said what it says stays out whatever it "
            + "says, takes what it says at the first whole read of the looks, and is "
            + "back once it says something else after",
            JSON.stringify(kept) === "[[0,0,0],[0,0,0],[0,0,0,2,true],[0,1,1]]",
            JSON.stringify(kept));
        stream.answeredThisWatch = toldBefore;
        stream.sources = sourcesBefore;
        now.heldAbsent = {};
        now.givenLeaves({});
        now.lookTexts = {};
    }

    // A session whose node says it stands not presenting, with others
    // waiting on it or its quest the one being driven, is a thing to do in
    // For You, seen without looking: on 16 December 2026 a lead session
    // stood 32 minutes at a question only its own terminal showed, its
    // whole web waiting, and nothing on Joel's laptop said so (KP0L6A's
    // ruling that day). It stands under its cell in Agents, says what he's
    // to do and how many sessions it blocks, counts in the tray, and home's
    // row and its letter say whose it is and how many it holds up. Go To
    // goes to its session, whose own terminal shows what it waits at. It
    // leaves the moment its record says `stuck` no more; one he put off
    // stays out while it has stood since the same moment, and is back once
    // it stands anew. One nothing hangs on, or stuck another way, isn't
    // listed.
    function standingSessionShows(forYou) {
        const since = Date.now() - 20 * 60000;
        const stuck = more => Object.assign({ by: "node", why: "not-presenting",
            of: "the hold 7a0c68f0 has run a program 45 s with nothing presenting",
            since: since, weight: { started: 2, orchestrates: 0,
                first: ["HW2L3M", "NMKI2S"] } }, more);
        const lead = said => Object.assign({ address: "VEASWG", title: "The Lead",
            machine: "lantern", presence: { session: "s-lead", addresses: ["VEASWG"] } },
            said === null ? {} : { stuck: said });
        const waiter = { address: "HW2L3M", title: "The First Waiting",
            presence: { session: "s-waits", addresses: ["HW2L3M"] } };
        const key = "on:waiting:stands:VEASWG";
        const row = () => forYou().find(one => one.key === key) ?? null;
        // How many For You holds, how many of them need him now, what the
        // tray says and whether it's lit, and what home's Now row says.
        const says = () => [ForYouHolds.count, now.forYouBands.now.length, inTray.value,
            inTray.active, now.homeSays()];
        const stoodBefore = [WaitingOnYou.now, Sessions.wanting, now.lookTexts, now.givenGone,
            Sessions.running, Sessions.parked];
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        Sessions.parked = [];
        now.lookTexts = {};
        now.givenLeaves({});
        agents.rows.VEASWG = { key: "agent:VEASWG", name: "The Lead", side: "",
            doing: "not presenting" };
        Sessions.running = [lead(null), waiter];
        const calm = says();
        Sessions.running = [lead(stuck({})), waiter];
        const stands = says();
        const shown = forYou().map(one => [one.key, one.heading === true ? one.name : ""]);
        root.same("a session standing not presenting that others wait on is a thing to do "
            + "in For You, under its cell in Agents",
            shown, [["on:waitingOnYou:kind:agent", ""],
                ["on:heading:cell:VEASWG", "The Lead \u00b7 not presenting"], [key, ""]]);
        root.same("it counts among what needs him now, lights the tray, and home's row says "
            + "whose it is",
            [calm, stands], [[0, 0, "0", false, ""],
                [1, 1, "1", true, "The Lead isn't answering"]]);
        const made = row();
        root.same("its row says what he's to do, how many sessions it blocks and how long "
            + "it has waited, as a thing to do a session left him",
            [made.name, made.side, made.note, made.forYou, made.hue],
            ["Find Out Why It Isn't Answering", "blocks 2 sessions", "waiting 20 min",
                { kind: "do", source: "sessions", says: String(since) }, "strong"]);
        Sessions.running = [lead(stuck({})), waiter];
        root.same("and is the same row while it says the same, the sessions listed anew",
            [row() === made], [true]);
        // Inside: Go To, the door to its cell where the launcher holds the
        // doors into Agents, and Save It for Later; nothing that says words to a
        // session that isn't answering.
        const sourcesWere = theLauncher.sources;
        theLauncher.sources = sourcesWere.concat([{ settings: { name: "doors" },
            withCell: (acts, address, name) =>
                acts.concat([{ name: `Its Cell ${address} ${name}` }]) }]);
        const acts = made.verbs().map(act => [act.name, act.side ?? ""]);
        theLauncher.sources = sourcesWere;
        root.same("inside are Go To, its cell's page, Save It for Later and Clear It, and no "
            + "words to say to it",
            acts, [["Go To", "The Lead"], ["Its Cell VEASWG The Lead", ""],
                ["Save It for Later", "until it stops answering again"], ["Clear It", ""]]);
        Sessions.wentTo = null;
        made.verbs()[0].run();
        root.same("Go To goes to its session", [Sessions.wentTo?.address ?? null], ["VEASWG"]);
        Sessions.wentTo = null;
        const plate = made.drawer();
        root.same("its drawer says whose it is, who waits on it by name, where it runs and "
            + "its node's own line, then what to press",
            [plate.eyebrow, plate.title, plate.facts.slice(2).map(fact => fact.value),
                plate.body.split("\n").length],
            ["from The Lead \u00b7 to-do", "Find Out Why It Isn't Answering",
                ["The First Waiting, NMKI2S", "lantern", "VEASWG",
                    "the hold 7a0c68f0 has run a program 45 s with nothing presenting"], 4]);
        // Its letter says whose it is in its path, what he's to do, and
        // how many sessions it holds up; Return on what it is goes there.
        const lies = now.letters.things().find(thing => thing.is === `stands:VEASWG:${since}`);
        const letter = lies ? now.letters.saysOf(lies) : null;
        root.same("it lies as a letter, his to do, that names its session, says what he's "
            + "to do and how many sessions it holds up",
            [lies?.from, lies?.does, letter?.triggered, letter?.is, letter?.holds,
                letter?.led.split("\n").length],
            ["todo", true, "The Lead", "Find Out Why It Isn't Answering", "2 sessions", 3]);
        // d on it clears it, by its name; it stays out while it has
        // stood since the same moment, u puts it back, and one standing
        // anew is back.
        const putOff = () => row().verbs().find(act => act.act === "ending");
        const off = putOff();
        off.run();
        const out = [row() === null].concat(says());
        off.undo();
        const undone = [row() === null].concat(says().slice(0, 1));
        putOff().run();
        Sessions.running = [lead(stuck({ since: since + 60000 })), waiter];
        const anew = [row() === null].concat(says().slice(0, 1));
        root.same("cleared it stays out and counts for nothing, u puts it back, and one "
            + "that stands anew is back",
            [out, undone, anew], [[true, 0, 0, "0", false, ""], [false, 1], [false, 1]]);
        // It leaves the moment its record says it's stuck no more, and the
        // row he held then says its session is gone where it is.
        Sessions.running = [lead(null), waiter];
        const left = [row() === null].concat(says());
        Sessions.running = [waiter];
        const toldBefore = theLauncher.heard.length;
        made.verbs()[0].run();
        root.same("it leaves once its session presents, and Go To on a row whose session "
            + "is listed no more says it's gone",
            [left, Sessions.wentTo, theLauncher.heard.length - toldBefore],
            [[true, 0, 0, "0", false, ""], null, 1]);
        // One whose quest is the one being driven is listed with nobody
        // waiting, saying since when and no count; one nothing hangs on, one stuck another
        // way and one parked that weighs nothing aren't. The one he cleared
        // is let back first, these having stood since the same moment.
        now.clearedLeaves({});
        const driven = stuck({ weight: { started: 0, orchestrates: 0, quest: "driving" } });
        // Twenty minutes back are said as the day where they reach past
        // midnight (ForYou.js's reason: how long ago within the day, before
        // it the day), as a run in a day's first twenty minutes meets (red
        // so on 17 December 2026). The day is read on each side of the
        // row's making, since midnight may turn between.
        const dayOf = at => Qt.formatDate(new Date(at), "yyyy-MM-dd");
        const agoOn = day => (day === dayOf(since) ? "20 min ago" : "yesterday");
        const agoBefore = agoOn(dayOf(Date.now()));
        Sessions.running = [lead(driven)];
        const alone = row();
        const agoMeant = alone?.side === agoBefore ? agoBefore : agoOn(dayOf(Date.now()));
        const aloneLies = now.letters.things()
            .find(thing => thing.is === `stands:VEASWG:${since}`);
        const aloneSays = [alone?.side, alone?.note, ForYouHolds.count, ForYouHolds.asks,
            aloneLies ? now.letters.saysOf(aloneLies).holds : null];
        Sessions.running = [];
        Sessions.parked = [lead(stuck({ weight: { started: 1, orchestrates: 1 } }))];
        const parked = [row()?.side, ForYouHolds.count];
        Sessions.parked = [];
        Sessions.running = [lead(stuck({ weight: { started: 0, orchestrates: 0 } })),
            Object.assign({}, waiter, { stuck: stuck({ why: "gone" }) })];
        const unweighed = [row() === null, ForYouHolds.count];
        root.same("one whose quest is driven is listed with nobody waiting, one parked as "
            + "one running, and one nothing hangs on or stuck another way isn't",
            [aloneSays, parked, unweighed],
            [[agoMeant, "", 1, 0, ""], ["blocks 2 sessions", 1], [true, 0]]);
        delete agents.rows.VEASWG;
        WaitingOnYou.now = stoodBefore[0];
        Sessions.wanting = stoodBefore[1];
        now.lookTexts = stoodBefore[2];
        now.givenLeaves(stoodBefore[3]);
        Sessions.running = stoodBefore[4];
        Sessions.parked = stoodBefore[5];
    }

    // dd on what a session asks him clears it (DM2UB0's terms,
    // 2026-12-18): he answers nothing, it leaves Needs You and every
    // count for History, which says he cleared it and when, and its
    // session is told once, as the machine's own line, only once the
    // launcher has closed, so a u before then tells nothing. Where its
    // session is parked the foot says it is told once it's back, and no
    // line is sent it meanwhile. One whose session asks something new
    // since is back, its side saying so. One he saved for later is
    // cleared from there the same. Until this, dd on an ask saved it for
    // later, and one taken out with Agents' row was back once he had
    // been to its session, or twelve hours on.
    function clearedAskStaysOut() {
        const words = Words.field.operators ?? {};
        const asking = { address: "WANTM", title: "Session WANTM", presence: {
            session: "s-WANTM", addresses: [], wants: { kind: "question",
                since: "2026-11-17T07:00:00Z", said: "Which branch?" } } };
        const key = "on:waiting:want:WANTM";
        const wasOpen = theLauncher.open;
        const acts = row => typeof row.operands === "function" ? row.operands() : row.verbs();
        const ending = row => acts(row).find(one => one.act === "ending") ?? null;
        // In Needs You an ask stands in Agents; Later and History list it themselves.
        const inNeeds = () => laid().reduce((all, row) => all.concat([row],
            row.key === "on:waitingOnYou:kind:agent" ? row.verbs() : []), [])
            .find(row => row.key === key) ?? null;
        const inLater = () => later().find(row => row.key === key) ?? null;
        const inHistory = () => now.historyRows().find(row => row.key === key) ?? null;
        const stands = () => [inNeeds() !== null, inLater() !== null, inHistory() !== null,
            now.toDoCount, inTray.value];
        const told = "The person cleared this without answering: it is no yes and no no. Go "
            + "on by a road that does not need it. The same thing asked again in other words "
            + "is not new: ask anew only if what you ask changes.";
        theLauncher.open = true;
        Sessions.saves = true;
        Sessions.savedClock = () => Date.now();
        Sessions.steeredUnasked = [];
        Sessions.clearsAsked = [];
        Sessions.clearsUndone = [];
        Sessions.running = [asking];
        Sessions.wanting = [asking];
        Sessions.knowns = { WANTM: "WANTM question@1" };
        const before = stands();
        const clear = ending(inNeeds());
        clear.run();
        const kept = inHistory();
        same("dd on an ask clears it: it leaves Needs You and its count for History, muted, "
            + "cleared by him, the foot saying its session is told as this closes",
            [before, stands(), clear.name, clear.cleared, kept?.hue,
                /^cleared by you \d\d:\d\d$/.test(String(kept?.side)),
                Clears.doneSaid([clear], 0, words), Sessions.clearsAsked],
            [[true, false, false, 1, "1"], [false, false, true, 0, "0"], "Clear It", true,
                "muted", true, "cleared \u00b7 its session is told as this closes \u00b7 u "
                    + "brings it back", ["WANTM WANTM question@1"]]);
        // In History it is kept: dd there cleared it again, its session told twice.
        const again = one => one.cleared === true || one.command === "snooze";
        same("its entry in History gives dd nothing to end and ss nothing to save, in what "
            + "they take or inside it, and dd there says History keeps it",
            [ending(kept), Later.saveOf(kept, acts(kept)), acts(kept).filter(again).length,
                kept.verbs().filter(again).length,
                Clears.said([now.waiting, { key: "on:waiting:history" }], [kept], () => false,
                    words)],
            [null, null, 0, 0, "History keeps this \u00b7 \u21b5 open"]);
        // Open still, nothing is told; u takes the clearing back, and the
        // launcher closing then has nothing to tell.
        now.clearsTells();
        const toldOpen = Sessions.steeredUnasked.length;
        clear.undo();
        const undone = stands();
        theLauncher.open = false;
        same("the launcher open its session is told nothing, and u brings it back untold "
            + "though the launcher then closes",
            [toldOpen, undone, Sessions.clearsUndone, Sessions.steeredUnasked.length],
            [0, before, ["WANTM WANTM question@1"], 0]);
        theLauncher.open = true;
        ending(inNeeds()).run();
        theLauncher.open = false;
        theLauncher.open = true;
        theLauncher.open = false;
        same("cleared and the launcher closed, its session is told once, as the machine's own "
            + "line and no word of his", Sessions.steeredUnasked,
            [{ address: "WANTM", fields: { text: told, from: "machine" } }]);
        // Its session asks something new: it is back in Needs You, saying so.
        Sessions.cleared = [];
        Sessions.wanting = [asking];
        Sessions.returned = { WANTM: "cleared" };
        same("one whose session asks something new is back in Needs You, its side saying it "
            + "changed since he cleared it", [stands(), inNeeds()?.side],
            [before, "changed since you cleared it: Session WANTM"]);
        Sessions.returned = {};
        // Parked, its session is told once it is back, and nothing is sent it meanwhile.
        Sessions.steeredUnasked = [];
        Sessions.running = [];
        Sessions.parked = [asking];
        theLauncher.open = true;
        const parked = ending(inNeeds());
        parked.run();
        theLauncher.open = false;
        const restingTold = Sessions.steeredUnasked.length;
        // Awake again, it is among those Now reads as owed and awake, and that
        // reading moving is what tells it (onClearsOwedChanged), with no close of the
        // launcher: the telling it queues is run here by hand, a queued call running
        // only once every case has.
        let moved = 0;
        const counts = () => {
            moved += 1;
        };
        now.clearsOwedChanged.connect(counts);
        const owedResting = now.clearsOwed;
        Sessions.parked = [];
        Sessions.running = [asking];
        now.clearsOwedChanged.disconnect(counts);
        const owedAwake = now.clearsOwed;
        now.clearsTells();
        same("one whose session is parked says it is told once it's back, sends it nothing "
            + "while it rests, and is read as owed and awake once it is, which tells it",
            [parked.tells, restingTold, owedResting, owedAwake, moved,
                Sessions.steeredUnasked.map(one => one.address)],
            ["cleared \u00b7 its session is told once it's back \u00b7 u brings it back", 0,
                "", "WANTM", 1, ["WANTM"]]);
        // One he saved for later is cleared from Later as from Needs You.
        Sessions.cleared = [];
        Sessions.wanting = [asking];
        theLauncher.open = true;
        Later.saveOf(inNeeds(), acts(inNeeds())).run();
        const saved = stands();
        const fromLater = ending(inLater());
        fromLater.run();
        const clearedThere = stands();
        fromLater.undo();
        same("dd on one he saved for later clears it from there, and u puts it back in Later",
            [saved, fromLater?.name, clearedThere, stands()],
            [[false, true, false, 0, "0"], "Clear It", [false, false, true, 0, "0"], saved]);
        // A question its session's ask tool holds in a panel is said as any question
        // is, and holds its run open: the machine's line of a clearing would wait
        // behind it unread. So one asked in the run its session is on is cleared by
        // no dd, and one that stood before that run, a reply's, is.
        Sessions.saved = [];
        const running = began => Object.assign({}, asking, { presence: Object.assign({},
            asking.presence, { busy: true, since: began }) });
        const trail = [now.waiting, { key: "on:waitingOnYou:menu:needs" }];
        const refused = row => [row?.unended, ending(row),
            Clears.said(trail, [row], () => false, words)];
        Sessions.running = [running("2026-11-17T06:59:00Z")];
        Sessions.wanting = Sessions.running;
        const panel = refused(inNeeds());
        Sessions.ridesFor = { WANTM: 20 };
        const riding = refused(inNeeds());
        Sessions.ridesFor = {};
        Later.saveOf(inNeeds(), acts(inNeeds())).run();
        const keptLater = refused(inLater());
        Sessions.saved = [];
        Sessions.running = [running("2026-11-17T07:01:00Z")];
        Sessions.wanting = Sessions.running;
        const reply = [inNeeds()?.unended, ending(inNeeds())?.name];
        same("a question a panel holds in its session's window, asked in the run it is on, "
            + "is cleared by no dd: its row says only its window answers it, names no Return "
            + "while it rides its machine's redial, and in Later says it is kept already and "
            + "that ss brings it back; one that stood before that run is cleared",
            [panel, riding, keptLater, reply],
            [["guard", null, "only its window answers this \u00b7 \u21b5 go to \u00b7 ss saves "
                + "it for later"],
                ["guard", null, "only its window answers this \u00b7 ss saves it for later"],
                ["saved", null, "it's already kept for later \u00b7 ss brings it back"],
                [undefined, "Clear It"]]);
        Sessions.saves = false;
        Sessions.savedClock = () => 0;
        Sessions.saved = [];
        Sessions.cleared = [];
        Sessions.clearsAsked = [];
        Sessions.clearsUndone = [];
        Sessions.putOffAsked = [];
        Sessions.knowns = {};
        Sessions.steeredUnasked = [];
        Sessions.running = [];
        Sessions.wanting = [];
        theLauncher.open = wasOpen;
        laid();
    }

    // The margin's in-tray is always in his eye, so it lights only for
    // what needs him now and says how many do (Joel, 2026-12-06: what
    // stands at the top demands him, so it has to be something that
    // does): a look and a landing to try that only wait light nothing,
    // though For You's row and home's Now row still count them, nor does
    // a look whose deadline comes within the day, his to read today with
    // nobody stuck (VV0WMB, 2026-12-15), and it lights as a to-do comes,
    // and for the sessions to reopen before Agents has made its row.
    // An answer of his that was let go with no ask left to bear it is a row to
    // read under To Read, made of the agents daemon's record alone (kind
    // `answer-ungiven`, stood in here as ruled on 2026-12-17): whose it was, what
    // was asked, what he answered, or when where his answer is held no more, and
    // why it reached nobody. It asks nothing of him: the tray, every count, home's
    // row and the letter pile stand as they did, and his to-do beside it still
    // leads. His own dd clears it, at his side alone, the daemon asked nothing:
    // the row goes at once and stands in History with what he answered, u brings
    // it back, and a walk from outside is refused in words. Return goes to its
    // session and clears nothing; Go To is offered only while its session still
    // has a window or is parked, and with neither Return says its session ended.
    // The shell counts each it showed and each he cleared, and none of what it
    // says outside the row and its drawer holds a word of his answer. One
    // the daemon marks as sent may have arrived: its row, its drawer's eyebrow and
    // the heading over its why say that, and nowhere that it reached nobody.
    function answerThatReachedNobodyIsRead(toDo) {
        // A moment of another year, which reads the same whenever this runs.
        const at = Date.parse("2025-11-13T19:12:00.000Z");
        const clock = when => now.forYouSaid(Date.now()).clock(when);
        const said = Words.of("on:waiting:ungiven").said;
        const ask = (address, title) => ({ key: `want:agents:${address}`, kind: "want",
            address: address, title: title, asked: "Which way?", said: "Which way?",
            whole: "Which way?\n\nNorth is shorter.", wants: "question",
            since: "2025-11-13T19:00:00.000Z", unheard: true });
        const record = (address, title, fields) => Object.assign({ kind: "answer-ungiven",
            key: `answer-ungiven:agents:${address}:question@2025-11-13T19:00:00.000Z:${at}`,
            address: address, ask: ask(address, title), answeredAt: at,
            answerRefused: "its session ended before it asked again",
            letGoAt: at + 60000 }, fields);
        // His own words, which only the row and its drawer may say: the check reads
        // the shell's whole log for them after.
        const own = "zephyr quill take the northern road past the mill and then the second left";
        const chosen = record("GONEB", "Session Ended", { answerLabel: "North" });
        const worded = record("GONEC", "", { answerWords: own });
        const unheld = record("GONED", "Session Moved", {});
        const keyOf = one => `on:ungiven:${one.key}`;
        const toRead = () => laid().find(row => row.key === "on:waitingOnYou:kind:read")
            ?.verbs() ?? [];
        const rowOf = one => toRead().find(row => row.key === keyOf(one)) ?? null;
        // The tray's number, whether it's lit and wants the margin, how many For You
        // holds, how many need him and wait on his answer, its row's side, home's
        // row, what needs him now and the letters of the pile.
        const stands = () => [inTray.value, inTray.active, inTray.wants, ForYouHolds.count,
            ForYouHolds.needs, ForYouHolds.asks, now.waiting.side, now.homeSays(),
            now.forYouBands.all.map(item => item.is),
            now.letters.things().map(thing => thing.is)];
        WaitingOnYou.now = [toDo("Sign In")];
        Sessions.wanting = [];
        Sessions.running = [];
        Sessions.parked = [];
        const before = stands();
        const shownBefore = now.ungivenCount.now.shown;
        agents.answersUngiven = [chosen, worded, unheld];
        const row = rowOf(chosen);
        // It wears the mark of what is only to read, muted: never an ask's, which
        // on a row says it wants him (Y2YBTS's ruling, 2026-12-17).
        expect("an answer that reached nobody is a row under To Read: whose, what was asked,"
            + " what he answered and that it reached nobody, in the mark of what is to read",
            row !== null && row.name === "Session Ended" && row.note === "Which way?"
                && row.side === "you answered North \u00b7 it reached nobody"
                && row.forYou.kind === "read" && row.hue === "muted" && toRead().length === 3
                && row.glyph === Words.glyph("for-you:kind:read")
                && row.glyph !== Words.glyph("for-you:menu:needs"),
            JSON.stringify([row?.name, row?.note, row?.side, row?.forYou, toRead().length,
                row?.glyph, Words.glyph("for-you:kind:read")]));
        same("dd on an answer that reached nobody finds its Clear It", rowEnds(row), true);
        expect("it rings nothing and counts nowhere: the tray, the counts, home's row, what"
            + " needs him and the letters stand as they did, his to-do leading still",
            JSON.stringify(stands()) === JSON.stringify(before) && before[8].length === 1,
            JSON.stringify([before, stands()]));
        const facts = one => (rowOf(one)?.drawer().facts ?? [])
            .map(fact => [fact.label, fact.value]);
        const drawer = row.drawer();
        expect("its drawer says whose it was, the ask whole, his answer, when, why and when"
            + " it was let go",
            drawer.eyebrow === "from Session Ended \u00b7 an answer that reached nobody"
                && drawer.title === "Which way?"
                && drawer.body === "Which way?\n\nNorth is shorter."
                && JSON.stringify(facts(chosen)) === JSON.stringify([["Your Answer", "North"],
                    ["Answered", clock(at)],
                    ["Why It Reached Nobody", "its session ended before it asked again"],
                    ["Let Go", clock(at + 60000)]]),
            JSON.stringify([drawer.eyebrow, drawer.title, drawer.body, facts(chosen)]));
        const wordedRow = rowOf(worded);
        expect("one whose ask has no title is named by its address, his own words cut short"
            + " at its side and whole in its drawer",
            wordedRow?.name === "GONEC"
                && wordedRow.side === "you answered zephyr quill take the northern road past"
                    + " the mill and then\u2026 \u00b7 it reached nobody"
                && JSON.stringify(facts(worded)[0]) === JSON.stringify(["Your Answer", own]),
            JSON.stringify([wordedRow?.name, wordedRow?.side, facts(worded)[0]]));
        expect("one whose answer the daemon holds no more says when he gave it, and why",
            rowOf(unheld)?.side === `you answered ${clock(at)} \u00b7 it reached nobody`
                && JSON.stringify(facts(unheld).slice(0, 3)) === JSON.stringify([
                    ["Your Answer", `given ${clock(at)} \u00b7 its words are held no more`],
                    ["Answered", clock(at)],
                    ["Why It Reached Nobody", "its session ended before it asked again"]]),
            JSON.stringify([rowOf(unheld)?.side, facts(unheld)]));
        expect("asked again as its record reads the same, its row is the one kept",
            rowOf(chosen) === row, rowOf(chosen)?.key);
        const actsOf = one => rowOf(one).verbs().map(act => act.key);
        const clears = one => `verb:on:look:clear:${keyOf(one)}`;
        const clearOf = one => rowOf(one).verbs().find(act => act.key === clears(one));
        expect("with its session gone it offers Clear It alone, an ending that refuses a walk,"
            + " and its Return says it goes to its session",
            JSON.stringify(actsOf(chosen)) === JSON.stringify([clears(chosen)])
                && clearOf(chosen).name === "Clear It" && clearOf(chosen).act === "ending"
                && clearOf(chosen).refusesWalks === true && row.verbSaid === "go to it"
                && row.refusesWalks === undefined,
            JSON.stringify([actsOf(chosen), clearOf(chosen)?.name, row.verbSaid]));
        // Its session gone, Return has nowhere to go: the foot says so, and which
        // key clears it, and the row stays.
        theLauncher.said = [];
        rowOf(chosen).run();
        expect("Return on one whose session has ended says so and that dd clears it, and"
            + " clears nothing",
            JSON.stringify([theLauncher.said, theLauncher.saidLoose, rowOf(chosen) !== null])
                === JSON.stringify([[["its session has ended \u00b7 dd clears this", ""]], true,
                    true]),
            JSON.stringify([theLauncher.said, theLauncher.saidLoose]));
        // Its session still here with a window, Return and Go To open it; parked,
        // they wake it; here with no window and not parked, there is nothing to open.
        const windowed = { address: "GONEB", title: "Session Ended", window: { id: 7 },
            presence: { session: "s-b", addresses: ["GONEB"] } };
        Sessions.running = [windowed];
        const goes = `verb:on:waiting:go:${keyOf(chosen)}`;
        const going = rowOf(chosen).verbs()[0];
        going?.run();
        const wentBy = [Sessions.wentTo === windowed];
        Sessions.wentTo = null;
        rowOf(chosen).run();
        wentBy.push(Sessions.wentTo === windowed, rowOf(chosen) !== null);
        expect("while its session runs with a window, Go To stands before Clear It, and it"
            + " and Return both go there, clearing nothing",
            JSON.stringify(actsOf(chosen)) === JSON.stringify([goes, clears(chosen)])
                && going.side === "Session Ended"
                && JSON.stringify(wentBy) === "[true,true,true]",
            JSON.stringify([actsOf(chosen), going?.side, wentBy]));
        Sessions.running = [Object.assign({}, windowed, { window: null })];
        const windowless = actsOf(chosen);
        Sessions.running = [];
        Sessions.parked = [Object.assign({}, windowed, { window: null })];
        rowOf(chosen).verbs()[0]?.run();
        expect("one with no window offers none, and one parked is woken to go to",
            JSON.stringify(windowless) === JSON.stringify([clears(chosen)])
                && JSON.stringify(actsOf(chosen)) === JSON.stringify([goes, clears(chosen)])
                && Sessions.woke === Sessions.parked[0],
            JSON.stringify([windowless, actsOf(chosen), Sessions.woke?.address]));
        Sessions.parked = [];
        Sessions.wentTo = null;
        Sessions.woke = null;
        // A walk from outside clears nothing and is told why in words a session reads.
        const foot = [theLauncher.said, theLauncher.saidLoose];
        theLauncher.walking = true;
        theLauncher.walkTold = [];
        clearOf(worded).run();
        const walked = theLauncher.walkTold;
        theLauncher.walking = false;
        theLauncher.walkTold = null;
        expect("a walk's dd on it clears nothing and is told why, with no word of his answer",
            JSON.stringify(walked) === JSON.stringify([said.outside])
                && said.outside.startsWith("the launcher cleared nothing: an answer that"
                    + " reached nobody is the person's to clear, by dd on its row")
                && rowOf(worded) !== null && now.ungivenCount.now.cleared === 0,
            JSON.stringify([walked, now.ungivenCount.now.cleared]));
        // His dd clears it at his side alone: its row goes at once and stands in
        // History, saying he cleared it and still what he answered, the daemon
        // serving its record all the while, and u takes it back whole.
        theLauncher.said = [];
        const clear = clearOf(worded);
        clear.run();
        const historied = () => now.historyRows().find(one => one.key === keyOf(worded)) ?? null;
        const kept = historied();
        const cleared = [theLauncher.said.length, rowOf(worded) === null, toRead().length,
            rowOf(chosen) !== null && rowOf(unheld) !== null, agents.answersUngiven.length,
            kept?.hue, /^cleared by you \d\d:\d\d$/.test(String(kept?.side)),
            kept?.drawer().facts[0].value === own, now.ungivenCount.now.cleared];
        expect("his dd clears it at his side: its row goes at once, the others stay, the foot"
            + " says nothing of its own, and History keeps it as cleared by him with what he"
            + " answered",
            JSON.stringify(cleared) === JSON.stringify([0, true, 2, true, 3, "muted", true, true,
                1]),
            JSON.stringify([cleared, kept?.side]));
        clear.undo();
        const back = [rowOf(worded) !== null, historied() === null, toRead().length,
            now.ungivenCount.now.cleared];
        clear.run();
        expect("u brings it back where it stood, out of History, and it is cleared again as"
            + " before",
            JSON.stringify([back, rowOf(worded) === null, now.ungivenCount.now.cleared])
                === "[[true,true,3,0],true,1]",
            JSON.stringify([back, rowOf(worded) === null, now.ungivenCount.now.cleared]));
        expect("the shell counts each it showed as a row once and each he cleared",
            now.ungivenCount.now.shown === shownBefore + 3 && now.ungivenCount.now.cleared === 1,
            JSON.stringify([now.ungivenCount.now.shown - shownBefore,
                now.ungivenCount.now.cleared]));
        expect("through all of it nothing rang and nothing was counted",
            JSON.stringify(stands()) === JSON.stringify(before),
            JSON.stringify([before, stands()]));
        // The daemon serving them no more, To Read holds none.
        agents.answersUngiven = [];
        expect("served no more, they are listed no more", toRead().length === 0,
            JSON.stringify(toRead().map(one => one.key)));
        // The daemon's mark, never its why's sentence, says one may have gone: this
        // one's why is the other records' own.
        const sent = record("GONEE", "Session Sent", { answerLabel: "North",
            answerRefusedBy: "sent" });
        agents.answersUngiven = [sent];
        const sentSays = [rowOf(sent)?.side, rowOf(sent)?.drawer().eyebrow, facts(sent)[2]];
        expect("one marked as sent says it may not have arrived, on its row and in its drawer,"
            + " and nowhere that it reached nobody",
            JSON.stringify(sentSays) === JSON.stringify([
                "you answered North \u00b7 it may not have arrived",
                "from Session Sent \u00b7 an answer that may not have arrived",
                ["Why It May Not Have Arrived", "its session ended before it asked again"]])
                && JSON.stringify(stands()) === JSON.stringify(before),
            JSON.stringify(sentSays));
        agents.answersUngiven = [];
        theLauncher.said = foot[0];
        theLauncher.saidLoose = foot[1];
        now.clearedLeaves({});
        WaitingOnYou.now = [];
    }

    function trayLightsForWhatNeedsHim(toDo, lookAt) {
        const given = (kind, name, hours) => ({ row: { key: `agent:${kind}:${name}`, name: name,
            forYou: { kind: kind, source: "sessions" } }, thing: { kind: kind, since: Date.now(),
            due: hours === undefined ? null : Date.now() + hours * 3600000 } });
        // The tray's number, whether it's lit and wants the margin, how
        // many For You holds in all, its row's side and home's Now row's.
        const stands = () => [inTray.value, inTray.active, inTray.wants, ForYouHolds.count,
            now.waiting.side, now.homeSays()];
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        now.lookTexts = { "a.json": lookAt("a", "Read A") };
        agents.forYou = [given("try", "Try the Portal")];
        const waits = stands();
        WaitingOnYou.now = [toDo("Sign In")];
        const needed = stands();
        const askedOf = [ForYouHolds.asks];
        WaitingOnYou.now = [];
        const calmed = stands();
        agents.forYou = [given("try", "Try the Portal"), given("look", "Read D", 10)];
        const lifted = stands();
        agents.forYou = [];
        now.lookTexts = {};
        const reopensWere = Sessions.toReopen;
        Sessions.toReopen = [{ id: "s-boot" }];
        const unmade = [agents.toReopen, inTray.value, inTray.active];
        askedOf.push(ForYouHolds.asks);
        // Agents' row made, they're counted once; and with the last of them
        // back while the launcher is shut, when Agents gives the row it last
        // made, the tray reads the sessions and goes dark.
        agents.toReopen = { key: "agents:to-reopen", name: "Sessions to Reopen",
            forYou: { kind: "do", source: "sessions" }, verbs: () => [] };
        const made = [inTray.value, inTray.active];
        askedOf.push(ForYouHolds.asks);
        Sessions.toReopen = [];
        const stale = [inTray.value, inTray.active];
        askedOf.push(ForYouHolds.asks);
        agents.toReopen = null;
        Sessions.toReopen = reopensWere;
        const none = stands().filter((_each, at) => at !== 4);
        // A look due a little past a day off lights nothing, and nothing
        // still as its lift comes within the minute its bands were made in.
        const liftedWas = now.liftedAt;
        const liftAt = (Math.floor((Date.now() + 1000) / 60000) + 1) * 60000 - 2;
        const soon = given("look", "Read E");
        soon.thing.due = liftAt + 86400000;
        agents.forYou = [soon];
        const dark = [inTray.value, inTray.active];
        now.liftedAt = liftAt + 1;
        const lit = [inTray.value, inTray.active];
        now.liftedAt = liftedWas;
        agents.forYou = [];
        const all = [waits, needed, calmed, lifted, unmade, made, stale, none, dark, lit];
        const waiting = "1 to look at \u00b7 1 to try";
        const withDue = "2 to look at \u00b7 1 to try";
        expect("the tray lights only for what needs him now, and says how many",
            JSON.stringify(all) === JSON.stringify([
                ["0", false, false, 2, waiting, waiting],
                ["1", true, true, 3, `1 to do \u00b7 ${waiting}`, "Sign In"],
                ["0", false, false, 2, waiting, waiting],
                ["0", false, false, 3, withDue, withDue],
                [null, "1", true],
                ["1", true],
                ["0", false],
                ["0", false, false, 0, ""],
                ["0", false],
                ["0", false]]),
            JSON.stringify(all));
        // The puppy on the ledge stands only for somebody waiting on his
        // answer (ForYouHolds.asks): nobody for a thing to do that blocks no
        // session, though it needs him; the sessions to reopen, each
        // waiting on him, read from the sessions themselves as the tray
        // reads them, so once whether Agents has made its row or not, and
        // none once the last is back though that row still stands.
        root.same("somebody waits on him for sessions to reopen, never for a to-do alone",
            askedOf, [0, 1, 1, 0]);
    }

    // dd clears an entry of For You that is no session's ask (O3RDTN's
    // design, 2026-12-18, on Joel's words that day: "not all things react
    // to a dd"): a to-do, which landed in Later, a look and a landing to
    // try alike. Each is Clear It, out of its menu and every count at
    // once and in History saying he cleared it and when; u brings it back
    // where it stood, and the foot says it was cleared, how many, and how
    // they come back. A to-do's clear and its taking back are the to-do
    // daemon's to keep, so its row leaves as the daemon tells it cleared;
    // one the daemon gives no way to clear says so to dd, and one it
    // didn't keep says which refusal on the foot. A look he cleared is
    // settled only as the launcher closes, so u before then writes
    // nothing.
    function ddClearsWhatIsNoAsk(toDo, lookAt) {
        const words = Words.field.operators ?? {};
        const wasOpen = theLauncher.open;
        // What cases before this one left named as cleared is none of
        // this one's to weigh.
        const namedBefore = Object.keys(now.clearedAt);
        const namedHere = () => Object.keys(now.clearedAt)
            .filter(name => !namedBefore.includes(name));
        theLauncher.open = true;
        WaitingOnYou.now = [toDo("Sign In"), toDo("Locked")];
        WaitingOnYou.unclearable = ["Locked"];
        WaitingOnYou.worded = [];
        now.lookTexts = { "a.json": lookAt("a", "Read A") };
        agents.forYou = [{ row: { key: "agent:try:portal", name: "Try the Portal",
            forYou: { kind: "try", source: "sessions" } },
            thing: { kind: "try", since: Date.now(), due: null } }];
        const entries = () => laid().reduce((all, row) => all.concat([row],
            row.key.startsWith("on:waitingOnYou:kind:") ? row.verbs() : []), []);
        const entry = name => entries().find(row => row.name === name) ?? null;
        const reads = row => typeof row.operands === "function" ? row.operands() : row.verbs();
        const dd = name => reads(entry(name)).find(act => act.act === "ending") ?? null;
        const kept = name => now.historyRows().find(row => row.name === name) ?? null;
        const clearedSide = name => /^cleared by you \d\d:\d\d$/.test(String(kept(name)?.side));
        const stands = () => [now.toDoCount, ForYouHolds.count];
        const names = ["Sign In", "Read A", "Try the Portal"];
        const clears = names.map(name => dd(name));
        same("dd on a to-do, a look and a landing to try is Clear It, each saying it cleared "
            + "and with a way back for u",
            clears.map(act => [act?.name, act?.ends, act?.cleared, typeof act?.undo]),
            names.map(() => ["Clear It", "clear", true, "function"]));
        same("the foot says one cleared, several by their count, how many it passed over, and "
            + "how each comes back",
            [Clears.doneSaid([clears[0]], 0, words), Clears.doneSaid(clears, 0, words),
                Clears.doneSaid(clears.slice(1), 1, words)],
            ["cleared \u00b7 u brings it back", "3 cleared \u00b7 u brings them back",
                "2 cleared \u00b7 1 can't be cleared here \u00b7 u brings them back"]);
        const before = stands();
        clears[1].run();
        clears[2].run();
        const out = [stands(), entry("Read A"), entry("Try the Portal"), clearedSide("Read A"),
            clearedSide("Try the Portal"), kept("Read A")?.hue,
            JSON.parse(now.lookTexts["a.json"]).state];
        same("a look and a landing he cleared leave their menus and every count at once, and "
            + "History lists each, muted, as cleared by him and when, the look's file not "
            + "yet written",
            out, [[before[0], before[1] - 2], null, null, true, true, "muted", "waiting"]);
        clears[1].undo();
        clears[2].undo();
        same("u brings each back where it stood, counted again and out of History",
            [stands(), entry("Read A") !== null, entry("Try the Portal") !== null,
                kept("Read A"), kept("Try the Portal")], [before, true, true, null, null]);
        // History lists a row a source gives by the moment he cleared
        // it, kept under its key while it is out; a row holding rows is
        // none of History's, so its clear keeps no moment.
        const holder = reads(laid().find(row => row.key === "on:waitingOnYou:kind:look"))
            .find(act => act.act === "ending");
        clears[2].run();
        holder.run();
        const stamped = namedHere();
        holder.undo();
        clears[2].undo();
        same("a row a source gives keeps the moment he cleared it while it is out, a row "
            + "holding rows keeps none, and u forgets it",
            [stamped, namedHere()], [["at:agent:try:portal"], []]);
        // Saved for later by its name and cleared there, it is History's
        // and Later's no longer, a link to it walks to History, and u
        // brings it back to Later.
        const saveOf = row => Later.saveOf(row, reads(row));
        saveOf(entry("Read A")).run();
        const inLater = () => later().find(row => row.name === "Read A") ?? null;
        const there = reads(inLater()).find(act => act.act === "ending");
        there.run();
        const left = [inLater(), clearedSide("Read A"), now.lookPlace("a")?.trail.slice(-1)];
        there.undo();
        same("a look saved for later and cleared there leaves Later for History, where a link "
            + "to it walks, and u brings it back to Later",
            [there.name, left, inLater() !== null, now.lookPlace("a")?.trail.slice(-1)],
            ["Clear It", [null, true, ["on:waiting:history"]], true,
                ["on:waitingOnYou:menu:later"]]);
        saveOf(inLater()).run();
        // Cleared again and the launcher shut, the look is settled as
        // cleared by him, so the to-do daemon keeps it in History. What
        // else is named that nothing is left to settle goes with it: a
        // look listed no longer, the looks heard whole, and the moment of
        // a row taken out by its key whose record went otherwise than by u.
        const stream = now.lookStream;
        const heardWas = [stream.answeredThisWatch, stream.sources];
        stream.answeredThisWatch = true;
        stream.sources = { looks: "answering" };
        const goneWas = now.givenGone;
        dd("Try the Portal").run();
        now.givenLeaves(goneWas);
        now.clearedNamed("look:gone ~0", true);
        dd("Read A").run();
        theLauncher.open = false;
        stream.answeredThisWatch = heardWas[0];
        stream.sources = heardWas[1];
        const settled = JSON.parse(now.lookTexts["a.json"]);
        same("the launcher shut, a look he cleared is settled as cleared by him, and History "
            + "still lists it so; a look listed no longer and a row out no longer are named "
            + "no more",
            [settled.state, settled.how, clearedSide("Read A"), namedHere()],
            ["cleared", "cleared by you", true, []]);
        theLauncher.open = true;
        // A to-do's clear is the to-do daemon's: dd asks it, u asks it
        // back, and the row leaves as the daemon tells it cleared.
        clears[0].run();
        clears[0].undo();
        clears[0].run();
        const signIn = WaitingOnYou.now[0];
        WaitingOnYou.now = [toDo("Locked")];
        WaitingOnYou.cleared = [{ item: signIn, resolved: Date.now() }];
        same("dd on a to-do asks the to-do daemon to clear it and u to take that back; told "
            + "cleared, it is out of Needs You and its count, not in Later, and History "
            + "says he cleared it",
            [WaitingOnYou.worded, entry("Sign In"), later().length, now.toDoCount,
                clearedSide("Sign In"), kept("Sign In")?.hue],
            [[["clear", "Sign In"], ["back", "Sign In"], ["clear", "Sign In"]], null, 0,
                before[0] - 1, true, "muted"]);
        // One the daemon gives no way to clear has no Clear It, and dd
        // says so and what he can press.
        const locked = entry("Locked");
        same("a to-do the daemon gives no way to clear says so to dd, and that ss saves it",
            [rowEnds(locked), reads(locked).some(act => act.name === "Clear It"),
                Clears.said([now.waiting, now.waitingRows()[0]], [locked], row => rowEnds(row),
                    words)],
            [false, false, "the to-do daemon gave no way to clear this, so nothing was cleared "
                + "\u00b7 ss saves it for later"]);
        // A press the daemon didn't keep says which refusal, on the foot.
        const foot = [theLauncher.said, theLauncher.saidLoose];
        const refused = (how, code) => {
            theLauncher.said = [];
            WaitingOnYou.uncleared(locked, how, code);
            return [theLauncher.said[0]?.[0] ?? "", theLauncher.saidLoose];
        };
        same("a clear the daemon refused as changed, one it kept none of and one it didn't "
            + "take back each say so on the foot, the machine first and ending on a way",
            [refused("clear", "changed"), refused("clear", ""), refused("back", "refused")],
            [["not cleared: it changed as you pressed \u00b7 dd clears it as it reads now", true],
                ["not cleared: the to-do daemon didn't keep the clear \u00b7 ss saves it for "
                    + "later", true],
                ["still cleared: the to-do daemon didn't take the clear back \u00b7 History "
                    + "keeps it", true]]);
        theLauncher.said = foot[0];
        theLauncher.saidLoose = foot[1];
        WaitingOnYou.now = [];
        WaitingOnYou.cleared = [];
        WaitingOnYou.unclearable = [];
        WaitingOnYou.worded = [];
        agents.forYou = [];
        now.lookTexts = {};
        now.givenLeaves({});
        now.clearedLeaves({});
        theLauncher.open = wasOpen;
        laid();
    }

    // dd on a row of For You that it ends nothing on says why in that row's
    // own words, where it said "nothing to end" on every one (O3RDTN's
    // design, 2026-12-18: "dd is never met with silence"): one of each as
    // Now draws it, and the foot's line for each word for word. Several
    // rows taken at once say only that nothing ended, as does a row met
    // with no step into For You.
    function clearSaysWhyNot(toDo) {
        const words = Words.field.operators ?? {};
        WaitingOnYou.now = [toDo("Sign Off")];
        WaitingOnYou.later = [{ v: 2, title: "Pay The Bill", ready: false, raisedAt: null }];
        WaitingOnYou.asked = [toDo("Signed Off")];
        WaitingOnYou.settled = { done: { "Signed Off": Date.now() - 3600000 } };
        const forYou = now.waiting;
        const menus = now.waitingRows();
        const needs = menus[0];
        const later = menus[3];
        const history = menus[4];
        const entry = needs.verbs().find(row => row.name === "Sign Off");
        const act = entry.verbs().find(row => row.act !== "ending");
        const done = now.historyRows().find(row => row.key === "on:waiting:done:Signed Off");
        const says = (trail, rows) => Clears.said(trail, rows, row => rowEnds(row), words);
        const menu = "dd clears an entry, not a menu \u00b7 \u21b5 in";
        same("dd on a menu, on History, on Later, on a History entry and on an act inside "
            + "an entry each says why it ends nothing there",
            [says([forYou], [needs]), says([forYou], [history]),
                says([forYou], [later]), says([forYou, history], [done]),
                says([forYou, needs, entry], [act])],
            [menu, menu, menu, "History keeps this \u00b7 \u21b5 open",
                "dd clears the entry, from its own line \u00b7 - up"]);
        same("For You's own row is a menu too, and several rows taken or a row met with no "
            + "step into For You say only that nothing ended",
            [says([], [forYou]), says([forYou], [needs, history]), says([], [needs])],
            [menu, "nothing to end", "nothing to end"]);
        WaitingOnYou.now = [];
        WaitingOnYou.later = [];
        WaitingOnYou.asked = [];
        WaitingOnYou.settled = {};
        laid();
    }

    // For You's own rows are its five menus, always the five and in one
    // order, so nothing moves under his cursor as things come and go
    // (Joel, 2026-12-14 18:23Z: "the for you list with the groupings is
    // not how launcher works, we would want a menu for each category").
    // Each says its name, then what leads it and how many more, and at
    // its side how many it holds; holding none it says so in its own
    // words and its list says its own empty line. What needs him is
    // Needs You's alone to count: a look whose due alone presses stands
    // in Important, counted as a look still and never as to do (VV0WMB,
    // 2026-12-15), a link to it walks there, and :filter finds it.
    function forYouIsFiveMenus(toDo, lookAt) {
        const key = menu => `on:waitingOnYou:menu:${menu}`;
        const said = () => now.waitingRows().slice(0, 3).map(row => [row.key, row.name,
            row.note, row.side, row.hue, row.empty, row.verbs().map(one => one.name)]);
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        now.lookTexts = {};
        agents.forYou = [];
        same("with nothing waiting For You holds its menus still, each saying it holds none",
            said(), [
                [key("needs"), "Needs You", "nothing needs you", "", "muted",
                    "Nothing needs you.", []],
                [key("important"), "Important", "nothing to read today", "", "muted",
                    "Nothing to read today.", []],
                [key("interest"), "Might Interest You", "nothing new", "", "muted",
                    "Nothing new.", []]]);
        const calm = now.waitingRows();
        same("and Later stands fourth and History last of the five", calm.map(row => row.key),
            [key("needs"), key("important"), key("interest"), key("later"),
                "on:waiting:history"]);
        same("Later holding none says so in its own words, as its list does",
            [calm[3].name, calm[3].note, calm[3].side, calm[3].hue, calm[3].empty,
                calm[3].glyph === Words.glyph("for-you:menu:later")],
            ["Later", "nothing kept for later", "", "muted", "Nothing kept for later.", true]);
        const dueSoon = JSON.stringify(Object.assign(JSON.parse(lookAt("d", "Read D")),
            { due: Date.now() + 10 * 3600000 }));
        WaitingOnYou.now = [toDo("Sign In"), toDo("Say Yes")];
        now.lookTexts = { "a.json": lookAt("a", "Read A"), "b.json": lookAt("b", "Read B"),
            "d.json": dueSoon };
        same("holding some, each says what leads it, how many more, and how many at its side",
            said(), [
                [key("needs"), "Needs You", "Sign In \u00b7 1 more", "2", "strong",
                    "Nothing needs you.", ["Sign In", "Say Yes"]],
                [key("important"), "Important", "Read D", "1", "muted",
                    "Nothing to read today.", ["Read D"]],
                [key("interest"), "Might Interest You", "Read A \u00b7 1 more", "2", "muted",
                    "Nothing new.", ["To Look At"]]]);
        const full = now.waitingRows();
        expect("the menus that say the same are the rows they were, and the rest made again",
            full[3] === calm[3] && full[4] === calm[4]
                && full.slice(0, 3).every((row, at) => row !== calm[at]),
            JSON.stringify(full.map((row, at) => row === calm[at])));
        same("what needs him is Needs You's alone, the look only due counted as a look",
            [now.toDoCount, now.waiting.side, inTray.value, ForYouHolds.count],
            [2, "2 to do \u00b7 3 to look at", "2", 5]);
        same("a link to a look only due walks through Important to its row",
            now.lookPlace("d"),
            { trail: ["collection:on", now.waiting.key, key("important")], spot: "on:look:d" });
        same("and a filter holds it among For You's rows, after what needs him",
            now.filterable().map(row => row.name),
            ["Sign In", "Say Yes", "Read D", "Read A", "Read B"]);
        // Might Interest You stands its kinds in the design's order however
        // they came: what to look at, then to try, then to read.
        const given = (kind, name) => ({ row: { key: `agent:${kind}:${name}`, name: name,
            forYou: { kind: kind, source: "sessions" } },
            thing: { kind: kind, since: Date.now(), due: null } });
        agents.forYou = [given("read", "Read the Note"), given("try", "Try the Portal")];
        same("Might Interest You holds what to look at, then to try, then to read",
            now.waitingRows()[2].verbs().map(one => one.name),
            ["To Look At", "To Try", "To Read"]);
        agents.forYou = [];
        WaitingOnYou.now = [];
        now.lookTexts = {};
        laid();
    }

    // For You holds four kinds of entry and no row that holds rows but its
    // menus (O3RDTN's design, ruled by VV0WMB, 2026-12-18; the person the
    // same day: "the sub-resource types were not thought through and are
    // often confusing to me"). Each entry wears its kind's mark, leads
    // with what it asks and names whose it is in its note. Needs You
    // lists a critical notice unread as its own entry, first, then his
    // own and each session's as one block, with no row
    // named Agents or Desktop and no heading; Might Interest You lists
    // what was left to look at, to try and to read as one run. :filter
    // offers the four kinds and no other, and For You's own row counts by
    // menu, its first figure the one number the tray says. What an older
    // dd on a row that held rows took out crosses the change with him
    // (Y2YBTS, 2026-12-18): a look into Later, a critical notice as
    // cleared from For You, nothing read.
    function forYouHoldsFourKinds(toDo, lookAt) {
        const asking = (address, said) => ({ address, title: `Session ${address}`, presence: {
            session: `s-${address}`, addresses: [], wants: { kind: "question", said,
                since: "2026-11-17T07:00:00Z" } } });
        const first = asking("KINDA", "Which branch?");
        const given = (kind, name) => ({ row: { key: `agent:${kind}:${name}`, name: name,
            forYou: { kind: kind, source: "sessions" } },
            thing: { kind: kind, since: Date.now(), due: null } });
        const battery = { id: 71, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: false };
        const marks = { ask: Theme.glyph.reply, "to-do": Theme.glyph.waitsOnJoel,
            look: Theme.glyph.look, notice: Theme.glyph.notifications };
        const holders = ["Agents", "Desktop", "Slack", "To Look At", "To Try", "To Read"];
        const holds = rows => rows.filter(row => row.heading === true
            || holders.includes(row.name)
            || String(row.key).startsWith("on:waitingOnYou:kind:")).map(row => row.name);
        const told = rows => rows.map(row => [row.forYou?.kind ?? "", row.name,
            row.glyph === marks[row.forYou?.kind]]);
        const [sessionsWere, askedWere, historyWere] = [WaitingOnYou.sessionOf, agents.asked,
            Notices.history];
        const [goneWere, laterWere, clearedWere] = [now.givenGone, now.laterSaved,
            now.clearedAt];
        Sessions.wanting = [first, asking("KINDB", "Where to?")];
        agents.asked = { KINDA: "Which branch?", KINDB: "Where to?" };
        WaitingOnYou.now = [toDo("File the Receipts")];
        WaitingOnYou.sessionOf = { "File the Receipts": first };
        now.lookTexts = { "x.json": lookAt("x", "Read X"), "y.json": lookAt("y", "Read Y"),
            "z.json": lookAt("z", "Read Z") };
        agents.forYou = [given("try", "Try the Portal")];
        Notices.history = [battery];
        const needs = () => now.waitingRows()[0].verbs();
        const interest = () => now.waitingRows()[2].verbs();
        same("Needs You lists its four entries one step in, the notice first, then each "
            + "session's as one block its ask leads, each wearing its kind's mark",
            told(needs()), [["notice", "Battery at 5%", true], ["ask", "Which branch?", true],
                ["to-do", "File the Receipts", true], ["ask", "Where to?", true]]);
        same("with no row named Agents or Desktop and no heading", holds(needs()), []);
        same("each names whose it is in its note: a notice its sender, an ask its session, "
            + "and a to-do the session behind it",
            needs().map(row => row.forYou?.kind === "to-do"
                ? String(row.note).includes("Session KINDA") : row.note),
            ["power", "Session KINDA", true, "Session KINDB"]);
        same("Might Interest You lists the three looks and the thing to try as four looks, "
            + "one run, each wearing a look's mark",
            told(interest()).sort(), [["look", "Read X", true], ["look", "Read Y", true],
                ["look", "Read Z", true], ["look", "Try the Portal", true]]);
        same("with no row named To Look At, To Try or To Read", holds(interest()), []);
        same(":filter offers the four kinds and no other, each by its name with how many",
            now.filterCommands(null)[0].args("").filter(one => one.field === "kind")
                .map(one => [one.value, one.note, one.side]),
            [["ask", "Asks", "2"], ["to-do", "To-Dos", "1"], ["look", "Looks", "4"],
                ["notice", "Notices", "1"]]);
        same("For You's row counts by menu, its first figure Needs You's entries and the "
            + "tray's", [now.toDoCount, now.waiting.side, inTray.value],
            [4, "4 need you \u00b7 4 of interest", "4"]);
        // What an older record keeps crosses the change: the look a dd on
        // To Look At took out stands in Later, saved, and the notice a dd
        // on Desktop's row hid is cleared from For You, nothing read.
        const lookX = now.forYouItems.find(item => item.look === "x")?.is ?? "";
        const marked = Notices.marks.length;
        now.givenLeaves({ "on:waitingOnYou:kind:look": JSON.stringify([lookX]),
            "on:waitingOnYou:lately:desktop": JSON.stringify([`71 ${battery.at} `]) });
        now.heldCarried();
        same("an older dd on To Look At is carried into Later as saved, and one on Desktop's "
            + "row as its notice cleared from For You, none marked read and none counted",
            [Object.keys(now.givenGone), later().map(row => row.name),
                told(interest()).map(row => row[1]).sort(), told(needs()).map(row => row[0]),
                now.toDoCount, inTray.value, Notices.marks.length - marked],
            [[], ["Read X"], ["Read Y", "Read Z", "Try the Portal"],
                ["ask", "to-do", "ask"], 3, "3", 0]);
        now.givenLeaves(goneWere);
        now.laterLeaves(laterWere);
        now.clearedLeaves(clearedWere);
        // One alone needs him, and home's row with nothing needing him says
        // the same run less its first figure.
        Sessions.wanting = [];
        Notices.history = historyWere;
        same("one entry alone needs you, in the singular", now.waiting.side,
            "1 needs you \u00b7 4 of interest");
        WaitingOnYou.now = [];
        same("with nothing needing him For You's row and home's say what is left, by menu",
            [now.waiting.side, now.homeSays()], ["4 of interest", "4 of interest"]);
        agents.forYou = [];
        agents.asked = askedWere;
        WaitingOnYou.sessionOf = sessionsWere;
        now.lookTexts = {};
        laid();
    }

    // Later is where an entry goes as he saves it for later, and where one
    // its owner keeps for later stands (O3RDTN's design, 2026-12-18). ss
    // on an ask takes it out of Needs You and its count into Later, muted,
    // its side saying he keeps it, Return there still its answers. Its
    // session is told once, as the machine's own line, only once the
    // launcher has closed, so a u before then tells nothing. ss on it
    // there brings it back, and u after that saves it again. dd on an ask
    // is no save: it clears it, in Later as in Needs You
    // (clearedAskStaysOut). A
    // to-do its owner keeps says what it waits for, at its side and first
    // in its drawer, and refuses ss in those words, which name dd as what
    // clears it; one he saved is taken back by u and by ss in Later, as
    // an ask is, and dd clears it there as anywhere. An entry with
    // no record of its own is saved by its name. A menu, History's entry
    // and an act inside an entry each say why ss saves nothing there, and
    // a save the agents daemon is too full to keep says so.
    function forYouKeepsLater(toDo) {
        const words = Words.field.operators ?? {};
        const asking = { address: "WANTL", title: "Session WANTL", presence: {
            session: "s-WANTL", addresses: [], wants: { kind: "question",
                since: "2026-11-17T07:00:00Z", said: "Which branch?" } } };
        const key = "on:waiting:want:WANTL";
        const wasOpen = theLauncher.open;
        const acts = row => typeof row.operands === "function" ? row.operands() : row.verbs();
        const saveOf = row => Later.saveOf(row, acts(row));
        // In Needs You an ask stands in Agents; Later lists it itself.
        const inNeeds = () => laid().reduce((all, row) => all.concat([row],
            row.key === "on:waitingOnYou:kind:agent" ? row.verbs() : []), [])
            .find(row => row.key === key) ?? null;
        const inLater = () => later().find(row => row.key === key) ?? null;
        const stands = () => [inNeeds() !== null, inLater() !== null, now.toDoCount,
            inTray.value];
        theLauncher.open = true;
        Sessions.saves = true;
        Sessions.steeredUnasked = [];
        Sessions.broughtBack = [];
        WaitingOnYou.now = [toDo("Sign In")];
        Sessions.wanting = [asking];
        Sessions.knowns = { WANTL: "WANTL question@1" };
        const asked = inNeeds();
        const answers = asked.verbs().map(one => one.name);
        const before = stands();
        const save = saveOf(asked);
        save.run();
        const kept = inLater();
        same("ss on an ask saves it: it leaves Needs You and its count for Later, muted, "
            + "kept by him, the foot saying its session is told as this closes",
            [before, stands(), save.name, kept?.side, kept?.hue, save.tells],
            [[true, false, 2, "2"], [false, true, 1, "1"], "Save It for Later",
                "later \u00b7 by you", "muted", "saved for later \u00b7 its session is told "
                    + "as this closes \u00b7 u brings it back"]);
        same("Return on it there is what it was, and inside are its answers, Bring It Back "
            + "where Save It for Later stood",
            [kept.verb === asked.verb, kept.verbs().map(one => one.name)],
            [true, answers.map(name => name === "Save It for Later" ? "Bring It Back" : name)]);
        // Open still, nothing is told; u takes the save back, and the
        // launcher closing then has nothing to tell.
        now.laterTells();
        const toldOpen = Sessions.steeredUnasked.length;
        save.undo();
        const undone = stands();
        theLauncher.open = false;
        same("the launcher open its session is told nothing, and u brings it back untold "
            + "though the launcher then closes",
            [toldOpen, undone, Sessions.broughtBack, Sessions.steeredUnasked.length],
            [0, before, ["WANTL WANTL question@1 true"], 0]);
        theLauncher.open = true;
        saveOf(inNeeds()).run();
        theLauncher.open = false;
        theLauncher.open = true;
        theLauncher.open = false;
        same("saved and the launcher closed, its session is told once, as the machine's own "
            + "line and no word of his", Sessions.steeredUnasked, [{ address: "WANTL",
                fields: { text: "The person saved this for later without answering: it is no "
                    + "yes and no no, and it stands in the person's Later. Go on by a road that "
                    + "does not need it, or ask anew only if what you ask changes.",
                    from: "machine" } }]);
        theLauncher.open = true;
        const forYou = now.waiting;
        const menus = now.waitingRows();
        const back = saveOf(inLater());
        back.run();
        const broughtBack = stands();
        back.undo();
        theLauncher.open = false;
        same("ss on it in Later brings it back to Needs You, and u saves it again as it "
            + "was, its session told nothing more",
            [back.name, back.saves, back.tells, broughtBack, back.undone, stands(),
                Sessions.broughtBack.slice(1), Sessions.steeredUnasked.length],
            ["Bring It Back", "back", "back in Needs You \u00b7 u undoes it", before,
                "back in Later", [false, true, 1, "1"], ["WANTL WANTL question@1 false"], 1]);
        theLauncher.open = true;
        saveOf(inLater()).run();
        const ending = acts(inNeeds()).find(one => one.act === "ending");
        same("dd on an ask is no save of it: Save It for Later is an act inside it and "
            + "ss's, and d's is Clear It",
            [ending.name, ending.cleared, ending.key === save.key, save.act ?? null,
                acts(inNeeds()).some(one => one.key === save.key)],
            ["Clear It", true, false, null, true]);
        // What it asks changed since: it is back in Needs You, saying so.
        Sessions.saved = [];
        Sessions.wanting = [asking];
        Sessions.returned = { WANTL: "saved" };
        same("one whose session asks something new is back in Needs You, its side saying it "
            + "changed since he saved it", [stands(), inNeeds()?.side],
            [before, "changed since you saved it: Session WANTL"]);
        Sessions.returned = {};
        Sessions.wanting = [];
        // A to-do its owner keeps for later, with its owner's words for
        // what it waits for.
        WaitingOnYou.later = [{ v: 2, title: "Pay The Bill", ready: false, raisedAt: null,
            when: "the invoice arrives" }];
        const owners = later().find(row => row.name === "Pay The Bill");
        const notReady = "not ready: it waits for the invoice arrives \u00b7 \u21b5 open"
            + " \u00b7 dd clear";
        same("a to-do its owner keeps stands in Later saying what it waits for, first in its "
            + "drawer too; ss on it says it is not ready and that dd clears it, which it does",
            [owners?.side, owners?.hue, owners?.drawer().facts[0], saveOf(owners),
                Later.said([forYou, menus[3]], [owners], row => saveOf(row) !== null, words),
                rowEnds(owners), owners?.unended],
            ["later \u00b7 waits for the invoice arrives", "muted", { label: "Later",
                value: "waits for the invoice arrives \u00b7 back when its owner says it is "
                    + "ready" }, null, notReady, true, undefined]);
        WaitingOnYou.later = [];
        // Where ss saves nothing it says why, in that row's own words.
        WaitingOnYou.asked = [toDo("Signed Off")];
        WaitingOnYou.settled = { done: { "Signed Off": Date.now() - 3600000 } };
        const entry = laid().find(row => row.name === "Sign In");
        const done = now.historyRows().find(row => row.key === "on:waiting:done:Signed Off");
        const says = (trail, rows) => Later.said(trail, rows, row => saveOf(row) !== null, words);
        const menu = "ss saves an entry for later, not a menu \u00b7 \u21b5 in";
        const none = "nothing to save for later";
        same("ss on a menu, on History, on a History entry and on an act inside an entry "
            + "each says why it saves nothing there; several rows taken, or a row met with "
            + "no step into For You, say only that nothing was saved",
            [says([forYou], [menus[0]]), says([forYou], [menus[4]]),
                says([forYou, menus[4]], [done]),
                says([forYou, menus[0], entry],
                    [entry.verbs().find(one => one.name === "Mark It Done")]),
                says([forYou], [menus[0], menus[4]]), says([], [menus[0]])],
            [menu, menu, "it's done with \u00b7 \u21b5 open",
                "ss saves the entry, from its own line \u00b7 - up", none, none]);
        // A to-do's save is taken back as any other's: u after it takes
        // his put-off back, and ss on it in Later does, where its
        // drawer says so and u saves it again.
        WaitingOnYou.worded = [];
        const mine = saveOf(entry);
        mine.run();
        mine.undo();
        same("ss on a to-do says what every save says, counted among them, and u takes his "
            + "put-off back",
            [mine?.name, Later.doneSaid([mine], 0, words), Later.doneSaid([save, mine], 0, words),
                WaitingOnYou.worded],
            ["Save It for Later", "saved for later \u00b7 u brings it back",
                "2 saved for later \u00b7 u brings them back",
                [["notNow", "Sign In"], ["back", "Sign In"]]]);
        WaitingOnYou.worded = [];
        WaitingOnYou.later = [Object.assign(toDo("Sign In"), { putOff: true }),
            Object.assign(toDo("Wait It Out"), { putOff: true, ready: false })];
        const mineLater = later().find(row => row.name === "Sign In");
        const mineBack = saveOf(mineLater);
        mineBack?.run();
        mineBack?.undo();
        same("a to-do he saved stands in Later as his, its drawer saying ss brings it back, "
            + "and dd clears it there; ss there takes his put-off back and u saves it "
            + "again; one not ready since is its owner's to bring back",
            [mineLater?.side, mineLater?.drawer().facts[0], rowEnds(mineLater),
                mineBack?.name, mineBack?.saves, mineBack?.tells, mineBack?.undone,
                WaitingOnYou.worded,
                saveOf(later().find(row => row.name === "Wait It Out"))],
            ["later \u00b7 by you", { label: "Later",
                value: "by you \u00b7 back when its owner says something new, or with ss" },
                true, "Bring It Back",
                "back", "back in Needs You \u00b7 u undoes it", "back in Later",
                [["back", "Sign In"], ["notNow", "Sign In"]], null]);
        WaitingOnYou.later = [];
        WaitingOnYou.worded = [];
        WaitingOnYou.asked = [];
        WaitingOnYou.settled = {};
        // An entry with no save among its acts is saved by its name: out
        // of its menu and the count, in Later, and back by ss there.
        agents.forYou = [{ row: { key: "given:plain", name: "Change Passwords",
            side: "3 breached", forYou: { kind: "do", source: "passwords" } },
            thing: { kind: "todo", ready: true } }];
        const given = rows => rows.find(row => row.key === "given:plain") ?? null;
        const counted = now.toDoCount;
        const named = saveOf(given(laid()));
        named.run();
        const out = [given(laid()) === null, given(later())?.hue,
            String(given(later())?.side).startsWith("later \u00b7 by you"),
            now.toDoCount - counted];
        const namedBack = saveOf(given(later()));
        namedBack.run();
        same("an entry with no save of its own is saved by its name, out of its menu and "
            + "the count and into Later, and ss there brings it back to its menu",
            [named.name, out, namedBack.name, namedBack.tells, given(laid()) !== null,
                given(later()) === null, now.toDoCount - counted],
            ["Save It for Later", [true, "muted", true, -1], "Bring It Back",
                "back in Needs You \u00b7 u undoes it", true, true, 0]);
        agents.forYou = [];
        // The daemon keeps so many and no more: the press it refused says so.
        Sessions.savedFull(64);
        same("a save the agents daemon is too full to keep says so where he pressed",
            [theLauncher.said, theLauncher.saidLoose],
            [[["Later is full at 64 asks \u00b7 answer one there first", ""]], true]);
        Sessions.saves = false;
        Sessions.saved = [];
        Sessions.knowns = {};
        Sessions.steeredUnasked = [];
        Sessions.broughtBack = [];
        Sessions.putOffAsked = [];
        WaitingOnYou.now = [];
        now.laterLeaves({});
        theLauncher.open = wasOpen;
        laid();
    }

    // Desktop stands in For You while it holds a critical notice unread,
    // the one row at For You's top that took no d (Joel, 2026-12-06: every
    // row there goes on one key and stays gone). d reads Clear It of it
    // there, which takes it out of For You at once, the launcher open:
    // back among Now's own rows with nothing read, and off For You's
    // count, home's and the margin's in-tray. The same notice waiting
    // keeps it out; a critical one that wasn't there brings it back, and
    // that one read doesn't take it out again; the one it went out for
    // said again in place with new words stays out, and raised again is
    // back; u puts it back, though its notice was read since.
    function latelyRowGoesOut(toDo) {
        const cameAt = Date.now();
        const critical = (id, summary) => ({ id: id, at: cameAt - id * 1000, app: "power",
            summary: summary, urgency: "critical", read: false });
        const readNow = notice => Object.assign({}, notice, { read: true, readHow: "read",
            readAt: new Date().toISOString() });
        const wasHistory = Notices.history;
        const wasLive = Notices.live;
        const wasHeld = theLauncher.held;
        const wasOpenedAt = now.openedAt;
        const key = "on:waiting:desktop";
        now.openedAt = Number.POSITIVE_INFINITY;
        WaitingOnYou.now = [toDo("Sign In")];
        Notices.history = [critical(1, "Battery at 5%")];
        const above = () => laid().find(row => row.key === key) ?? null;
        const below = () => now.everything().find(row => row.key === key) ?? null;
        // Whether it stands in For You, whether in Now's own rows, then For
        // You's count, the tray's and the in-tray's own, its row's side, and
        // what home's row says.
        const says = () => [above() !== null, below() !== null, now.toDoCount, ForYouHolds.count,
            inTray.value, inTray.active, now.waiting.side, now.homeSays()];
        const steps = [says()];
        // Open from here, when none of Lately's rows leaves For You by itself.
        now.openedAt = Date.now() - 1000;
        const dReads = JSON.stringify(above().operands().map(act =>
            `${act.name} ${act.act} ${typeof act.undo}`));
        expect("Desktop in For You says Clear It alone for d, with a way back for u",
            dReads === '["Clear It ending function"]', dReads);
        const cleared = above().operands()[0];
        const unreadWas = Notices.marked;
        cleared.run();
        // Placed again as his next step asks, it stays where he put it.
        now.replaceLately();
        steps.push(says());
        expect("Clear It asks for none of its notices to be read",
            Notices.marked === unreadWas && below().side === "1 to read",
            JSON.stringify([unreadWas, Notices.marked, below().side]));
        const belowReads = below()?.operands().length ?? -1;
        expect("in Now's own rows it says nothing for d", belowReads === 0, belowReads);
        // A critical notice that wasn't there: back, with both.
        Notices.history = [critical(2, "Disk full"), critical(1, "Battery at 5%")];
        steps.push(says());
        // That one read, the first still waits: it stays, let go when it came back.
        Notices.history = [readNow(critical(2, "Disk full")), critical(1, "Battery at 5%")];
        steps.push(says());
        // Where it doesn't stand in For You there's nothing to run, and the
        // steps say so.
        const clearIt = () => above()?.operands()[0]?.run();
        clearIt();
        steps.push(says());
        // The one it went out for, said again in place, new words under
        // the same id and time, is the same notice: it stays out, as one
        // counting its minutes down must. Raised again, as one that tells
        // something new is, it's one that wasn't there.
        Notices.history = [readNow(critical(2, "Disk full")), critical(1, "Battery at 2%")];
        steps.push(says());
        Notices.history = [readNow(critical(2, "Disk full")),
            Object.assign(critical(1, "Battery at 2%"), { raisedAt: cameAt })];
        steps.push(says());
        clearIt();
        steps.push(says());
        cleared.undo();
        steps.push(says());
        // Out with the to-do done, nothing is left to ask for him.
        clearIt();
        WaitingOnYou.now = [];
        steps.push(says());
        const wanted = [[true, false, 2, 2, "2", true, "2 to do", "Battery at 5% \u00b7 1 more"],
            [false, true, 1, 1, "1", true, "1 to do", "Sign In"],
            [true, false, 3, 3, "3", true, "3 to do", "Disk full \u00b7 2 more"],
            [true, false, 2, 2, "2", true, "2 to do", "Battery at 5% \u00b7 1 more"],
            [false, true, 1, 1, "1", true, "1 to do", "Sign In"],
            [false, true, 1, 1, "1", true, "1 to do", "Sign In"],
            [true, false, 2, 2, "2", true, "2 to do", "Battery at 2% \u00b7 1 more"],
            [false, true, 1, 1, "1", true, "1 to do", "Sign In"],
            [true, false, 2, 2, "2", true, "2 to do", "Battery at 2% \u00b7 1 more"],
            [false, true, 0, 0, "0", false, "nothing now", ""]];
        expect("Desktop taken out of For You with d stands in Now's rows, off every count "
            + "and home's row, out still as its notice is said again in place, back on a "
            + "critical notice new or raised again, or on u",
            JSON.stringify(steps) === JSON.stringify(wanted), JSON.stringify(steps));
        // Taken out, then its notice read while the launcher is open: u
        // puts it back in For You, where it stood when he pressed d, though
        // nothing critical is left to place it. Standing under Now's own
        // rows, where it went, or inside it, u leaves it where he is.
        const stood = within => {
            now.givenLeaves({});
            Notices.history = [critical(1, "Battery at 5%")];
            now.openedAt = Number.POSITIVE_INFINITY;
            now.openedAt = Date.now() - 1000;
            const spent = above().operands()[0];
            const stands = [above() !== null];
            spent.run();
            Notices.history = [readNow(critical(1, "Battery at 5%"))];
            stands.push(above() !== null);
            theLauncher.held = within;
            spent.undo();
            stands.push(above() !== null);
            theLauncher.held = wasHeld;
            return JSON.stringify(stands);
        };
        const underNow = { row: { from: now, key: "on" } };
        const inside = { row: { key: key, forYou: { source: "desktop" } } };
        // For You as the launcher holds it found by its name from home: the
        // first step, its row saying no source for it.
        const forYou = { row: { key: "on:waitingOnYou" } };
        const undone = [stood(wasHeld), stood([underNow]), stood([forYou, inside])];
        expect("u puts Desktop back in For You though its notice was read since d, but not "
            + "from under him while he stands under Now's rows, nor while inside it",
            JSON.stringify(undone)
                === '["[true,false,true]","[true,false,false]","[true,false,false]"]',
            JSON.stringify(undone));
        // Its card up, a notice isn't among what the count holds, so the
        // row cleared then is kept by none: the card put away unread
        // brings it back, rather than leave out one he may not have seen.
        now.givenLeaves({});
        Notices.history = [critical(1, "Battery at 5%")];
        now.openedAt = Number.POSITIVE_INFINITY;
        now.openedAt = Date.now() - 1000;
        Notices.live = { "1": {} };
        above().operands()[0].run();
        const carded = [above() !== null, below() !== null];
        Notices.live = {};
        carded.push(above() !== null, now.toDoCount, ForYouHolds.count);
        expect("Desktop cleared while its notice's card was up goes, and is back once the "
            + "card rests",
            JSON.stringify(carded) === "[false,true,true,1,1]", JSON.stringify(carded));
        now.givenLeaves({});
        Notices.live = wasLive;
        Notices.history = wasHistory;
        WaitingOnYou.now = [];
        now.openedAt = wasOpenedAt;
    }

    // Sessions to Reopen says an ending of its own for the last boot's
    // alone, so holding a session another machine carried here it took no
    // d that moved it and stood at For You's top, against Joel's rule of
    // 2026-12-06 (a review round's finding). d on it is Clear It, whatever
    // it holds: the row is out of For You and every count, back once a
    // session comes that wasn't there, nothing put off, and u puts it
    // back. Its Not Now stays an act inside it and is d's no longer
    // (O3RDTN's design, 2026-12-18).
    // A session keeps pi's id for it, so the same one left by a later boot
    // or carried here again is one that wasn't there; and the tray counts
    // the sessions themselves, so it leaves the row out while Agents has
    // made none, as in a shell not yet opened.
    function reopenRowGoesOut(toDo) {
        const lost = id => ({ id: id, title: `Lost ${id}` });
        const ferried = (id, at) => Object.assign(lost(id), { carried: { from: "far", at: at } });
        const all = { key: "verb:agents:to-reopen:all", name: "Reopen Them All", run: () => {} };
        const notNow = { key: "verb:agents:to-reopen:notNow", name: "Not Now", act: "ending",
            run: () => Sessions.putOffLastBoot() };
        // Agents' row as it says itself: Not Now only while the last boot left any.
        const holds = (boot, carried) => {
            Sessions.lastBoot = boot.map(lost);
            Sessions.apart = carried;
            Sessions.toReopen = Sessions.lastBoot.concat(Sessions.apart);
            agents.toReopen = Sessions.toReopen.length === 0 ? null : {
                key: "agents:to-reopen", name: "Sessions to Reopen",
                forYou: { kind: "do", source: "sessions" },
                verbs: () => [all].concat(Sessions.lastBoot.length === 0 ? [] : [notNow])
            };
        };
        const above = () => laid().find(row => row.key === "agents:to-reopen") ?? null;
        const dReads = () => JSON.stringify((above()?.operands() ?? [])
            .filter(act => act.act === "ending").map(act => `${act.name} ${typeof act.undo}`));
        const clearIt = () => above().operands().find(act => act.act === "ending").run();
        // Whether it stands in For You, For You's count, the tray's and the
        // in-tray's own, its row's side, what home's row says, and how often
        // the last boot's were put off.
        const says = () => [above() !== null, now.toDoCount, ForYouHolds.count, inTray.value,
            now.waiting.side, now.homeSays(), Sessions.lastBootPutOff];
        WaitingOnYou.now = [toDo("Sign In")];
        holds(["s-boot"], []);
        const steps = [says()];
        const inside = () => above().operands().map(act => `${act.name} ${act.act ?? ""}`);
        expect("holding the last boot's alone, d reads Clear It, and Not Now is an act inside",
            dReads() === '["Clear It function"]' && JSON.stringify(inside())
                === '["Reopen Them All ","Not Now ","Clear It ending"]',
            JSON.stringify([dReads(), inside()]));
        // With one carried here too, the row goes at once, and the last
        // boot's are put off by nothing.
        holds(["s-boot"], [ferried("s-carried", "1")]);
        expect("holding one carried here with them, d reads Clear It, with a way back for u",
            dReads() === '["Clear It function"]', dReads());
        clearIt();
        steps.push(says());
        holds([], [ferried("s-carried", "1")]);
        steps.push(says());
        // One that wasn't there is carried here: back, holding both.
        holds([], [ferried("s-carried", "1"), ferried("s-new", "2")]);
        steps.push(says());
        // That one reopened, the first still waits: it stays, let go when
        // it came back. u straight after a d puts the row back as it was.
        holds([], [ferried("s-carried", "1")]);
        steps.push(says());
        expect("holding those carried here alone, d reads Clear It, with a way back for u",
            dReads() === '["Clear It function"]', dReads());
        const cleared = above().operands().find(act => act.act === "ending");
        cleared.run();
        steps.push(says());
        cleared.undo();
        steps.push(says());
        cleared.run();
        steps.push(says());
        // The same session reopened and carried here again is one that
        // wasn't there, though pi's id for it is the one recorded.
        holds([], [ferried("s-carried", "3")]);
        steps.push(says());
        // Out with one of the last boot's, the next boot leaves that same
        // session: back.
        holds(["s-boot"], [ferried("s-carried", "3")]);
        clearIt();
        Sessions.restoring = { boot: "the-next" };
        holds(["s-boot"], []);
        steps.push(says());
        // Out, and Agents' row unmade as in a shell not yet opened: the
        // tray, which counts the sessions themselves, leaves it out too.
        holds(["s-boot"], [ferried("s-carried", "3")]);
        clearIt();
        agents.toReopen = null;
        steps.push(says());
        holds([], [ferried("s-carried", "3")]);
        steps.push(says());
        const there = [true, 2, 2, "2", "2 to do",
            "Sessions to Reopen \u00b7 1 more"];
        const out = [false, 1, 1, "1", "1 to do", "Sign In"];
        // The last of each is how often the last boot's were put off:
        // never, by Clear It or by u.
        const wanted = [there, out, out, there, there, out, there, out, there, there, out, out]
            .map(step => step.concat([0]));
        expect("Sessions to Reopen taken out of For You with d is off every count, Agents' row "
            + "made or not, the last boot's never put off by it, back on a session that "
            + "wasn't there, the same one offered anew, or on u",
            JSON.stringify(steps) === JSON.stringify(wanted), JSON.stringify(steps));
        now.givenLeaves({});
        holds([], []);
        Sessions.restoring = { boot: "the-last" };
        Sessions.lastBootPutOff = 0;
        WaitingOnYou.now = [];
    }

    // Every row Now makes for For You as Joel's to do offers inside a way to
    // do it and Save It for Later: a to-do, a session's plain ask, one with its
    // answers, a yes. Joel found a session's yes he could neither answer nor
    // put off on 16 Nov ("i can't get this highlighted notice to go away"),
    // so a row with answers offers each one, and each session's Save It for Later
    // puts off the ask it showed, though the session asked anew since. Rows
    // from other sources offer their own: Agents' sessions to reopen go by
    // Reopen or Forget and put off only the last boot's, and Sound's offer
    // by No Thanks. d on a to-do and on a row a source gives is Clear It,
    // whatever ending the row brought of its own, which stays an act
    // inside it; on an ask its session ends a reply on it is Clear It
    // too, and one served with answers or held by a panel in its
    // session's window says no ending, its row saying why and by which
    // word its Return goes.
    function everyAskHasAWayOut(forYou, toDo) {
        const since = "2026-11-17T07:00:00Z";
        const asks = (address, kind, said) => ({ address: address, title: `Session ${address}`,
            presence: { session: `s-${address}`, addresses: [], wants: { kind: kind, since: since,
                said: said } } });
        WaitingOnYou.now = [toDo("Sign In")];
        Sessions.wanting = [asks("WANTG", "question", "Which branch?"),
            asks("WANTH", "approval", "Run enable_a_backend_of_tools"),
            asks("WANTI", "question", "Push it?"),
            asks("WANTJ", "approval", "Run a held call")];
        agents.wants = {
            WANTH: { answers: { want: "approval@2026-11-17T07:00:00.000Z", own: false,
                choices: [{ value: "yes", label: "Yes", description: "", recommended: false },
                    { value: "no", label: "No", description: "", recommended: false }] } },
            WANTI: { answers: { want: "question@2026-11-17T07:00:00.000Z", own: true,
                choices: [{ value: "push", label: "Push", description: "",
                    recommended: true }] } }
        };
        Sessions.knowns = { WANTG: "WANTG question@1", WANTH: "WANTH approval@1",
            WANTI: "WANTI question@1", WANTJ: "WANTJ approval@1" };
        const putOff = act => /^verb:on:waiting:notNow:/.test(act.key)
            && typeof act.run === "function";
        const answer = act => act.key.startsWith("verb:on:waiting:answer:")
            && typeof act.run === "function";
        const does = act => !putOff(act)
            && (typeof act.run === "function" || typeof act.given === "function");
        const served = { "on:waiting:want:WANTH": 2, "on:waiting:want:WANTI": 1 };
        // What agents ask is Joel's to do as well, though its own kind.
        const doing = forYou().filter(row => ["do", "agent"].includes(row.forYou?.kind));
        // What each row lacks, so a red run says which half went missing.
        const lacks = doing.map(row => {
            const inside = typeof row.verbs === "function" ? row.verbs() : [];
            const answers = inside.filter(answer).length;
            return [row.key, inside.some(putOff) ? "" : "put off",
                inside.some(does) && answers === (served[row.key] ?? 0) ? "" : `do (${answers})`];
        }).filter(([, off, way]) => off !== "" || way !== "");
        expect("every row Now gives For You as Joel's to do has a way to do it and to put it off",
            JSON.stringify(doing.map(row => row.key).sort()) === JSON.stringify([
                "on:waiting:item:Sign In", "on:waiting:want:WANTG", "on:waiting:want:WANTH",
                "on:waiting:want:WANTI", "on:waiting:want:WANTJ"]) && lacks.length === 0,
            JSON.stringify([doing.map(row => row.key), lacks]));
        // Each session asks anew before Joel presses; he put off what he read.
        Sessions.knowns = { WANTG: "WANTG question@2", WANTH: "WANTH approval@2",
            WANTI: "WANTI question@2", WANTJ: "WANTJ approval@2" };
        for (const row of doing.filter(one => one.key.startsWith("on:waiting:want:"))) {
            row.verbs().find(putOff).run();
        }
        expect("each session's Save It for Later in For You puts off the ask its row showed",
            JSON.stringify(Sessions.putOffAsked.slice().sort()) === JSON.stringify([
                "WANTG WANTG question@1", "WANTH WANTH approval@1", "WANTI WANTI question@1",
                "WANTJ WANTJ approval@1"]),
            JSON.stringify(Sessions.putOffAsked));
        // Every row there answers d, by an ending said among what d reads
        // of it (Launcher's actionsOf) or by saying why it has none: a
        // plain ask's is Clear It, as a to-do's is, never Mark It Done,
        // and a row another source gives is given Clear It, which takes
        // it out until it says something new and u puts back (Joel,
        // 2026-12-06: rows "that are not removable"). An ask served with
        // answers says none: a clear can't close its question yet, so its
        // row says that, and that its Return steps in. One a panel in
        // its session's window holds says none either, and names its
        // Return by the row's own word, never a fixed one: a sentence
        // that said "goes there" named a key wrongly where Return
        // steps in (Y2YBTS, 2026-12-18).
        const breached = side => [{ row: { key: "given:plain", name: "Change Passwords",
            side: side, forYou: { kind: "do", source: "passwords" } },
            thing: { kind: "todo", ready: true } }];
        agents.forYou = breached("3 breached");
        const said = row => typeof row.verbs === "function" ? row.verbs() : [];
        const dReads = row => typeof row.operands === "function" ? row.operands() : said(row);
        const ending = row => dReads(row).find(act => act.act === "ending"
            && typeof act.run === "function") ?? null;
        const endings = forYou().filter(row => ["do", "agent"].includes(row.forYou?.kind))
            .map(row => `${row.key} ${ending(row)?.name ?? `none: ${row.unended} ${
                row.unendedVerb}`}`).sort();
        expect("every row that needs him in For You says an ending for d, or why it has none",
            JSON.stringify(endings) === JSON.stringify(["given:plain Clear It",
                "on:waiting:item:Sign In Clear It",
                "on:waiting:want:WANTG Clear It",
                "on:waiting:want:WANTH none: question in",
                "on:waiting:want:WANTI none: question in",
                "on:waiting:want:WANTJ none: guard go to"]),
            JSON.stringify(endings));
        const refused = forYou().find(row => row.key === "on:waiting:want:WANTH");
        root.same("dd on an ask served with answers says a clear can't close its question "
            + "yet, and names its Return's own word and ss as the ways on",
            Clears.said([now.waiting, now.waitingRows()[0]], [refused], row => rowEnds(row),
                Words.field.operators ?? {}),
            "a clear can't close its question from here yet \u00b7 \u21b5 in \u00b7 ss saves "
                + "it for later");
        const held = forYou().find(row => row.key === "on:waiting:want:WANTJ");
        root.same("dd on an ask a panel in its session's window holds says only that window "
            + "answers it, and names its Return by the row's own word",
            [held.unendedVerb === held.verb, Clears.said([now.waiting, now.waitingRows()[0]],
                [held], row => rowEnds(row), Words.field.operators ?? {})],
            [true, "only its window answers this \u00b7 \u21b5 go to \u00b7 ss saves it for "
                + "later"]);
        Sessions.putOffAsked = [];
        Sessions.clearsAsked = [];
        ending(forYou().find(row => row.key === "on:waiting:want:WANTG")).run();
        expect("d on a session's ask clears the ask its row showed, and saves none",
            JSON.stringify([Sessions.clearsAsked, Sessions.putOffAsked])
                === '[["WANTG WANTG question@2"],[]]',
            JSON.stringify([Sessions.clearsAsked, Sessions.putOffAsked]));
        Sessions.clearsAsked = [];
        Sessions.cleared = [];
        const givenRow = () => forYou().find(row => row.key === "given:plain") ?? null;
        const cleared = ending(givenRow());
        cleared.run();
        const gone = [givenRow() === null];
        // Its source gives it again, saying the same: it stays out.
        agents.forYou = breached("3 breached");
        gone.push(givenRow() === null);
        cleared.undo();
        gone.push(givenRow() === null);
        ending(givenRow()).run();
        gone.push(givenRow() === null);
        // It says something new, so it's back, and stays once it says the old again.
        agents.forYou = breached("4 breached");
        gone.push(givenRow() === null);
        agents.forYou = breached("3 breached");
        gone.push(givenRow() === null);
        expect("a given row cleared with d stays out while it says the same, u puts it "
            + "back, and one saying something new is back",
            JSON.stringify(gone) === "[true,true,false,true,false,false]", JSON.stringify(gone));
        // One with an ending of its own, as the safe word's stop brings
        // Resume, goes on d by Clear It all the same, and its own ending
        // is an act inside it that d never finds: d on its row resumed
        // every stopped session. So does one whose ending d alone read,
        // as Sound's offer says No Thanks plainly in its step.
        const ran = [];
        const leaves = { key: "given:ends", name: "The Safe Word", forYou: { kind: "do" },
            verbs: () => [{ key: "resume", name: "Resume", act: "ending", ends: "resume",
                lasts: true, run: () => ran.push("resume") }] };
        const apart = { key: "given:apart", name: "Choose by Ear", forYou: { kind: "do" },
            verbs: () => [{ key: "no", name: "No Thanks", run: () => ran.push("no") }],
            operands: () => [{ key: "no", name: "No Thanks", act: "ending", ends: "decline",
                run: () => ran.push("no") }] };
        // One whose own ending is a clear already, as a start that failed
        // drops what the agents daemon keeps of it, keeps that clear.
        const drops = { key: "given:drops", name: "A Start That Failed", forYou: { kind: "do" },
            verbs: () => [{ key: "its", name: "Clear It", act: "ending", ends: "clear",
                run: () => ran.push("dropped") }] };
        agents.forYou = [leaves, apart, drops]
            .map(row => ({ row: row, thing: { kind: "todo", ready: true } }));
        const brought = key => forYou().find(row => row.key === key) ?? null;
        const readBy = key => dReads(brought(key)).map(act => `${act.name} ${act.act ?? ""}`);
        expect("a given row with an ending of its own goes on d by Clear It, its own an act "
            + "inside it",
            JSON.stringify([readBy("given:ends"), readBy("given:apart")])
                === '[["Resume ","Clear It ending"],["No Thanks ","Clear It ending"]]',
            JSON.stringify([readBy("given:ends"), readBy("given:apart")]));
        // His fingers know d on each by what it used to do, so the foot
        // says what the clear didn't, by the row's own ending's word.
        const tells = [ending(brought("given:ends")).tells, ending(brought("given:apart")).tells];
        expect("the foot says the safe word's clear resumed nothing and Sound's declined "
            + "nothing",
            JSON.stringify(tells) === JSON.stringify([
                "cleared \u00b7 nothing resumed \u00b7 u brings it back",
                "cleared \u00b7 not declined \u00b7 u brings it back"]),
            JSON.stringify(tells));
        ending(brought("given:ends")).run();
        ending(brought("given:apart")).run();
        expect("and d on each clears its row and runs nothing the row brought",
            JSON.stringify([ran, brought("given:ends"), brought("given:apart")])
                === "[[],null,null]",
            JSON.stringify([ran, brought("given:ends")?.key, brought("given:apart")?.key]));
        const own = ending(brought("given:drops"));
        own.run();
        expect("a given row whose own ending is a clear keeps it for d, said as cleared",
            JSON.stringify([readBy("given:drops"), own.key, own.cleared, ran])
                === '[["Clear It ending"],"its",true,["dropped"]]',
            JSON.stringify([readBy("given:drops"), own.key, own.cleared, ran]));
        agents.forYou = [];
        now.givenLeaves({});
        now.clearedLeaves({});
        WaitingOnYou.now = [];
        Sessions.wanting = [];
        Sessions.knowns = {};
        Sessions.putOffAsked = [];
        agents.wants = {};
    }

    function remakesWhatChanged(toDo) {
        let ran = "";
        const lately = (source, who, act) => ({ entry: { mark: source }, piece: {
            present: true, active: true, group: "on", title: source, value: "",
            lately: source, came: [{ who: who, at: Date.now() - 60000 }],
            actions: [{ name: "Open It", run: act }, { name: "Mark It Read", run: () => {} }]
        } });
        const notice = id => ({ id: id, at: Date.now() - id * 60000, app: "Tester",
            summary: `Notice ${id}`, body: "said", glyph: 0xf0f3, hue: "program",
            read: id > 3, missed: false, readAt: id > 3 ? Date.now() - id * 60000 : null });
        const told = [];
        for (let id = 2; id <= 20; id++)
            told.push(notice(id));
        const session = (busy, said, digest) => ({ address: "WANTD", title: "Session D",
            told: digest, presence: { session: "s-d", addresses: [], busy: busy,
                wants: { kind: "question", said: said, since: "2026-11-10T12:00:00Z" } } });
        // Lately's places are fixed while the launcher is open, and none
        // leaves For You then, so these start shut, as Now hears it, and
        // say when it opens (openedAt).
        const wasOpenedAt = now.openedAt;
        now.openedAt = Number.POSITIVE_INFINITY;
        Facts.all = [lately("mail", "Ann", () => ran = "mail"), lately("slack", "Bo", () => {})];
        Notices.history = told;
        WaitingOnYou.now = [toDo("Sign In")];
        WaitingOnYou.later = [toDo("Renew It")];
        Sessions.wanting = [session(false, "Which?", "d1")];
        // Agents' sessions read beside the rest, and Now's own rows,
        // where what asks nothing of Joel stands.
        const inForYou = () => laid().reduce((all, row) => all.concat([row],
            row.key === "on:waitingOnYou:kind:agent" ? row.verbs() : []), []);
        const forYou = () => inForYou().concat(now.everything());
        const byKey = rows => rows.reduce((keyed, row) => Object.assign(keyed,
            { [row.key]: row }), {});
        // Mail, Slack and Desktop ask nothing of Joel, so they stand in
        // Now's own rows, not What Needs Me (Joel, 2026-11-19: "I almost
        // never know what I am supposed to do with it").
        const asksNothing = ["on:mail", "on:slack", "on:waiting:desktop"];
        const keysOf = rows => rows.map(row => row.key);
        expect("Mail, Slack and Desktop stand in Now's own rows, not For You",
            asksNothing.every(key => keysOf(now.everything()).includes(key)
                && !keysOf(inForYou()).includes(key)),
            JSON.stringify([keysOf(inForYou()), keysOf(now.everything())]));
        // They come right after the moment's, before every piece's group,
        // so what Joel reads first under the time is what came for him.
        const moment = now.momentAt(now.location).length;
        expect("Mail, Slack and Desktop come right after the moment's rows",
            JSON.stringify(keysOf(now.everything()).slice(1 + moment, 4 + moment).sort())
                === JSON.stringify(asksNothing.slice().sort()),
            JSON.stringify([moment, keysOf(now.everything())]));
        // A critical notice unread is one to do, so Desktop, which holds
        // it, stands in For You while it waits, and leaves Now's rows.
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: false }].concat(told);
        expect("a critical notice unread keeps Desktop in For You, and out of Now's rows",
            keysOf(inForYou()).includes("on:waiting:desktop")
                && !keysOf(now.everything()).includes("on:waiting:desktop")
                && now.leadsTo("notices")[0] === now.waiting
                && now.leadsTo("notices")[1].key === "on:waiting:desktop"
                && now.leadsTo("notices").length === 2,
            JSON.stringify([keysOf(inForYou()), now.leadsTo("notices").map(row => row.key)]));
        // What's on screen is reached the same way, through For You.
        expect("and Super+N with notices on screen goes through For You to them",
            now.leadsTo("onScreen").length === 2 && now.leadsTo("onScreen")[0] === now.waiting
                && now.leadsTo("onScreen")[1].key === "on:waiting:screen",
            JSON.stringify(now.leadsTo("onScreen").map(row => row.key)));
        // Read elsewhere while Joel looks, which Lately doesn't hold still,
        // it no longer waits, but Desktop keeps the place he found it in.
        now.openedAt = Date.now() - 1000;
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: true, readAt: Date.now(), readHow: "read on the phone" }]
            .concat(told);
        expect("a critical notice read while the launcher's open keeps Desktop in For You",
            keysOf(inForYou()).includes("on:waiting:desktop"), JSON.stringify(keysOf(inForYou())));
        // Withdrawn by its sender, or woken back onto the screen, it no
        // longer waits, but Desktop keeps the place Joel found it in until
        // the launcher closes, whatever moved the notice.
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: true, withdrawn: true, readAt: Date.now() }].concat(told);
        expect("a critical notice withdrawn while the launcher's open keeps Desktop in For You",
            keysOf(inForYou()).includes("on:waiting:desktop"), JSON.stringify(keysOf(inForYou())));
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: false }].concat(told);
        Notices.live = { "1": {} };
        expect("a critical notice woken onto the screen while it's open keeps Desktop in For You",
            keysOf(inForYou()).includes("on:waiting:desktop"), JSON.stringify(keysOf(inForYou())));
        now.openedAt = Number.POSITIVE_INFINITY;
        // Opened with its card up, Desktop stands in Now's rows. Once the
        // card's put away unread it waits, so Desktop comes into For You,
        // which counts it, but not while Joel stands inside Desktop or in
        // Now's own rows, where it would leave from under him.
        expect("a critical notice with its card up leaves Desktop in Now's rows",
            !keysOf(inForYou()).includes("on:waiting:desktop")
                && keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        const wasHeld = theLauncher.held;
        const nowStep = { row: { from: now, key: "on" } };
        // Opened while Now waits its turn to wake, it isn't shut, though it
        // hasn't opened yet, so a card put away then leaves Desktop where
        // Joel stands inside it.
        now.openingAt = Date.now();
        theLauncher.held = [nowStep,
            { row: { key: "on:waiting:desktop", forYou: { source: "desktop" } } }];
        Notices.live = {};
        expect("before Now wakes, a critical card put away inside Desktop leaves it there",
            !keysOf(inForYou()).includes("on:waiting:desktop")
                && keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        // Shut before Now wakes, it never opened, so Now itself puts Desktop
        // back where a shut launcher keeps it, for the next opening.
        now.asleep = true;
        theLauncher.open = false;
        expect("shut before Now wakes, Desktop goes back where a shut launcher keeps it",
            now.latelyPlaced.desktop === true, JSON.stringify(now.latelyPlaced));
        theLauncher.held = wasHeld;
        Notices.live = { "1": {} };
        now.asleep = false;
        theLauncher.open = true;
        now.openedAt = Number.POSITIVE_INFINITY;
        now.openedAt = Date.now();
        theLauncher.held = [nowStep,
            { row: { key: "on:waiting:desktop", forYou: { source: "desktop" } } }];
        Notices.live = {};
        expect("a critical card put away while Joel's inside Desktop leaves it in Now's rows",
            !keysOf(inForYou()).includes("on:waiting:desktop")
                && keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        theLauncher.held = [nowStep];
        expect("stepped back out onto Now's rows, Desktop still stands where he left it",
            keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(now.everything())));
        // The launcher asks a step's rows before it holds the step, so For
        // You lists Desktop on the first asking, not a refresh later.
        expect("and For You, asked as he steps into it, lists Desktop at once",
            keysOf(inForYou()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        // One step down another of Now's rows, - climbs back to Now's rows,
        // so Desktop stays there too.
        theLauncher.held = [nowStep, { row: { key: "on:mail", forYou: { source: "mail" } } }];
        expect("inside Mail, Desktop still stands in the Now rows - climbs back to",
            keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(now.everything())));
        const forYouStep = { row: { key: "on:waitingOnYou" } };
        theLauncher.held = [nowStep, forYouStep];
        expect("and once he steps into For You, Desktop is there, which counts it",
            keysOf(inForYou()).includes("on:waiting:desktop")
                && !keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        // Read inside Desktop before he steps into For You, the tray no
        // longer counts it, so nothing comes into For You for it.
        now.openedAt = Number.POSITIVE_INFINITY;
        Notices.live = { "1": {} };
        now.openedAt = Date.now() - 1000;
        theLauncher.held = [nowStep,
            { row: { key: "on:waiting:desktop", forYou: { source: "desktop" } } }];
        Notices.live = {};
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: true, readAt: Date.now(), readHow: "read" }].concat(told);
        theLauncher.held = [nowStep, forYouStep];
        expect("a critical notice read inside Desktop brings nothing into For You",
            !keysOf(inForYou()).includes("on:waiting:desktop")
                && keysOf(now.everything()).includes("on:waiting:desktop"),
            JSON.stringify([keysOf(inForYou()), keysOf(now.everything())]));
        // Found by name from home, For You is the one step held, its row
        // saying no source for it, so he stands under none of Now's own
        // rows: Desktop comes in there and stays once it has.
        now.openedAt = Number.POSITIVE_INFINITY;
        now.openedAt = Date.now() - 1000;
        theLauncher.held = [{ row: { key: "on:waitingOnYou" } }];
        Notices.live = { "1": {} };
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: false }].concat(told);
        Notices.live = {};
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: true, readAt: Date.now(), readHow: "read on the phone" }]
            .concat(told);
        expect("in For You found by name, Desktop stays once its notice is read elsewhere",
            keysOf(inForYou()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        theLauncher.held = wasHeld;
        now.openedAt = Number.POSITIVE_INFINITY;
        Notices.history = [{ id: 1, at: Date.now(), app: "power", summary: "Battery at 5%",
            urgency: "critical", read: true, readAt: Date.now() }].concat(told);
        expect("and once the launcher's shut, Desktop goes back to Now's rows",
            !keysOf(inForYou()).includes("on:waiting:desktop"),
            JSON.stringify(keysOf(inForYou())));
        // A critical one Slack's row holds is one to do in Slack's row, so
        // Slack's row stands in For You with it, and Desktop stays put.
        Notices.history = [{ id: 2, at: Date.now(), app: "Slack", summary: "Pager",
            urgency: "critical", read: false }].concat(told);
        expect("a critical notice Slack's row holds brings Slack's row, not Desktop, to For You",
            !keysOf(inForYou()).includes("on:waiting:desktop")
                && keysOf(inForYou()).includes("on:slack")
                && !keysOf(now.everything()).includes("on:slack")
                && now.leadsTo("notices").length === 1,
            JSON.stringify([keysOf(inForYou()), now.leadsTo("notices").map(row => row.key)]));
        // Slack's row is its piece's, which says acts of its own, and goes
        // on d there too: Clear It, the one ending among them, takes it
        // back to Now's rows and its notice off the count, and u undoes it.
        const slackActs = inForYou().find(row => row.key === "on:slack").operands();
        const slackClear = slackActs[slackActs.length - 1];
        const slackCounted = now.toDoCount;
        const slackWanted = ["Open It, Mark It Read, Clear It", 1, false, true, -1, true, 0];
        const slackSays = [slackActs.map(act => act.name).join(", "),
            slackActs.filter(act => act.act === "ending").length];
        slackClear.run();
        slackSays.push(keysOf(inForYou()).includes("on:slack"),
            keysOf(now.everything()).includes("on:slack"), now.toDoCount - slackCounted);
        slackClear.undo();
        slackSays.push(keysOf(inForYou()).includes("on:slack"), now.toDoCount - slackCounted);
        expect("Slack's row in For You goes on d by Clear It, off the count, and u puts it back",
            JSON.stringify(slackSays) === JSON.stringify(slackWanted),
            JSON.stringify(slackSays));
        // Slack's daemon answering, its notices stand for nothing in its
        // row, but a critical one still counts, so its row comes too.
        Facts.all = [lately("mail", "Ann", () => ran = "mail"), Object.assign(
            lately("slack", "Bo", () => {}), { piece: Object.assign(lately("slack", "Bo",
                () => {}).piece, { answers: true }) })];
        expect("a critical Slack notice while Slack's daemon answers brings Slack's row too",
            keysOf(inForYou()).includes("on:slack"), JSON.stringify(keysOf(inForYou())));
        Facts.all = [lately("mail", "Ann", () => ran = "mail"), lately("slack", "Bo", () => {})];
        Notices.history = told;
        expect("once it's gone, Slack's row goes back to Now's, and Super+N to Desktop there",
            !keysOf(inForYou()).includes("on:slack")
                && !keysOf(inForYou()).includes("on:waiting:desktop")
                && now.leadsTo("notices").length === 1
                && now.leadsTo("notices")[0].key === "on:waiting:desktop",
            JSON.stringify(now.leadsTo("notices").map(row => row.key)));
        expect("and Super+N with notices on screen goes straight to them, under Now",
            now.leadsTo("onScreen").length === 1
                && now.leadsTo("onScreen")[0].key === "on:waiting:screen",
            JSON.stringify(now.leadsTo("onScreen").map(row => row.key)));
        // The names it leads into, which the chords' places read without
        // making a row, are For You, the notices, what's on screen, the next
        // letter and Needs You, and a name it doesn't list leads nowhere.
        expect("Now leads into For You, the notices, what's on screen, the next letter and "
            + "Needs You, and nothing else",
            JSON.stringify(now.leadsInto)
                === JSON.stringify(["forYou", "notices", "onScreen", "next", "needsYou"])
                && now.leadsTo("weather") === null,
            JSON.stringify([now.leadsInto, now.leadsTo("weather")]));
        now.openedAt = wasOpenedAt;
        const first = byKey(forYou());
        const mail = first["on:mail"];
        let before = now.tally.rows;
        const again = byKey(forYou());
        expect("asked again with nothing changed, For You makes none of its rows",
            now.tally.rows === before && Object.keys(first).every(key => again[key] === first[key]),
            now.tally.rows - before);
        // A piece said anew as it was keeps its row, and its act runs the
        // piece as it is now.
        Facts.all = [lately("mail", "Ann", () => ran = "mail now"), lately("slack", "Bo",
            () => {})];
        before = now.tally.rows;
        const said = byKey(forYou());
        said["on:mail"].verbs()[0].run();
        expect("Mail said anew as it was keeps its row, and its act is Mail's as it is now",
            said["on:mail"] === mail && ran === "mail now", `${ran}, ${said["on:mail"] === mail}`);
        const waitingRow = now.waiting;
        // Counted from before it comes, since Now's own rows, where Desktop
        // stands, are made as it does.
        before = now.tally.rows;
        Notices.history = [notice(1)].concat(told);
        const came = byKey(forYou());
        const remade = Object.keys(came).filter(key => came[key] !== first[key]);
        expect("one notice arriving makes only Desktop's row again",
            now.tally.rows - before === 1 && JSON.stringify(remade)
                === JSON.stringify(["on:waiting:desktop"]) && now.waiting === waitingRow,
            JSON.stringify([now.tally.rows - before, remade]));
        const desktop = () => now.everything().find(row => row.key === "on:waiting:desktop")
            .verbs();
        desktop();
        before = now.tally.rows;
        desktop();
        expect("Desktop stepped into again makes none of its rows", now.tally.rows === before,
            now.tally.rows - before);
        // A session working, its want the same, is a shown-only change, its
        // digest unmoved: none of For You's rows, nor its count, hear it.
        const bands = now.forYouBands;
        before = now.tally.rows;
        Sessions.wanting = [session(true, "Which?", "d1")];
        expect("a session's shown-only move reaches none of For You's rows",
            now.tally.rows === before && now.forYouBands === bands && now.waiting === waitingRow,
            JSON.stringify([now.tally.rows - before, now.forYouBands === bands]));
        // Without a digest, it's told by what For You reads of it.
        Sessions.wanting = [session(false, "Which?")];
        const undigested = now.forYouBands;
        Sessions.wanting = [session(true, "Which?")];
        expect("and without a digest, by what For You reads of it",
            now.forYouBands === undigested, "its bands were made again");
        // With it the daemon's row serves the new ask, which the row is kept by.
        Sessions.wanting = [session(false, "Which one?", "d2")];
        agents.asked = { WANTD: "Which one?" };
        const asked = byKey(forYou())["on:waiting:want:WANTD"];
        agents.asked = {};
        expect("its want changed, its row says so",
            now.forYouBands !== undigested && asked?.name === "Session D"
                && asked !== first["on:waiting:want:WANTD"], JSON.stringify(asked?.name));
        // Needs You held inside For You, a to-do said otherwise, its count
        // the same, leaves For You's own row as it was, so Now asks once
        // the change is done whether what's held reads otherwise
        // (heldHears).
        theLauncher.open = true;
        theLauncher.held = [{ row: { from: now, key: "on" } },
            { row: { key: "on:waitingOnYou" } }, { row: { key: "on:waitingOnYou:menu:needs" } }];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        root.nowSaid = [];
        root.heldTimeRow = now.timeRow;
        root.heldRowWas = now.lastHeldRow;
        WaitingOnYou.now = [toDo("Sign In Again")];
        expect("a to-do said otherwise, its count the same, keeps For You's own row",
            now.waiting === waitingRow && root.nowChanged === 0, root.nowChanged);
    }

    // The notices moving, with For You held, aren't said outright as they
    // move, Now leaving them to For You's own ask: a session's notice updated
    // as its work turned just after Return into For You was drawn as
    // Return's act (seen on niri, 2026-11-18). This is where that's proven:
    // a case on niri laying a session's turn beside Return couldn't land
    // one within the launcher's 50 ms on a loaded builder, its turns heard
    // 150 to 520 ms after Return's work with the node itself held, so it
    // never reached the race (2026-11-24). Deeper, where the notices
    // themselves are shown, and with nothing held, they're said outright;
    // so too with Desktop or what's on screen held right under Now, where
    // Super+N leads with no critical notice waiting (round 7, F77), though
    // not with another of Now's rows there, Mail's (round 8, F80). What
    // isn't proven here is that For You's ask then draws them, nor that a
    // say put off a turn is none: each case reads what was said as the
    // notices move.
    function noticesWeighed(into) {
        const outright = (name, held, said) => {
            theLauncher.held = held;
            root.nowChanged = 0;
            root.nowMoved = "";
            now.noticesMoved("the notices' rows");
            expect(name, root.nowChanged === said
                && root.nowMoved === (said === 1 ? "the notices' rows" : ""),
                JSON.stringify([root.nowChanged, root.nowMoved]));
        };
        outright("For You held, the notices moving aren't said outright",
            into(now.waiting.verbs()), 0);
        // Nor in a For You found by its name from home, the first step
        // held, its row saying no source for it: said outright there, as
        // with nothing held, each was drawn as the key's act beside it.
        outright("nor with For You the first step held, as found by name from home",
            [{ row: { key: "on:waitingOnYou" }, rows: now.waiting.verbs() }], 0);
        // So too as Now hears them, by the notices' rows and history, not
        // only through noticesMoved: a handler that went round it would
        // say them outright again with For You held.
        // Each is first heard with nothing held, said outright by its own
        // words, so the silence held after it is the guard's and not a
        // move that never reached Now.
        const heardBy = (name, why, moves) => {
            for (const held of [[], into(now.waiting.verbs())]) {
                const said = held.length === 0 ? 1 : 0;
                theLauncher.held = held;
                root.nowChanged = 0;
                root.nowMoved = "";
                moves();
                expect(said === 1 ? `${name}, heard with nothing held` : name,
                    root.nowChanged === said && root.nowMoved === (said === 1 ? why : ""),
                    JSON.stringify([root.nowChanged, root.nowMoved]));
            }
        };
        heardBy("nor as their daemon says its rows moved", "the notices' rows",
            () => pastNotices.changed());
        heardBy("nor as their history moves", "the notices' history", () => {
            Notices.history = Notices.history.slice();
        });
        outright("held below For You, they are", into(now.waiting.verbs()).concat([
            { row: { key: "on:waiting:screen" }, rows: [] }]), 1);
        const underNow = key => [{ row: { from: now, key: "on" } },
            { row: { key: key }, rows: [] }];
        outright("held right under Now, what's on screen, they are",
            underNow("on:waiting:screen"), 1);
        outright("and Desktop right under Now, they are", underNow("on:waiting:desktop"), 1);
        outright("and Slack's notices right under Now, they are",
            underNow("on:waiting:slack"), 1);
        outright("but Mail right under Now, they aren't", underNow("on:mail"), 0);
        outright("as they are with nothing held", [], 1);
    }

    function heldHears() {
        // Told once by what Now compares, which says what moved. Now says
        // the notices' rows changed outright with nothing held, naming
        // nothing, and held asks them with For You's own, so their daemon
        // answering late is no second telling of For You: counting
        // every change read 2 on loaded builders (train run 23a23e5d and
        // three more, 16 and 17 November), as it does with the notices'
        // rows changed just after the case. A turn of the clock places the
        // time again, a tell as Now's own rows, which is set aside once.
        // Now compares what's held as it tells its own rows, reading For
        // You's rows then, so a turn told before For You's ask carries For
        // You's change and leaves the ask nothing to say (Provider.qml's
        // changedTo): a turn told alone stands for For You's tell when the
        // row held read otherwise as it was told. That shows what's held
        // moved, by the change or by the minute, since some of For You's
        // rows read by the clock, though not that For You asked. A For You
        // that never asks, or a change that never reached what's held, is
        // caught on every run the clock doesn't turn in; on one it does,
        // the turn draws what's held anew, as Joel would see.
        const moved = root.nowSaid;
        const told = moved.filter(said => said.why !== "");
        const turnedAt = told.findIndex(said => said.why === "its own rows" && said.retimed);
        const turned = turnedAt >= 0;
        const others = told.filter((said, at) => at !== turnedAt);
        const heard = (others.length === 1 && others[0].why === "the rows it holds")
            || (turned && others.length === 0 && told[turnedAt].heldMoved);
        expect("and For You held hears it once the change is done", heard,
            `${JSON.stringify(moved)} after ${root.tellWaitedFor} ms`);
        // Said last with nothing held, Now stepped into For You since
        // compares what For You shows, as the launcher made it stepping
        // in: Joel's journal timed For You drawn again as Return's act
        // after 73 of 81 steps into it (2026-11-15).
        const into = rows => [{ row: { from: now, key: "on" } },
            { row: { key: "on:waitingOnYou" }, rows: rows }];
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        theLauncher.held = into(now.waiting.verbs());
        now.changedTo(now.everything());
        expect("stepped into For You, a change that moves none of its rows says nothing",
            root.nowChanged === 0, root.nowChanged);
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        theLauncher.held = into([]);
        now.changedTo(now.everything());
        expect("and one whose rows differ from what For You shows says so",
            root.nowChanged === 1, root.nowChanged);
        // Each change says what moved while it's heard, and nothing once
        // it's said, so a change said outright names none.
        expect("saying it was the rows For You holds",
            root.nowMoved === "the rows it holds as it stepped", root.nowMoved);
        expect("and nothing once said", now.changedWhy === "", now.changedWhy);
        // Found by its name from home, For You is the first step held and
        // no step is Now's own, so it's asked what it holds there as it is
        // under Now's own rows: compared with what the launcher shows as
        // it stepped in, saying nothing where that reads the same.
        const byName = rows => [{ row: { key: "on:waitingOnYou" }, rows: rows }];
        const steppedByName = rows => {
            theLauncher.held = [];
            now.changedTo(now.everything());
            root.nowChanged = 0;
            root.nowMoved = "";
            theLauncher.held = byName(rows);
            now.changedTo(now.everything());
            return [root.nowChanged, root.nowMoved];
        };
        same("so too stepped into For You by its name from home: nothing said where its "
            + "rows read as shown, and where they differ, that the rows it holds moved",
            [steppedByName(now.waiting.verbs()), steppedByName([])],
            [[0, ""], [1, "the rows it holds as it stepped"]]);
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowMoved = "";
        now.changedTo([]);
        expect("a change with nothing held says its own rows moved",
            root.nowMoved === "its own rows", root.nowMoved);
        now.changedTo(now.everything());
        theLauncher.held = into([]);
        root.nowMoved = "";
        now.changedTo([]);
        expect("and stepped in, one moving its own rows says so",
            root.nowMoved === "its own rows as it stepped", root.nowMoved);
        // For You held, one of Now's other rows moving is drawn nowhere,
        // so it's no key's act: a session's work turning just after Return
        // was timed as Return's (seen on niri, 16 November).
        const another = { key: "on:another", name: "Another" };
        const said = (name, changes, unseen) => expect(name,
            root.nowChanged === changes && root.nowUnseen === unseen,
            JSON.stringify([root.nowChanged, root.nowUnseen]));
        const forYouAs = made => now.everything().map(row => row.key === "on:waitingOnYou"
            ? Object.assign({}, row, made) : row);
        // For You the first step held, found by its name: what it holds
        // moving, its own line the same, is said as the rows it holds,
        // and another of Now's rows moving as shown nowhere, as under
        // Now's own rows below.
        theLauncher.held = byName(now.waiting.verbs());
        now.changedTo(now.everything());
        root.nowChanged = 0;
        root.nowMoved = "";
        now.changedTo(forYouAs({ verbs: () => [] }));
        same("found by its name, what For You holds moving, its own line the same, is said "
            + "as the rows it holds, and shown",
            [root.nowChanged, root.nowMoved, root.nowUnseen], [1, "the rows it holds", false]);
        now.changedTo(now.everything());
        now.changedTo(now.everything().concat([another]));
        said("and another of Now's rows moving there says none of it is shown", 3, true);
        theLauncher.held = into(now.waiting.verbs());
        now.changedTo(now.everything());
        root.nowChanged = 0;
        now.changedTo(now.everything().concat([another]));
        said("For You held, another of Now's rows moving says none of it is shown", 1, true);
        expect("and not unseen once said", !now.changedUnseen, "it stayed unseen");
        now.changedTo(forYouAs({ name: "For You Renamed" }));
        said("but For You's own line moving is shown", 2, false);
        now.changedTo(now.everything());
        said("as is For You put back", 3, false);
        now.changedTo(forYouAs({ verbs: () => [] }));
        said("and what For You holds moving, its own line the same", 4, false);
        now.changedTo(now.everything());
        // A held row gone from the rows is never unseen, since what the
        // launcher draws for it can't be read: Windows' agents' fold isn't
        // among its things, and its keys' acts went untimed.
        now.changedTo(now.everything().filter(row => row.key !== "on:waitingOnYou"));
        said("For You gone from Now's rows is shown", 6, false);
        // This one pins the guard: the change before left nothing held to
        // compare with, so a gone row read as "" would match it.
        now.changedTo(now.everything().filter(row => row.key !== "on:waitingOnYou")
            .concat([another]));
        said("and so is a change after, while it's still gone", 7, false);
        // Stepping, what For You holds is compared with what the launcher
        // made as it stepped, and its own line with what it read before.
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        theLauncher.held = into(now.waiting.verbs());
        now.changedTo(now.everything().concat([another]));
        said("stepped into For You, another row moving says none of it is shown", 1, true);
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        theLauncher.held = into(now.waiting.verbs());
        now.changedTo(forYouAs({ name: "For You Renamed" }).concat([another]));
        said("but For You's own line moving as it's stepped into is shown", 1, false);
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        theLauncher.held = into([]);
        now.changedTo(now.everything().concat([another]));
        said("as is what it holds differing from what the launcher made", 1, false);
        theLauncher.held = [];
        now.changedTo(now.everything());
        root.nowChanged = 0;
        now.changedTo(now.everything().concat([another]));
        said("with nothing held, any row moving is shown", 1, false);
        const gone = () => now.everything().filter(row => row.key !== "on:waitingOnYou");
        now.changedTo(gone());
        root.nowChanged = 0;
        theLauncher.held = into(now.waiting.verbs());
        now.changedTo(gone().concat([another]));
        said("stepped into For You while it's gone, another row moving is shown", 1, false);
        // For You's rows are asked once a change, held or stepped into:
        // waitingRows() is costly, and two asks could read across a turn.
        let asks = 0;
        const counted = forYouAs({ verbs: () => {
            asks += 1;
            return now.waiting.verbs();
        } });
        now.changedTo(now.everything());
        asks = 0;
        now.changedTo(counted);
        expect("For You held, a change asks what it holds once", asks === 1, asks);
        theLauncher.held = [];
        now.changedTo(now.everything());
        theLauncher.held = into(now.waiting.verbs());
        asks = 0;
        now.changedTo(counted);
        expect("and stepped into, once too", asks === 1, asks);
        noticesWeighed(into);
        theLauncher.held = [];
        Facts.all = [];
        Notices.history = [];
        WaitingOnYou.now = [];
        WaitingOnYou.later = [];
        Sessions.wanting = [];
    }
}
