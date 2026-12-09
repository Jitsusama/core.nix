// How Receptors says every receptor of the realms this machine's nodes
// run, in Qt's own JavaScript engine, the one the shell runs it in. The
// `the-launcher-says-how-each-receptor-stands` check copies
// modules/quickshell/launcher/ReceptorRows.js beside this file and runs
// `qml -platform offscreen receptors.qml`, over receptor records as the
// realms' mycelium nodes serve them (kind `receptor`). Those whose node
// isn't answering come first, then those failing, off, reading and quiet,
// each by name, and one standing a way this doesn't know last; a row's note
// says what it took in this hour and today and how much was for Joel,
// its realm only with two realms; its side says how it stands in the
// node's own word and when it last read; the drawer says each figure
// once and leaves out what no node said; the count says how many stand
// each way, every one listed among them, then each realm whose node isn't
// answering with no receptor held to say so on, by its realm where there's
// more than one; and a field holding what no node should say there is read
// as nothing said. It exits 0 once every case holds, and otherwise 1, saying
// which didn't.
import QtQuick
import "Expect.js" as Expect
import "ReceptorRows.js" as Receptors

QtObject {
    Component.onCompleted: Expect.run(cases)

    // The words the vocabulary gives Receptors, as words.json says them.
    readonly property var said: ({
        yesterday: "yesterday", reading: "reading", quiet: "quiet", failing: "failing",
        off: "off", silent: "not answering", asOf: "as of {time}",
        lastRead: "last read {time}",
        hour: "{count} this hour", today: "{count} today", addressed: "{count} for you",
        minutes: "every {count} min", seconds: "every {count} s",
        on: "on {realm} \u00b7 receptor", "count:failing": "{count} failing",
        "count:off": "{count} off", "count:reading": "{count} reading",
        "count:quiet": "{count} quiet", "count:silent": "{count} not answering",
        "count:other": "{count} other", realmSilent: "{realm} not answering"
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
        unheardRealms();
        silence();
        strangeFields();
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
        Expect.same("the count says how many stand each way, those wanting a look first, and"
            + " counts every one listed, one standing a way it doesn't know among the others",
            Receptors.counted(records, said), "1 failing, 1 off, 3 reading, 1 quiet, 1 other");
        Expect.same("with none listed it says nothing", Receptors.counted([], said), "");
    }

    // A realm whose node isn't answering and holds no receptor has no row
    // to say so on, so the count says it: read only where nothing was
    // listed at all, a node that was never there went unsaid as soon as
    // another realm listed one.
    function unheardRealms() {
        Expect.same("a silent realm holding no receptor is unheard; one holding any isn't",
            [Receptors.unheard(["absent", "work"], records), Receptors.unheard([], records)],
            [["absent"], []]);
        Expect.same("the one realm this machine runs, unheard, says only that",
            Receptors.counted([], said, { unheard: ["absent"], realms: 1 }), "not answering");
        Expect.same("one of two says which, after what the other lists",
            Receptors.counted(records, said, { unheard: ["absent"], realms: 2 }),
            "1 failing, 1 off, 3 reading, 1 quiet, 1 other, absent not answering");
        Expect.same("two of two say each",
            Receptors.counted([], said, { unheard: ["absent", "away"], realms: 2 }),
            "absent not answering, away not answering");
        Expect.same("and none unheard says nothing more",
            Receptors.counted([], said, { unheard: [], realms: 2 }), "");
        // Only a record naming its source is a receptor, as a row is made of none
        // other: held to count, one naming none left its silent realm unsaid.
        Expect.same("a silent realm holding only records that name no source is unheard",
            [Receptors.unheard(["absent"], [{ realm: "absent" }, { realm: "absent", source: 7 }]),
                Receptors.unheard(["absent"], [{ realm: "absent", source: "mail" }])],
            [["absent"], []]);
        // The head says the same of them while the place is entered, with no count.
        Expect.same("the realms no row speaks for are said alone, by realm where two are run",
            [Receptors.unheardSaid({ unheard: ["absent"], realms: 1 }, said),
                Receptors.unheardSaid({ unheard: ["absent", "away"], realms: 3 }, said),
                Receptors.unheardSaid({ unheard: [], realms: 2 }, said),
                Receptors.unheardSaid(undefined, said)],
            ["not answering", "absent not answering, away not answering", "", ""]);
        // Which sentence for holding none the place says: its own while every node
        // answers, of the nodes answering while some don't, and that none does.
        Expect.same("what's said for holding none goes by how many realms aren't heard",
            [Receptors.emptyState(0, 2), Receptors.emptyState(1, 2), Receptors.emptyState(2, 2),
                Receptors.emptyState(1, 1), Receptors.emptyState(3, 2), Receptors.emptyState(1, 0),
                Receptors.emptyState(0, 0)],
            ["", "partial", "silent", "silent", "silent", "", ""]);
    }

    // A realm whose node isn't answering: its records are held as they last
    // stood and marked so (Receptors.qml's records), since "reading" would
    // be said of them for as long as the node is down.
    function silence() {
        const one = place(1);
        const held = records.map(record => Object.assign({}, record,
            { silent: record.realm === "work" }));
        const slack = held.find(record => record.source === "slack" && record.silent);
        Expect.same("one whose node isn't answering says so, and when it last read as its last",
            [Receptors.side(slack, one), Receptors.way(slack), Receptors.stands(slack)],
            ["not answering \u00b7 last read 01:58", "silent", false]);
        Expect.same("its drawer says the same of its state and keeps its figures",
            Receptors.drawer(slack, one).facts.slice(0, 2), [
                { label: "State", value: "not answering" },
                { label: "Last Read", value: "01:58" }]);
        Expect.same("those whose node isn't answering lead the list, by name",
            Receptors.ordered(held, named).map(record => `${record.realm}/${record.source}`),
            ["work/calendar", "work/calls", "work/github", "work/ledgers", "work/mail",
                "work/slack", "personal/slack"]);
        Expect.same("and lead the count, each counted once", Receptors.counted(held, said),
            "6 not answering, 1 reading");
        Expect.same("a mark that isn't the shell's own true marks nothing",
            ["yes", 1, null, undefined].map(silent => Receptors.way({ source: "mail",
                state: "quiet", silent })), ["quiet", "quiet", "quiet", "quiet"]);
    }

    // A record is another program's: a field holding a number, a list or an
    // object where a word belongs is read as nothing said, never made into
    // text, which an object with no way to be text refuses by throwing.
    function strangeFields() {
        const one = place(2);
        const bare = Object.create(null);
        const odd = { source: "mail", realm: bare, machine: ["anchor"], state: { is: "off" },
            read_at: bare, since: 7, counts: "many", every: bare, pid: bare, wanted: bare };
        Expect.same("a field that holds no word says nothing: its row is still made",
            [Receptors.rowKey(odd), Receptors.note(odd, one), Receptors.side(odd, one),
                Receptors.way(odd), Receptors.drawer(odd, one)],
            ["receptors:/mail@", "", "", "other",
                { eyebrow: "on  \u00b7 receptor", title: "Mail", facts: [] }]);
        Expect.same("a source that isn't a word is no receptor's",
            [bare, 7, ["mail"], null].map(source => Receptors.sourced({ source })),
            [false, false, false, false]);
        Expect.same("and is neither listed nor counted",
            [Receptors.ordered([{ source: bare, state: "reading" }], named).length,
                Receptors.counted([{ source: bare, state: "reading" }], said)], [0, ""]);
    }
}
