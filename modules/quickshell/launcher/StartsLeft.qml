// The starts Joel gave Start New Work, each kept from his Return until it's
// seen through (StartsLeft.js says why, and what each is), and what For You
// holds of them: the cells he left until a key of his reads each, and the
// starts that failed until he starts one again or clears it. A cell's row
// that goes with no key of his on it, since a key of his reached its cell
// elsewhere or its session ended, says why in the journal (leaves). Kept in
// the shell's state folder so a shell started again, as every update starts
// it, still holds them: a cell started a minute before an update is as left
// after it as before, and one still coming up then is watched on.
//
// The file is read as the shell starts and again as another shell writes
// it, as the one a switch hands over to or from does (followed), and
// written whole at each change, off the shell's thread, one write at a
// time (Kept.js), and, blocking, as the shell stops with one going or owed.
import qs
import Quickshell
import Quickshell.Io
import QtQuick
import "../Kept.js" as Kept
import "../When.js" as When
import "ForYou.js" as ForYou
import "ForYouKeys.js" as ForYouKeys
import "Openings.js" as Openings
import "Presented.js" as Presented
import "Sprouting.js" as Sprouting
import "StartSaid.js" as StartSaid
import "StartsLeft.js" as StartsLeft

Scope {
    id: root

    // Those kept, the oldest first.
    property var held: []
    // What For You holds of them, each `{ key, at, one }` (StartsLeft.held).
    readonly property var shown: StartsLeft.held(held)
    // The addresses of the cells left that were out of reach as last judged.
    property var away: []

    // His Return asked the start `one`.
    function asked(one) {
        keep(StartsLeft.asked(held, one));
    }
    // The start asked at `at` ended `how`, told him as `said` (StartsLeft.answered).
    function answered(at, how, said) {
        keep(StartsLeft.answered(held, at, { how, said }, Date.now()));
    }
    // The start asked at `at` is kept no more: its cell stood, or he cleared it.
    function ended(at) {
        keep(StartsLeft.ended(held, at));
    }
    // The start the daemon keeps by `token`, or null.
    function startBy(token) {
        return StartsLeft.startBy(held, String(token ?? ""));
    }
    // `one`, cleared, is put back as it was (his u).
    function putBack(one) {
        keep(StartsLeft.putBack(held, one));
    }

    // Whether this shell watches the starts kept: at once started alone, and
    // one a switch loaded held only once it's released, which is after the
    // shell it takes over from, which watches them until then, has ended
    // (StartsLeft.watches).
    readonly property bool watches: StartsLeft.watches(Quickshell.env("QS_HELD"),
        agents?.launcher?.serves)
    // The starts kept coming up are watched on from then, so each is told
    // as it stands or is lost, once: a moment on, so what holds this is whole.
    // A shell released reads the file again first, as the shell before it
    // wrote it last while it stopped, which the file's watch may not have
    // said yet, and says in the journal that it watches from here, so a
    // switch that left no shell watching reads as one with no such line.
    Timer {
        interval: 1
        running: root.watches
        onTriggered: {
            root.read();
            if (String(Quickshell.env("QS_HELD") ?? "") !== "") {
                root.followed();
                console.info("launcher: released, this shell watches the starts kept from here");
            }
            root.agents.openings = root.agents.openings.concat(
                StartsLeft.watched(root.held, Date.now(), root.agents.openings));
            root.unheard();
        }
    }

    // The tokens of the starts being asked of the daemon (unheard).
    property var asking: ({})
    // A start kept that no shell hears the end of (StartsLeft.unheard), as one
    // whose shell went before any answer came, is asked of the agents daemon
    // by its token, as this shell looks at the starts the daemon keeps
    // (Agents' sproutsKept). One it still keeps ends by its record. One it
    // keeps no more has no end to come, so it's ended here as unanswered:
    // journalled and told as any start's end is, and held by For You, where
    // it was kept, his words in it, with no row and no line of its end.
    // Never by a shell still held, whose asker is up beside it.
    function unheard() {
        const daemon = agents.rowsKind;
        if (!watches || !daemon || daemon.state !== "answering")
            return;
        const known = () => StartsLeft.endsHeard(agents.sproutTokens, agents.sproutChecking,
            agents.sproutsServed(), asking);
        const stood = StartsLeft.unheard(held, known(), Date.now(),
            Sprouting.ASKER_ANSWERS_MS);
        if (stood.next !== null)
            agents.sproutAgainIn(stood.next);
        if (stood.ask.length === 0)
            return;
        stood.ask.forEach(one => {
            asking[one.token] = true;
        });
        daemon.ask({ ask: "sprout-kept", starts: stood.ask.map(one => one.token) }, answer => {
            stood.ask.forEach(one => {
                delete asking[one.token];
            });
            if (!Array.isArray(answer?.kept)) {
                agents.sproutAgainIn(Sprouting.SETTLE_MS);
                return;
            }
            const how = Sprouting.ended(null, agents.sproutWords());
            StartsLeft.unkept(stood.ask, answer, held, known()).forEach(one => {
                agents.sproutReaches(how);
                agents.sproutEnded(one.asked, Openings.endOf(how, false));
                root.answered(one.asked, how, Sprouting.told(how, agents.sproutWords()));
            });
        });
    }

    // The cell `one` is up and he was told so rather than taken to it.
    // Those whose cells have ended since go as it comes, so the file never
    // grows by what nothing lists, and the journal says each row gone so.
    function left(one) {
        leaves(StartsLeft.left(StartsLeft.standing(held, sessions()), one), "ended");
    }

    // A key of his read the cell at `address`: he went to it from here, said
    // or answered something to it, typed a line in its own window or cleared it.
    // By the `road` its caller names: his Return or his d on its row ("row"),
    // or a line he typed ("typed"). Told with none, as Agents tells every act
    // of his on a session (its onVisited), it's the row's own Return while
    // that goes, and otherwise a key of his elsewhere than the row, which
    // the journal says (leaves).
    function visited(address, road) {
        leaves(StartsLeft.without(held, address), road ?? StartsLeft.roadOf(address, returning));
    }
    // The cell left his Return on its row is going to, while it goes
    // (goToLeft): Go To tells he was at it before it returns.
    property string returning: ""
    // `next` is kept in place of what's held, and the journal says of each
    // cell left that goes by it, by `road`, why its row went from For You,
    // where no key of his on the row took it (StartsLeft.goneSaid).
    function leaves(next, road) {
        StartsLeft.goneSaid(held, next, road).forEach(line => console.info(line));
        keep(next);
    }

    // Those running and parked, as a cell left is judged still to stand.
    function sessions() {
        return Sessions.running.concat(Sessions.parked);
    }
    // Judged as he opens the launcher, where he'd meet them, and only once
    // the sessions are heard, since before that none is here and each would
    // go: a cell left that has ended is held no more, which the journal says
    // of its row (leaves), and one whose machine can't be reached stays, said
    // out of reach. One he went to and typed nothing in is drawn unread,
    // which the journal says each opening, by its row and when he was there,
    // so an hour counts those he met so.
    function judged() {
        if (!Sessions.heard)
            return;
        typed();
        if (cells && Date.now() - keysSince >= ForYouKeys.STAYED)
            seen();
        leaves(StartsLeft.standing(held, sessions()), "ended");
        const out = StartsLeft.away(held, sessions());
        if (JSON.stringify(out) !== JSON.stringify(away))
            away = out;
        StartsLeft.held(held).filter(each => Number.isFinite(each.one.there)).forEach(each => {
            console.info("Now: went to, typed nothing, still unread: "
                + `${Presented.quoted(each.key)} there ${When.clock(each.one.there)}`);
        });
    }

    // Agents, the place these are of: it makes their rows (its thing and
    // member), goes to a cell (goToFor) and starts new work (sprout).
    property var agents: null

    // The rows For You holds of them, each with the thing it counts, among
    // what might interest him: none asks anything of him, so none rings and Needs
    // You never counts one (Y2YBTS and A1OT7J, 2026-12-16). `kept` makes a
    // row once for its key while what it's made of reads the same.
    function rows(kept) {
        // The folders a failed start's could be taken for: those of the
        // starts kept and those Start New Work lists, read only with one
        // to say.
        const others = shown.some(each => each.one.address === undefined)
            ? StartsLeft.folders(held).concat(agents.startFolders()) : [];
        const said = Words.of("agents:start-new-work").said ?? {};
        return shown.map(each => {
            const cell = each.one.address !== undefined;
            const out = cell && away.includes(each.one.address);
            const side = cell ? StartsLeft.thereSaid(each.one, said, momentSaid(each.one.there))
                : StartsLeft.sideSaid(each.one, said, others);
            return {
                row: kept(each.key, JSON.stringify([each.one, out, side]),
                    () => cell ? root.leftRow(each.one, out, side)
                        : root.failedRow(each.one, side)),
                thing: { kind: "look", since: each.at }
            };
        });
    }
    // When he was at a cell left, as For You says every moment (ForYou.js's
    // moment, with When's day and clock, as Now.qml's forYouSaid hands them).
    function momentSaid(at) {
        const said = Words.of("on:waiting").said ?? {};
        return ForYou.moment(at, Date.now(), {
            moment: said.moment,
            day: (time, today) => When.day(time, today, {
                yesterday: said.yesterday,
                tomorrow: said.tomorrow,
                date: (date, format) => Qt.formatDate(date, format)
            }),
            time: time => When.clock(time)
        });
    }
    // A cell he left as For You lists it: by its address and what it's for, as
    // its notice said it, where it runs at its side, and Return goes to its cell
    // as its own row's Go To does, which reads it, so it leaves as he goes: the
    // foot says so whole (Launcher.qml's returnSaid), since no other road there
    // reads it but a line he types. One he went to and typed nothing in says
    // `there` at its side instead, when he was and that it's still unread.
    // What it was named as it came up is kept: read live, every session's move
    // would make For You's rows again while one stood. One `out` of reach says
    // so at its side, in the muted ink a cell out of reach wears. d clears it
    // from what's kept too, so one that can never be told ended goes at his word.
    function leftRow(one, out, there) {
        const clear = clears(`started:${one.address}`,
            () => root.visited(one.address, "row"), one);
        const goes = agents.thing({
            key: "verb:agent:switch",
            verb: Words.verb("verb:agent:switch"),
            verbSaid: (Words.of("agents:start-new-work").said ?? {}).leftGoes ?? "",
            name: Words.name("verb:agent:switch"),
            glyph: Words.glyph("verb:agent:switch"),
            hue: "action",
            later: true,
            run: () => root.goToLeft(one)
        });
        return agents.member({
            thing: true,
            key: `on:waiting:started:${one.address}`,
            name: Openings.cellSaid(one.address, one.title),
            glyph: Theme.glyph.agent,
            hue: out ? "muted" : "action",
            side: out ? machineSaid("away", one) : there || one.machine,
            forYou: { kind: "look", source: "sessions" },
            returns: goes,
            verbs: () => [goes, clear]
        });
    }
    // Clear It as a row of these brings its own, named by `key`: `run` drops
    // what's kept of `one`, and his u puts it back.
    function clears(key, run, one) {
        return agents.thing(Object.assign({
            key: `verb:on:look:clear:${key}`,
            verb: Words.verb("verb:on:look:clear"),
            name: Words.name("verb:on:look:clear"),
            glyph: Words.glyph("verb:on:look:clear"),
            hue: "action",
            stays: true,
            run,
            undo: () => root.putBack(one)
        }, Words.ending("verb:on:look:clear")));
    }
    function machineSaid(key, one) {
        return Openings.filled(Words.of("agents:machine").said ?? {}, key,
            { machine: one.machine });
    }
    // Goes to the cell left `one`. Where nobody is found there, one whose
    // machine can't be reached is said so and stays, since it may be there
    // still, as is any while the sessions aren't heard; one that has ended
    // since is said gone, as a Go To that finds nobody is (Launcher.qml's
    // toldGone), and held no more: a press must never do nothing.
    function goToLeft(one) {
        returning = one.address;
        let went = false;
        try {
            went = agents.goToFor(one.address) !== null;
        } finally {
            returning = "";
        }
        if (went)
            return;
        const end = StartsLeft.unfound(one, sessions(), Sessions.heard);
        if (end !== "gone") {
            agents.launcher?.tellOnOpen([[Openings.cellSaid(one.address, one.title),
                machineSaid(end, one)]], true);
            return;
        }
        agents.launcher?.toldGone?.();
        visited(one.address, "row");
    }
    // Starts `one` again, a start that failed, from its row (failedRow): forgotten as
    // made unless it may have started (StartsLeft.forgets), so his Return there starts
    // it rather than says when it was asked, and its keys spent, since he waits on no
    // act of it and its cell may open no window under him. Asked, the row leaves and
    // the foot says so. Not asked, it's made again as it was, so the same words on the
    // act still say when they were asked; a refusal is told as any start's is and the
    // row stays, and what only its act would say, the foot says (StartsLeft.again).
    // Here rather than in Agents, which makes this component by the script's own name
    // and so can't read the script by it: asked there, his Return did nothing at all.
    function startAgain(one) {
        const made = agents.sproutsMade;
        const anew = StartsLeft.forgets(one);
        if (anew)
            agents.sproutsMade = StartSaid.forgot(made, one);
        const did = agents.sprout(one.key, one.words, one.folder, one.on);
        const does = StartsLeft.again(did);
        if (did === "asked")
            agents.sproutGiven = Openings.spent(agents.sproutGiven);
        else if (anew)
            agents.sproutsMade = made;
        if (does.leaves)
            ended(one.asked);
        if (does.says)
            agents.launcher?.tellOnOpen([[Words.name("agents:start-new-work"),
                agents.sproutSaid[one.key] ?? ""]], true);
    }
    // A start that failed as For You lists it: named by the words he gave it,
    // which of the three ends it came to at its `side` and where it was to
    // start (StartsLeft.sideSaid), in the warning's ink, and what he was told
    // of it as its note. Return starts it again as it was asked; d clears it,
    // and u puts it back.
    function failedRow(one, side) {
        const again = agents.thing({
            key: `verb:agents:start-new-work:again:${one.asked}`,
            verb: Words.verb("verb:agents:start-new-work:again"),
            name: Words.name("verb:agents:start-new-work:again"),
            glyph: Words.glyph("verb:agents:start-new-work:again"),
            hue: "action",
            stays: true,
            run: () => root.startAgain(one)
        });
        const clear = clears(`unstarted:${one.asked}`, () => root.ended(one.asked), one);
        return agents.member({
            thing: true,
            key: `on:waiting:unstarted:${one.asked}`,
            name: one.words,
            glyph: Words.glyph("agents:start-new-work"),
            hue: "warning",
            side,
            note: one.failed,
            forYou: { kind: "look", source: "sessions" },
            returns: again,
            verbs: () => [again, clear]
        });
    }

    // A cell he reached by a road that isn't the launcher's, as its own
    // window walked to or a portal typed in a terminal, is one he's been
    // at once the window with the keys has shown it for a stay
    // (ForYouKeys.STAYED): the pointer crossing a window gives it the keys
    // for less. Being at it reads nothing: its row then says he was there
    // and is still unread (seen), and a line he types there is what reads it
    // (typed). Nothing says a portal changed what it shows (Sessions.qml's
    // windowShows), so it's asked a stay after the keys move, a stay after a
    // cell is first left, and as he opens the launcher, where he'd meet the
    // row: a portal typed where the keys already were is seen by then.
    readonly property bool cells: shown.some(each => each.one.address !== undefined)
    // When the keys last came to a window, or a cell was first left.
    property real keysSince: 0
    onCellsChanged: {
        if (cells) {
            keysSince = Date.now();
            stayed.restart();
        }
    }
    Connections {
        target: Niri
        enabled: root.cells

        function onFocusedChanged() {
            if ((Niri.focused ?? null) !== null)
                root.keysSince = Date.now();
            stayed.restart();
        }
    }
    Timer {
        id: stayed

        interval: ForYouKeys.STAYED
        onTriggered: {
            if ((Niri.focused ?? null) !== null)
                root.seen();
        }
    }
    // Those the window the keys are in, or were as a layer took them, shows
    // are ones he's been at, which each keeps the time of (StartsLeft.wentTo).
    // Asked of the window alone (Sessions.qml's windowShows), never of
    // whether it is in front of him now (focusShows): it's asked as he
    // opens the launcher, whose layer then holds his keys, of where he was
    // before it; and being there rings nothing and reads nothing.
    function seen() {
        const cell = Sessions.focusCell();
        const all = sessions();
        keep(StartsLeft.wentTo(held, StartsLeft.shown(held, address => all.some(session =>
            StartsLeft.capitals(session.address) === StartsLeft.capitals(address)
            && Sessions.windowShows(session, cell))), Date.now()));
    }
    // A line he typed in a cell's own window since it was left reads its row,
    // by when its session says he last wrote in it (StartsLeft.typedIn), on
    // whichever machine it runs; the journal says each row read so. Asked as
    // the launcher opens and as the sessions move, so the row has gone by
    // when he'd meet it. A session whose harness says no such time reads
    // none, and its row stays until his Return or his d.
    function typed() {
        const all = sessions();
        const spoke = address => StartsLeft.spokeAt(all.find(session =>
            StartsLeft.capitals(session.address) === StartsLeft.capitals(address))?.presence);
        const those = StartsLeft.typedIn(held, spoke);
        StartsLeft.held(held).filter(each => those.includes(each.one.address)).forEach(each => {
            console.info("Now: read by a line he typed in its own window: "
                + `${Presented.quoted(each.key)} typed ${When.clock(spoke(each.one.address))}`);
            visited(each.one.address, "typed");
        });
    }
    Connections {
        target: Sessions
        enabled: root.cells

        function onRunningChanged() {
            root.typed();
        }
        function onParkedChanged() {
            root.typed();
        }
    }

    function keep(next) {
        if (next === held)
            return;
        held = next;
        write();
    }

    // Whether a write is going and whether one is owed after it (Kept.js).
    property var keeping: Kept.idle()
    function write() {
        const text = JSON.stringify(held);
        const asked = Kept.asked(keeping, text, file.text());
        keeping = asked.state;
        if (asked.write)
            file.setText(text);
    }
    function written() {
        const ended = Kept.ended(keeping);
        keeping = ended.state;
        if (ended.again)
            Qt.callLater(() => root.write());
    }

    // Another shell wrote the file, as the one a switch hands over from does
    // while this one stands held beside it, and this one to it: what it says
    // is taken, unless a write of this shell's is going or owed, which is the
    // later word, or it says no list, as a file caught half made would. The
    // file is read again and waited for (its blockAllReads), so what's taken
    // is what this change left and not the text from before it.
    function followed() {
        if (Kept.owedAtStop(keeping))
            return;
        file.reload();
        const said = StartsLeft.read(file.text(), null);
        if (said !== null && JSON.stringify(said) !== JSON.stringify(held))
            held = said;
    }

    // Said once a shell, since every change would say it again.
    property bool failSaid: false

    FileView {
        id: file
        path: Quickshell.statePath("agents-starts-left.json")
        blockLoading: true
        // Every read waits for a load asked before it: blockLoading alone
        // waits only for the first, and a read after a reload would give the
        // text from before the change it follows.
        blockAllReads: true
        blockWrites: false
        printErrors: false
        watchChanges: true
        onFileChanged: root.followed()
        onSaved: root.written()
        onSaveFailed: error => {
            if (!root.failSaid) {
                root.failSaid = true;
                console.warn("launcher: "
                    + Kept.failedSaid("the starts kept", FileViewError.toString(error)));
            }
            root.written();
        }
    }

    // Read as it's first asked for, by whichever of this and what holds it
    // completes first.
    property bool wasRead: false
    function read() {
        if (wasRead)
            return;
        wasRead = true;
        held = StartsLeft.read(file.text(), []);
    }
    Component.onCompleted: read()

    // As the shell stops, a write still going or owed is written before it goes.
    Component.onDestruction: {
        if (Kept.owedAtStop(keeping)) {
            file.blockWrites = true;
            file.setText(JSON.stringify(held));
        }
    }
}
