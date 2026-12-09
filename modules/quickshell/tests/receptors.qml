// How Receptors says every receptor of the realms this machine's nodes
// run, in Qt's own JavaScript engine, the one the shell runs it in. The
// `the-launcher-says-how-each-receptor-stands` check copies
// modules/quickshell/launcher/ReceptorRows.js beside this file and runs
// `qml -platform offscreen receptors.qml`, over receptor records as the
// realms' mycelium nodes serve them (kind `receptor`). Those failing come
// first, then those off, reading and quiet, each by name; a row's note
// says what it took in this hour and today and how much was for Joel,
// its realm only with two realms; its side says how it stands in the
// node's own word and when it last read; the drawer says each figure
// once and leaves out what no node said; and the count says how many
// stand each way. It exits 0 once every case holds, and otherwise 1,
// saying which didn't.
import QtQuick
import "Expect.js" as Expect
import "ReceptorRows.js" as Receptors

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The words the vocabulary gives Receptors, as words.json says them.
    readonly property var said: ({
        yesterday: "yesterday", reading: "reading", quiet: "quiet", failing: "failing",
        off: "off", asOf: "as of {time}", lastRead: "last read {time}",
        hour: "{count} this hour", today: "{count} today", addressed: "{count} for you",
        minutes: "every {count} min", seconds: "every {count} s",
        on: "on {realm} \u00b7 receptor", "count:failing": "{count} failing",
        "count:off": "{count} off", "count:reading": "{count} reading",
        "count:quiet": "{count} quiet"
    })

    // A part's name, as the vocabulary's receptors: parts are named, and its
    // id for one it doesn't name, as Words.qml says one.
    function named(id) {
        return {
            state: "State", read: "Last Read", every: "Reads", hour: "This Hour",
            today: "Today", addressed: "For You", wanted: "Units Wanted", since: "Since",
            machine: "Machine", process: "Process", "source:slack": "Slack",
            "source:github": "GitHub", "source:mail": "Mail", "source:calendar": "Calendar"
        }[id] ?? `receptors:${id}`;
    }

    // Two in the morning, 8 Nov 2026, local time.
    readonly property real now: new Date(2026, 10, 8, 2, 0).getTime()

    function stamp(day, hours, minutes) {
        return new Date(2026, 10, day, hours, minutes, 2).toISOString();
    }

    function place(realms) {
        return {
            said: said, named: named, now: now, realms: realms,
            day: (moment, today) => (new Date(moment).getDate() === new Date(today).getDate()
                ? "" : "yesterday"),
            clock: moment => Qt.formatDateTime(new Date(moment), "HH:mm")
        };
    }

    // As the nodes serve them: Slack reading with all its figures, mail
    // quiet with none for Joel, GitHub failing since last night, the
    // calendar's off, a source the vocabulary doesn't name, one whose
    // state is a word this doesn't know, and the other realm's Slack.
    readonly property var records: [
        { source: "slack", realm: "work", machine: "anchor", state: "reading",
            since: stamp(8, 0, 12), read_at: stamp(8, 1, 58), every: 120, pid: 4194,
            counts: { hour: 11, today: 47, addressed: 9 }, wanted: 16 },
        { source: "mail", realm: "work", machine: "anchor", state: "quiet",
            since: stamp(8, 1, 30), read_at: stamp(8, 1, 59), every: 45,
            counts: { hour: 0, today: 3, addressed: 0 } },
        { source: "github", realm: "work", machine: "anchor", state: "failing",
            since: stamp(7, 23, 41), read_at: stamp(7, 23, 40), every: 300,
            counts: { hour: 0, today: 0, addressed: 0 } },
        { source: "calendar", realm: "work", machine: "anchor", state: "off" },
        { source: "ledgers", realm: "work", machine: "anchor", state: "reading",
            read_at: stamp(8, 1, 57), counts: { hour: 2 } },
        { source: "calls", realm: "work", machine: "anchor", state: "resting",
            read_at: stamp(8, 1, 50) },
        { source: "slack", realm: "personal", machine: "anchor", state: "reading",
            read_at: stamp(8, 1, 58), counts: { hour: 1, today: 1, addressed: 1 } },
        // A record that names no source is no receptor's.
        { realm: "work", state: "reading" }
    ]

    function sourced(source, realm) {
        return records.find(record => record.source === source && record.realm === realm);
    }

    function cases() {
        ordering();
        rowsSaid();
        drawers();
        counting();
    }

    function ordering() {
        const listed = Receptors.ordered(records, named)
            .map(record => `${record.realm}/${record.source}`);
        Expect.same("those failing first, then off, reading by name and realm, quiet, and one"
            + " whose state isn't known last", listed, ["work/github", "work/calendar",
                "work/ledgers", "personal/slack", "work/slack", "work/mail", "work/calls"]);
        Expect.same("a source is named by the vocabulary, else by its own word with a capital",
            ["github", "ledgers", "slack"].map(source => Receptors.named({ source }, named)),
            ["GitHub", "Ledgers", "Slack"]);
        Expect.same("a row is keyed by its realm, source and machine",
            Receptors.rowKey(sourced("slack", "personal")), "receptors:personal/slack@anchor");
    }

    function rowsSaid() {
        const one = place(1);
        const notes = ["slack", "mail", "calendar", "ledgers"]
            .map(source => Receptors.note(sourced(source, "work"), one));
        Expect.same("a note says this hour, today and what was for Joel, leaving out none for"
            + " him and what no node said", notes, ["11 this hour \u00b7 47 today \u00b7 9 for you",
                "0 this hour \u00b7 3 today", "", "2 this hour"]);
        Expect.same("its realm leads a note only where two realms are listed",
            Receptors.note(sourced("slack", "personal"), place(2)),
            "personal \u00b7 1 this hour \u00b7 1 today \u00b7 1 for you");
        const sides = ["slack", "mail", "github", "calendar", "calls"]
            .map(source => Receptors.side(sourced(source, "work"), one));
        Expect.same("a side says how it stands in the node's word and when it last read, as the"
            + " last time where it isn't reading", sides, ["reading \u00b7 as of 01:58",
                "quiet \u00b7 as of 01:59", "failing \u00b7 last read yesterday 23:40", "off",
                "resting \u00b7 last read 01:50"]);
        const whole = stamp(8, 1, 58);
        Expect.same("a moment the node says to the nanosecond, as it does, is the same moment",
            [whole.replace(/\.\d+Z$/, ".123456789Z"), whole.replace(/\.\d+Z$/, "Z"), "soon", null]
                .map(at => Receptors.when(at, one)), ["01:58", "01:58", "", ""]);
        Expect.same("how often it reads is said in minutes where they're whole, else seconds",
            [120, 45, 300, 0, undefined, "60"].map(each => Receptors.every(each, said)),
            ["every 2 min", "every 45 s", "every 5 min", "", "", ""]);
    }

    function drawers() {
        const one = place(1);
        const slack = Receptors.drawer(sourced("slack", "work"), one);
        Expect.same("a drawer says where it is and each figure once", slack, {
            eyebrow: "on work \u00b7 receptor", title: "Slack", facts: [
                { label: "State", value: "reading" }, { label: "Last Read", value: "01:58" },
                { label: "Reads", value: "every 2 min" }, { label: "This Hour", value: "11" },
                { label: "Today", value: "47" }, { label: "For You", value: "9" },
                { label: "Units Wanted", value: "16" }, { label: "Since", value: "00:12" },
                { label: "Machine", value: "anchor" }, { label: "Process", value: "4194" }]
        });
        const off = Receptors.drawer(sourced("calendar", "work"), one);
        Expect.same("a drawer leaves out what no node said", off.facts, [
            { label: "State", value: "off" }, { label: "Machine", value: "anchor" }]);
        const late = Receptors.drawer(sourced("github", "work"), one).facts
            .filter(fact => fact.label === "Last Read" || fact.label === "Since");
        Expect.same("a moment before today says its day", late, [
            { label: "Last Read", value: "yesterday 23:40" },
            { label: "Since", value: "yesterday 23:41" }]);
        const odd = Receptors.drawer({ source: "mail", realm: "work", state: "reading",
            counts: { hour: -1, today: 2.5, addressed: "4" }, every: 0, pid: null,
            read_at: "never" }, one);
        Expect.same("a figure that isn't a whole count, or a time that isn't one, isn't said",
            odd.facts, [{ label: "State", value: "reading" }]);
    }

    function counting() {
        Expect.same("the count says how many stand each way, those wanting a look first",
            Receptors.counted(records, said), "1 failing, 1 off, 3 reading, 1 quiet");
        Expect.same("with none listed it says nothing", Receptors.counted([], said), "");
    }
}
