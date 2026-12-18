// A line of Super+S's done by a program at his Return, run in Qt's own JavaScript engine,
// the one the shell runs it in: what the agents daemon's `void` is asked, what its answer
// makes of the line said here, who the foot says hears such a line and on which realm,
// which road a line takes where the program isn't there,
// how a start's standing is told, and the lines read back from the void's record, with
// what the list and the thread then say of them. The
// `the-talk-line-says-what-became-of-its-words` check copies modules/quickshell/TalkVoid.js,
// the TalkLine.js and TalkThread.js it's read with, tests/lib/Expect.js and
// tests/lib/Beside.js, Agents' own words as words.json and the line's view as
// talk-line-view.txt beside this file and runs `qml -platform offscreen talk-void.qml`
// after talk-where.qml.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "TalkLine.js" as Said
import "TalkThread.js" as Thread
import "TalkVoid.js" as Void

QtObject {
    Component.onCompleted: Expect.run(() => {
        const when = (hour, minute, second) => new Date(2026, 11, 16, hour, minute,
            second ?? 0).getTime();
        const words = { has: "{who} has it", waiting: "waiting on {who}", void: "the void",
            began: "{who} began from it", taken: "taken back", starting: "starting a cell",
            startingAs: "{who} is starting for it",
            unheld: "no cell has it yet", unstarted: "no cell started for it: {why}",
            unsaid: "nothing came back", follows: "follows it", picks: "picks a line",
            back: "back to the lines", opens: "opens it" };
        const key = "2026-12-16 07:05";
        const line = Object.assign(Said.begun("VOIDAA", "is the reef fix in?",
            "is the reef fix in?\n\n[window] kestrel", when(7, 5, 12)), { asking: true });

        // What the daemon is asked: its ask's name, what the line does, and its fields.
        Expect.same("the daemon is asked by its void ask, with what the line does",
            Void.asked("say", { text: "hi", at: 5, hears: "VOIDAA" }),
            { ask: "void", does: "say", text: "hi", at: 5, hears: "VOIDAA" });

        // Who hears a line said to no session, as the foot names it: the void, and on
        // which realm wherever the shell's record names one, so nothing that isn't that
        // realm's is said there by surprise (Y2YBTS, 2026-12-17 [4c2abebf]).
        const hearing = { hearer: "to the void", hearerOn: "to the void on {realm}" };
        Expect.same("a line to no session says the realm it goes to: the one the record "
                + "names, as written, and never a word of the shell's own",
            [Void.hearer(hearing, "harbour"), Void.hearer(hearing, "cove"),
                Void.hearer(hearing, "$&")],
            ["to the void on harbour", "to the void on cove", "to the void on $&"]);
        Expect.same("where the record names no realm the foot says the void alone",
            [Void.hearer(hearing, ""), Void.hearer(hearing, undefined),
                Void.hearer(hearing, null)],
            ["to the void", "to the void", "to the void"]);
        Expect.same("words with no place for a realm say the void alone, never half a line, "
                + "and no words say nothing",
            [Void.hearer({ hearer: "to the void" }, "harbour"),
                Void.hearer({ hearer: "to the void", hearerOn: "to the void on" }, "harbour"),
                Void.hearer(null, "harbour")],
            ["to the void", "to the void", ""]);
        // The words shipped, which the check copies beside this file as words.json: held
        // to a made-up table alone, a key mistyped in them said no realm on the foot and
        // passed.
        const shipped = Beside.json(Qt.resolvedUrl("words.json")).things
            .find(one => one.id === "agents:line") ?? {};
        const alone = Void.hearer(shipped.said, "");
        Expect.same("the words shipped name the realm on the foot, and the void alone where "
                + "none is named",
            [Void.hearer(shipped.said, "harbour").includes("harbour"), alone !== "",
                alone.includes("harbour") || alone.includes("{realm}")],
            [true, true, false]);
        Expect.same("the empty field's hint shipped says a line may go to a new cell, and "
                + "that the cell is in the cloud",
            ["new", "cell", "cloud"].filter(word => !String(shipped.ask ?? "").includes(word)),
            []);
        // The foot and what the line reports of who hears it read one hearer, of the
        // realm Sessions says a line speaks to, so neither names a realm of its own nor
        // draws it only where two are linked, as a start's row does.
        const view = Beside.viewed(Qt.resolvedUrl("talk-line-view.txt"));
        const heardBy = "readonly property string hearer: "
            + "Void.hearer(said, Sessions.realmSpokenTo)";
        Expect.same("the line's hearer is the realm Sessions says it speaks to, read by its "
                + "foot and by its report alike",
            [view.includes(heardBy), view.split(": root.hearer").length - 1,
                view.includes("said.hearer")],
            [true, 2, false]);

        // What became of an ask: the program's own word, or which road is left.
        const went = { went: "held", line: key, address: "TERN01", who: "Reef fix",
            how: "address", msg: "ab12cd34", ms: 420 };
        Expect.same("an answer saying what the program did is the program's road",
            Void.became({ void: went }), { road: "program", went });
        Expect.same("no daemon, a refusal, or an answer of another shape goes to the session",
            [Void.became(null), Void.became({ error: { code: "unbuilt", message: "no words" } }),
                Void.became({ void: { line: key } }), Void.became({})],
            [{ road: "session", code: "unasked", why: "" },
                { road: "session", code: "unbuilt", why: "no words" },
                { road: "session", code: "unasked", why: "" },
                { road: "session", code: "unasked", why: "" }]);
        Expect.same("a program that ran and never answered goes nowhere else",
            Void.became({ error: { code: "unanswered", message: "20 s" } }),
            { road: "none", why: "20 s" });

        Expect.same("a key's time is read, and nothing of what's no key",
            [Void.timeOf(key), Void.timeOf("07:05"), Void.timeOf(""), Void.timeOf(null)],
            ["07:05", "", "", ""]);
        Expect.same("a cell is named by its address, then what it's for",
            [Void.named("TERN01", "Reef fix"), Void.named("TERN01", ""), Void.named("", "Reef"),
                Void.named(" TERN01 ", undefined)],
            ["TERN01, Reef fix", "TERN01", "Reef", "TERN01"]);

        // Held: keyed, taken back by its key's time, and said as waiting on the cell by
        // its address until the record is served.
        const held = Void.held(line, went);
        Expect.same("a line a cell has is keyed, and can be taken back",
            [held.asking, held.said, held.key, held.kept, held.undo, held.byLine, held.reply],
            [false, "answered", key, "07:05", "07:05", true, "TERN01, Reef fix has it"]);
        Expect.same("before the record is served, it waits on the cell by its address",
            [Said.exchange(held, [], words).waiting, Said.keyOf(held)],
            ["waiting on TERN01, Reef fix", key]);
        Expect.same("while it's asked, it waits on the void, as any line just sent",
            Said.exchange(line, [], words).waiting, "waiting on the void");

        // Unheld, failed, passed on, taken back.
        const unheld = Void.unheld(line, { went: "unheld", line: key, tried: [], near: [] });
        Expect.same("a line no cell claims is keyed and starting a cell",
            [unheld.asking, unheld.said, unheld.key, unheld.byLine,
                Said.exchange(unheld, [], words).stands],
            [false, "starting", key, true, "starting a cell"]);
        // The id the program minted for its cell's hypha goes with the start; the line
        // names the address ahead of the cell only where the record proved the last.
        const minted = { went: "unheld", line: key, tried: [], near: [],
            as: "QEST-20261216-OSPR01" };
        const unproven = Void.unheld(line, Object.assign({ proven: false }, minted), words);
        const proven = Void.unheld(line, Object.assign({ proven: true }, minted), words);
        Expect.same("its start names the id minted for it, and says no address unproven",
            [unproven.under, unproven.said, Said.exchange(unproven, [], words).stands],
            ["QEST-20261216-OSPR01", "starting", "starting a cell"]);
        Expect.same("once the last cell begun so came up at its id, the line says which is "
            + "starting",
            [proven.under, proven.said, Said.exchange(proven, [], words).stands,
                Said.open(proven, [], {})],
            ["QEST-20261216-OSPR01", "starting", "OSPR01 is starting for it", true]);
        Expect.same("a line with no id minted names none, proven or not",
            [unheld.under, Void.unheld(line, { went: "unheld", line: key, proven: true },
                words).starts],
            ["", ""]);
        const failed = Void.failed(line, words.unsaid);
        Expect.same("a line whose asking ended with nothing done says why",
            [failed.asking, failed.said, Said.exchange(failed, [], words).stands],
            [false, "told", "nothing came back"]);
        Expect.same("a line passed to the void's session is as any sent there",
            Void.passed(line), Object.assign({}, line, { asking: false }));
        Expect.same("a line taken back says so",
            [Void.taken(Object.assign({}, held, { said: "taking", taking: "x" })).said,
                Void.taken(held).taking],
            ["taken", ""]);

        // A start: which begin at no place, and what the program is told of how it went.
        const began = { since: when(7, 5, 12), sent: "is the reef fix in?", machine: "skiff",
            line: key };
        const typed = { since: when(7, 6), sent: "start: mend the reef", machine: "" };
        Expect.same("only a start of a line the program wrote down begins at no place",
            [Void.unplaced(began), Void.unplaced(typed), Void.unplaced(null),
                Void.unplaced({ line: "" })],
            [true, false, false, false]);
        Expect.same("its cell begins in the cloud where a machine is offered, else here; "
            + "a start typed here in the cloud either way",
            [Void.beginsOn(began, true), Void.beginsOn(began, false),
                Void.beginsOn(typed, true), Void.beginsOn(typed, false)],
            ["cloud", "", "cloud", "cloud"]);
        Expect.same("a start that's up is told by its line, with the cell and its machine",
            Void.stood({ started: true, address: "OSPR01" }, began),
            { at: when(7, 5, 12), line: key, cell: { address: "OSPR01", machine: "skiff" } });
        Expect.same("a start typed here is told by its words, for the program to write down",
            [Void.stood({ started: true, address: "OSPR01" }, typed),
                Void.stood({ started: false, why: "no machine took it" }, typed)],
            [{ at: when(7, 6), text: "start: mend the reef",
                cell: { address: "OSPR01", machine: "" } },
                { at: when(7, 6), text: "start: mend the reef", why: "no machine took it" }]);
        const started = Void.startedAs(unheld, { went: "started", line: key, address: "OSPR01",
            who: "Reef fix in", ms: 41000 }, words);
        Expect.same("the line of a start that's up names the cell begun",
            [started.said, started.reply, started.undo, started.key],
            ["answered", "OSPR01, Reef fix in has it", "07:05", key]);
        const unstarted = Void.startedAs(unheld, { went: "unstarted", line: key,
            why: "no machine took it: $& none" }, words);
        Expect.same("the line of a start that never began says why, as written",
            [unstarted.said, unstarted.told, Said.exchange(unstarted, [], words).stands],
            ["told", "no cell started for it: no machine took it: $& none",
                "no cell started for it: no machine took it: $& none"]);

        // The lines the program kept, read back from the void's record.
        const other = "2026-12-16 07:09";
        const third = "2026-12-16 07:11";
        const events = [
            { line: key, event: "routed", msg: "ab12cd34", owner: "TERN01", who: "Reef fix",
                how: "address", at: "07:05", words: "is the reef fix in?", since: when(7, 5, 12),
                ms: 420, by: "line" },
            { line: "2026-12-16 07:07", event: "routed", msg: "m1", owner: "KEST01",
                who: "Your orchestrator", at: "07:07" },
            { line: other, event: "unheld", tried: ["an address"], near: [], at: "07:09",
                words: "mend the shoal", since: when(7, 9, 3), ms: 310, by: "line" },
            { line: other, event: "spawned", cell: "OSPR01", who: "Mend the shoal",
                machine: "skiff", since: when(7, 9, 3), ms: 52000, by: "line" },
            { line: third, event: "unheld", tried: [], near: [], at: "07:11",
                words: "count the terns", since: when(7, 11), ms: 280, by: "line" },
            { line: third, event: "unstarted", why: "no machine took it", since: when(7, 11),
                ms: 61000, by: "line" },
            { line: key, event: "answered", msg: "m2", re: "ab12cd34", who: "Reef fix",
                at: "07:20", text: "Merged." }
        ];
        const kept = Void.lines("VOIDAA", events);
        Expect.same("each line the program wrote is read once, by its first event",
            kept.map(one => [one.key, one.line, one.since, one.kept, one.byLine, one.said]),
            [[key, "is the reef fix in?", when(7, 5, 12), "07:05", true, "answered"],
                [other, "mend the shoal", when(7, 9, 3), "07:09", true, "answered"],
                [third, "count the terns", when(7, 11), "07:11", true, "answered"]]);
        Expect.same("one a cell has can be taken back; one answered or unstarted can't",
            kept.map(one => one.undo), ["", "07:09", ""]);
        Expect.same("nothing is read of no record",
            [Void.lines("VOIDAA", null), Void.lines("VOIDAA", [{ line: key, event: "routed" }])],
            [[], []]);
        // Every line the program kept asked every event the void wrote who has it, each
        // time the void wrote one (Joel's journal, 2026-12-18, a chord heard 51 ms late
        // behind it). Counted by how often an event's line is read, never by a clock.
        {
            let reads = 0;
            const counted = event => new Proxy(event, { get: (written, field) => {
                reads += field === "line" ? 1 : 0;
                return written[field];
            } });
            const minutes = Array.from({ length: 40 }, (_, minute) => minute + 10);
            const wrote = minutes.map(minute => ({ line: `2026-12-16 08:${minute}`,
                event: "unheld", tried: [], near: [], at: `08:${minute}`,
                words: `line ${minute}`, since: when(8, minute), ms: 300, by: "line" }));
            const cells = minutes.map(minute => ({ line: `2026-12-16 08:${minute}`,
                event: "spawned", cell: "OSPR01", who: "Mend the shoal", machine: "skiff",
                since: when(8, minute), ms: 52000, by: "line" }));
            const many = wrote.concat(cells).map(counted);
            Expect.same("forty lines the program kept are each read, a cell having each",
                Void.lines("VOIDAA", many).map(one => one.undo),
                minutes.map(minute => `08:${minute}`));
            Expect.expect("forty kept lines read each of the void's eighty events a few times "
                + "in all, not once a line", reads <= 4 * many.length,
                `${reads} reads of a line over ${many.length} events`);
        }

        // What the list says of them: who has each by its address, and how the others stand.
        const says = one => {
            const read = Said.exchange(one, events, words);
            return [read.answers, read.waiting, read.stands];
        };
        Expect.same("the list names the cell a line reached or began by its address",
            kept.map(says),
            [[["Merged."], "", ""], [[], "waiting on OSPR01, Mend the shoal", ""],
                [[], "", "no cell started for it: no machine took it"]]);
        Expect.same("a line no cell has yet says so",
            Said.exchange(kept[1], events.slice(0, 3), words).stands, "no cell has it yet");
        Expect.same("a line the void's session routed still reads by its name alone",
            Said.past(events, "2026-12-16 07:07").waiting, "your orchestrator");

        // The line said here and the one read back are one line, by when he pressed
        // Return: the record holds his words without what went with them.
        Expect.same("a line said here is the one the program kept, by its time",
            [Said.same(held, kept[0]), Said.same(held, kept[1]),
                Said.same(Object.assign({}, held, { since: when(7, 5, 13) }), kept[0])],
            [true, false, false]);
        const gathered = Said.gathered([held, unheld], kept, events, { seen: {} });
        Expect.same("gathered, each shows once, and a line starting a cell stays the shell's",
            gathered.map(one => [one.key, one.said]).sort(),
            [[key, "starting"], [other, "answered"], [third, "answered"]]);
        // A line the program keyed keeps its key, though an earlier routing is free.
        const late = Void.lines("VOIDAA", [events[1], Object.assign({}, events[2],
            { since: when(7, 6, 58) })]);
        Expect.same("a line the program keyed takes no other line's routing as its key",
            Said.keyed(late, [events[1]]).map(one => one.key), [other]);

        // The thread says the same of each event, and Ctrl+] is offered over the list.
        const steps = Thread.threadOf(kept[2], events, words).steps.map(step => step.text);
        Expect.same("a thread says no cell has it, then why none started",
            steps, ["no cell has it yet", "no cell started for it: no machine took it"]);
        const reach = address => ({ OSPR01: "Mend the shoal", TERN01: "Reef fix" })[address]
            ?? null;
        // Until the cell a line reached answers it, which ends its having it, as for
        // any line (TalkHeld.js); a cell begun for one stays where the key goes.
        Expect.same("Ctrl+] goes to the cell a line reached, and to the cell begun for one",
            [Thread.followed(key, events.slice(0, 6), reach),
                Thread.followed(key, events, reach), Thread.followed(other, events, reach),
                Thread.followed(third, events, reach)],
            [{ address: "TERN01", who: "Reef fix" }, null,
                { address: "OSPR01", who: "Mend the shoal" }, null]);
        const footed = asked => Thread.footKeys(Object.assign({ listed: true, opens: false,
            threadOpen: false, typing: false, takes: "" }, asked), words);
        Expect.same("over the lines, the foot offers Ctrl+] where it goes somewhere",
            [footed({ follows: true }), footed({ follows: false }),
                footed({ follows: true, typing: true, opens: true })],
            [[["j", "picks a line"], ["Ctrl+]", "follows it"]], [["j", "picks a line"]],
                [["\u21b5", "opens it"], ["Esc Ctrl+]", "follows it"]]]);
        Expect.same("a line to go from, or a thread, is what Ctrl+] needs, the launcher down",
            [Thread.followable(key, { open: false, opening: false }),
                Thread.followable(null, { open: false, opening: false }),
                Thread.followable(key, { open: true, opening: false })],
            [true, false, false]);
    })
}
