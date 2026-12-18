// The line Joel says something on from anywhere, on Super+S: one frame a step inside the top
// of the focused screen, over the furniture of his windows (a browser's tabs, a terminal's
// oldest lines) rather than what he's reading, its typing the hero (Joel, 2026-11-13: "so many
// padding issues, no room to type"). What's typed wraps at a whole word, a line at a time,
// never scrolling off its start. Under it, quiet, who hears it, the void, which passes each
// line to whoever owns it, and the window it's said over, which goes with the words for the
// void to route it by (QCXZEB, 2026-11-13 [ae5dfdb6]). Return sends it and the line stays up:
// under a hairline, his last three lines, newest first, each with whom it waits on until
// every answer comes, all in this frame and never on a card elsewhere (VKCF3Z, 2026-11-13
// [092d52ca]; WCJQSG [cf8639ab]). Put away first, the answers wait here for its next opening. Where the void can undo what it did,
// :take in normal takes it back, the foot naming it while it's offered. It opens in insert;
// Escape gives normal and never puts it away; the chord again does, or :q, the words kept, as
// a switch keeps them (Drafts.qml). TalkLine.js says what it says and sends. Long because the
// typing, its modes, the foot and the lines that wait on answers share one frame's keys and
// focus, so splitting them would pass the same few states between files on every key.
pragma ComponentBehavior: Bound
import qs
import Quickshell
import Quickshell.Io
import Quickshell.Wayland
import QtQuick
import KeyTimes
import "Asks.js" as Asks
import "Columns.js" as Columns
import "HeardOf.js" as HeardOf
import "TalkColon.js" as Colon
import "TalkLine.js" as Said
import "TalkOver.js" as Over
import "TalkStarts.js" as Starts
import "TalkThread.js" as Thread
import "TalkVoid.js" as Void
import "TalkWhere.js" as Where
import "When.js" as When
import "launcher/Cloud.js" as Cloud

