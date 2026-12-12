// How the margin sets its glyphs, run in Qt's own JavaScript engine, the
// one the shell runs it in. The `the-margins-marks-stand-level` check
// copies Marks.js and pieces/Holding.js beside this file and runs `qml -platform offscreen
// marks.qml` over ink measured as TextMetrics measures it: from the
// baseline, its top negative.
import QtQuick
import "Marks.js" as Marks
import "Holding.js" as Holding

QtObject {
    // A test that throws ends as a failure, rather than leaving qml running.
    Component.onCompleted: {
        try {
            run();
        } catch (error) {
            console.warn(`the test threw: ${error}`);
            Qt.exit(1);
        }
    }

    function run() {
        const failures = [];
        const near = (a, b) => Math.abs(a - b) < 1e-9;
        const expect = (name, got, want) => {
            if (!(typeof want === "number" ? near(got, want)
                : JSON.stringify(got) === JSON.stringify(want)))
                failures.push(`${name}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
        };

        // Each glyph's ink, set to 8 high on the middle of a 12 high gap,
        // so its top is 2 down and its foot 2 up, whatever its size was.
        // [what, its ink at the size it was measured at]
        const glyphs = [
            ["a tall glyph", { x: 1, y: -14, width: 12, height: 16 }],
            ["a short one, as pi is", { x: 0.5, y: -6, width: 7, height: 6 }],
            ["a wide one, as the screen share is", { x: 0, y: -9, width: 20, height: 10 }],
            ["one that hangs below its baseline", { x: 2, y: -4, width: 8, height: 8 }]
        ];
        for (const [what, ink] of glyphs) {
            const set = Marks.fit(ink, 8, 6);
            // Where its ink lands once the font is scaled and its baseline
            // moved where fit says.
            const top = set.baseline + ink.y * set.scale;
            expect(`${what}: its height`, ink.height * set.scale, 8);
            expect(`${what}: its top`, top, 2);
            expect(`${what}: its foot`, top + ink.height * set.scale, 10);
            expect(`${what}: its left`, set.x + ink.x * set.scale, 0);
            expect(`${what}: its width`, set.width, ink.width * set.scale);
        }
        expect("a glyph with no ink takes no room",
            Marks.fit({ x: 0, y: 0, width: 0, height: 0 }, 8, 6),
            { scale: 1, x: 0, baseline: 6, width: 0 });

        // From the corner inward, on air, then what wants Joel, then what's
        // left on, each in the overview's order; drawn left to right, so
        // the corner's is last.
        const thing = (name, kind, order) => ({ name: name, kind: kind, order: order });
        expect("the corner holds what's on air",
            Marks.arranged([
                thing("awake", "leftOn", 60),
                thing("pi", "wants", 53),
                thing("camera", "onAir", 85),
                thing("caps", "leftOn", 75),
                thing("sharing", "onAir", 80),
                thing("battery", "wants", 30)
            ]).map(one => one.name),
            ["caps", "awake", "pi", "battery", "camera", "sharing"]);
        expect("nothing on, nothing drawn", Marks.arranged([]), []);

        // Colour says only how much it asks.
        const piece = (kind, now) => ({ kind: kind, now: now });
        expect("on air is strong", Marks.tone(piece("onAir", false)), "strong");
        expect("what wants Joel is strong", Marks.tone(piece("wants", false)), "strong");
        expect("what's left on is muted", Marks.tone(piece("leftOn", false)), "muted");
        expect("what needs him now is the alert", Marks.tone(piece("wants", true)), "alert");
        expect("left on but needed now is the alert too",
            Marks.tone(piece("leftOn", true)), "alert");
        // A want of the many, as Slack's unread channel posts, is muted,
        // and lights strong only once something in it is to Joel himself.
        expect("a hushed want is muted",
            Marks.tone({ kind: "wants", now: false, hushed: true }), "muted");
        expect("a hushed want needed now is still the alert",
            Marks.tone({ kind: "wants", now: true, hushed: true }), "alert");
        // A program's want is hushed but for a notice of its to Joel, one the
        // notices daemon says chimes, unread since he was last in its window.
        const notice = (at, more) => Object.assign({ app: "Slack", at: at, chimes: true,
            read: false }, more);
        expect("one to him, unread since he was in its window, waits",
            Marks.toHim([notice(200)], "slack", 100), true);
        expect("nor one read, one from before he was there, nor one only counted",
            Marks.toHim([notice(200, { read: true }), notice(50),
                notice(200, { chimes: false })], "slack", 100), false);
        expect("nor another program's",
            Marks.toHim([notice(200, { app: "Mail" })], "slack", 100), false);

        // Something on air that goes stays a while, muted, where it was, so
        // a camera let go is still seen to have been on; left on or
        // wanting Joel goes at once.
        const lit = (mark, kind) => ({ mark: mark, kind: kind, tone: "strong" });
        const camera = lit("camera", "onAir");
        const pi = lit("pi", "wants");
        let kept = Marks.lingers([], [camera, pi], [], { at: 1000, linger: 15000 });
        expect("a camera let go lingers, muted, and pi doesn't",
            kept.map(one => [one.mark, one.until, one.thing.tone, one.thing.kind]),
            [["camera", 16000, "muted", "onAir"]]);
        expect("what lingered is still the thing it was", camera.tone, "strong");
        kept = Marks.lingers(kept, [], [], { at: 9000, linger: 15000 });
        expect("it lingers till its time", kept.map(one => one.mark), ["camera"]);
        expect("then goes", Marks.lingers(kept, [], [], { at: 16000, linger: 15000 }), []);
        expect("taken again, it lingers no more",
            Marks.lingers(kept, [], [camera], { at: 2000, linger: 15000 }), []);
        expect("let go while it lingers, it lingers once",
            Marks.lingers(kept, [camera], [], { at: 5000, linger: 15000 }).map(one => one.until), [16000]);

        // What a notice will say waits a moment, so its glyph never shows
        // only to go as the card comes; the rest is drawn at once.
        const said = { mark: "agent", app: "pi" };
        const plain = { mark: "awake", app: "" };
        let waits = Marks.awaited([], [], [said, plain], { at: 1000, wait: 1000 });
        expect("pi's want waits, Keep Awake doesn't",
            waits, [{ mark: "agent", until: 2000 }]);
        expect("still lit, it keeps its time",
            Marks.awaited(waits, [said], [said], { at: 1500, wait: 1000 }),
            [{ mark: "agent", until: 2000 }]);
        expect("then it's drawn",
            Marks.awaited(waits, [said], [said], { at: 2000, wait: 1000 }), []);
        expect("gone, it waits no more", Marks.awaited(waits, [said], [], { at: 1500, wait: 1000 }),
            []);

        // Lag lasts while the same thing keeps the desktop or apps waiting.
        const waited = (worst, who, since) => ({ worst, who, since });
        expect("nothing waits, nothing lasts", Marks.lasted(waited("", "", null), null, 100), null);
        let lag = Marks.lasted(waited("memory", "apps", 40), null, 100);
        expect("a run lag-watch began counts from then", lag, { worst: "memory", since: 40 });
        expect("the same worst keeps its start",
            Marks.lasted(waited("memory", "apps", 40), lag, 110), { worst: "memory", since: 40 });
        expect("another worst starts again from now",
            Marks.lasted(waited("disk", "desktop", 40), lag, 120), { worst: "disk", since: 120 });
        expect("once it ends, it's gone", Marks.lasted(waited("", "", null), lag, 130), null);

        // Each mark stands in a square cell the gap's height, its drawing
        // half that, so the room above, below and either side is the same.
        // Nothing grows, so nothing ever reaches a window.
        expect("a cell the gap's height, its mark half", Marks.sized(12),
            { cell: 12, ink: 6, room: 3 });
        expect("and a gap of another size the same", Marks.sized(16),
            { cell: 16, ink: 8, room: 4 });

        // Now points at the row the keys are on, or at the thing
        // stepped into, as its actions are; anything else points nowhere.
        const launcher = (open, collection, keys) => ({ open, collection, keys });
        expect("shut, Now isn't asked", Marks.asked(launcher(false, "on", [])), false);
        expect("open on Now, it is", Marks.asked(launcher(true, "on", [])), true);
        expect("open on another collection, it isn't",
            Marks.asked(launcher(true, "notices", ["on:camera"])), false);
        expect("the row the keys are on",
            Marks.pointed(launcher(true, "on", ["on:camera"])), "camera");
        expect("a thing stepped into, on one of its actions",
            Marks.pointed(launcher(true, "on", ["on:awake", "verb:on:awake:Let It Sleep"])),
            "awake");
        expect("an action alone says its thing",
            Marks.pointed(launcher(true, "on", ["verb:on:muted:Unmute It"])), "muted");
        expect("nothing selected points nowhere",
            Marks.pointed(launcher(true, "on", [""])), "");
        expect("shut points nowhere", Marks.pointed(launcher(false, "on", ["on:camera"])), "");
        expect("For You's row points at its tray",
            Marks.pointed(launcher(true, "on", ["on:waitingOnYou"])), "forYou");
        expect("and so does anything within it",
            Marks.pointed(launcher(true, "on", ["on:waitingOnYou", "on:waitingOnYou:kind:look"])),
            "forYou");
        // Its rows inside are keyed under `on:waiting`, and a look's act
        // under `on:look` (Y2YBTS, 2026-11-09).
        expect("a row inside For You points at its tray",
            Marks.pointed(launcher(true, "on", ["on:waiting:QUEST1:ask", "on:waiting:later"])),
            "forYou");
        expect("and so do its acts",
            Marks.pointed(launcher(true, "on", ["verb:on:waiting:go:QUEST1:ask"])), "forYou");
        expect("and a look's", Marks.pointed(launcher(true, "on", ["verb:on:look:open"])),
            "forYou");

        // For You's tray is lit by what For You holds, of every kind, and
        // nothing else (Joel's pick, VKCF3Z, 2026-11-09).
        // How many of each kind For You holds.
        const sized = holds => Object.keys(holds).map(kind => `${kind} ${holds[kind].length}`)
            .join(", ");
        const none = "wanting 0, toDo 0, looks 0, given 0, reopen 0, notices 0, joined 0";
        const session = { title: "pi", presence: { wants: { kind: "question" } } };
        const acting = { title: "pi", presence: { wants: { kind: "action" } } };
        const critical = { id: 7, urgency: "critical", read: false };
        const holds = [
            ["nothing held, nothing lit", {}, none],
            ["a session's want, a to-do, a look and a source's to-do each count",
                { wanting: [session], toDo: [{}], looks: [{}], given: [{}] },
                "wanting 1, toDo 1, looks 1, given 1, reopen 0, notices 0, joined 0"],
            // However many there are, Reopen Them All is the one thing to do.
            ["sessions to reopen are one to-do", { toReopen: [{ id: "a" }, { id: "b" }] },
                "wanting 0, toDo 0, looks 0, given 0, reopen 1, notices 0, joined 0"],
            // As For You lists it (2026-10-31: four items read as eight).
            ["a want that's an action is its own to-do, counted there",
                { wanting: [acting], toDo: [{}] },
                "wanting 0, toDo 1, looks 0, given 0, reopen 0, notices 0, joined 0"],
            ["only a critical notice unread counts, the rest came lately",
                { notices: [critical, { id: 8, urgency: "normal" }, { id: 9, urgency: "low" }] },
                "wanting 0, toDo 0, looks 0, given 0, reopen 0, notices 1, joined 0"],
            ["a critical notice read counts no more",
                { notices: [Object.assign({}, critical, { read: true })] }, none],
            ["nor while its card is up, which says it, by its id as a key",
                { notices: [critical], onScreen: ["7"] }, none],
            ["nor one saying a to-do, which is that to-do",
                { notices: [Object.assign({}, critical, { waits: "QUEST1:ask" })] }, none],
            // What Needs Me lists a session's own notice under its cell,
            // critical or not, so it counts there, as itself, once.
            ["a notice joining its cell counts as itself, critical or not",
                { notices: [Object.assign({ app: "pi" }, critical), { id: 8, app: "pi" }],
                    joined: [{ id: 8, app: "pi" }, Object.assign({ app: "pi" }, critical)] },
                "wanting 0, toDo 0, looks 0, given 0, reopen 0, notices 0, joined 2"],
            // Its card up, it still counts: its row stands under its cell
            // while the card says it, and one rule counts that row.
            ["a notice joining its cell counts with its card up",
                { notices: [Object.assign({ app: "pi" }, critical)],
                    joined: [Object.assign({ app: "pi" }, critical)], onScreen: ["7"] },
                "wanting 0, toDo 0, looks 0, given 0, reopen 0, notices 0, joined 1"],
            // Desktop lists none of pi's (Lately.js's LISTED), so one counted
            // as critical would have no row: a session's own counts joined,
            // one of a session asking is its want's, and one of a session
            // gone is its card, which a critical one keeps up till Joel acts.
            ["a critical notice of pi's counts only as joined",
                { notices: [Object.assign({ app: "pi" }, critical)] }, none],
            ["a source that isn't a list holds nothing",
                { wanting: null, notices: "x", joined: "x" }, none]
        ];
        for (const [what, sources, held] of holds)
            expect(`For You holds: ${what}`, sized(Holding.held(sources)), held);
        expect("its count is every kind's", Holding.count(Holding.held({ wanting: [session],
            toDo: [{}], looks: [{}], given: [{}], toReopen: [{}], notices: [critical],
            joined: [{ id: 8 }] })), 7);
        // What sits inside rows Joel took out of For You is off the count,
        // which is never under none.
        const two = Holding.held({ wanting: [session], toDo: [{}] });
        expect("its count leaves out what sits in rows taken out, never under none",
            [Holding.count(two, 1), Holding.count(two, 2), Holding.count(two, 3),
                Holding.count(two, undefined)], [1, 0, 0, 2]);
        // What it holds that the sources don't list is counted before those are taken
        // off, which count it too: added after, one taken out still counted.
        expect("what it holds beside its lists is counted before what is taken out",
            [Holding.count(two, 0, 1), Holding.count(two, 3, 1), Holding.count(two, 4, 1)],
            [3, 0, 0]);

        // The to-do daemon's records, as its stream holds them: a look's file
        // whole, beside a to-do and the summary, which are no looks.
        const plan = { id: "a1", title: "Read the plan", state: "waiting" };
        expect("a streamed look is its file, as the folder holds it",
            Holding.lookFiles({ "look:a1": { kind: "look", look: plan },
                "to-do:QUEST1:ask": { kind: "to-do", state: "now" },
                "waiting:summary": { kind: "waiting", looks: { waiting: 1 } } }),
            [{ file: "a1.json", text: JSON.stringify(plan) }]);
        expect("and a record holding no look, or none at all, is none",
            Holding.lookFiles({ "look:b2": { kind: "look" } })
                .concat(Holding.lookFiles(null)), []);

        for (const failure of failures)
            console.warn(`FAIL ${failure}`);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}