// A rehearsal session's own row in Agents stays and says it rehearses (DM2UB0's ruling
// of 2026-12-18), run in Qt's own JavaScript engine, the one the shell runs it in. The
// `a-rehearsals-row-says-it-rehearses` check copies modules/quickshell/Rehearsals.js
// beside this file with the seam's own rows (modules/agents/contract/places.json), the
// launcher's words for Agents and the sources of the two views that wire it, as text.
// A rehearsal is a session its node started to prove the road an ask takes, and what it
// asks is never the person's. Its row is told by Sessions.qml's `rehearses` alone, the
// one function Sessions.asks judges by, so the row and his list can't disagree. Where
// that says so, the row the agents daemon serves as needing him says the rehearsal's
// words in the place of «needs you», wears no alert and no waiting mark, and leads with
// no Answer, so its Return goes to its session; a session it says nothing of keeps the
// very row served. Every case is gathered before any fails, so a run says them all.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "Rehearsals.js" as Rehearsals

QtObject {
    Component.onCompleted: Expect.run(gathered)

    property var failed: []
    function hold(what, said, meant) {
        const was = JSON.stringify(said);
        if (was !== JSON.stringify(meant))
            failed = failed.concat([`${what}: said ${was}, meant ${JSON.stringify(meant)}`]);
    }
    function gathered() {
        told();
        said();
        wired();
        Expect.expect("a rehearsal's row says it rehearses", failed.length === 0,
            `${failed.length} cases failed:\n${failed.join("\n")}`);
    }

    // The seam's rows, as the agents daemon made them: Chart the Reef, REEF01, needs
    // him for a question, and its row is served in six places.
    readonly property var seam: Beside.json(Qt.resolvedUrl("places.json"))
    function served(key) {
        return seam.find(one => one.key === key).row;
    }
    readonly property var reefs: seam.filter(one => one.row?.kind === "cell"
        && one.row.held?.address === "REEF01").map(one => one.row)
    readonly property var reef: served("row:cells:cell:REEF01")
    // Its page's Standing part as cell_page.rs serves one that needs him: the part of
    // TIDE01's page, keyed and standing as REEF01's.
    readonly property var standing: Object.assign({}, served("row:cell/TIDE01:standing"), {
        key: "row:cell/REEF01:standing", place: "cell/REEF01",
        side: [{ said: "needs you", keep: 3, hue: "alert" }, { said: "thinking", keep: 2 }]
    })

    // The vocabulary's words for a rehearsal's row, as launcher/words/agents.json says
    // them once.
    readonly property var words: (Beside.json(Qt.resolvedUrl("agents-words.json")).things
        .find(thing => thing.id === "agents:rehearses") ?? {}).said ?? {}

    // What Sessions says of its sessions, stood in: `sessions` each say whether
    // Sessions.rehearses would, and `asked` gathers each address looked up.
    function heard(sessions) {
        const asked = [];
        return {
            asked,
            any: () => sessions.some(one => one.rehearses === true),
            sessionAt: address => {
                asked.push(address);
                return sessions.find(one => one.address === address) ?? null;
            },
            rehearses: session => session.rehearses === true,
            parked: session => session.parked === true
        };
    }
    function session(address, kind, more) {
        return Object.assign({ address, presence: { addresses: [address],
            wants: { kind, said: "Which tide?", rehearsal: true } } }, more);
    }

    // Which rows are a rehearsal's is Sessions' to say, by its one judge.
    function told() {
        const none = heard([session("REEF01", "question", {})]);
        hold("with no session rehearsing no row is a rehearsal's, and none looks its "
            + "session up", [reefs.map(row => Rehearsals.laid(row, none)), none.asked],
            [reefs.map(() => null), []]);

        const one = heard([session("REEF01", "question", { rehearses: true }),
            session("TIDE01", "question", {})]);
        hold("a cell's row is a rehearsal's in every place that serves it, only where "
            + "Sessions says its session rehearses",
            [reefs.map(row => Rehearsals.laid(row, one)),
                Rehearsals.laid(served("row:cells:cell:TIDE01"), one),
                Rehearsals.laid(served("row:cells:cell:KELP01"), one)],
            [reefs.map(() => ({ kind: "question", parked: false })), null, null]);
        hold("its page's Standing part is told by its key, as its own row is by what it "
            + "holds", [Rehearsals.laid(standing, one),
                Rehearsals.laid(served("row:cell/TIDE01:standing"), one)],
            [{ kind: "question", parked: false }, null]);

        const others = heard([session("REEF01", "blocked", { rehearses: true,
            parked: true })]);
        hold("it says the kind of ask it lays and whether it is parked",
            Rehearsals.laid(reef, others), { kind: "blocked", parked: true });

        const rows = heard([session("REEF01", "question", { rehearses: true })]);
        hold("a row that says no cell's standing is nobody's, and looks no session up",
            [[served("row:mycelium:cells"), served("row:cell/TIDE01:work"),
                { kind: "cell", held: {} }, { kind: "part", key: "row:cell/REEF01:work" },
                null, undefined].map(row => Rehearsals.laid(row, rows)), rows.asked],
            [[null, null, null, null, null, null], []]);
    }

    // What a row says, by its items' words, a time by its form.
    function sided(row) {
        return row.side.map(item => item.said ?? item.as);
    }
    // A row without the four things a rehearsal's changes.
    function rest(row) {
        const kept = Object.assign({}, row);
        for (const moved of ["side", "hue", "glyph", "acts"])
            delete kept[moved];
        return kept;
    }
    function keys(row) {
        return row.acts.map(act => act.key);
    }

    // What a rehearsal's row says, wears and does.
    function said() {
        hold("the vocabulary says a rehearsal's ask once, each bearing the word",
            words, { question: "rehearsal \u00b7 asks a question",
                blocked: "rehearsal \u00b7 ended blocked" });

        const asks = { kind: "question", parked: false };
        const before = JSON.stringify(reefs);
        const made = reefs.map(row => Rehearsals.rowed(row, asks, words));
        hold("a rehearsing session's row with a question says so in the place of needing "
            + "him, its figures after as served, in every place",
            made.map(sided), reefs.map(row => ["rehearsal \u00b7 asks a question"]
                .concat(sided(row).slice(1))));
        hold("its words keep the place and the keep of those they stand for, in no hue",
            made.map(row => row.side[0]), reefs.map(() => ({
                said: "rehearsal \u00b7 asks a question", keep: 2 })));
        hold("it wears a live program's hue and the agent's mark, never the alert's or "
            + "his waiting mark", made.map(row => `${row.hue} ${row.glyph}`),
            reefs.map(() => "program agent"));
        hold("no item of its side is in the alert's hue",
            made.map(row => row.side.filter(item => item.hue === "alert").length),
            reefs.map(() => 0));
        hold("its Return goes to its session, as any row's, and no act answers its ask",
            made.map(row => [keys(row)[0], keys(row).includes("verb:agent:answer")]),
            reefs.map(() => ["verb:agent:switch", false]));
        hold("its other acts stand in the order served",
            made.map(keys), reefs.map(row => keys(row).slice(1)));
        hold("its name, its note of what it asks, its drawer and all else are as served",
            made.map(rest), reefs.map(rest));
        hold("the rows served are left as they came", JSON.stringify(reefs), before);

        const blocked = Rehearsals.rowed(reef, { kind: "blocked", parked: false }, words);
        hold("one whose run ended blocked says that, and wears and does the same",
            [sided(blocked), blocked.hue, blocked.glyph, keys(blocked)[0]],
            [["rehearsal \u00b7 ended blocked"].concat(sided(reef).slice(1)), "program",
                "agent", "verb:agent:switch"]);

        hold("a session not rehearsing keeps the very row served, untouched",
            [reefs.every(row => Rehearsals.rowed(row, null, words) === row),
                Rehearsals.rowed(null, null, words), JSON.stringify(reefs)],
            [true, null, before]);

        const full = Object.assign({}, reef, { side: [{ said: "84% full", keep: 4,
            hue: "warning" }].concat(reef.side) });
        const nearly = Rehearsals.rowed(full, asks, words);
        hold("one nearly full still warns of it, first, and one parked never looks live",
            [sided(nearly).slice(0, 2), nearly.hue,
                Rehearsals.rowed(full, { kind: "question", parked: true }, words).hue],
            [["84% full", "rehearsal \u00b7 asks a question"], "warning", "muted"]);

        // Kelp Count stands quiet, 84% full, its answer unread: as the daemon would
        // serve one it judged to need nobody.
        const kelp = served("row:cells:cell:KELP01");
        const quiet = Rehearsals.rowed(kelp, asks, words);
        hold("where the row served says nothing of needing him, the words lead its side "
            + "and all it wears and does is as served",
            [sided(quiet), quiet.side[0], quiet.hue, quiet.glyph, keys(quiet), rest(quiet)],
            [["rehearsal \u00b7 asks a question"].concat(sided(kelp)),
                { said: "rehearsal \u00b7 asks a question", keep: 2 }, kelp.hue, kelp.glyph,
                keys(kelp), rest(kelp)]);

        const part = Rehearsals.rowed(standing, asks, words);
        hold("its page's Standing part says the same words where it said needing him",
            [sided(part), part.side[0], part.hue, part.glyph, keys(part)],
            [["rehearsal \u00b7 asks a question", "thinking"],
                { said: "rehearsal \u00b7 asks a question", keep: 3 }, standing.hue,
                standing.glyph, keys(standing)]);
    }

    // Nothing runs Agents' view short of the desktop's, and neither its node nor the
    // agents daemon there says a rehearsal yet, so its wiring is read from its source:
    // every served row is made through the one rewrite, told by Sessions.rehearses and
    // by nothing of the view's own; a Talk answers no rehearsal's ask; and the rows are
    // made again as the set of those rehearsing changes.
    function wired() {
        const view = Beside.viewed(Qt.resolvedUrl("agents-view.txt"));
        const places = Beside.viewed(Qt.resolvedUrl("places-view.txt"));
        const lines = [
            "worded: (row, ready, key) => provider.placeWorded(row, ready, key)",
            "function placeWorded(row, ready, key) { const said = SessionRow.worded(row, "
                + "provider.topSaid, ready.actsOf); const lays = Rehearsals.laid(said, "
                + "rehearsalsHeard); if (lays !== null) Mycelium.noted(rehearsalsKept, "
                + "ready.place, key, { line: lays.kind }); const rehearsed = "
                + 'Rehearsals.rowed(said, lays, Words.of("agents:rehearses").said); '
                + "return provider.keptMarked(rehearsed); }",
            'readonly property var rehearsalsHeard: ({ any: () => Sessions.rehearsed !== "", '
                + "sessionAt: address => provider.sessionAt(address), rehearses: session => "
                + "Sessions.rehearses(session), parked: session => "
                + "Sessions.parked.includes(session) })",
            "const asking = SessionRow.asks(session.presence) && "
                + "!Sessions.parkedAs(session.address) && !Sessions.rehearses(session);",
            "function onRehearsedChanged() { provider.rehearsalsCome(); }",
            "function rehearsalsCome() { const kept = Mycelium.forgot(rehearsalsKept, "
                + "() => null); let gone = places.remade(); for (const [place, keys] of "
                + "kept) gone += places.remadeAt(place, keys); "
                + 'provider.rowsLetGo("a rehearsal\'s ask came or went", gone); }'
        ];
        hold("Agents makes every served row through the one rewrite, told by Sessions' own "
            + "judge, answers no rehearsal's ask in a Talk, and makes its rows again as "
            + "those rehearsing change", lines.map(line => view.split(line).length - 1),
            [1, 1, 1, 1, 1, 1]);
        hold("the view judges no rehearsal itself, and asks Sessions' judge only there",
            ["Rehearsals.leftOut", "Rehearsals.marked", "Sessions.rehearses("]
                .map(named => view.split(named).length - 1), [0, 0, 2]);
        hold("a place hands the rewrite the key each row is made by",
            places.split('const said = typeof worded === "function" ? worded(whole, ready, '
                + "key) : whole;").length - 1, 1);
    }
}