Scope {
    id: root

    // The launcher, whose drafts it keeps and whose Agents it says through.
    required property var launcher
    // Whether it's up, and on which screen: the one focused as the chord came.
    property bool up: false
    // The sessions are told as the line takes the keys and as it gives
    // them back, for a guard on where his keys are (Sessions.keysWent)
    // and since no window shows him a session while it has them
    // (Sessions.focusShows).
    onUpChanged: {
        if (up)
            Sessions.layerTook("the talk line");
        else
            Sessions.layerLeft("the talk line");
    }
    property var screen: null
    // Who hears it, `{ to, name }`: the void, or null while none stands at Agents' top.
    property var hears: null
    // What goes with a line of the window it's said over (TalkLine.js's attached), read as
    // it comes up; the session in it comes a moment later, from the agents daemon.
    property var window: null
    property var session: null
    // A reply in an open thread is about its thread, so it takes only what's attached by
    // hand, never the window it's said over.
    readonly property var rows: Said.attached({
        window: root.thread === null ? root.window : null,
        session: root.thread === null ? root.session : null,
        tab: root.thread === null ? root.tab : null,
        registers: root.registers
    })
    // The rows shown of them under a hairline before it's sent, the window
    // left to a tab or a session that already names it (TalkLine.js).
    readonly property var shownRows: Said.shownRows(rows)
    // What Ctrl+R * and Ctrl+R + attached, the selection and the clipboard
    // as Vim names its registers, kept with the words until they're sent.
    property var registers: []
    // The tab in front of the Chrome window it's said over, as the programs daemon answers
    // it (askTab), or null.
    property var tab: null
    // The talks Returns in this shell began (TalkLine.js's begun), newest first, as each goes.
    property var saidHere: []
    // Every line the line shows: those said here and those the void keeps, which outlive the
    // shell, lines still open first (TalkLine.js's gathered); and the first, or null before
    // any, which :take acts on.
    // A reply is its thread's, never a line of its own, so it's kept out of them before any
    // is keyed, which would give it a line's routing (TalkThread.js's threadKeyOf).
    readonly property var talks: Said.gathered(
        saidHere.filter(one => Thread.threadKeyOf(one.sent) === ""),
        servedLines.filter(one => Thread.threadKeyOf(one.sent) === "").concat(programLines),
        listed,
        { seen: seen, keep: [Thread.heldOf(openedHeld), Thread.heldOf(pickedHeld)] })
    readonly property var servedLines: heard.filter(one => !Said.unanswered(one))
        .map(one => Said.fromServed(hears.to, one))
    // The lines a program did at his Return and no session heard (askVoid), read back
    // from the void's own record, where the program wrote each as he said it, so they
    // outlive the shell as the void's talks do (TalkVoid.js's lines).
    readonly property var programLines: hears === null ? [] : Void.lines(hears.to, events)
    // The replies said here and those the void keeps, which their threads show.
    readonly property var replies: saidHere.concat(servedLines)
        .filter(one => Thread.threadKeyOf(one.sent) !== "")
    readonly property var talk: talks.length > 0 ? talks[0] : null

    // How many of each line's answers he has seen, by its key in the void's day file, kept
    // on disk so a restart shows again only what he hasn't; written as the line is put away,
    // what it showed then being what he saw (WCJQSG [a2eb9575]).
    property var seen: ({})
    FileView {
        id: seenFile
        path: Quickshell.statePath("talk-line-seen.json")
        blockLoading: true
        printErrors: false
    }
    Component.onCompleted: seen = Said.seenIn(seenFile.text())

    TalkLineMark {
        up: root.up
    }
    function sawShown() {
        const after = Said.seenAfter(seen, talks, events, Date.now());
        if (JSON.stringify(after) === JSON.stringify(seen))
            return;
        seen = after;
        seenFile.setText(JSON.stringify(after));
    }
    // Whether the command line has the keys, in the field's place.
    property bool commanding: false
    // What's typed on the line is kept under its own name until it's sent.
    readonly property string key: "line"
    readonly property var words: Words.of("agents:line")
    readonly property var said: words.said ?? {}
    // Who hears a line said here, as the foot names it: the void, and on which realm,
    // wherever the shell's record names the one a line typed here speaks to, so nothing
    // that isn't that realm's is said here by surprise (Y2YBTS, 2026-12-17 [4c2abebf]).
    readonly property string hearer: Void.hearer(said, Sessions.realmSpokenTo)
    // The line with a thread open, whose hint asks for a reply.
    readonly property var inThread: Words.of("agents:line", "thread")
    readonly property string takes: String(Words.of("verb:agent:take-back").name ?? "")

    function agents() {
        return launcher.collections.find(one => one.settings.name === "agents") ?? null;
    }

    // Agents opens the line from the void's row, so it's told which line is this one.
    Binding {
        target: root.agents()
        property: "line"
        value: root
        when: root.agents() !== null
    }

    // Brought up from a row rather than its chord, and left up where it already is.
    function open() {
        if (!up)
            toggle(-1);
    }

    // Brings the line up for a mycelium: link, which holds Joel's first keys back as
    // Prompt.qml's linked says; false where it was up already, which a link leaves alone.
    function openLinked() {
        if (up)
            return false;
        toggle(-1);
        prompt.linked();
        return true;
    }

    // `chord` is when launcher-say ran for it, on the wall clock in ms, or -1 where it didn't
    // say, as qs ipc doesn't.
    function toggle(chord) {
        if (up) {
            putAway();
            return;
        }
        // Read once, as the line comes up, in a function rather than a binding, so there's
        // nothing for a notify to update.
        const after = surface.FramePresentation.framesBegun; // qmllint disable stale-property-read
        const now = KeyTimes.now();
        timing = { heard: now, late: chord > 0 ? Math.max(0, Date.now() - chord) : -1,
            after, asking: Asks.askingSince(timing, now) };
        bringUp();
        surface.FramePresentation.ask();
    }

    // From its chord to niri presenting its first frame up, held to Joel's 50 ms (VKCF3Z,
    // e8b4139e), said once each time it comes up; null once said.
    property var timing: null
    function presented(frame, at) {
        if (timing === null)
            return;
        if (frame <= timing.after) {
            surface.FramePresentation.ask();
            return;
        }
        const shown = Math.round(at - timing.heard);
        const late = timing.late;
        console.info(late < 0 ? `talk line: up ${shown} ms after it was asked`
            : `talk line: up ${shown + late} ms after its chord, heard ${late} ms in`);
        timing = null;
    }

    function bringUp() {
        screen = launcher.focusedScreen;
        const from = agents();
        hears = from?.voidOf() ?? null;
        window = null;
        commanding = false;
        whereAsked = false;
        picked = -1;
        openedHeld = "";
        nerdy = false;
        const kept = launcher.drafts.kept(key);
        prompt.text = kept.text;
        up = true;
        prompt.take();
        prompt.typing();
        if (kept.text !== "")
            prompt.caretTo(kept.caret);
        look();
    }

    // The window it's said over, read again while it's up as niri says more of it, since a
    // window opened a moment before the chord may not be listed yet, nor its title said.
    // Once the line's layer has the keys niri says no window has them, which leaves the
    // window it was said over as it was.
    // Opened again the moment it was put away, niri may not have given that window the keys
    // back yet, so it's said over the window it was last, while niri still lists it.
    // It's read again as its title, its own title or its program changes, the last two as
    // the windows daemon names them (core #4242).
    function look() {
        const id = Niri.focused ?? (window === null ? lastOver : null);
        const focused = id === null ? null : Niri.windows[id] ?? null;
        if (focused === null && window !== null)
            return;
        if ((focused?.id ?? null) === (window?.id ?? null)
            && lookedAs(focused) === looked)
            return;
        const asked = (focused?.id ?? null) !== (window?.id ?? null);
        window = focused;
        if (focused !== null)
            lastOver = focused.id;
        looked = lookedAs(focused);
        if (!asked)
            return;
        session = null;
        unnamedOver = false;
        agents()?.sessionIn(focused?.id ?? null, found => {
            if (!root.up || (root.window?.id ?? null) !== (focused?.id ?? null))
                return;
            const over = Over.overOf(found, () => root.shownIn(focused));
            root.unnamedOver = over.unnamed;
            root.session = over.session;
            if (over.refused)
                root.shapeRefused();
        });
    }
    // The daemon named the window's session by what is no address's shape, which the
    // journal couldn't tell from a window that's nobody's (a council, 2026-12-10): said
    // by count and never by the address, which is a session's writing.
    property int shapesRefused: 0
    function shapeRefused() {
        shapesRefused += 1;
        console.warn("talk line: the daemon named a window's session by no address's shape, "
            + `${shapesRefused} so far while this shell ran; the shell's own reading stands in`);
    }
    // The session `window` shows where the daemon names none for it, as it names none
    // for a cell on another machine or for the portal's once he has moved to another
    // cell inside (TalkOver.js): the one whose own window it is, else the one the node
    // says is joined from that window's kitty, or null. Nobody until the windows daemon
    // has answered (windowsUnheard), as TalkOver.js says why. The sessions' own first
    // hearing needs no wait, there being none to read before it; a list that comes in
    // parts after it can leave one where two would stand until the second comes, and
    // it's read again then.
    function shownIn(window) {
        return Over.named(Over.shownIn(window, { sessions: Sessions.running,
            windows: Object.values(Niri.windows), pidOf: socket => Sessions.kittyPid(socket),
            isPortal: named => Sessions.aPortalsName(named), unheard: windowsUnheard }));
    }
    // Whether the windows daemon has yet to answer, so no session's own window is known.
    readonly property bool windowsUnheard: Sessions.windowsFrom.answered !== true
    onWindowsUnheardChanged: readAgain()
    // Whether the daemon named none for the window the line is over, so its session is
    // the shell's own reading: read once, as the daemon answered, a line brought up
    // before the node said a join, or as the portal moved, stayed nobody's or the cell
    // just left's for as long as it was up (a council, 2026-12-09). It's read again as
    // the sessions, the windows daemon's first answer or niri's windows move, and kept
    // as it was where that reads the same session by the same name (TalkOver.js's
    // keptOver), so the rows over the line aren't made again for nothing.
    property bool unnamedOver: false
    function readAgain() {
        if (!up || !unnamedOver || window === null)
            return;
        const read = Over.keptOver(session, shownIn(window));
        if (read !== session)
            session = read;
    }
    Connections {
        target: root.up ? Sessions : null
        function onRunningChanged() {
            root.readAgain();
        }
    }
    property string looked: ""
    function lookedAs(window) {
        return JSON.stringify([window?.title ?? "", window?.named ?? "", window?.program ?? ""]);
    }
    property var lastOver: null

    Connections {
        target: root.up ? Niri : null
        function onFocusedChanged() {
            root.look();
        }
        function onRevisionChanged() {
            root.look();
        }
        function onWindowsChanged() {
            root.look();
            root.readAgain();
        }
    }

    // The tab in front of a Chrome window, asked of the programs daemon by niri's id for the
    // window as the line comes up over it, or as it's said over another, over a connection
    // held only while it's up over one, so it reads Chrome's tabs for nothing else. The
    // daemon matches the window's title to its front tab and answers none on a tie (FEH1HE,
    // core #4190). The tab stands while the window does, so a title the window changes as
    // it loads leaves the row as it was rather than dropping it to ask again.
    readonly property string browser: "google-chrome"
    readonly property bool browsing: up && (window?.app_id ?? "") === browser
    Daemon {
        id: fronts
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/daemons/programs.sock`
        kind: "front"
        live: false
        connects: root.browsing
        onWireChanged: root.askTab()
    }
    onBrowsingChanged: askTab()
    onWindowChanged: askTab()
    function askTab() {
        const over = window?.id ?? null;
        if (!browsing || over === null) {
            tab = null;
            return;
        }
        if (tab !== null && tab.window === over)
            return;
        tab = null;
        if (fronts.wire === null)
            return;
        fronts.find({ ask: "get", keys: [Said.tabKey(browser, over)] }, answer => {
            if (root.browsing && (root.window?.id ?? null) === over)
                root.tab = Said.tabFrom(answer, root.browser, over);
        });
    }

    // The selection, read from the clipboard's history only as Ctrl+R * asks for it and
    // never kept but as what's attached, as On the Selection reads it (OnSelection.qml),
    // over a connection held only while the line is up.
    Daemon {
        id: selection
        socket: `${Quickshell.env("XDG_RUNTIME_DIR")}/clipboard-history.sock`
        kind: "selection"
        live: false
        connects: root.up
    }

    // Ctrl+R and a register: * attaches the selection, + the clipboard, each a row; any
    // other attaches nothing.
    function attach(name) {
        if (name === "+") {
            registers = Said.registered(registers, name, Copied.text, said);
            return;
        }
        if (name !== "*")
            return;
        selection.find({ ask: "get", keys: ["selection:primary"] }, answer => {
            const record = (answer?.records ?? []).find(one => one?.key === "selection:primary");
            if (record !== undefined)
                root.registers = Said.registered(root.registers, name, record.text, root.said);
        });
    }

    function putAway() {
        refused = "";
        if (up)
            sawShown();
        launcher.drafts.flush();
        // An ask left open goes with the line, or the foot still asked where at its next
        // opening and the next : let go resumed as the ask does (a council, 2026-12-10).
        commanding = false;
        whereAsked = false;
        whereKept = null;
        prompt.unlinked();
        up = false;
    }

    // Return: the words go to the void with what's attached, and the line stays up, saying
    // under them how the talk stands; in an open thread they go as its reply, which the
    // thread shows as they go. Nobody to hear it keeps the words on the line, as does a
    // thread the void hasn't written yet, which has no key to reply to.
    function send() {
        const text = prompt.text.trim();
        const replyTo = thread?.key ?? "";
        if (text === "" || hears === null || (thread !== null && replyTo === ""))
            return;
        const sent = thread === null ? Said.said(text, rows)
            : Thread.replying(replyTo, Said.said(text, rows));
        if (starts) {
            if (start === null && Where.waits(startAhead)) {
                // Kept as the line stood, the session under it and where that worked
                // among it, so it's taken up for these words alone and at the place
                // they'd have begun at as he pressed (TalkWhere.js's becomes). And the
                // places are asked for, since the wait is for them and the ask made as
                // the start first stood may have failed since.
                console.info("talk line: a start typed here waits for the places to be heard");
                whereKept = { text, sent, to: hears.to, at: session?.to ?? "", over: session,
                    worked: worksAt(session), own: JSON.stringify(registers) };
                wherePatience.restart();
                agents()?.askPlaces(true);
            } else if (start === null && Where.asks(startAhead, startPlaces)) {
                askWhere();
            } else {
                begin(text, sent);
            }
            return;
        }
        // Done by a program at his Return, with no session's turn before he's told which
        // cell has it (askVoid, voidSaid): a line goes to the live cell that claims it or
        // starts one, and a reply to whoever has its thread. His words as the line shows
        // them, and as a cell begun for them would be seeded, are kept as he pressed.
        const at = Date.now();
        const kept = { to: hears, at, text, sent, reply: thread !== null,
            seed: Said.said(text, Starts.seedRows(shownRows)), over: session,
            worked: worksAt(session) };
        saidHere = [Object.assign(Said.begun(hears.to, text, sent, at), { asking: true })]
            .concat(saidHere);
        askVoid(kept.reply ? "reply" : "say", kept.reply
            ? { line: replyTo, text: Said.said(text, rows), at, hears: hears.to }
            : { text: sent, at, hears: hears.to }, became => root.voidSaid(kept, became));
        voidPatience.restart();
        registers = [];
        prompt.clear();
        if (thread !== null)
            Qt.callLater(() => threadView.scroll(Infinity));
    }

    // Asks the agents daemon's `void` what a line `does` (TalkVoid.js's asked), which runs
    // the harness's program for it and answers in a second or so (modules/agents/src/
    // void.rs); `then` is given what became of it (TalkVoid.js's became), with no daemon
    // to ask too. Asked of the daemon's rows link itself: Agents has nothing to add.
    function askVoid(does, fields, then) {
        const daemon = agents()?.rowsKind ?? null;
        if (daemon === null)
            then(Void.became(null));
        else
            daemon.ask(Void.asked(does, fields), answer => then(Void.became(answer)));
    }

    // Words that went nowhere, as those for a session this machine only hears of do
    // (HeardOf.js): the line said here that is `mine` says where they are said instead,
    // under his words, and where the line he types on is empty `text` is laid back on it,
    // whole, its caret at its end, and kept as typed. Where he has typed on since, his
    // words stand whole in that line under the one he types, and nothing he types is
    // written over.
    function laidBack(mine, text, to) {
        const why = agents()?.keptSaid(to) ?? "";
        saidHere = saidHere.map(one => mine(one) ? Void.failed(one, why) : one);
        if (text === "" || prompt.text !== "")
            return;
        prompt.text = text;
        prompt.caretTo(text.length);
        launcher.drafts.typed(key, text, text.length);
    }

    // Words said here to the session at `to` that its node refused after they went, the
    // session come to live where none reach it (Sessions' refusedAfar): each line said
    // here that sent them says `why` under his words, where they are kept and read
    // (Agents' refusedAfar keeps them as that session's), rather than standing as sent.
    function refusedAfar(to, sent, why) {
        const mine = one => String(one.to).toUpperCase() === to && one.sent === sent
            && one.asking !== true;
        if (saidHere.some(mine))
            saidHere = saidHere.map(one => mine(one) ? Void.failed(one, why) : one);
    }

    // What became of a line said here (`kept`, as send kept it): held by the cell the
    // program sent it to, which the line then names; claimed by none, so a cell is
    // started for it, his words its seed (beginVoid); or, the program not there or
    // failing before it did anything, said to the void's session as every line was,
    // which the journal counts by the program's code and never his words. One that may
    // have gone with nothing saying so is said to no one else, and says that. A line
    // whose asking was given up on (voidPatience) hears nothing of a late answer.
    function voidSaid(kept, became) {
        const mine = one => one.since === kept.at && one.asking === true;
        if (!saidHere.some(mine))
            return;
        const now = made => saidHere = saidHere.map(one => mine(one) ? made(one) : one);
        if (became.road === "session") {
            console.warn(`talk line: a line wasn't done by the void's program (${became.code}); `
                + "it's said to the void's session");
            // A session this machine only hears of is said nothing (Agents' say): the
            // words went nowhere, and are laid back here.
            if (agents()?.say(kept.to, kept.sent, true) === HeardOf.STAYS) {
                laidBack(mine, kept.text, kept.to.to);
            } else {
                now(Void.passed);
                launcher.drafts.sent(kept.to.to, kept.sent);
            }
        } else if (became.road === "none") {
            console.warn("talk line: the void's program gave no answer of a line in time");
            now(one => Void.failed(one, said.unsaid));
        } else if (kept.reply) {
            // Its thread shows it as his until the record does (TalkThread.js's pendingOf).
            console.info("talk line: a reply went to the cell that has its thread");
            now(Void.passed);
        } else if (became.went.went === "unheld") {
            console.info("talk line: no cell claims a line; one is started for it");
            now(one => Void.unheld(one, became.went, said));
            voidStarts = voidStarts.concat([Object.assign({ line: String(became.went.line),
                under: String(became.went.as ?? "") }, kept)]);
            beginVoid();
        } else {
            console.info(`talk line: a line is ${became.went.went}, by `
                + `${JSON.stringify(became.went.address ?? "")}, `
                + `${Date.now() - kept.at} ms after his Return`);
            now(one => Void.held(one, became.went));
        }
    }
    // The daemon answers within its own patience for the program, 20 s; should it go
    // without answering, as in a switch, a line still asking then says it may not have
    // gone rather than waiting on the void for good.
    Timer {
        id: voidPatience
        interval: 30000
        onTriggered: {
            const late = one => one.asking === true && Date.now() - one.since >= 25000;
            if (root.saidHere.some(late))
                root.saidHere = root.saidHere.map(one => late(one)
                    ? Void.failed(one, root.said.unsaid) : one);
            if (root.saidHere.some(one => one.asking === true))
                restart();
        }
    }

    // The lines no cell claimed that wait their turn to start one, oldest first, each as
    // send kept it with its key in the void's record (`line`): Agents starts one at a
    // time, so a second said while the first starts begins once that one is told.
    property var voidStarts: []
    // Starts a cell for the oldest of them, where no start is under way: in the cloud,
    // seeded with his words as the line showed them, and at no place, since he said
    // nothing of starting and the cell clones what its work needs (mycelium's sprout,
    // which begins one named no place in a folder of its own; Joel, 2026-12-10: "it is
    // possible that I will something need to sprout something with no repo associated
    // with it"). By the same guard as a start typed here: only his own Return starts
    // anything, and this is its Return, a second on (Sprouting.js's fromJoel).
    function beginVoid() {
        if (start !== null || voidStarts.length === 0)
            return;
        const next = voidStarts[0];
        voidStarts = voidStarts.slice(1);
        start = { to: next.to, since: next.at, text: next.text, sent: next.sent,
            seed: next.seed, over: next.over, worked: next.worked, ahead: null, asked: false,
            held: "", machine: "", line: next.line, under: next.under };
        agents()?.askOffers(true);
        startPatience.restart();
        askStart();
    }

    // Whether what's typed begins a start (TalkStarts.js), which Return starts as a cell of
    // his own rather than saying it to the void; never a reply in a thread, which is its
    // thread's. The foot says so while it stands, so no start is a silent guess and any
    // other line goes to the void as it always did (KP0L6A [e180cbb8]). What the cloud
    // offers and the places a start may name are asked for as one first stands, since its
    // Return needs both and a provider's program may take half a minute to say.
    readonly property bool starts: up && thread === null && hears !== null
        && Starts.begins(prompt.text)
    onStartsChanged: {
        if (!starts)
            return;
        agents()?.askOffers();
        agents()?.askPlaces(true);
    }
    // Whether what's typed names a thing to start, a start or a line that asks and is the
    // void's (TalkStarts.js's names). The places are asked for over the second too, since
    // which word the foot says a colon goes after turns on what they list.
    readonly property bool startNamed: up && thread === null && hears !== null
        && Starts.names(prompt.text)
    onStartNamedChanged: {
        if (startNamed && !Starts.begins(prompt.text))
            agents()?.askPlaces(true);
    }
    // What the foot says over a line that names a thing to start yet asks, which is the
    // void's (TalkColon.js's saidAsking), "" over any other: so a task that only bears a
    // mark is seen to go to the void before his Return, and the word a colon after would
    // start it by, at the place it puts, where there is one and the start would begin
    // somewhere (startsSomewhere). The places count as heard as a start's own foot counts
    // them (TalkColon.js's heard).
    readonly property string asksVoid: startNamed && !starts
        ? Colon.saidAsking(prompt.text, said, { wheres: startRows, zones: startZones,
            cut: agents()?.startPlacesCut === true, heard: placesHeard,
            begun: tried => startsSomewhere(tried) }) : ""
    readonly property bool placesHeard: agents() !== null
        && Colon.heard({ places: agents().startPlaces.length,
            asking: agents().startPlacesAsking,
            asked: agents().startPlacesAsked || placesAnswered,
            unlisted: agents().startPlacesUnlisted })
    // Whether a start of the words `tried`, said where the line is, would begin
    // somewhere (TalkColon.js's somewhere), by what its own foot would go by: the foot
    // said a colon starts it, he typed it, and the foot then said nothing starts, the
    // repositories unlisted (a council, 2026-12-10).
    function startsSomewhere(tried) {
        return agents() !== null
            && Colon.somewhere(aheadFor(session, worksAt(session), tried), startPlaces);
    }
    // Where the session a line is said over (`over`, or null) works as it says now,
    // null for none (TalkStarts.js's worked): read for the foot, and kept at his Return.
    function worksAt(over) {
        return Starts.worked(over === null ? null : agents()?.heldAt(over.to)?.presence);
    }
    // The place a start of the words `text`, said over a session working at `worked`
    // (worksAt's, or null), begins at (TalkStarts.js's placeBy, `{ place, named, near
    // }`): the one his words name, else where that session works, else where he last
    // started work from Start New Work; none where his words name one that isn't
    // listed, kept with the listed zone near it. Where none of those says one, the
    // place he picked for these words when asked (askWhere), else the one he last
    // picked so, else the only one listed (TalkWhere.js's placed).
    function placeFor(worked, text) {
        const door = agents();
        if (door === null)
            return { place: "", named: "", near: "" };
        const rows = startNamed ? startRows
            : Cloud.wheres(door.startWheres(), door.startPlaces);
        const zones = startNamed ? startZones : Starts.zonesNamed(door.startPlaces);
        return Where.placed(Starts.placeBy({ text, session: worked, made: door.sproutsMade },
            rows, door.startPlacesCut, zones), { picked: startPicked, last: startLast },
            startNamed ? startPlaces : Where.listed(rows, zones));
    }
    // The places a start could begin at, In the Cloud's rows and the node's own names
    // for its zones, kept while the line names a thing to start and made again only as what
    // they read is set again, the places for one: made at each reading, every letter
    // typed after a start began made both again over as many as 2000 places (a
    // council, 2026-12-10). A
    // start already Returned is asked with the line holding none, and reads them afresh.
    readonly property var startRows: startNamed && agents() !== null
        ? Cloud.wheres(agents().startWheres(), agents().startPlaces) : []
    readonly property var startZones: startNamed && agents() !== null
        ? Starts.zonesNamed(agents().startPlaces) : []
    // Every place of them a start may be told to begin at, each once, which he picks
    // among when asked where (TalkWhere.js's listed).
    readonly property var startPlaces: Where.listed(startRows, startZones)
    // The place he picked for the words typed now, "" for none: his until a letter
    // changes them. And the one he last picked, which a start that says no place goes
    // by from then on, so he's asked once; kept while the shell runs.
    property string startPicked: ""
    property string startLast: ""
    // Whether the : line is open asking where a start begins (askWhere), and the mode his
    // Return opened it from, which the keys go back to (TalkWhere.js's resumed).
    property bool whereAsked: false
    property string whereFrom: "insert"
    // His Return on a start that waits for the places to be heard, his words still typed
    // (TalkWhere.js's waits): the line as he pressed, `{ text, sent, to, at, over,
    // worked, own }`, the session under it by its address and whole and the registers
    // he attached as one word, null while none waits. Once the places are heard, or
    // aren't to be, it's taken up as it stood, to start, to ask him where or to say why
    // not (takeUp); a line put away since, a letter changed or his : opened lets it go,
    // since the Return was for the line as it stood.
    property var whereKept: null
    readonly property bool whereWaits: whereKept !== null
    // What becomes of the Return that waits, its patience run out (`late`) or not
    // (TalkWhere.js's becomes), and it's done. The wait is let go only here, as it's
    // taken up: let go as the places came and taken up a turn later, a line put away in
    // between had his words said to the void, the line no longer holding a start. What
    // the foot goes by is worked out for the words, the session and its place as kept,
    // so a session come under the line since, or one that moved, picks no place for
    // his Return. Begun nowhere, the foot says why: that the places weren't heard in
    // time, that what goes with his words changed as it waited, or what it says of
    // such a line before any Return (startsSaid; TalkWhere.js's saidBecame).
    function takeUp(late) {
        const kept = whereKept;
        if (kept === null)
            return;
        const text = prompt.text.trim();
        const ahead = starts ? aheadFor(kept.over, kept.worked, kept.text) : null;
        const what = Where.becomes(kept, { up, commanding, ahead, places: startPlaces,
                sent: Said.said(text, rows), to: hears?.to ?? "", at: session?.to ?? "",
                own: JSON.stringify(registers) }, late === true);
        if (what === Where.WAIT)
            return;
        whereKept = null;
        wherePatience.stop();
        console.info(`talk line: a start typed here waited for the places: ${what}`);
        const became = Where.saidBecame(what, said);
        if (became !== "")
            refused = became;
        else if (what === Where.ASK)
            askWhere();
        else if (what === Where.START)
            begin(kept.text, kept.sent, { over: kept.over, worked: kept.worked, ahead });
    }
    // Taken up a turn after the places change, never as they do: Agents sets what it
    // lists and that its ask is over one after the other, and read between the two a
    // list just heard still counted as none.
    onStartAheadChanged: {
        if (whereKept !== null)
            Qt.callLater(root.takeUp);
        // That the places aren't heard is no longer so once they are.
        if (Where.heardSince(refused, said, startAhead))
            refused = "";
    }
    // And as what goes with his words changes: the wait is for the line as he pressed,
    // and left until the places came the foot went on saying it waits over a Return
    // already lost (a council, 2026-12-10). A session come under the line changes what
    // the foot goes by, which takes it up above, as does a thread he opens, which
    // leaves no start to go by. Who hears them is read once as the line comes up
    // (bringUp), when no Return waits, so there's nothing to take up as that changes.
    onRowsChanged: {
        if (whereKept !== null)
            Qt.callLater(root.takeUp);
    }
    // The places may never be heard, so a Return waiting on them is let go after as long
    // as a start waits on what the cloud offers, nothing begun and his words still typed:
    // begun anyway, it waited as long again for the start to fail, his words gone from
    // the line (a council, 2026-12-10).
    Timer {
        id: wherePatience
        interval: 40000
        onTriggered: root.takeUp(true)
    }
    // What the foot says over a line that begins a start: that Return starts it and
    // where, since the place is worked out and none of it typed, and said over a session
    // working in no place listed it's the one he last started work in, which the foot
    // never named (a council, 2026-12-09); with the places still on their way, that it
    // starts; and with none to begin at, that nothing would and whether for want of
    // the places' list, or of any place in it, before he presses (TalkStarts.js's
    // saidAhead). What it goes by is worked out once (startAhead) and kept at his Return,
    // so the start asked is the one the foot said. Where Return asks him where instead
    // (TalkWhere.js's asks), it says that, and what to do while he's asked.
    readonly property string startsSaid: startAhead === null ? ""
        : whereAsked ? said.startWhereAsked ?? ""
        : whereWaits ? said.startWhereWaits ?? ""
        : Where.asks(startAhead, startPlaces) ? said.startsAsks ?? ""
        : Starts.saidAhead(startAhead.place, startAhead, said)
    readonly property var startAhead: starts && agents() !== null
        ? aheadFor(session, worksAt(session), prompt.text) : null
    // What the foot goes by for a start of the words `text` said over `over`, a session
    // working at `worked` (TalkStarts.js's aheadOf): its place and how the places stand
    // as Agents holds them now. They count as asked once the line has heard an ask of them answered
    // (placesAnswered), and as asked for only where the ask isn't the foot's own again
    // over a failure (placesRetried).
    function aheadFor(over, worked, text) {
        const door = agents();
        const at = placeFor(worked, text);
        return Starts.aheadOf(at.place, over !== null, {
            named: at.named, near: at.near, places: door.startPlaces.length,
            asking: door.startPlacesAsking && !placesRetried,
            asked: door.startPlacesAsked || placesAnswered,
            unlisted: door.startPlacesUnlisted });
    }
    // Whether the line heard an ask of the places answered. Agents' own word that they
    // were asked is its rows' and is cleared at every launcher opening, asking nothing:
    // read alone, a list answered empty then stood as coming for good, and its start
    // was told the places weren't heard in time (a council, 2026-12-09).
    property bool placesAnswered: false
    // Whether the ask of the places now out is the foot's own again over a failure
    // (placesAgain): the failure stays said through it, where counted as coming the foot
    // blinked a start every few seconds over a node that still wasn't answering.
    property bool placesRetried: false
    // The foot standing on a places ask that failed asks again every few seconds, so it
    // says a start once the node answers rather than holding a failure no longer true
    // until he Returns into it (TalkStarts.js's failed). One ask out at a time.
    Timer {
        id: placesAgain
        interval: 3000
        repeat: true
        running: root.starts && Starts.failed(root.startAhead)
        onTriggered: {
            const door = root.agents();
            if (door === null || door.startPlacesAsking)
                return;
            root.placesRetried = true;
            door.askPlaces(true);
            root.placesRetried = door.startPlacesAsking;
        }
    }
    // The start Returned on the line, until the void is told how it went: `{ to, since,
    // text, sent, seed, over, worked, ahead, asked, held, machine }`, whom it's told, when
    // he said it, his words as typed, which may name its place, and with what went with
    // them as the void is told them and as the cell is seeded with them, the pi session
    // he said it over and where that worked as he pressed (worksAt), what the foot went
    // by then (startAhead), whether Agents was asked yet, and the hold it started under
    // and the machine that holds it, "" until it has; null while none is. One at a time,
    // as Agents starts one at a time.
    property var start: null

    // Return on a line that begins a start: his words leave the line and stand under it
    // as starting, and Agents is asked what Start New Work in the cloud asks, his words
    // with what went with them as the seed, by the same guard: only his own Return, here
    // the line's, starts anything (launcher/Sprouting.js's fromJoel). The void hears
    // nothing until it's known how the start went (started). A second start while one is
    // under way stays typed, its why on the foot, since Agents would refuse it as busy.
    function begin(text, sent, held) {
        if (start !== null) {
            refused = said.startBusy ?? "";
            return;
        }
        const since = Date.now();
        // The cell is his own, so what a window or a page wrote of itself goes into its
        // seed as plain words and only where he saw it go: the rows shown above the line,
        // each line of one as the words seen in it (TalkStarts.js's seedLine), as a
        // link's offered words are read. The void is still told every row, as it was
        // sent them (a council, 2026-12-09).
        const seed = Said.said(text, Starts.seedRows(shownRows));
        // A Return that waited begins as it was kept (`held`, takeUp's): over the
        // session under the line as he pressed and where that worked then.
        start = { to: hears, since, text, sent, seed, over: held ? held.over : session,
            worked: held ? held.worked : worksAt(session),
            ahead: held?.ahead ?? startAhead, asked: false, held: "", machine: "" };
        saidHere = [Object.assign(Said.begun(hears.to, text, sent, since),
            { said: Starts.STARTING })].concat(saidHere);
        registers = [];
        prompt.clear();
        agents()?.askOffers(true);
        agents()?.askPlaces(true);
        startPatience.restart();
        askStart();
    }

    // Return on a start that says no place, with nothing else to say one and more than
    // one listed: his words stay typed and the : line opens on `in`, the places under it
    // for Tab and the arrows, so he's asked where on the line itself and nothing is told
    // the void, where his words used to leave the line for a start that failed for want
    // of a place (TalkWhere.js). The journal says he was asked, never his words.
    function askWhere() {
        console.info("talk line: a start typed here says no place; he's asked where");
        whereAsked = true;
        whereFrom = prompt.mode;
        commanding = true;
        commandLine.take("", `${Where.COMMAND} `);
    }
    // `:in` and a place, his answer or typed outright over a line that begins a start:
    // the place it names among those listed is his pick for these words and the next
    // such start's, and the start is begun there at once, as his Return on the choice
    // asks. One that names none, or several, starts nothing and says so on the foot, his
    // words still typed.
    function placedBy(named) {
        if (!starts)
            return;
        const place = Where.picked(startPlaces, named);
        if (place === "") {
            refused = Where.unpicked(named, said, Where.unheard(startAhead, startPlaces));
            return;
        }
        startPicked = place;
        startLast = place;
        console.info("talk line: a start typed here begins where he picked");
        send();
    }

    // Asks Agents for the start once what the cloud offers has been heard, and the places
    // too where the foot said they were coming, or `anyway` once its patience ran out,
    // where Agents says in its own words which hasn't come: asked at once, a Return in
    // the shell's first moments was refused for offers still on their way, his words
    // already gone from the line. It starts at the place the foot named as he pressed,
    // waiting on no list it won't read; where the foot named none while the places were
    // coming, at the one TalkStarts.js's placeOf names once they're heard, for where the
    // session worked as he pressed, and told at once where that is nowhere; and where the
    // foot said nothing would start, nothing is asked (TalkStarts.js's askedAt). With no
    // place it
    // says why: Agents' own why where the places weren't listed, which said over a
    // session's window was told as "say which repository: over a session's window", and
    // said over a session working in no place listed, that (TalkStarts.js's whyNowhere).
    // Agents answers a start it refuses unasked by counting no sprout, its why on the
    // act's key; one it asks is told as it stands (startStood).
    function askStart(anyway) {
        const door = agents();
        if (start === null || start.asked || door === null)
            return;
        const offers = door.cloudOffersAt > 0 || door.cloudUnoffered !== "";
        // A cell for a line no cell claimed begins at no place (beginVoid), so it waits
        // on what the cloud offers alone and reads no place; with nothing offered it
        // begins here (TalkVoid.js's beginsOn).
        const nowhere = Void.unplaced(start);
        const at = nowhere ? (offers || anyway === true ? { place: "", by: null } : null)
            : Starts.askedAt(start.ahead, { offers, anyway: anyway === true },
                aheadFor(start.over, start.worked, start.text));
        if (at === null)
            return;
        startPatience.stop();
        start = Object.assign({}, start, { asked: true });
        const place = at.place;
        if (place === "" && !nowhere) {
            started({ started: false, why: Starts.whyNowhere(at.by, said) });
            return;
        }
        const before = door.sprouts;
        door.sprout(Starts.KEY, start.seed, place, Void.beginsOn(start,
            door.cloudOffersAt > 0 && Cloud.offering(door.cloudOffers)), Starts.DOOR, start.under);
        if (door.sprouts === before)
            started({ started: false, why: door.sproutSaid[Starts.KEY] ?? "" });
    }
    // A provider's program may take half a minute to say what the cloud offers
    // (launcher/Cloud.js), so a start waits that and a little more before it's asked anyway.
    Timer {
        id: startPatience
        interval: 40000
        onTriggered: root.askStart(true)
    }
    Connections {
        target: root.agents()
        function onCloudOffersAtChanged() {
            Qt.callLater(root.askStart);
        }
        function onCloudUnofferedChanged() {
            Qt.callLater(root.askStart);
        }
        function onStartPlacesAskingChanged() {
            if (root.agents()?.startPlacesAsking === false) {
                root.placesAnswered = true;
                root.placesRetried = false;
            }
            Qt.callLater(root.askStart);
        }
        function onSproutStood(key, how) {
            if (key === Starts.KEY)
                root.startStood(how);
        }
    }

    // How Agents says the start stands (its sproutStood): started, it's journalled by
    // its hold and its machine, never his words, so the node's record of it can be found
    // before its session has an address (KP0L6A [67191f00]); and once it's up, refused
    // or lost, the void is told (TalkStarts.js's stood). Only the start asked here is
    // heard: every start typed on the line is asked on one key, so an earlier one's
    // session come up late is told by its hold and its machine (TalkStarts.js's mine).
    function startStood(how) {
        if (start === null || !Starts.mine(how, start))
            return;
        if (how?.started === true && how.up !== true) {
            console.info(`talk line: a start typed here is held ${JSON.stringify(how.held)}`
                + ` on ${JSON.stringify(how.machine)}`);
            start = Object.assign({}, start, { held: String(how.held ?? ""),
                machine: String(how.machine ?? "") });
        }
        const stands = Starts.stood(how, said);
        if (stands !== null)
            started(stands);
    }

    // Has how the start went written in the void's record by its program (askVoid;
    // TalkVoid.js's stood), under the line it was started for or, for a start typed
    // here, as a line written now, and the line under the field then names the cell
    // begun, or says why none was (startTold). The next line waiting to start a cell
    // begins (beginVoid).
    function started(stands) {
        const began = start;
        if (began === null)
            return;
        start = null;
        startPatience.stop();
        askVoid(stands.started ? "started" : "unstarted", Void.stood(stands, began),
            became => root.startTold(began, stands, became));
        console.info(stands.started ? "talk line: a start made here is up"
            : "talk line: a start made here didn't start");
        Qt.callLater(root.beginVoid);
    }
    // The start's line once the program has written how it went (TalkVoid.js's
    // startedAs). Where the program isn't there, or didn't write it, the void's session
    // is told instead, in the form it keeps for one (TalkStarts.js's told), said now as
    // any line of his was, and the line becomes the one the void will keep, so its
    // answer lands under it and it shows once.
    function startTold(began, stands, became) {
        const mine = one => one.since === began.since && one.said === Starts.STARTING;
        if (became.road === "program") {
            saidHere = saidHere.map(one => mine(one)
                ? Void.startedAs(one, became.went, said) : one);
            return;
        }
        console.warn("talk line: how a start went wasn't written by the void's program "
            + `(${became.code ?? "unanswered"}); the void's session is told`);
        const told = Starts.told(stands, began.sent);
        const now = Date.now();
        // A session this machine only hears of is told nothing (Agents' say). Only a
        // start that didn't start owes him his words back: one that did took them as
        // its seed.
        if (agents()?.say(began.to, told, true) === HeardOf.STAYS) {
            laidBack(mine, stands.started ? "" : began.text, began.to.to);
            return;
        }
        launcher.drafts.sent(began.to.to, told);
        saidHere = saidHere.map(one => mine(one)
            ? Said.fromServed(began.to.to, { id: `talk-${now}`, words: told }) : one);
    }

    // Said again whenever a talk's line comes, its answer among them, up or not, so an
    // answer that came while it was put away is there as it opens.
    // It reads the talks as Agents folds them, so it hears them once folded rather than
    // when the sources change, which comes first.
    // The void's talks, which it keeps through restarts, are the line's too.
    readonly property var heard: hears === null ? [] : agents()?.talksOf(hears.to) ?? []
    onHeardChanged: follow()
    function follow() {
        let moved = false;
        const now = saidHere.map(one => {
            const next = Said.followed(one, heard);
            moved = moved || next !== null;
            return next ?? one;
        });
        if (moved)
            saidHere = now;
    }

    // What became of each line past the void, as the void writes it: every answer, one
    // superseding another, and who has it meanwhile (8GYNJ6 [a9490eb0]). The home realm's
    // node serves the void's file as one `void-answers` record, its lines in the order written
    // (modules/mycelium/home.nix), so the shell opens no file of the void's and is told each
    // line as the node hears it, rather than reading the whole file again on each. Watched only
    // while the line is up, the one time anything of it is drawn.
    readonly property var answersKind: answersLink.item
    LazyLoader {
        id: answersLink
        active: Sessions.nodePath !== ""

        Daemon {
            socket: Sessions.nodePath
            kind: "void-answers"
            readBy: "the void's answers"
            live: root.up
            changesDiffer: true
            answersWhole: true
            keptThroughGap: true
        }
    }
    // The node's one record of the void's answers, keyed by the machine's name.
    readonly property var events: {
        void answersKind?.revision;
        return Said.eventsOf(Object.values(answersKind?.held ?? {})[0]?.lines);
    }
    // The day a line was said, where it was an earlier one, said beside its time.
    function dayOf(since) {
        return When.day(since, Date.now(), { yesterday: String(said.yesterday ?? ""),
            date: (date, format) => Qt.formatDate(date, format) });
    }
    // The events as the list reads them: a line waits on a cell the void began for it only
    // while that cell's session is still here, running or parked, since the void writes of
    // a cell's end only when its owner answers (8GYNJ6 [ccf26d10]). Which have gone is held
    // by value and read only while the line's up, so a session starting or parking remakes
    // the lines only when a cell begun goes (TalkThread.js's goneSaid and listedOf). A cell
    // is here by any address its session goes by, as the thread's key reaches one and never
    // the void (reachedBy), and none reads as gone until the node's sessions have been heard
    // once (Sessions' heard), since "ended" is then said on no evidence (council 000005 over
    // #8517).
    readonly property string goneSaid: root.up ? Thread.goneSaid(root.events,
        address => Thread.reachedBy(root.agents() ?? null, address) === null ? null : address,
        Sessions.heard) : ""
    readonly property var listed: Thread.listedOf(root.events, root.goneSaid)
    // Each line as it shows.
    readonly property var exchanges: talks.map(one => Said.exchange(one, listed, said,
        since => root.dayOf(since)))

    // The line j and k picked in normal, -1 for none; the one Return opened as its thread,
    // by when he said it, so a line moving up the list as an answer comes keeps its thread
    // open, 0 for none; and whether za opened the thread's fold (8GYNJ6 [851e94b2]).
    property int picked: -1
    // A pick is held to its line, by when he said it, as the list moves under it: a line
    // falls down the list as the cell it waited on goes, and Return would open the line
    // now in its place, a reply going out under that one's key (council 000002 over
    // #8517), and to a line just said as the void's kept one takes its place (council
    // 000004). The list keeps a picked line while it's picked, as it keeps an open thread's
    // (gathered's keep), so it never leaves under a Return on its way, which would then
    // send what's typed (council 000005). Held as one text (TalkThread.js's heldSaid), so
    // holding the same line again remakes no list. The list is made from what's held, so
    // what's held is written only once the list has been made (rehold), never while it's
    // being told of: written there it told the list again while it was still being made,
    // which Qt says as a binding loop and answers by leaving the list as it was (council
    // 000006).
    property string pickedHeld: ""
    // The line whose thread is open, held as the picked one is; "" for none.
    property string openedHeld: ""
    function rehold() {
        pickedHeld = Thread.heldSaid(picked < 0 ? null : talks[picked]);
        // An open thread goes with its line to the one the void keeps in its place.
        const still = Thread.openedOf(talks, Thread.heldOf(openedHeld));
        if (still !== null)
            openedHeld = Thread.heldSaid(still);
    }
    onPickedChanged: Qt.callLater(root.rehold)
    onTalksChanged: {
        const held = Thread.heldOf(pickedHeld);
        if (picked >= 0 && held !== null)
            picked = Thread.comingBack(picked, talks, held.since, held);
        Qt.callLater(root.rehold);
    }
    property bool nerdy: false
    readonly property var opened: Thread.openedOf(talks, Thread.heldOf(openedHeld))
    readonly property var thread: opened === null ? null
        : Thread.threadOf(opened, events, said, { dayOf: since => root.dayOf(since), replies })

    // Return: with a line picked, in insert or normal, it opens as its thread; else what's
    // typed goes (TalkThread.js's opening). The thread opens ready to type, its hint asking for
    // a reply where the first letter goes, as the empty line opens, so a reply needs no i
    // first (Joel, 2026-11-14 22:2x, on #4344: "i is not super intuitive"); Escape gives j, k,
    // za and - back.
    function returned() {
        refused = "";
        const since = Thread.opening(picked, talks, opened);
        if (since !== 0) {
            openedHeld = Thread.heldSaid(talks.find(one => one.since === since));
            nerdy = false;
            prompt.typing();
        } else {
            send();
        }
    }

    // j and k in normal pick a line, or scroll the open thread, as many as counted; za opens
    // and folds the thread's nerdy bits.
    function stepped(act, count) {
        const by = (act === "next" ? 1 : -1) * Math.max(1, count);
        refused = "";
        if (act === "follow" && follows !== null)
            goFollowed();
        else if (act === "fold" && opened !== null)
            nerdy = !nerdy;
        else if (act !== "next" && act !== "previous")
            return;
        else if (opened !== null)
            threadView.scroll(by);
        else
            picked = Thread.picking(picked, by, talks.length);
    }

    // The line Ctrl+] goes from, by its key in the void's record: the open thread's, or
    // with none open the one picked in the list, else the newest, so the cell his last
    // line reached or started is one press away, its thread unopened (Joel, 2026-12-05
    // 16:11: "things that spawn from the void that i can track and then dive into");
    // "" while the line is down or that line isn't written yet.
    readonly property string followKey: !root.up ? ""
        : root.thread !== null ? root.thread.key
        : Said.keyOf(root.picked >= 0 ? root.talks[root.picked] ?? null : root.talk)
    // Where Ctrl+] goes from that line, `{ address, who, parked, finished }`: whichever
    // came last of the cell the void began for its line and whoever has the line now, where
    // either is a session still here that isn't the void, named by its own title, as the thread's
    // pinned step says (`drawn`); else null, and the foot offers no Ctrl+]
    // (TalkThread.js's followed and reachedBy). Held by value (goingSaid), so a session's
    // record moving remakes neither the thread nor the foot while it names the same.
    // Joel: "things that spawn from the void that i can track and then dive into"
    // (2026-12-05 16:11). With the line down it
    // reads nothing else, and with no line to go from or the launcher up, which Go To
    // would wait behind, nothing of the sessions, so a session starting or parking
    // remakes nothing here (0AC8C136 [804bd9fc]).
    readonly property string followsSaid: {
        const going = Thread.followable(root.followKey === "" ? null : root.followKey,
            root.launcher)
            ? Thread.followed(root.followKey, root.events,
                address => Thread.reachedBy(root.agents() ?? null, address))
            : null;
        // Parked as the session Go To would go to is, the one whose own address it is
        // before one that only goes by it (Agents' heldAt).
        const session = going === null ? null : root.agents()?.heldAt(going.address) ?? null;
        return Thread.goingSaid(going, session !== null && Sessions.parked.includes(session),
            going !== null && Thread.finished(root.followKey, root.listed));
    }
    readonly property var follows: Thread.goingOf(root.followsSaid)
    // The open thread as it's drawn, a step pinned under it naming the session Ctrl+] goes
    // to and whether it's parked, so a press that wakes one says so first, and on a line
    // answered or landed since, that the session hasn't ended rather than is on it (onItOf).
    readonly property var drawn: Thread.drawnOf(root.thread, root.follows, root.said)
    // How often it was made anew, for the check that another session's coming makes none
    // (an-agents-return-does-its-harmless-act-on-niri), which nothing drawn reads.
    property int drawnMade: 0
    onDrawnChanged: drawnMade += 1

    // Why the last Ctrl+] from this thread went nowhere, said on the thread's foot in the
    // alert colour where who hears it stands, until the next key that does anything; ""
    // while there's none. The why alone: the pinned step above already names the session.
    property string refused: ""
    onOpenedHeldChanged: refused = ""

    // Ctrl+] in the thread: Agents goes to the cell as its Go To does (goToFor), raising its
    // window or opening one on it, woken first where it's parked, and only then is the line
    // put away, its words kept. A press Go To refuses stays in the thread and says why on
    // its foot (`refused`): the line used to go first and the launcher open on Agents to say
    // it, which took Joel out of the thread he pressed in to be told it went nowhere. One
    // gone since is said the same way, in a notice's Go To's words; a guard, since the key
    // is offered over the sessions Go To asks (wentFor). Asked of Agents rather than
    // goToCell, whose journal line counts asks from outside. A refusal that comes later, as
    // a join's that failed on the other machine, finds the line down and is told as any
    // Go To's is.
    function goFollowed() {
        const address = follows.address;
        const going = root.agents()?.goToFor(address, true) ?? null;
        // Said once Go To answers, as TalkThread.js's wentFor words it.
        const went = Thread.wentFor(going, address, Words.of("verb:notice:goTo").said);
        console.info(went.said);
        if (went.went)
            putAway();
        else
            refused = went.refused;
    }

    // :take, while the void can undo what it did with the line.
    function take() {
        const asked = Said.taking(talk, Date.now());
        if (asked === null)
            return;
        // A line the void kept from before is said here from now, as it's taken back.
        saidHere = [asked.talk].concat(saidHere.filter(one => !Said.same(one, talk)));
        // One the program did is taken back by the program, which tells the cell that
        // has it; said to the void's session, that session would know nothing of it.
        if (talk.byLine === true && hears !== null) {
            const taking = asked.talk;
            askVoid("take", { line: Said.keyOf(talk), at: Date.now(), hears: hears.to },
                became => root.voidTook(taking, became));
            return;
        }
        agents()?.talkTo(talk.to, asked.asked);
    }
    // How taking a line back went: taken, as the program says; else why it wasn't, in
    // the program's words, or that nothing came back.
    function voidTook(taking, became) {
        const mine = one => one.since === taking.since && one.said === "taking";
        saidHere = saidHere.map(one => !mine(one) ? one
            : became.road === "program" ? Void.taken(one)
            : Void.failed(one, became.why || root.said.unsaid));
    }

    // What : runs: take, or q, which puts it away as the chord does; and over a line
    // that begins a start, in, which says where it begins (placedBy).
    readonly property var menu: {
        const entry = (command, short, title) => ({ command, short, title, key: "", kind: "line",
            argument: "", after: "", lowered: ` ${title.toLowerCase()}`, bang: false,
            takes: false, ranged: false, undoable: false });
        const away = entry("quit", "q", "Put Away");
        const own = (talk?.undo ?? "") !== "" ? [entry("take", "take", takes), away] : [away];
        const where = Object.assign(entry(Where.COMMAND, Where.COMMAND, "Start It In"),
            { takes: true });
        return starts ? [where].concat(own) : own;
    }

    // The : line let go or run: the keys go back to what's typed, in the mode his Return
    // opened it from where it asked where a start begins, and else in normal, where his
    // : did (TalkWhere.js's resumed).
    function uncommanded() {
        const to = Where.resumed(whereAsked, whereFrom);
        whereAsked = false;
        commanding = false;
        prompt.resume(to);
    }

    function ran(read) {
        const command = read.entry?.command ?? "";
        uncommanded();
        if (command === "take")
            take();
        else if (command === "quit")
            putAway();
        else if (command === Where.COMMAND)
            placedBy(read.arg ?? "");
        // What the : line couldn't read is said on the foot in its own words, as Vim
        // says E492: let go with nothing said, an answer to where a start begins that
        // named no command left him asked no longer and told nothing (a council,
        // 2026-12-10).
        else if ((read.error ?? "") !== "")
            refused = read.error;
    }

    // A screen going takes the line's surface with it, and when it comes back Qt moves the
    // window onto it by itself, so Quickshell sees no change of screen and never makes the
    // surface again: Super+S only flipped `up`, with nothing to draw or take the keys (Joel,
    // 2026-11-13 23:01, after the laptop's only screen went dark under the lock at 21:58). So
    // once the screens change and the one it's on is gone, it's put away, its draft kept, and
    // made again on the screen the keys are on, as the launcher's is (Launcher.qml's remake);
    // with no screen at all it waits unmade for the next, which changes the screens again.
    // The screen it's on, gone, is let go at once rather than once the change settles: up
    // till then its place and width read a screen Qt has freed, and Quickshell warns it's
    // dangling (the net's vm-screens-keep-the-launcher, 2026-11-14 11:00 on, as the line came
    // up and both screens went).
    Connections {
        target: Quickshell
        function onScreensChanged() {
            const on = [root.screen, surface.screen].filter(one => one !== null);
            if (on.some(one => !Quickshell.screens.includes(one)))
                root.remake();
            else
                Qt.callLater(root.remake);
        }
    }
    function remake() {
        const real = Quickshell.screens.filter(one => one.name !== "");
        if (surface.visible && real.includes(surface.screen))
            return;
        if (up)
            putAway();
        screen = null;
        surface.visible = false;
        surface.visible = real.length > 0;
    }

    PanelWindow {
        id: surface

        Counted { name: "talk-line" }
        visible: true
        screen: root.screen ?? root.launcher.focusedScreen
        anchors.top: true
        anchors.left: true
        // The card is the launcher's frame, as tall and in the same place, so the two are one
        // box (Joel, 2026-11-14 09:44: "super-s kinda goes to top of screen and does not have
        // co-equal top and bottom margins, but launcher does, i want them to feel like more of
        // part of the same"). The launcher's card is its chrome and its rows, eight on any
        // screen of his, whatever it shows, centred on the screen (Launcher.qml's frameTop;
        // not its low place over a viewer, which the line never sits over). Worked out from
        // the screen alone, so it never moves as it grows.
        readonly property real frame: root.launcher.cardChrome
            + root.launcher.rows * root.launcher.rowTall
        // Read only while it's up, so a screen going under a quiet line is never measured.
        readonly property real top: !root.up || !screen ? 0
            : root.launcher.frameTop(screen, frame)
        // Quickshell's type files can't place margins, so qmllint can't.
        margins.top: root.up ? surface.top - card.reach // qmllint disable unqualified
            : 1 - implicitHeight
        // The same holds for the left margin.
        margins.left: !root.up || !surface.screen ? 1 - implicitWidth // qmllint disable unqualified
            : Math.round((surface.screen.width - root.launcher.width) / 2) - card.reach
        implicitWidth: root.launcher.width + 2 * card.reach
        implicitHeight: card.height + 2 * card.reach
        exclusionMode: ExclusionMode.Ignore
        color: "transparent"
        mask: root.up ? card.area : nowhere
        BackgroundEffect.blurRegion: root.up ? card.area : nowhere
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.keyboardFocus: root.up ? Niri.asksForKeys : WlrKeyboardFocus.None
        WlrLayershell.namespace: "talk-line"
        FramePresentation.onPresented: (frame, at) => root.presented(frame, at)
        // Asked again only for so long, since niri drops every frame of a line it isn't
        // showing (Asks.js).
        FramePresentation.onDiscarded: frame => {
            if (root.timing !== null && Asks.stillAsks(root.timing.asking, KeyTimes.now()))
                surface.FramePresentation.ask();
        }

        Region {
            id: nowhere
        }

        Card {
            id: card
            x: reach
            y: reach
            width: root.launcher.width
            keys: root.up
            // Clear rather than hidden while put away, since a hidden field can't hold the
            // focus, and a letter typed as it comes would be lost.
            opacity: root.up ? 1 : 0

            // Everything at the inset on every side, measured to the ink: the field's first
            // capital at the top, the foot's baseline at the bottom (docs/design.md, The
            // Ladder). Down it, space counts in lines: each line of one thing a pitch on, each
            // group a beat further, and the talk a region of its own under a hairline.
            Item {
                id: body

                readonly property real pitch: Theme.level.figure.pitch
                readonly property real beat: Theme.space.beat
                readonly property real caps: prompt.lineBaseline - prompt.capsTop
                // Where what's typed ends: its last line's baseline.
                readonly property real typedEnds: caps + prompt.wrapsTall
                readonly property bool talking: root.talk !== null
                // What goes with it a region under what's typed, under a hairline halfway
                // between, so the room over it and under it is the same to the ink; the
                // talks another under that, the same way.
                readonly property bool attaching: root.shownRows.length > 0
                readonly property real attachedAt: typedEnds + 2 * pitch + beat
                readonly property real attachedRuleAt: Math.round((typedEnds + attachedAt - caps)
                    / 2)
                // The last row's baseline.
                readonly property real attachedEnds: attachedAt - pitch + attached.height
                readonly property real talksFrom: attaching ? attachedEnds : typedEnds
                readonly property real lineAt: talksFrom + 2 * pitch + beat
                readonly property real ruleAt: Math.round((talksFrom + lineAt - caps) / 2)
                // The last talk's last baseline.
                readonly property real talksEnd: lineAt - pitch
                    + (root.thread === null ? spoken.height : threadView.height)
                readonly property real textAt: prompt.fieldX - card.inset
                // How tall the body stands in the launcher's frame: the frame less its border
                // and the card's inset over and under.
                readonly property real framed: surface.frame - 2 * (card.inset + Theme.border)
                // The talks' room: the frame's, less everything above them and the foot below.
                readonly property real talksRoom: framed - (lineAt - pitch) - pitch - beat

                width: card.contentWidth
                height: foot.y + foot.baselineOffset

                Item {
                    x: -card.inset
                    y: -prompt.capsTop
                    width: card.contentWidth + 2 * card.inset
                    height: prompt.height

                    Prompt {
                        id: prompt
                        width: parent.width
                        lineTall: body.pitch
                        height: body.pitch + wrapsTall
                        wraps: true
                        steady: true
                        modal: true
                        words: true
                        awake: root.up
                        taking: root.up && !root.commanding
                        opacity: root.commanding ? 0 : 1
                        fade: Options.caret.fade
                        stopsAfter: Options.caret.stopsAfter
                        wait: Options.keyTiming.wait
                        // A mycelium: link's quiet and visual's operator, timed on the
                        // clock that never steps, as the launcher's line is.
                        keyNow: () => KeyTimes.now()
                        glyph: ""
                        lead: Theme.glyph[root.words.glyph ?? ""] ?? ""
                        leadHue: Theme.voice
                        // Its own frame, not the launcher's, so the lead stands at the inset
                        // as the first capital does, rather than on the launcher's columns.
                        glyphWidth: 0
                        // Held on a mark's column (Columns.js), as the launcher's lead is,
                        // so what's typed and what's attached start on one text column, a
                        // mark rung clear of the rows' marks under the lead.
                        leadColumn: Columns.across(0, 0, Columns.ofMark(Theme.level.name.pitch),
                            Theme.space.rung).text
                        hint: root.hears === null ? root.said.nobody ?? ""
                            : root.thread !== null ? root.inThread.ask ?? "" : root.words.ask ?? ""
                        aside: ""
                        registers: true
                        onRegistered: name => root.attach(name)
                        onAccepted: root.returned()
                        // - back to the list from a thread, its line still picked.
                        onBackward: {
                            const left = Thread.heldOf(root.openedHeld);
                            root.openedHeld = "";
                            root.picked = Thread.comingBack(root.picked, root.talks,
                                left?.since ?? 0, left);
                        }
                        // Typing lets a picked line go but in its thread (afterTyping).
                        onTextChanged: {
                            root.refused = "";
                            root.startPicked = "";
                            root.whereKept = null;
                            root.picked = Thread.afterTyping(root.picked, root.opened !== null);
                            root.typed();
                        }
                        onCaretChanged: root.typed()
                        // And as i or I types where it rests (Launcher.qml's talk says why).
                        onTypingNowChanged: root.typed()
                        onCommanded: range => {
                            // His : is for something else, so a Return that waits is
                            // let go: taken up over it, the ask wrote `in` over what
                            // he'd typed there (a council, 2026-12-10).
                            root.whereKept = null;
                            root.commanding = true;
                            commandLine.take(range, "");
                        }
                        onStepped: (act, count) => root.stepped(act, count)
                    }

                    // The command line, the launcher's own, in the field's place while : is
                    // open, as Vim's : takes the line.
                    CommandLine {
                        id: commandLine
                        visible: root.commanding
                        width: parent.width
                        height: body.pitch
                        markMiddle: prompt.cellMiddle
                        typedAt: prompt.fieldX
                        menu: root.menu
                        // The places under `in`, as what's typed after it narrows them.
                        argued: (entry, typed) => entry.command === Where.COMMAND
                            ? Where.offered(root.startPlaces, typed) : null
                        onRan: read => root.ran(read)
                        onLetGo: how => root.uncommanded()
                    }
                }

                // What's attached its region, inset to inset, never meeting the frame.
                Rectangle {
                    visible: body.attaching && !root.commanding
                    y: body.attachedRuleAt
                    width: parent.width
                    height: Theme.border
                    color: Theme.edge
                }

                // What goes with the line once it's sent, a muted row each.
                TalkAttached {
                    id: attached
                    visible: body.attaching && !root.commanding
                    y: body.attachedAt - body.pitch
                    width: parent.width
                    rows: root.shownRows
                    textAt: body.textAt
                }

                // The talk's region, inset to inset, never meeting the frame.
                Rectangle {
                    visible: body.talking && !root.commanding
                    y: body.ruleAt
                    width: parent.width
                    height: Theme.border
                    color: Theme.edge
                }

                // The talks, newest first, as many as the screen has room for under the
                // field and over the foot, the rest a scroll away (TalkSpoken.qml).
                TalkSpoken {
                    id: spoken
                    visible: body.talking && root.thread === null && !root.commanding
                    y: body.lineAt - body.pitch
                    width: parent.width
                    exchanges: root.exchanges
                    textAt: body.textAt
                    gap: body.pitch
                    up: root.up
                    picked: root.picked
                    reach: card.inset
                    room: body.talksRoom
                }

                // A line opened as its thread, in the list's place (TalkThread.qml).
                TalkThread {
                    id: threadView
                    visible: body.talking && root.thread !== null && !root.commanding
                    y: body.lineAt - body.pitch
                    width: parent.width
                    shown: root.drawn
                    textAt: body.textAt
                    gap: body.pitch
                    nerdy: root.nerdy
                    room: body.talksRoom
                }

                // While : is open, its menu in what's attached's and the talks' place, as
                // many lines as stand over the foot (TalkCommands.qml).
                TalkCommands {
                    id: commandMenu
                    visible: root.commanding
                    y: body.typedEnds
                    width: parent.width
                    shown: root.commanding ? commandLine.shown : []
                    chosen: commandLine.choosing.at
                    reach: card.inset
                    room: body.framed - body.typedEnds - body.pitch - body.beat
                    up: root.up
                }

                // The foot, a group under the last line: who hears it and the window it's
                // about, quiet, on the text's column; and, while the void can undo what it
                // did, :take at its right. Who hears it shows whole or not at all, giving way
                // to the keys where they leave it too little, as in a thread with Ctrl+] and
                // :take offered (docs/design.md: a run gives way whole, never to an ellipsis).
                // A Ctrl+] refused says why here instead, in the alert colour, and then it's
                // the keys that give way to it (`offer`); wider than the card's own room it
                // ends in an ellipsis, never over the keys or past the card. So do the words
                // over a line that begins a start: they are the only telling that Return
                // starts a cell, and giving way to Tab and :take beside a line he could take
                // back they'd have gone unsaid (`leads`; a council, 2026-12-09). And so do
                // those over a start that asks, the only telling that it starts none.
                Text {
                    id: foot
                    readonly property bool leads: root.refused !== "" || root.starts
                        || root.asksVoid !== ""
                    x: body.textAt
                    // At the frame's foot, as the launcher's status line is, whatever stands
                    // above it; lower only when what's typed outgrows the frame.
                    y: Math.max((body.talking ? body.talksEnd : body.talksFrom) + body.pitch
                        + body.beat, body.framed) - baselineOffset
                    width: (offer.visible ? offer.x - Theme.space.rung.groups : parent.width) - x
                    visible: leads || implicitWidth <= width
                    // Who hears it alone: what goes with it is its own rows above. Over a
                    // line that begins a start, that Return starts it instead, and where
                    // (startsSaid); over one that would but for asking, that (asksVoid).
                    text: root.refused !== "" ? root.refused : root.hears === null ? ""
                        : root.starts ? root.startsSaid
                        : root.asksVoid !== "" ? root.asksVoid : root.hearer
                    textFormat: Text.PlainText
                    // A start's place ends its words and is what he reads them for, so
                    // cut for room they lose their middle, never the place's end, which
                    // tells it from its neighbours. Only where a place is named: the
                    // feet that start nothing end alike and differ in their middles.
                    elide: root.refused === "" && root.starts
                        && (root.startAhead?.place ?? "") !== "" ? Text.ElideMiddle
                        : Text.ElideRight
                    color: root.refused !== "" ? Theme.alert : Theme.muted
                    font.family: Theme.level.note.family
                    font.pointSize: Theme.level.note.pointSize
                }

                // At its right, the keys for what's shown: how to pick a line and open it, how
                // to come back from its thread, and :take (TalkThread.js's footKeys), as many
                // whole as the card holds (fittedKeys).
                KeyHints {
                    id: offer
                    visible: keys.length > 0
                    x: parent.width - width
                    anchors.baseline: foot.baseline
                    keys: Thread.fittedKeys(Thread.footKeys({ listed: root.talks.length > 0,
                        opens: Thread.opening(root.picked, root.talks, root.opened) !== 0,
                        threadOpen: root.thread !== null, typing: prompt.mode === "insert",
                        follows: root.follows !== null,
                        takes: (root.talk?.undo ?? "") !== "" ? root.takes : "" }, root.said),
                        !foot.leads ? parent.width : Math.max(0, parent.width - foot.x
                            - foot.implicitWidth - Theme.space.rung.groups),
                        (key, word) => offer.advance(key, word), offer.spacing)
                }
            }
        }
    }

    // How a talk reads under his words, for the launcher's showing: its answers and what a
    // question takes, or else whom it waits on, or how it stands.
    function standingOf(shown) {
        if (shown === null)
            return "";
        const said = shown.answers.concat((shown.takes ?? "") === "" ? [] : [shown.takes]);
        return said.length > 0 ? said.join("\n")
            : shown.waiting !== "" ? shown.waiting : shown.stands;
    }

    function typed() {
        if (up)
            launcher.drafts.typed(key, prompt.text, prompt.keptCaret());
    }

    // What the line shows, for the launcher's showing: whether it's up with the keys, what's
    // typed, its mode and caret, keys a link's quiet dropped, who it names and what it's about,
    // how the talk stands and what it offers, and how far down the screen its card stands.
    function shown() {
        return { up, keys: up && prompt.Window.active, typed: prompt.text, mode: prompt.mode,
            caret: prompt.caret, quietDropped: prompt.quietDropped,
            // How many keys the line has taken since the shell began, so a case that
            // types and reads fewer letters can say whether the missing key reached it.
            taken: prompt.keysTaken,
            hears: root.hears === null ? "" : root.hearer,
            about: foot.text, refused: root.refused,
            // Where the foot's words end as they're painted, and whether they were cut
            // to fit, so a case sees a why said whole rather than one that only fits.
            footEnds: foot.visible ? foot.x + foot.contentWidth : 0, footCut: foot.truncated,
            footKeysAt: offer.visible ? offer.x : foot.parent.width,
            attached: root.shownRows.map(row => ({ kind: row.kind, text: row.text,
                note: row.note })), lines: prompt.typedLines, talk: root.talk?.said ?? "",
            standing: root.standingOf(root.exchanges[0] ?? null), talks: root.exchanges,
            takes: (root.talk?.undo ?? "") !== "", footKeys: offer.keys, commanding,
            command: commandLine.text,
            menu: commandMenu.shown.map(one => commandMenu.named(one)),
            menuDrawn: commandMenu.drawn, menuChosen: commandMenu.chosen,
            menuEnds: commandMenu.y + commandMenu.height, footAt: foot.y,
            top: up ? surface.margins.top + card.reach : -1,
            bottom: up ? surface.margins.top + card.reach + card.height : -1,
            screen: surface.screen?.height ?? 0, scrolled: spoken.scrolled, picked,
            thread: root.thread, follows: root.follows, nerdy,
            onIt: threadView.pinDrawn, drawnMade,
            hintsInside: offer.x >= 0,
            threadScrolled: threadView.scrolled,
            // Whether niri has given the surface the size it asks for, so a picture of it
            // isn't taken while it still stands at the last.
            sized: surface.height === surface.implicitHeight,
            over: { focused: Niri.focused, known: Object.keys(Niri.windows).length,
                title: root.window?.title ?? "" } };
    }
}
