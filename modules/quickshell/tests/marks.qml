// What the margin shows at the top of the screen and where, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `the-margins-things-stand-level` check copies Marks.js and
// pieces/Holding.js beside this file and runs `qml -platform offscreen
// marks.qml` over drawings it makes up.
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

        // What the theme draws as a made thing stands in the corner as
        // that thing, whatever its kind; what wants Joel and has no
        // picture lies as a letter; the rest is the launcher's to say.
        expect("a camera on air, pictured, stands as its thing",
            Marks.stands({ kind: "onAir" }, true), "thing");
        expect("so does the moon, though quiet was only left on",
            Marks.stands({ kind: "leftOn" }, true), "thing");
        expect("and a battery low, though it wants him",
            Marks.stands({ kind: "wants" }, true), "thing");
        expect("what wants him with no picture is a letter",
            Marks.stands({ kind: "wants" }, false, true), "letter");
        expect("nor is a want that holds only the many, though with a picture it stands",
            [Marks.stands({ kind: "wants", hushed: true }, false, true),
                Marks.stands({ kind: "wants", hushed: true }, true, true)],
            ["", "thing"]);
        expect("what was left on with no picture isn't shown",
            [Marks.stands({ kind: "leftOn" }, false, true),
                Marks.stands({ kind: "onAir" }, false, true)],
            ["", ""]);
        expect("with no cat to lay letters a want is no letter, and a pictured one stands still",
            [Marks.stands({ kind: "wants" }, false, false),
                Marks.stands({ kind: "wants" }, true, false)],
            ["", "thing"]);
        // What stands as nothing is the launcher's foot's.
        expect("the foot wears what the top of the screen doesn't show, and nothing else",
            Marks.footed([{ kind: "leftOn", drawn: "awake" }, { kind: "leftOn", drawn: "quiet" },
                { kind: "wants", drawn: "disk" }, { kind: "onAir", drawn: "camera" },
                { kind: "wants", hushed: true, drawn: "chat" }],
                mark => ["quiet", "camera"].includes(mark), true).map(thing => thing.drawn),
            ["awake", "chat"]);
        expect("and what wants him too, where nothing lays letters",
            Marks.footed([{ kind: "leftOn", drawn: "awake" }, { kind: "wants", drawn: "disk" },
                { kind: "onAir", drawn: "camera" }],
                mark => mark === "camera", false).map(thing => thing.drawn),
            ["awake", "disk"]);
        // A letter for each thing that's for him: For You says how many
        // need him, and a piece that says none is one.
        expect("For You's letters are as many as need him, any other's one",
            Marks.letters([{ letters: 3 }, {}, { letters: 1 }]), 5);
        expect("none for none, and never fewer",
            [Marks.letters([]), Marks.letters([{ letters: -2 }])], [0, 0]);
        // One thing is one letter: a notice For You counts, whose program
        // shows at the top itself, is no second one.
        expect("For You gives up each notice whose program shows itself, and no other",
            [Marks.letters([{ letters: 3, noticed: ["tokens", "tokens", "mail"] }, {}],
                ["tokens"]),
                Marks.letters([{ letters: 1, noticed: ["tokens"] }], ["tokens"]),
                Marks.letters([{ letters: 2, noticed: ["mail"] }], [])],
            [2, 0, 2]);

        // Nothing comes while he types: more is said only once the keys
        // are still, and fewer at once.
        expect("a letter more waits for the keys to rest", Marks.rested(1, 2, false), 1);
        expect("then comes", Marks.rested(1, 2, true), 2);
        expect("and one answered goes at once", Marks.rested(2, 1, false), 1);
        const comes = (mark, kind, arrives) => ({ mark: mark, kind: kind, arrives: arrives });
        const battery = comes("low", "wants", true);
        const quiet = comes("quiet", "leftOn", false);
        const seen = comes("camera", "onAir", true);
        expect("while he types, what's on air and what his keys turned on come, a battery waits",
            Marks.arrived([], [battery, quiet, seen], false).map(one => one.mark),
            ["quiet", "camera"]);
        expect("the keys still, it comes",
            Marks.arrived([], [battery, quiet, seen], true).map(one => one.mark),
            ["low", "quiet", "camera"]);
        expect("and once it stands it stays as he types again",
            Marks.arrived(["low"], [battery], false).map(one => one.mark), ["low"]);
        // What needs him now never waits (2026-12-14: "i need to have some
        // indication that something needs me and the importance of that
        // something"), since no card says it any more.
        expect("a battery about to go comes as he types",
            Marks.arrived([], [Object.assign({ now: true }, battery)], false)
                .map(one => one.mark), ["low"]);
        expect("a thing that needs him now presses with each letter, a critical notice with one",
            [Marks.pressing([{ now: true }, { now: true, letters: 2 }, { letters: 3 }]),
                Marks.pressing([{ letters: 3, noticed: ["mail"] }]),
                Marks.pressing([{ letters: 2, noticed: ["tokens"] }], ["tokens"]),
                Marks.pressing([{ letters: 4, waited: true }])],
            [3, 1, 0, 0]);

        // A drawing in the animals' square of 32 whose ink stands 22 rows
        // on the ground line, from one column to another.
        const drawing = (left, right) => Array.from({ length: 32 }, (_, y) => y < 10
            ? ".".repeat(32)
            : ".".repeat(left) + "#".repeat(right - left + 1) + ".".repeat(31 - right));
        const wide = drawing(6, 25);
        const slim = drawing(10, 21);
        expect("a drawing's ink is from its first inked column to its last",
            [Marks.inked(wide), Marks.inked(slim), Marks.inked(["....", "...."])],
            [{ left: 6, right: 25 }, { left: 10, right: 21 }, { left: -1, right: -1 }]);
        const stood = (mark, kind, order, rows, tone) => ({ mark: mark, kind: kind, order: order,
            rows: rows, tone: tone ?? "strong" });
        // Two facts drawn as one thing stand once: a share and a recording
        // are both a screen.
        expect("each picture stands once, the one nearer the corner",
            Marks.cornered([stood("quiet", "leftOn", 57, slim, "muted"),
                stood("recording", "onAir", 90, wide), stood("sharing", "onAir", 80, wide)])
                .map(one => one.mark), ["quiet", "sharing"]);
        expect("and one still lit rather than one that only lingers",
            Marks.cornered([stood("recording", "onAir", 90, wide),
                stood("sharing", "onAir", 80, wide, "muted")]).map(one => one.mark),
            ["recording"]);
        expect("nothing true, nothing stands", Marks.cornered([]), []);
        // What's lit on a thing says how it stands.
        expect("a thing that lingers has its lamp out, in its shade",
            Marks.relit("muted", "onAir"), { "!": "=" });
        expect("a battery that needs him now has its charge in the alert",
            Marks.relit("alert", "wants"), { w: "!", "!": "=" });
        expect("a call that only rings has its lamp out, since nobody hears him yet",
            Marks.relit("alert", "wants")["!"], "=");
        expect("and what's on air wears its own, its lamp lit",
            Marks.relit("strong", "onAir"), {});

        // What the top shows next, from what it showed and what's held.
        const fact = (mark, as, more) => Object.assign({ mark: mark, as: as, kind: "wants",
            order: 1, tone: "strong", rows: slim, arrives: true, app: "" }, more);
        const nothing = { things: [], stood: [], letters: 0, waited: false };
        const post = fact("forYou", "letter", { letters: 1 });
        const asks = fact("forYou", "letter", { letters: 2, waited: true });
        const lies = Marks.settled(nothing, [post], true);
        const shows = next => [next.things.map(one => one.mark), next.stood, next.letters,
            next.waited];
        expect("a letter comes once the keys are still, nobody waiting",
            [shows(Marks.settled(nothing, [post], false)), shows(lies)],
            [[[], [], 0, false], [[], [], 1, false]]);
        expect("an ask arriving as he types leaves the letters and the puppy as they were",
            shows(Marks.settled(lies, [asks], false)), [[], [], 1, false]);
        const puppied = Marks.settled(lies, [asks], true);
        expect("and both come together once the keys rest", shows(puppied), [[], [], 2, true]);
        expect("an ask answered as he types sends the puppy off at once, a letter still lying",
            shows(Marks.settled(puppied, [post], false)), [[], [], 1, false]);
        expect("the last letter gone, nobody is waited on, whatever its piece still says",
            shows(Marks.settled(puppied, [fact("forYou", "letter", { letters: 0, waited: true })],
                false)), [[], [], 0, false]);
        // A critical notice among For You's lies at once, the rest of its
        // letters and its puppy with the keys' rest; so does a timer rung.
        const urgent = fact("forYou", "letter", { letters: 3, noticed: ["mail"], waited: true });
        expect("a critical notice's letter lies as he types, a session's ask and its puppy wait",
            [shows(Marks.settled(nothing, [urgent], false)),
                shows(Marks.settled(nothing, [urgent], true))],
            [[[], [], 1, false], [[], [], 3, true]]);
        expect("a timer rung lies at once beside a letter that already lay",
            shows(Marks.settled(lies, [post, fact("timers", "letter", { now: true })], false)),
            [[], [], 2, false]);
        // What lay at once is known from what waited, from one change to
        // the next: read as he types, it hands its place to no ask held
        // back behind it, and the asks come with the keys' rest.
        const pressed = Marks.settled(nothing, [urgent], false);
        const read = Marks.settled(pressed, [asks], false);
        expect("a critical notice read as he types leaves no letter for the asks behind it",
            [[pressed.pressed, pressed.calm], shows(read),
                shows(Marks.settled(read, [asks], true))],
            [[1, 2], [[], [], 0, false], [[], [], 2, true]]);
        // What a piece says reaches the rule as the margin hands it on:
        // one that needs him now presses, a session's ask doesn't.
        const held = piece => Marks.heldAs({ mark: "tokens", kind: "wants", hushed: false,
            order: 1, tone: "strong", app: "", piece: piece }, null, true);
        const out = held({ now: true, arrives: true, letters: 1 });
        const asking = held({ arrives: true, letters: 2, waited: true, noticed: ["mail"] });
        const drawn = Marks.heldAs({ mark: "moon", kind: "wants", piece: {} }, ["ab"], true);
        expect("a piece that needs him now lies through his typing, as the margin hands it on",
            [[out.as, out.now, out.arrives, out.letters],
                shows(Marks.settled(nothing, [out], false)),
                [asking.now, asking.waited, asking.noticed, asking.letters],
                shows(Marks.settled(nothing, [asking], false)),
                Marks.heldAs({ kind: "wants", piece: {} }, null, false).as,
                [drawn.as, drawn.rows, drawn.now]],
            [["letter", true, true, 1], [[], [], 1, false], [false, true, ["mail"], 2],
                [[], [], 1, false], "", ["thing", ["ab"], false]]);
        const rung = fact("tokens", "letter", { now: true });
        const eased = fact("tokens", "letter");
        expect("one that stops pressing and is a letter still stays where it lies",
            shows(Marks.settled(Marks.settled(nothing, [rung], false), [eased], false)),
            [[], [], 1, false]);
        // Where no letter can lie, what can't wait stands in the corner as
        // one letter, however many press; what can wait stands nowhere, and
        // the corner's letter goes once one can lie again.
        const inCorner = fact("post", "thing", { drawn: "letter", now: true });
        const posted = Marks.settled(nothing, [urgent, rung], false, inCorner);
        expect("where no letter can lie, what presses stands in the corner as one thing",
            [shows(posted), shows(Marks.settled(nothing, [asks], true, inCorner)),
                shows(Marks.settled(nothing, [urgent], false, null)),
                shows(Marks.settled(posted, [urgent, rung], false, null))],
            [[["post"], [], 2, false], [[], [], 2, true], [[], [], 1, false],
                [[], ["post"], 2, false]]);
        const low = fact("low", "thing");
        const up = Marks.settled(nothing, [low], true);
        const again = Marks.settled(up, [low], false);
        expect("a thing that came stands, and the same thing in the same shade is left as it was",
            [shows(up), again.things === up.things, again.stood === up.stood],
            [[["low"], [], 0, false], true, true]);
        const now = Marks.settled(up, [fact("low", "thing", { tone: "alert" })], false);
        expect("its shade alone changing draws it again, as one that already stood",
            [now.things !== up.things, now.things[0].tone, now.stood], [true, "alert", ["low"]]);
        expect("a letter whose program stands as a thing itself is that thing alone",
            shows(Marks.settled(nothing, [fact("low", "thing", { app: "Battery" }),
                fact("forYou", "letter", { letters: 1, noticed: ["battery"] })], true)),
            [["low"], [], 0, false]);

        // Where they stand, at the cat's own size in the theme's gap of
        // 32: a whole screen pixel to each of a drawing's at 1.5 and two
        // at 2, the last one's ink a step inside the windows' edge, each
        // before it four pixels off, ink to ink, all on one ground line,
        // two pixels above the windows' top where the gap has them.
        const row = [stood("quiet", "leftOn", 57, slim), stood("camera", "onAir", 85, wide)];
        const at = ratio => ({ across: 1000, gap: 32, inside: 8, ratio: ratio });
        const places = laid => laid.placed.map(one => [one.thing.mark, one.x, one.y]);
        let laid = Marks.laid(row, at(1.5));
        expect("at 1.5 a drawing's pixel is one of the screen's", laid.pixel, 1 / 1.5);
        expect("at 1.5 the camera's ink ends 8 inside the edge, and the moon 4 pixels before it",
            places(laid), [["quiet", 1394 / 1.5, 14 / 1.5], ["camera", 1414 / 1.5, 14 / 1.5]]);
        expect("at 1.5 the row reaches 64 from the screen's right", laid.reaches, 64);
        laid = Marks.laid(row, at(2));
        expect("at 2 a drawing's pixel is two of the screen's", laid.pixel, 1);
        expect("at 2 they stand on the windows' top, the square as tall as the gap",
            places(laid), [["quiet", 914, 0], ["camera", 934, 0]]);
        expect("at 2 the row reaches 76", laid.reaches, 76);
        laid = Marks.laid(row, at(1));
        expect("at 1 a thing is as tall as the gap, with no air to stand on",
            [laid.pixel, laid.placed[1].y], [1, 0]);
        expect("nothing stands, nothing is placed and nothing reached",
            Marks.laid([], at(2)), { pixel: 1, placed: [], reaches: 0 });
        expect("a screen with no width yet has nothing placed on it, so none is said drawn",
            Marks.laid(row, Object.assign(at(2), { across: 0 })),
            { pixel: 1, placed: [], reaches: 0 });
        expect("the row is as wide as its inks and the four pixels between each",
            [Marks.across(row), Marks.across([row[0]]), Marks.across([])], [36, 12, 0]);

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

        // For You's letters lie for what For You holds, of every kind, and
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
            ["nor does one of a sender kept to the history, however urgent it says it is",
                { notices: [Object.assign({ level: "history" }, critical)] }, none],
            // Where the machine draws no card it never had one (`held`),
            // and Desktop lists one of a session gone, so it counts there;
            // one of a session here or to reopen is that session's still.
            ["but one that had no card, of a session gone, counts, since Desktop lists it",
                { notices: [Object.assign({ app: "pi", held: true }, critical)],
                    lone: () => true },
                "wanting 0, toDo 0, looks 0, given 0, reopen 0, notices 1, joined 0"],
            ["and not one whose session stands, nor one that had its card",
                { notices: [Object.assign({ app: "pi", held: true }, critical),
                    Object.assign({ app: "pi" }, critical, { id: 8 })],
                    lone: one => one.id === 8 }, none],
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