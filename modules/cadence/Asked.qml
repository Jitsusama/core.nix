// Asked For in the launcher: what Joel asked the agents for that is
// still open, one view of it all (WCJQSG, 2026-11-26, d903dead, loop 6).
// Typing "asked" or "asked for" answers with its headline, "4 of 30
// with no one on it", and a row a seat: its quest, how many it has open
// and, only where true, that it isn't on them. A seat steps into what it
// has open: each pain in his own words, then each must, marked as said
// by its session. Return on one talks to its seat, and the act after
// copies his words, or a must's key, never its session's words as his.
// No row says a date to meet but a must's outside time: he works by
// order of importance, which the seats come in.
//
// The rows and the headline are cadence-spec's (./spec), served ready
// over its socket beside Spec's (ReadyRows.qml), so nothing is read,
// worded or ordered here (Joel, 2026-11-10: "the daemons need to be the
// data layer"). The daemon reads them only while Asked For can be seen
// (Seen.js), and at most once a minute. Only Talk is the shell's: the
// daemon names the seat to talk to, and Agents, which holds the sessions
// and every talk, does it. A seat with no session Agents holds can't be
// talked to, so its row says so once and Return on what it has open
// copies his words instead.
import qs
import Quickshell
import QtQuick
import "Seen.js" as Seen
import "ReadyRows.js" as Ready

Provider {
    id: provider

    // The words it answers whole, and by their start (Provider.qml).
    questions: Words.answers("agents:asked-for")

    // Whether its rows can be seen: its answer, or words typed that ask
    // it, or a row of it, so the daemon reads them only then.
    readonly property bool seen: Seen.seen(launcher, provider, [],
        typed => Seen.asks(questions, plainly(typed)))

    ReadyRows {
        id: ready

        socket: `${Quickshell.env("XDG_RUNTIME_DIR") ?? ""}/daemons/cadence-spec.sock`
        place: "asked"
        beside: ["head"]
        live: provider.seen
        paced: provider.launcher
        maker: provider
        drawn: provider.launcher?.open ?? false
        make: (row, key) => ready.thing(provider.reaching(row), key,
            { hue: row.hue || "agent" })
        actMade: (key, one, row) => provider.talkTo(one)
    }
    // What the daemon serves, for a reader told of each change it hears.
    readonly property alias served: ready

    // The act the daemon serves to talk to a seat, by its key, as Agents
    // names its own.
    readonly property string talk: "verb:agent:talk"

    // Agents, which Talk goes through; none on a machine without it.
    property var agents: source("agents")

    function source(name) {
        return (provider.launcher?.sources ?? []).find(one => one.settings.name === name) ?? null;
    }

    // The session Agents holds for the seat going by `address`, running
    // or parked, or null.
    function sessionOf(address) {
        return address && agents ? agents.sessionAt(address) ?? null : null;
    }

    // Talk to a seat, as Agents makes it for the session it holds, so the
    // words go, are kept and are answered as any talk is; null for any
    // other act, and for a seat with no session.
    function talkTo(one) {
        const session = one?.key === talk ? sessionOf(one.ask?.address) : null;
        return session ? agents.sessionAct(session, "talk") : null;
    }

    // A row as it's made where its seat has no session to talk to: a
    // seat's row says so in its note, once for all it has open, and a row
    // inside it loses its Talk, which would reach nobody, so Return copies
    // his words. Any other row is made as served.
    function reaching(row) {
        if (!row.owner || sessionOf(row.owner) !== null)
            return row;
        if (row.kind === "seat")
            return Object.assign({}, row,
                { note: Words.of("asked:seat").said?.unreached ?? "" });
        return Object.assign({}, row,
            { acts: (row.acts ?? []).filter(one => one.key !== talk) });
    }

    // The seats served that have a session to talk to, by address, so the
    // rows are made again only as a seat's session comes or goes: a row
    // is kept as made until its record changes, which a session starting
    // doesn't do.
    readonly property string reached: {
        const seats = [];
        for (const key of ready.keys) {
            const row = ready.held[key]?.row;
            if (row?.kind === "seat" && sessionOf(row.owner) !== null)
                seats.push(row.owner);
        }
        return seats.join(" ");
    }
    onReachedChanged: {
        ready.remade();
        if (seen)
            answered();
    }

    // Whether the daemon has served its headline, saying nothing where
    // nothing he asked for is open.
    readonly property bool headed: ready.placings >= 0 && !!ready.held["head:asked"]

    // Whether the daemon hasn't yet answered this watch whole, so a
    // terminal's show asks again rather than printing what it held before
    // (Provider.stillReading).
    stillReading: provider.seen && ready.link !== null && ready.state !== "not answering"
        && (!ready.link.answeredThisWatch || !headed)

    function answer(typed) {
        if (asks(typed) === "" || ready.state === "not answering")
            return null;
        if (!(ready.link?.answered ?? false) || !headed)
            return {
                headline: "\u2026",
                parted: true,
                rows: [],
                asking: true,
                glyph: Words.glyph("agents:asked-for"),
                note: "",
                live: provider
            };
        const head = ready.held["head:asked"]?.head ?? {};
        return {
            headline: head.said ?? "",
            warns: head.glyph === "failed",
            glyph: Ready.glyphOf(head.glyph ?? "", Theme.glyph) || Words.glyph("agents:asked-for"),
            rows: ready.rows(),
            note: "",
            // Its answer and each row are Asked For's, so the daemon is
            // watched while one is stepped into (Seen.js).
            live: provider
        };
    }

    // A watch's rows coming or going are answered again while seen, and
    // once its whole answer is heard, as Firmware's are.
    Connections {
        target: ready

        function onHeard(changed, gone) {
            if (provider.seen)
                provider.answered();
        }
    }
    Connections {
        target: ready.link

        function onAnsweredChanged() {
            if (ready.link.answered && provider.seen)
                provider.answered();
        }
    }
}
