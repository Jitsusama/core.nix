// What the arrival line says and how long a notice stays on it, when a
// notice knocks, and how long a line asks for a frame niri dropped, run in
// Qt's own JavaScript engine, the one the shell runs it in. The
// `the-arrival-line-shows-what-still-waits` check copies
// modules/quickshell/NoticeLine.js, modules/quickshell/Knock.js,
// modules/quickshell/Asks.js and tests/lib/Expect.js beside this file and
// runs `qml -platform offscreen notice-line.qml`.
import QtQuick
import "Asks.js" as Asks
import "Expect.js" as Expect
import "Knock.js" as Knock
import "NoticeLine.js" as Line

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
        // The front as the notices daemon serves it (front.rs): the one in
        // front, the first critical one, and how many wait. Which one
        // that is, read or withdrawn ones left out, is the daemon's,
        // tested there (modules/notices). A notice replaced in place keeps
        // its id there (daemon.rs), so the line, which reads the one it
        // shows by id, shows the replacement where the first one stood.
        const front = (id, critical, waiting) => ({ id, critical, waiting });

        // [what, the front, whether notices are held, the one shown]
        const choosing = [
            ["the front shows", front(3, null, 2), false, 3],
            ["a critical one behind the front still lets the front show", front(3, 1, 2),
                false, 3],
            ["nothing waiting shows nothing", front(null, null, 0), false, -1],
            ["no front heard yet shows nothing", null, false, -1],
            ["a front missing its id shows nothing", {}, false, -1],
            ["held, a plain one shows nothing", front(3, null, 1), true, -1],
            ["held, the critical one shows", front(3, 1, 2), true, 1],
            ["held, a critical front shows", front(1, 1, 1), true, 1]
        ];
        for (const [what, served, held, want] of choosing)
            Expect.same(what, Line.chosen(served, held), want);

        // In a call a notice waits for the call's end (Joel, 2026-12-15:
        // "silence the bell in calls for sure"; a card drew over his call
        // the day after): the line takes the first in the daemon's order
        // that shows through one, whoever is in front, and with notices
        // held as well the critical one alone, as it did.
        const ordered = (id, critical, order) => ({ id, critical, waiting: order.length, order });
        const among = ids => id => ids.includes(id);
        // [what, the front, whether notices are held, those that show
        // through a call, the one shown]
        const inCall = [
            ["in a call, a plain front waits", ordered(3, null, [3]), false, [], -1],
            ["in a call, the first that shows through one shows, whoever is in front",
                ordered(3, null, [3, 4, 5]), false, [5, 4], 4],
            ["in a call, nothing waiting shows nothing", ordered(null, null, []), false, [], -1],
            ["in a call, no front heard yet shows nothing", null, false, [9], -1],
            ["in a call, a front that says no order shows nothing", front(3, null, 1), false,
                [3], -1],
            ["in a call with notices held, the critical one alone shows", ordered(3, 1, [3, 1]),
                true, [3], 1]
        ];
        for (const [what, served, held, showing, want] of inCall)
            Expect.same(what, Line.chosen(served, held, true, among(showing)), want);
        Expect.same("out of a call, the front shows whatever would show through one",
            Line.chosen(ordered(3, null, [3, 4]), false, false, among([4])), 3);

        // What shows through a call: a critical one, his safe word, and
        // the calendar's telling that a meeting he's in with others has
        // begun, which held to the call's end would tell of a start
        // already missed. The daemon says which chime (judged.rs); the
        // meeting's own hint tells it from a message to him.
        const begun = { "x-meeting-others": true, "x-meeting-begun": true };
        // [what, the notice as the history has it, its sender's hints,
        // whether it shows through a call]
        const throughCalls = [
            ["a message to him waits out a call", { urgency: "normal", chimes: true }, {}, false],
            ["a plain notice waits out a call", { urgency: "normal" }, {}, false],
            ["a low one waits out a call", { urgency: "low" }, {}, false],
            ["a critical one shows through a call", { urgency: "critical" }, {}, true],
            ["his safe word shows through a call", { urgency: "normal", alarms: true }, {}, true],
            ["a meeting he's in with others that has begun shows through a call",
                { urgency: "normal", chimes: true }, begun, true],
            ["a meeting begun that he holds alone, which doesn't chime, waits",
                { urgency: "normal", chimes: false },
                { "x-meeting-others": false, "x-meeting-begun": true }, false],
            ["a reminder before a meeting's start waits", { urgency: "normal", chimes: false },
                { "x-meeting-others": true, "x-meeting-begun": false }, false],
            ["a meeting's hint said as a word, not a yes, waits",
                { urgency: "normal", chimes: true }, { "x-meeting-begun": "true" }, false],
            ["one the history hasn't made waits", undefined, undefined, false],
            ["one that chimes and says no hints waits", { urgency: "normal", chimes: true },
                undefined, false]
        ];
        for (const [what, made, hints, want] of throughCalls)
            Expect.same(what, Line.through(made, hints), want);

        // Whether a call is on, by what the account's calls-heard file
        // last said and whether it's gone stale: only a fresh "on" is a
        // call, so a keeper that stopped shows his notices.
        // [what, what the file said, whether it's stale, whether a call is on]
        const heardCalls = [
            ["the file saying on, written lately, is a call", "on\n", false, true],
            ["the file saying off is no call", "off\n", false, false],
            ["on gone stale is no call", "on\n", true, false],
            ["a file never read is no call", "", false, false],
            ["anything else it says is no call", "maybe\n", false, false]
        ];
        for (const [what, fileSaid, stale, want] of heardCalls)
            Expect.same(what, Line.calling(fileSaid, stale), want);

        // What the shell says as a call ends of those it left waiting
        // through it: how many, and how many of each of the daemon's
        // kinds in his own order, one of no kind or of a kind unknown
        // here counted as unsaid.
        // [what, the kind of each left waiting, what's said]
        const heldThrough = [
            ["a call that held none says so", [], "held through the call: 0"],
            ["each kind is counted, in his order, whatever order they came in",
                ["none", "needs", "interest", "needs", "important"],
                "held through the call: 5 (needs 2, important 1, interest 1, none 1)"],
            ["one of no kind, or of a kind unknown here, is counted as unsaid",
                ["needs", undefined, "", "urgent"],
                "held through the call: 4 (needs 1, unsaid 3)"]
        ];
        for (const [what, kinds, want] of heldThrough)
            Expect.same(what, Line.heldSaid(kinds), want);

        // [what, the one chosen, gathered, talking, critical, up]
        const standing = [
            ["a notice chosen is up", 3, false, false, false, true],
            ["none chosen is down", -1, false, false, false, false],
            ["the launcher showing the notices puts it down", 3, true, false, false, false],
            ["even a critical one goes while gathered", 3, true, false, true, false],
            ["the talk line puts a plain one down", 3, false, true, false, false],
            ["a critical one stays over the talk line", 3, false, true, true, true]
        ];
        for (const [what, chosen, gathered, talking, isCritical, want] of standing)
            Expect.same(what, Line.up(chosen, gathered, talking, isCritical), want);

        Expect.same("those behind still waiting are counted", Line.more(front(3, null, 3), 3), 2);
        Expect.same("none behind counts none", Line.more(front(3, null, 1), 3), 0);
        Expect.same("nothing chosen counts every one waiting",
            Line.more(front(3, null, 2), -1), 2);
        Expect.same("no front heard counts none", Line.more(null, -1), 0);

        // [what, a notice up, critical, playing, gathered, talking, shown]
        const showing = [
            ["a notice up shows it", true, false, false, false, false, "notice"],
            ["nothing up shows nothing", false, false, false, false, false, ""],
            ["what's playing shows for its moment", false, false, true, false, false, "playing"],
            ["what's playing goes over a notice that can wait", true, false, true, false, false,
                "playing"],
            ["but never over a critical one", true, true, true, false, false, "notice"],
            ["nor in the launcher's notices", false, false, true, true, false, ""],
            ["nor under the talk line", false, false, true, false, true, ""]
        ];
        for (const [what, noticeUp, critical, playing, gathered, talking, want] of showing) {
            const shown = Line.shows({ noticeUp, critical, playing, gathered, talking });
            Expect.same(what, shown, want);
        }

        Expect.same("a notice stays as long as its sender asked", Line.lasts(8000, 0), 8000);
        Expect.same("or five seconds", Line.lasts(0, 0), 5000);
        Expect.same("or ten with something to do", Line.lasts(-1, 2), 10000);
        // Past two resting the oldest goes, never a critical one unread
        // or a piece's own, neither of which counts toward the two.
        const resting = [
            { id: 1, at: 10, critical: true, read: false }, { id: 2, at: 20, arrival: true },
            { id: 3, at: 30, critical: true, read: true }, { id: 4, at: 50 }, { id: 5, at: 40 }
        ];
        Expect.same("past the most resting the oldest closes, but for one unread and critical",
            [Line.spared(resting, 2), Line.spared(resting, 3), Line.spared([], 2),
                Line.spared(resting, 1)],
            [[3], [], [], [3, 5]]);
        Expect.same("an artist's name reads as written", Line.escaped("Simon & <Garfunkel>"),
            "Simon &amp; &lt;Garfunkel&gt;");

        // Whether a knock is due is asked apart from what holds one, so
        // what holds it is read only for one that is.
        // [what, chimes, alarms, the sound, due]
        const knocking = [
            ["a notice that needs Joel is due a knock", true, false, "knock.oga", true],
            ["any other notice comes without a sound", false, false, "knock.oga", false],
            ["no sound set knocks nothing", true, false, "", false],
            ["the safe word is due one", false, true, "knock.oga", true],
            ["the safe word with no sound set knocks nothing", false, true, "", false]
        ];
        for (const [what, chimes, alarms, sound, want] of knocking)
            Expect.same(what, Knock.due({ chimes, alarms, sound }), want);
        // What a notice heard asks of the knock was chosen in Notices.qml's
        // took, where no check ran it: a meeting said in place as it
        // starts is raised carrying `chimes`, and only reading said it
        // knocked (councils, 2026-12-15 and 2026-12-16).
        // [what, was, now, came, raised, chimes, alarms]
        const hearing = [
            ["one that came while the shell was hearing knocks where it chimes", undefined,
                { chimes: true }, true, false, true, false],
            ["and for his safe word where it alarms", undefined, { alarms: true }, true,
                false, false, true],
            ["and for nothing where it does neither", undefined, {}, true, false, false, false],
            ["one open as the shell starts knocks for nothing", undefined,
                { chimes: true, alarms: true, raisedAt: 9 }, false, false, false, false],
            ["one raised since it was last heard knocks where it chimes", { raisedAt: 5 },
                { chimes: true, raisedAt: 9 }, false, true, true, false],
            ["as does one never raised before", {}, { chimes: true, raisedAt: 9 }, false, true,
                true, false],
            ["and is raised with no knock where it doesn't", { raisedAt: 5 }, { raisedAt: 9 },
                false, true, false, false],
            ["one heard again as it was raised before is raised no second time",
                { raisedAt: 9 }, { chimes: true, raisedAt: 9 }, false, false, false, false],
            ["one never raised is not raised", { raisedAt: 9 }, { chimes: true }, false, false,
                false, false],
            ["a raise sounds no safe word", { raisedAt: 5 }, { alarms: true, raisedAt: 9 },
                false, true, false, false]
        ];
        for (const [what, was, now, came, raised, chimes, alarms] of hearing)
            Expect.same(what, Knock.heard(was, now, came), { raised, chimes, alarms });
        // A burst is of one kind: a knock held stamped the time every
        // knock was held to, and his safe word behind it made no sound
        // (a council, 2026-12-12).
        Expect.same("a knock is of the kind its burst is kept by: his safe word's, one that "
            + "sounds, or one held, whatever held it",
            [Knock.kind(true, "knocked"), Knock.kind(false, "knocked"),
                Knock.kind(false, "locked"), Knock.kind(false, "held")],
            ["alarm", "knock", "held", "held"]);
        // A moment on the two clocks a knock is made by (Knocks.qml's
        // clock), the wall's reading as the running one where none is said.
        const at = (ran, wall) => ({ ran, wall: wall ?? ran });
        Expect.same("a burst knocks once, at the very moment it began too, and two seconds "
            + "on it knocks again",
            [Knock.begins(at(10000), at(9000)), Knock.begins(at(10000), at(10000)),
                Knock.begins(at(11000), at(9000))],
            [false, false, true]);
        // The clock counts from when the machine came up, so nought is a
        // time like any other: read as never, a first knock inside the
        // clock's first two seconds made no sound.
        Expect.same("the first of a kind begins a burst, on a clock under two seconds old "
            + "too, where one that began at nought is a burst as any is",
            [Knock.begins(at(1500), undefined), Knock.begins(at(1500), null),
                Knock.begins(at(1500), at(0)), Knock.begins(at(2000), at(0))],
            [true, true, false, true]);
        // A time before the burst's, or one that's no number, is a fault
        // somewhere, and a fault knocks: held to a burst said to begin
        // later, every knock of the kind made no sound and no line until
        // the clock passed it again. Nothing, an empty word and a no
        // read as nought where they were only compared, and so as inside
        // a burst that began at nought (a council, 2026-12-12).
        Expect.same("a time before the burst's own, or one that is no number, begins a "
            + "burst, the knock being the side to fail on",
            [Knock.begins(at(9000), at(10000)), Knock.begins(at(9999), at(10000)),
                Knock.begins(at(NaN), at(10000)), Knock.begins(at(10000), at(NaN)),
                Knock.begins(undefined, at(10000)), Knock.begins(at(null), at(0)),
                Knock.begins(at(1500), at(false)), Knock.begins(at(""), at(0))],
            [true, true, true, true, true, true, true, true]);
        // A burst is what both clocks call one. The running clock stands
        // still while the machine sleeps, so by it alone a knock up to
        // two seconds after a wake made no sound and no line; the wall's
        // is set, back as well as on, so by it alone a stamp left ahead
        // held every knock until the clock came round again (councils,
        // 2026-12-12).
        const began = at(10000, 10000);
        Expect.same("half a second on by the running clock begins a burst where the wall's "
            + "clock says an hour went by, as across a sleep, or was set back, or on; so "
            + "does the wall's clock come round to a stamp the running one is long past, "
            + "and a running clock that stands still once the wall's says two seconds; "
            + "so does a running clock gone back, and either clock no number or not "
            + "said, while the other says inside two seconds; and where both say "
            + "inside two seconds it is one burst",
            [Knock.begins(at(10500, 3610500), began), Knock.begins(at(10500, 5000), began),
                Knock.begins(at(10500, 99999), began), Knock.begins(at(60000, 10500), began),
                Knock.begins(at(10000, 12000), began), Knock.begins(at(9500, 10500), began),
                Knock.begins(at(NaN, 10500), began), Knock.begins(at(10500, NaN), began),
                Knock.begins({ ran: 10500 }, began), Knock.begins({ wall: 10500 }, began),
                Knock.begins(at(10500, 10600), began)],
            [true, true, true, true, true, true, true, true, true, true, false]);
        // Each kind's burst in `freed`, as a moment on both clocks.
        const both = last => Object.keys(last).reduce((made, one) => Object.assign(made, {
            [one]: at(last[one])
        }), {});
        // [what, now, the kind, when each kind's burst began, free]
        const freed = [
            ["a message that sounds waits on its own burst", 10001, "knock", { knock: 10000 },
                false],
            ["and on his safe word's", 10001, "knock", { alarm: 10000 }, false],
            ["but on no held knock's", 10001, "knock", { held: 10000 }, true],
            ["his safe word waits on its own burst", 10001, "alarm", { alarm: 10000 }, false],
            ["and on no message's, sounded or held", 10001, "alarm",
                { knock: 10000, held: 10000 }, true],
            ["a knock held waits on its own burst", 10001, "held", { held: 10000 }, false],
            ["and on no sound's, so its line is said", 10001, "held",
                { knock: 10000, alarm: 10000 }, true],
            ["the first knock there ever was is free", 1500, "knock", {}, true]
        ];
        for (const [what, now, sort, last, want] of freed)
            Expect.same(what, Knock.free(at(now), sort, both(last)), want);
        // What holds one is the want bell's word for a sound, "rung" where
        // it's free: the knock sounded in an empty room while the bell
        // was held, five times inside five minutes on a morning he was
        // away (his desktop's journal, 2026-12-12), since held notices
        // alone held it. One held becomes the word of what held it, and
        // the safe word knocks whatever holds.
        Expect.same("a knock sounds where the bell would, and is held by what holds the bell",
            ["rung", "hushed", "held", "locked", "stilled"].map(held => Knock.knock(false, held)),
            ["knocked", "hushed", "held", "locked", "stilled"]);
        Expect.same("the safe word knocks whatever holds",
            ["rung", "hushed", "held", "locked", "stilled"].map(held => Knock.knock(true, held)),
            ["knocked", "knocked", "knocked", "knocked", "knocked"]);
        // What a call held the knock of waits for the call's end: each
        // notice once, in the order it came, and only those the shell
        // still holds unread are knocked for then.
        const waitedWith = Knock.waitedWith ?? (() => null);
        const stillUnread = Knock.stillUnread ?? (() => null);
        Expect.same("what came in a call waits for its end once each, those that chimed "
            + "ahead of those of his kind needs that came with them, and as it ends only "
            + "those the shell still holds unread are knocked for",
            [waitedWith([7], [9, 7], [8, 9]), waitedWith([], [], []),
                stillUnread([7, 8, 9, 10], { 7: { read: false }, 8: { read: true }, 9: {} })],
            [[7, 9, 8], [], [7, 9]]);
        // A call heard on this machine holds it, whatever else does: it
        // asked the calls program as it played, so the shell never knew
        // whether one sounded, said each as knocked, and made none for
        // it once the call ended.
        Expect.same("a call on holds a knock that would sound, and one held besides is "
            + "said as held by the call; his safe word knocks in one",
            [Knock.knock(false, "rung", true), Knock.knock(false, "locked", true),
                Knock.knock(true, "rung", true), Knock.knock(false, "rung", false)],
            ["called", "called", "knocked", "knocked"]);
        Expect.same("a knock is said for whom it was, by each notice's number, and one "
            + "held with why",
            [Knock.said("knocked", false, "", [7]), Knock.said("knocked", false, "", [7, 9]),
                Knock.said("knocked", true, "", [7]), Knock.said("knocked", true, ""),
                Knock.said("locked", false, "since his screen is locked", [7])],
            ["notices: knocked for notice 7, which needs Joel",
                "notices: knocked for notices 7, 9, which need Joel",
                "notices: knocked for Joel's safe word", "notices: knocked for Joel's safe word",
                "notices: held the knock for notice 7, which needs Joel, since his screen is "
                + "locked"]);
        // Only an Error with a message was ever thrown at it, so one
        // that read `error.message` bare passed, and threw in its turn
        // at a thrown nothing, out of the knock (a council, 2026-12-12).
        // It claims no sound, since a knock held makes none, and no
        // burst begun, since a knock with no moment begins none.
        const unread = why => `notices: couldn't read the knock's clock (${why}), so this `
            + "knock is inside no burst and begins none";
        Expect.same("a clock that went unread is said with why, whatever was thrown: its "
            + "message, the thing itself, its name where the message is empty, and that "
            + "nothing says why for nothing or what has no words, all on one line",
            [Knock.unread(new Error("no clock")), Knock.unread("gone"),
                Knock.unread(new Error("")), Knock.unread(undefined), Knock.unread(null),
                Knock.unread(Object.create(null)), Knock.unread(new Error("a\nb \t c")),
                Knock.timeless()],
            [unread("no clock"), unread("gone"), unread("Error"), unread("nothing says why"),
                unread("nothing says why"), unread("nothing says why"), unread("a b c"),
                unread("it answered no time")]);
        // A nought, a no and a no-number were passed over with
        // whatever else read as no, and said as nothing; a word with
        // a bell or an escape in it was said whole, where the check's
        // reader of the journal stops at one; and a word of any length
        // was said whole (a council, 2026-12-12).
        const long = "tick".repeat(40);
        const bell = "\ud83d\udd14";
        Expect.same("a thrown nought, no and no-number are said as the words they are, an "
            + "empty word as nothing, a control character as a space, and a word past "
            + "120 characters is cut there and says so, one short where that would cut "
            + "a character written as two in half",
            [0, false, NaN, "", "a\u0007b\u001b[1mc\u009fd", long, `a${bell.repeat(60)}`]
                .map(thrown => Knock.unread(thrown)),
            [unread("0"), unread("false"), unread("NaN"), unread("nothing says why"),
                unread("a b [1mc d"), unread(`${long.slice(0, 120)} (cut at 120 characters)`),
                unread(`a${bell.repeat(59)} (cut at 120 characters)`)]);
        // Said the same of both, the line told nobody which clock to
        // look at (a council, 2026-12-12).
        Expect.same("a clock that answered a time on one clock alone is said by the clock "
            + "that gave none, and one with none on either as answering no time",
            [{ ran: 1 }, { ran: 1, wall: NaN }, { wall: 1 }, { ran: "1", wall: 1 }, {},
                { ran: NaN, wall: Infinity }, undefined, null]
                .map(moment => Knock.timeless(moment)),
            [unread("its wall clock answered no time"), unread("its wall clock answered no time"),
                unread("its running clock answered no time"),
                unread("its running clock answered no time"), unread("it answered no time"),
                unread("it answered no time"), unread("it answered no time"),
                unread("it answered no time")]);
        Expect.same("a moment is one only with a number on both clocks",
            [at(1, 2), at(0, 0), at(NaN, 2), at(1, Infinity), at("1", 2), { ran: 1 }, undefined,
                null, 5].map(one => Knock.timed(one)),
            [true, true, false, false, false, false, false, false, false]);

        // A line waiting on its frame asks again for one niri dropped for
        // ten seconds from when it began asking, and then stops, as on a
        // locked screen, where niri drops every one. [what, heard, now, want]
        const asking = [
            ["a frame dropped as it's heard asks again", 5000, 5000, true],
            ["one dropped just short of ten seconds on asks again", 5000, 14999, true],
            ["one dropped ten seconds on doesn't", 5000, 15000, false],
            ["nor one dropped a minute on", 5000, 65000, false]
        ];
        for (const [what, heard, now, want] of asking)
            Expect.same(what, Asks.stillAsks(heard, now), want);

        // A stream of notices heard before any frame of the line shows asks
        // from the first, so on a locked screen it stops ten seconds on,
        // however many come; a frame shown ends the wait, and so do ten
        // seconds heard of nothing, so the next notice asks afresh.
        const heardAt = (timing, at) => ({ heard: at, asking: Asks.askingSince(timing, at) });
        const stream = [5000, 9000, 13000, 17000].reduce(heardAt, null);
        Expect.same("a stream asks from its first notice", stream.asking, 5000);
        Expect.same("a stream stops asking ten seconds on from its first",
            Asks.stillAsks(stream.asking, 17000), false);
        Expect.same("a notice heard after a frame shown asks afresh",
            Asks.askingSince(null, 20000), 20000);
        Expect.same("a notice heard ten seconds after the stream's last asks afresh",
            Asks.askingSince(stream, 27000), 27000);
        Expect.same("one heard just short of that is still the stream's",
            Asks.askingSince(stream, 26999), 5000);

        Qt.exit(0);
    }
}
