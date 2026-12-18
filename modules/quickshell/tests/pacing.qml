// How an open launcher paces the refreshes its sources ask for, run in Qt's
// own JavaScript engine, the one the shell runs it in. The
// `the-launcher-paces-its-refreshes` check copies the launcher's files its
// cases read beside this file, as its copy lines list, and runs
// `qml -platform offscreen pacing.qml`. A burst of
// changes is taken a pace apart, and never two refreshes closer than that,
// however the first was asked for; a source's rows are wanted only where
// they're shown or searched, so a change nobody sees asks none; a key's
// act is said shown by the first frame begun after its refresh, and what
// waits on a frame runs each in turn, one that throws said and the rest
// run still; a row asked to run once the launcher is gone joins the frame
// or the moment waited for already, and one his Return took is handed
// what its row showed (launcher/OnceGone.js); and an
// opening says its parts slowest first, and weighs the foot's verbs only
// once the words or the face have changed, and each row's keys once for
// what's typed, the steps and the mode; an opening's stall is said by the
// work it ran into, each frame's rows laid out and its sync apart, and its
// sources' waking counts home found after its fill as a slice, which only
// home's fill leaves to one, searching home again but for a chord. What
// was presented is said by
// place, each change timed from the earliest line not yet drawn, and a
// drawer only from a key its own opening heard shortly before
// (launcher/Presented.js). A closing makes again only the spots of the
// things whose stamp moved (launcher/Spots.js). y's flash starts its
// time a turn after the frame that draws it, only for the newest yank
// (launcher/Flash.js). An opening the collector stalled says where the
// heap stood at the ask its felt record began with, and an open launcher
// collects once nobody's been at it a while and its chunks have grown
// (launcher/Collector.js). An opening's laps take a part said apart out
// of the lap it's in, and its settling keeps work that ran past it
// (launcher/Laps.js). An opening calm from its first frame is watched on,
// so a stall that comes after is its longest, said with the daemon lines
// heard in it, and one not yet usable keeps what was its own apart from
// what Joel did, its line's every form held word for word
// (launcher/Felt.js).
// Long because its cases
// share one check's qml run, so each part split from it would need a check
// and a run of its own.
import QtQuick
import "ActsSaid.js" as ActsSaid
import "Ahead.js" as Ahead
import "Beside.js" as Beside
import "ChangesPresented.js" as ChangesPresented
import "Collector.js" as Collector
import "DrawerSaid.js" as DrawerSaid
import "Felt.js" as Felt
import "Flash.js" as Flash
import "Laps.js" as Laps
import "Makings.js" as Makings
import "OnceGone.js" as OnceGone
import "Pacing.js" as Pacing
import "Presented.js" as Presented
import "Spots.js" as Spots
import "Thrown.js" as Thrown
import "Thread.js" as Thread
import "WakeTurns.js" as WakeTurns
import "Wanted.js" as Wanted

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

    function check(failures, what, got, want) {
        if (got !== want)
            failures.push(`${what}: got ${got}, wanted ${want}`);
    }

    // A frame's drawing is said apart whenever what waited on it runs:
    // in the turn that heard its swap or one after (Thread.frameSplit),
    // and the launcher's source is held to tell the rule which it was.
    function drawnApart(failures) {
        const said = (times, begun, shown, carried) => {
            const split = Thread.frameSplit(times, begun, shown, carried);
            return split === null ? "none"
                : `${split.syncing} ${split.rendering} ${split.heard}`;
        };
        const frame = swapped => ({ synchronizing: 1001, synchronized: 1004, rendered: 1020,
            swapped });
        check(failures, "a frame's drawing is said apart by its own times",
            said(frame(1021), 1000, 1023), "4 17 2");
        check(failures, "a frame heard swapped before its swap is kept was heard as it swapped",
            said(frame(0), 1000, 1021), "4 17 0");
        // Where the GUI thread renders, the swap's time is kept after the
        // shell's own handler heard it, and what waits on a frame is told
        // of it a turn later once that turn had no room.
        check(failures, "a swap kept after it was heard, read a turn later, was heard as it "
            + "swapped too", said(frame(1029), 1000, 1021, true), "4 17 0");
        // Read in the turn that heard the swap, a time kept later is
        // another frame's: a render thread keeps its own before it's heard.
        check(failures, "a swap kept after it was heard, read in the hearing's own turn, is "
            + "another frame's", said(frame(1029), 1000, 1021), "none");
        check(failures, "a swap kept as it was heard is the frame's own",
            said(frame(1021), 1000, 1021), "4 17 0");
        check(failures, "a frame synced after the swap heard, read a turn later, is another's",
            said({ synchronized: 1030, rendered: 1040, swapped: 1041 }, 1000, 1021, true),
            "none");
        check(failures, "a frame told no beginning says none",
            said(frame(1021), undefined, 1023), "none");
        check(failures, "a frame whose sync ended before it was told to begin isn't its own",
            said(frame(1021), 1010, 1023), "none");
        check(failures, "a frame with no sync says none",
            said({ rendered: 1020, swapped: 1021 }, 1000, 1023), "none");
        check(failures, "a frame synced and not rendered says none",
            said({ synchronized: 1004 }, 1000, 1023), "none");
        check(failures, "a frame with no times says none", said({}, 1000, 1023), "none");
        const source = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = ["function frameSplit(key, shown, carried) { return Thread.frameSplit("
                + "surface.FramePresentation.timesOf(key.frame ?? 0), key.begun, shown,"
                + " carried === true); }",
            "function openShown(begun, frame, swappedAt, carried) {",
            "openFirstSplit = frameSplit({ frame, begun }, openFirstDrawn, carried);",
            "function openDrawn(beganAt, frame, swappedAt, carried) {",
            "? null : frameSplit({ frame, begun: beganAt }, sized, carried));"];
        check(failures, "the launcher's source tells a frame's split whether it was carried",
            wired.filter(line => !source.includes(line)).join(" | "), "");
    }

    // An opening's chord is felt from as its frame was heard, however late
    // openDrawn runs after it, so the keys' and the acts' handlers before
    // it never lengthen the chord's figure (Presented.chordBefore).
    function chordBefore(failures) {
        // The chord at wall 1000, the frame heard at mono 5040, and the
        // two clocks read 30 ms after it, at mono 5070 and wall 1070.
        const steady = (mono, wall) => [() => mono, () => wall];
        check(failures, "a chord is felt to its frame as heard, not to now",
            Presented.chordBefore(1000, 5040, ...steady(5070, 1070)), 40);
        check(failures, "read as the frame is heard, the chord's time is all of it",
            Presented.chordBefore(1000, 5070, ...steady(5070, 1070)), 70);
        check(failures, "read later, the chord's time holds",
            Presented.chordBefore(1000, 5040, ...steady(5500, 1500)), 40);
        check(failures, "with no chord, none is felt",
            Presented.chordBefore(-1, 5040, ...steady(5070, 1070)), -1);
        check(failures, "a fraction of a millisecond is rounded, not cut",
            Presented.chordBefore(1000, 5040.6, ...steady(5070, 1070)), 41);

        // Each read 10 ms after the one before, as a busy thread may: the
        // monotonic clock read first puts the chord's figure 10 ms long,
        // never short, so a delay never flatters the 50 ms bar.
        let clocksRead = 0;
        const readFirst = (at) => () => at + 10 * clocksRead++;
        check(failures, "a delay between the clocks' reads lengthens the chord's figure",
            Presented.chordBefore(1000, 5040, readFirst(5070), readFirst(1070)), 50);
    }

    // Of niri's answers kept, an opening takes its own frame's, though it
    // came before the shell heard that frame swapped, and the next only
    // where niri dropped it, never an earlier one (Presented.shownFirst).
    // That every frame is answered at all is following's, which only the
    // shell shows.
    function openingShownFirst(failures) {
        const kept = [{ frame: 40, at: 990 }, { frame: 41, at: 1006.7 },
            { frame: 42, at: 1023.3 }];
        check(failures, "its own frame's answer is taken, though it came first",
            Presented.shownFirst(kept, 41)?.at, 1006.7);
        check(failures, "its frame dropped, the next one niri showed is taken",
            Presented.shownFirst([kept[0], kept[2]], 41)?.frame, 42);
        check(failures, "an earlier frame is never taken for it",
            Presented.shownFirst(kept.slice(0, 1), 41), null);
        check(failures, "with none answered, none is taken",
            Presented.shownFirst([], 41), null);
        let answers = [];
        for (let frame = 1; frame <= 12; frame += 1)
            answers = Presented.answersWith(answers, { frame, at: frame * 16 });
        check(failures, "only the newest answers are kept", answers.length, 8);
        check(failures, "the newest kept is the last answered", answers[7].frame, 12);
        check(failures, "the oldest kept is the eighth from the end", answers[0].frame, 5);
    }

    // A frame dropped while an opening waits asks for one more only when
    // it was the opening's own or after it, none was begun after it, and
    // again only for a frame begun since its last ask, within a second of
    // the opening being asked up (Presented.asksAgain).
    function openingDroppedAsks(failures) {
        const waits = { from: 39, frame: 41, asked: -1, shown: false, waited: 20 };
        check(failures, "dropped as a later frame replaced it, nothing is asked",
            Presented.asksAgain(41, 42, waits), false);
        check(failures, "its own dropped with none begun after it, one more is asked",
            Presented.asksAgain(41, 41, waits), true);
        check(failures, "one after its own dropped with none after it, one more is asked",
            Presented.asksAgain(43, 43, waits), true);
        check(failures, "a frame before its own dropped with none after it asks nothing",
            Presented.asksAgain(40, 40, waits), false);
        const askedAt43 = Object.assign({}, waits, { asked: 43 });
        check(failures, "the frame one more drew dropped in turn, one more again is asked",
            Presented.asksAgain(44, 44, askedAt43), true);
        check(failures, "a frame begun before the last ask dropped asks nothing again",
            Presented.asksAgain(43, 43, askedAt43), false);
        check(failures, "its frame taken, a drop after it asks nothing",
            Presented.asksAgain(43, 43, Object.assign({}, waits, { shown: true })), false);
        check(failures, "read as the frames begun when timed, the frame before isn't its own",
            Presented.asksAgain(39, 39, Object.assign({}, waits, { frame: 39 })), false);
        check(failures, "with its own frame not yet known, the drop waits to be weighed",
            Presented.asksAgain(40, 40, Object.assign({}, waits, { frame: -1 })), false);
        check(failures, "its own dropped just inside a second of the ask, one more is asked",
            Presented.asksAgain(41, 41, Object.assign({}, waits, { waited: 999 })), true);
        check(failures, "a second after the ask, a screen showing nothing asks no more",
            Presented.asksAgain(44, 44, Object.assign({}, askedAt43, { waited: 1000 })), false);
    }

    // A frame dropped while keys, drawers or changes wait asks for one
    // more only while one of them waits within a second of its own ask, so
    // a screen showing nothing isn't asked forever (Presented.stillAsks).
    function waitingDroppedAsks(failures) {
        check(failures, "with nothing waiting, nothing is asked",
            Presented.stillAsks([], 5000), false);
        check(failures, "a key waiting just inside a second of its ask asks again",
            Presented.stillAsks([{ asked: 4001 }], 5000), true);
        check(failures, "a key waiting a second since its ask asks no more",
            Presented.stillAsks([{ asked: 4000 }], 5000), false);
        check(failures, "one newer key waiting asks again for every one waiting",
            Presented.stillAsks([{ asked: 1000 }, { asked: 4900 }], 5000), true);
    }

    // An opening's figure goes onto its own record, and one shut before it
    // was timed leaves the record before it as it was
    // (Presented.openingsPresented).
    function openingPresentedOwn(failures) {
        const records = [{ took: 30 }, { took: 40, presented: 52 }];
        check(failures, "a timed opening's figure goes onto its own record",
            Presented.openingsPresented(records, true, 61)[1].presented, 61);
        check(failures, "a timed opening leaves the records before it",
            Presented.openingsPresented(records, true, 61)[0].presented, undefined);
        check(failures, "one shut before it was timed leaves the last record's figure",
            Presented.openingsPresented(records, false, -1)[1].presented, 52);
        check(failures, "timed, then shut before niri showed it, its own record says so",
            Presented.openingsPresented(records, true, -1)[1].presented, -1);
        check(failures, "with no records, a figure makes none",
            Presented.openingsPresented([], true, 61).length, 0);
        check(failures, "a presented opening says when niri presented it",
            Presented.openingsPresented(records, true, 61, 9061)[1].presentedAt, 9061);
        check(failures, "one shut before niri showed it says no presenting",
            Presented.openingsPresented(records, true, -1, 9061)[1].presentedAt, undefined);
    }

    // An opening says what its own work went on, slowest first, so the
    // line Joel's slow opening left names its cause (2026-11-10).
    function opening(failures) {
        check(failures, "the parts are said slowest first",
            Pacing.openingParts({ joining: 14.2, finding: 30.6, foot: 3 }),
            "finding 31, joining 14, foot 3");
        check(failures, "a part under a millisecond is left out",
            Pacing.openingParts({ joining: 5, before: 0.4 }), "joining 5");
        check(failures, "parts as long are said by name",
            Pacing.openingParts({ verbs: 2, foot: 2 }), "foot 2, verbs 2");
        check(failures, "an opening with none says so", Pacing.openingParts({ before: 0 }),
            "none over a millisecond");
        // Its settling says what it spent on, after its time, most first,
        // and nothing where nothing was named (2026-12-02, 18:50). The
        // launcher's opening runs each source's inside it, which has its
        // own time, so the parts never add up past the settling.
        const settled = [{ name: "opening", from: 0, to: 80 },
            { name: "Applications opening", from: 10, to: 60 }];
        check(failures, "a settling gives work inside other work its own time",
            Presented.settlingParts(settled, 0, 100),
            " (Applications opening 50, opening 30, 20 unnamed)");
        check(failures, "a settling says only its part of work running past it",
            Presented.settlingParts([{ name: "searching", from: 90, to: 140 }], 0, 100),
            " (searching 10, 90 unnamed)");
        check(failures, "a settling with nothing named says nothing more",
            Presented.settlingParts([{ name: "searching", from: 5, to: 5.3 }], 0, 100), "");
        check(failures, "a settling unheard says nothing more",
            Presented.settlingParts(null, 0, 100), "");

        // Each opening walked every thing's verbs to weigh the foot's room.
        let weighings = 0;
        const weigh = words => {
            weighings += 1;
            return words.widest;
        };
        const words = { widest: "connect" };
        const face = {};
        const first = Pacing.verbRoom(null, words, face, weigh);
        check(failures, "the first opening weighs the verbs", first.widest, "connect");
        const again = Pacing.verbRoom(first, words, face, weigh);
        check(failures, "the next keeps what it weighed", again, first);
        check(failures, "so the verbs were weighed once", weighings, 1);
        const reread = { widest: "brighten" };
        check(failures, "words read again are weighed again",
            Pacing.verbRoom(again, reread, face, weigh).widest, "brighten");
        check(failures, "and so are they in another face",
            Pacing.verbRoom(again, words, {}, weigh) === again, false);
        check(failures, "each weighed once more", weighings, 3);
    }

    // One act in For You's 115 rows weighed every row's keys again, where
    // one row had changed (2026-11-10).
    function weighing(failures) {
        let weighed = 0;
        const weigh = row => {
            weighed += 1;
            return { keys: row.name };
        };
        const words = {};
        const face = {};
        const rows = [{ name: "a" }, { name: "b" }, { name: "c" }];
        const first = Pacing.weighing(null, "|find", words, face);
        rows.forEach(row => Pacing.weighedRow(first, row, weigh));
        check(failures, "the first rows are each weighed", weighed, 3);
        const again = Pacing.weighing(first, "|find", words, face);
        check(failures, "the same typed, steps, mode, words and face keep them",
            again.rows === first.seen, true);
        const changed = [rows[0], { name: "B" }, rows[2]];
        const said = changed.map(row => Pacing.weighedRow(again, row, weigh).keys).join("");
        check(failures, "a row changed is weighed, the rest kept", weighed, 4);
        check(failures, "each says its own keys", said, "aBc");
        check(failures, "and the count says so", again.weighed, 4);
        // Home's key is the same across every opening, so what it held of
        // a row replaced was held for the life of the shell.
        const next = Pacing.weighing(again, "|find", words, face);
        check(failures, "the next holds only the rows the last saw", next.rows.size, 3);
        check(failures, "so a row replaced is let go", next.rows.has(rows[1]), false);
        // The selected row is weighed afresh, as it says more, and kept so
        // it isn't weighed again once it's left.
        Pacing.keptRow(next, changed[1]);
        changed.filter(row => row !== changed[1]).forEach(row => Pacing.weighedRow(next, row,
            weigh));
        const left = Pacing.weighing(next, "|find", words, face);
        changed.forEach(row => Pacing.weighedRow(left, row, weigh));
        check(failures, "a row selected, then left, isn't weighed again", weighed, 4);
        for (const [what, kept] of [["typed or a mode", Pacing.weighing(again, "x|find", words,
            face)], ["words", Pacing.weighing(again, "|find", {}, face)],
            ["a face", Pacing.weighing(again, "|find", words, {})]]) {
            Pacing.weighedRow(kept, rows[0], weigh);
            check(failures, `another ${what} weighs again`, kept === again, false);
        }
        check(failures, "once each", weighed, 7);
        // Emoji's 1,924 rows were each weighed as it opened (2026-11-11).
        const named = (alike, picked) => {
            const listed = alike.map((like, at) => ({ name: `${at}`, keysAlike: like }));
            return Pacing.toWeigh(listed, listed[picked] ?? null).map(row => row.name).join(" ");
        };
        const emoji = Array.from({ length: 1924 }, () => "emoji");
        check(failures, "a run of rows alike is weighed once", named(emoji, -1), "0");
        check(failures, "and the selection among them as well", named(emoji, 1000), "0 1000");
        check(failures, "rows not said alike are each weighed", named(["", undefined, ""], -1),
            "0 1 2");
        // Joel's unread notices, alike in few ways and each among the
        // others, were each weighed as a run of one (2026-12-06).
        check(failures, "rows alike are weighed once though others stand between them",
            named(["emoji", "emoji", "", "emoji", "copy", "copy", "emoji"], -1), "0 2 4");
        // A word is its source's own, so rows of two sources that number
        // their kinds alike never take each other's keys.
        check(failures, "rows of two sources numbered alike are each weighed",
            named(["notice:1", "start-new-work:1", "notice:1", "start-new-work:1", "1"], -1),
            "0 1 4");
        check(failures, "an empty list weighs none", named([], -1), "");
        // A backspace back to Emoji's whole list weighed every row again,
        // though the list was the one shown before (2026-11-11).
        const mixed = ["emoji", "emoji", "", "emoji", "copy", "copy", "emoji", "emoji"]
            .map((like, at) => ({ name: `${at}`, keysAlike: like }));
        const at = Pacing.weighedAt(mixed);
        // Each row that's the first of its kind, and the selection,
        // walked as the foot first walked them.
        const walked = picked => mixed.filter((row, place) => row === picked || row.keysAlike === ""
            || mixed.findIndex(one => one.keysAlike === row.keysAlike) === place);
        const kept = [null].concat(mixed).every(picked => Pacing.weighedWith(mixed, at, picked)
            .map(row => row.name).join(" ") === walked(picked).map(row => row.name).join(" "));
        check(failures, "where rows are weighed is kept whatever is selected", kept, true);
        check(failures, "and the selection goes in its place",
            Pacing.weighedWith(mixed, at, mixed[5]).map(row => row.name).join(" "), "0 2 4 5");
    }

    // Going home and back weighed every one of Windows' rows again on each
    // kept opening (2026-11-11).
    function weighingPlaces(failures) {
        let weighed = 0;
        const weigh = row => {
            weighed += 1;
            return { keys: row.name };
        };
        const words = {};
        const face = {};
        const made = names => names.map(name => ({ name }));
        const windows = made(["kitty", "chrome", "slack"]);
        const home = made(["windows", "apps"]);
        // Shows `rows` in the place `key`, as the foot weighs them, and
        // gives what's held after.
        const shown = (held, key, rows, place) => {
            const now = Pacing.weighingAmong(held, key, { words, face }, place);
            rows.forEach(row => Pacing.weighedRow(now[0], row, weigh));
            return now;
        };
        let held = shown([], "windows|", windows, true);
        held = shown(held, "|", home, true);
        check(failures, "each place's rows are weighed once", weighed, 5);
        held = shown(held, "windows|", windows, true);
        check(failures, "a place shown again weighs none", weighed, 5);
        const retitled = [windows[0], { name: "chrome, a new tab" }, windows[2]];
        held = shown(held, "|", home, true);
        held = shown(held, "windows|", retitled, true);
        check(failures, "a row that changed is weighed again, alone", weighed, 6);
        check(failures, "and the place lets go of the row it was",
            held[0].seen.has(windows[1]), false);
        held = shown(held, "windows|k", [windows[0]], false);
        held = shown(held, "|", home, true);
        held = shown(held, "windows|k", [windows[0]], false);
        check(failures, "a typed search isn't held past the next", weighed, 8);
        for (const key of ["a|", "b|", "c|"])
            held = shown(held, key, made([key]), true);
        check(failures, "no more than four places are held", held.length, 4);
        held = shown(held, "windows|", retitled, true);
        check(failures, "so one pushed out weighs again", weighed, 14);
    }

    // An opening is usable once the shell's thread answers its ticks on
    // time for a while, not at its first frame: Joel's 15:08 openings
    // logged 437 ms to their frame and showed him the launcher 7 s after
    // his chord (Joel, 2026-11-10).
    function felt(failures) {
        const pace = { every: 16, within: 17, calmFor: 100 };
        const tick = (from, times) => times.reduce((felt, at) => Pacing.feltTicked(felt, at,
            pace), from);
        const calm = tick(Pacing.feltBegun(0), [16, 32, 48, 64, 80, 96, 112]);
        check(failures, "a thread free from its first frame is usable from it", calm.usable, 0);
        const pegged = tick(Pacing.feltBegun(0), [16, 1500, 1516, 1532, 1548, 1564, 1580]);
        check(failures, "a thread held after its frame isn't usable before 100 ms on time",
            pegged.usable, -1);
        const freed = tick(pegged, [1596, 1612]);
        check(failures, "it's usable from when it came free", freed.usable, 1500);
        check(failures, "and its longest stall is said", freed.stall, 1484);
        check(failures, "with when it began", freed.stallAt, 16);
        const jittered = tick(Pacing.feltBegun(0), [30, 46, 62, 78, 94, 110]);
        check(failures, "a tick a frame late isn't a stall", jittered.usable, 0);
        check(failures, "once usable, a later stall changes nothing",
            tick(freed, [5000]).usable, 1500);
        collector(failures, pace);
        idling(failures);
        threaded(failures, pace);
        stalled(failures);
        framed(failures);
        watched(failures);
        untold(failures);
    }

    // An opening calm from its first frame said its longest stall a tenth
    // of a second in, whatever its thread ran after: 16 of Joel's 54
    // openings stalled 60 to 219 ms from 116 ms after the ask, seen only
    // because their starts weren't calm (2026-12-04). The clocks here are
    // the tick's own time, so a stall's share of each reads as its length.
    function watched(failures) {
        const pace = { every: 16, within: 17, calmFor: 100, watchFor: 600 };
        const tick = (from, times, paced) => times.reduce((felt, at) => Felt.ticked(felt, at,
            paced ?? pace, { collected: at, thread: { ran: at, waited: 0 } }), from);
        const even = (from, to) => Array.from({ length: (to - from) / 16 + 1 },
            (_, at) => from + 16 * at);
        const calm = tick(Felt.begun(0), even(16, 112));
        check(failures, "an opening calm from its first frame is usable from it",
            Felt.told(calm).usable, 0);
        check(failures, "and watched on", calm.done, false);
        const late = tick(calm, [128, 144, 300].concat(even(316, 604)));
        const told = Felt.told(late);
        check(failures, "a stall that comes after is its longest", told.stall, 156);
        check(failures, "said with when it began", told.stallAt, 144);
        check(failures, "what the collector took of it", told.stallCollected, 156);
        check(failures, "and what its thread ran of it", told.stallThread.ran, 156);
        check(failures, "it's usable still from when it first was", told.usable, 0);
        check(failures, "and done once its watch has passed", late.done, true);
        check(failures, "not a tick before",
            tick(calm, [128, 144, 300].concat(even(316, 588))).done, false);
        const held = tick(calm, even(128, 560).concat([700]).concat(even(716, 796)));
        check(failures, "a stall at its watch's end keeps it on", held.done, false);
        check(failures, "until the thread is calm again", tick(held, [812]).done, true);
        check(failures, "once done, a later stall changes nothing",
            Felt.told(tick(late, [5000])).stall, 156);
        const early = tick(Felt.begun(0), [16, 216].concat(even(232, 344)).concat([444])
            .concat(even(460, 620)));
        check(failures, "a longer stall before it was usable stays its longest",
            JSON.stringify([Felt.told(early).stall, Felt.told(early).stallAt, early.done]),
            JSON.stringify([200, 16, true]));
        check(failures, "a pace with no watch is done as it's usable, as before",
            tick(Felt.begun(0), even(16, 112), { every: 16, within: 17, calmFor: 100 }).done,
            true);
        check(failures, "one not yet usable isn't done, however long it's watched",
            tick(Felt.begun(0), [16, 1500]).done, false);
        // What Joel does once it's usable is his own: the tick his key or
        // his closing made late isn't the opening's stall.
        const actedAt = at => ({ collected: at, thread: { ran: at, waited: 0 }, acted: true });
        const acted = Felt.ticked(tick(calm, [128, 144]), 300, pace, actedAt(300));
        check(failures, "a key heard once it's usable ends the watch, its tick uncounted",
            JSON.stringify([acted.done, Felt.told(acted).stall]), JSON.stringify([true, 16]));
        const typedEarly = Felt.ticked(Felt.begun(0), 200, pace, actedAt(200));
        check(failures, "one heard before it's usable is counted, as it always was",
            JSON.stringify([typedEarly.done, Felt.told(typedEarly).stall]),
            JSON.stringify([false, 200]));
        // A thread late every 60 ms never calms, so the watch has an end
        // of its own.
        const restless = Array.from({ length: 40 }, (_, at) => 172 + 60 * at);
        const most = Object.assign({ watchMost: 2000 }, pace);
        check(failures, "a thread that never calms is watched no longer than its most",
            JSON.stringify([tick(calm, restless.filter(at => at < 2000), most).done,
                tick(calm, restless.filter(at => at < 2060), most).done]),
            JSON.stringify([false, true]));
        // A stall's shares are what passed in it, each on a clock of its
        // own, and the first gap after usable has the first's to begin at.
        const shares = at => ({ collected: at / 2, thread: { ran: at / 4, waited: at / 8 } });
        const shared = (from, times, given) => times.reduce((felt, at) => Felt.ticked(felt, at,
            pace, (given ?? shares)(at)), from);
        const atOnce = Felt.told(shared(shared(Felt.begun(0, shares(0)), even(16, 112)),
            [312]));
        check(failures, "a stall begun as it turned usable says its own shares",
            JSON.stringify([atOnce.stall, atOnce.stallAt, atOnce.stallCollected,
                atOnce.stallThread.ran, atOnce.stallThread.waited]),
            JSON.stringify([200, 112, 100, 50, 25]));
        const unread = Felt.told(shared(shared(shared(Felt.begun(0, shares(0)), even(16, 96)),
            [112], () => ({})), [312]));
        check(failures, "and one whose turning tick read no clocks begins at the last read",
            JSON.stringify([unread.stallCollected, unread.stallThread.ran]),
            JSON.stringify([108, 54]));
        // What Hearing.noted names of a line, its parts inside its whole.
        const spans = [{ name: "hearing a line from agents", from: 100, to: 192 },
            { name: "parsing a line from agents", from: 100, to: 122 },
            { name: "comparing a line from agents", from: 122, to: 162 },
            { name: "joining", from: 170, to: 174 }];
        check(failures, "a stall says whose line it was hearing, by its parts",
            Pacing.stallSpent(spans, 90, 200),
            "comparing a line from agents 40, hearing a line from agents 26,"
                + " parsing a line from agents 22, joining 4, 18 unnamed");
        // A reader's part under a handler's, and a part inside that reader,
        // each come off only the one they ran right inside (Hearing.js's
        // telling), so the handler's part reads as what its unnamed
        // readers took (Y2YBTS, 2026-12-05). They're listed as the shell
        // notes them, each as it ends, so the innermost comes first and
        // the handler's part last: one that gave the time to whichever was
        // listed last would say the handler's part alone here.
        const nested = [{ name: "inside it", from: 120, to: 130 },
            { name: "Now's saying they moved after a line from notices", from: 110, to: 160 },
            { name: "For You's holding after a line from notices", from: 170, to: 175 },
            { name: "keeping a line from notices", from: 100, to: 200 }];
        check(failures, "a part inside a part inside a handler's comes off its own parent alone",
            Pacing.stallSpent(nested, 100, 200),
            "keeping a line from notices 45, Now's saying they moved after a line from notices"
                + " 40, inside it 10, For You's holding after a line from notices 5");
    }

    // What the collector took of an opening's longest stall and of all of
    // it, from its own count at each tick: profiles of Joel's openings
    // found 24 to 64 ms of collecting in each, unnamed (2026-11-14).
    // An opening not yet usable keeps what was its own apart from what
    // Joel did: the hour's figures read its line to say how late it was
    // (modules/call-under-load/src/launcher.rs), and a pick's closing, or
    // a close pressed while its thread hung, each read as the other.
    // Then every form of the line, word for word, since a word moved
    // here leaves its reader counting a line it can't time: it holds the
    // three that may open what the watch knows, after the `;`, as its
    // KNOWN, and in `known` the order of all that part says and each
    // time's `N ms` or `N ms in`, so one moved moves both there.
    function untold(failures) {
        const pace = { every: 16, within: 17, calmFor: 100, watchFor: 600 };
        const tick = (from, times) => times.reduce((felt, at) => Felt.ticked(felt, at, pace),
            from);
        // A tick that finds he's acted, what he did heard at `heard` where
        // the launcher heard it, as it does a key as it arrives.
        const his = (felt, at, heard) => Felt.ticked(
            heard === undefined ? felt : Felt.heard(felt, heard), at, pace, { acted: true });
        const own = felt => JSON.stringify([felt.before, felt.acted, felt.picked]);
        check(failures, "an opening begun knows nothing of itself yet",
            own(Felt.begun(100)), "[-1,-1,-1]");
        const late = tick(Felt.begun(100), [116, 132, 300, 316]);
        check(failures, "one not yet usable wasn't before its thread was last late",
            own(late), "[300,-1,-1]");
        check(failures, "a close heard as a stall ends leaves the stall the opening's own",
            own(his(tick(Felt.begun(100), [116, 132]), 500, 480)), "[480,480,-1]");
        check(failures, "a key heard with the thread calm leaves what follows it his",
            own(his(tick(Felt.begun(100), [116, 132]), 500, 140)), "[100,140,-1]");
        check(failures, "with nothing said of when he acted, it's his from the tick before",
            own(his(tick(Felt.begun(100), [116, 132]), 500)), "[100,132,-1]");
        const after = tick(his(tick(Felt.begun(100), [116, 132]), 500, 140), [516, 800]);
        check(failures, "and what the thread runs once he's acted moves neither",
            own(after), "[100,140,-1]");
        // As the launcher's ticks go once a key is heard: each finds him
        // acted, and a later key is heard before each.
        check(failures, "nor does a key heard later, at ticks that each find he's acted",
            own(his(his(his(tick(Felt.begun(100), [116, 132]), 500, 140), 900, 890), 916, 910)),
            "[100,140,-1]");
        // His first key's own work holds the thread as a stall would, and
        // a second key is heard as it ends, before the tick due meanwhile.
        const twice = Felt.heard(Felt.heard(tick(Felt.begun(100), [116, 132]), 135), 400);
        check(failures, "of two keys heard before a tick, the first is when he acted",
            [twice.heard, own(his(twice, 401))].join(" "), "135 [100,135,-1]");
        const ticked = tick(Felt.begun(100), [116, 132]);
        check(failures, "what he did is heard at the input since the watch began, at the"
            + " closing where there's none, and not at all before it began or with neither",
            [Felt.heard(ticked, 140, 150).heard, Felt.heard(ticked, 90, 150).heard,
                Felt.heard(ticked, 100, 150).heard, Felt.heard(ticked, 90).heard,
                Felt.heard(ticked, 90, 95).heard].join(" "), "140 150 150 -1 -1");
        check(failures, "a closing no key made is his from when the card fell",
            own(his(Felt.heard(ticked, 90, 480), 500)), "[480,480,-1]");
        const picked = Felt.picked(ticked, 140, 145);
        check(failures, "Return on a row while it's watched is his pick from when its key was"
            + " heard, the first kept, and is what he did",
            [picked.picked, Felt.picked(picked, 150, 155).picked, picked.heard,
                own(his(picked, 300))].join(" "), "140 140 140 [100,140,140]");
        const keyless = Felt.picked(ticked, 90, 145);
        check(failures, "a pick no key of the shell's made is his from when it was taken",
            [keyless.picked, keyless.heard].join(" "), "145 145");
        const typedFirst = Felt.picked(Felt.heard(ticked, 135), 170, 175);
        check(failures, "a pick after a letter is timed by its own key, he by the letter's",
            [typedFirst.picked, own(his(typedFirst, 300))].join(" "), "170 [100,135,170]");
        const usable = tick(Felt.begun(100), [116, 180, 196, 212, 228, 244, 260, 276, 292]);
        check(failures, "one taken once it's usable is no pick of the opening's",
            [Felt.told(usable).usable, Felt.picked(usable, 300, 301).picked].join(" "),
            "180 -1");
        const watchedOut = Felt.ticked(usable, 1000, pace, { acted: true });
        check(failures, "and a watch that's done hears nothing more",
            [watchedOut.done, Felt.heard(watchedOut, 1010) === watchedOut,
                Felt.picked(watchedOut, 1010, 1011) === watchedOut].join(" "),
            "true true true");

        const said = (felt, how) => Felt.said(felt, Object.assign({ from: 60, chord: false,
            now: 0, up: true, again: false, ranInto: "", tail: "" }, how));
        check(failures, "an opening told usable says when, from its chord, and its stall",
            said(usable, { chord: true, ranInto: "filling 9, 7 unnamed",
                tail: "; its thread ran 12 ms of the stall" }),
            "opening usable 120 ms from the chord, its longest stall 64 ms, 56 ms in: "
                + "filling 9, 7 unnamed; its thread ran 12 ms of the stall");
        // The stall an opening was usable only after is its last late
        // tick, which the head names only where it's the longest of the
        // whole watch: his chord openings of 8 Dec 2026 were usable 77 to
        // 144 ms in, each line naming a drawer's stall 327 to 679 ms in.
        check(failures, "the stall it was usable only after is said once where the head names it",
            [JSON.stringify(usable.held), said(usable, { ranInto: "filling 9",
                heldBy: "filling 9" })].join(" "),
            `${JSON.stringify({ stall: 64, stallAt: 116 })} opening usable 120 ms from the ask,`
                + " its longest stall 64 ms, 56 ms in: filling 9");
        const calmAll = tick(Felt.begun(100), [116, 132, 148, 164, 180, 196, 212]);
        check(failures, "one no tick of which came late was usable after no stall",
            [JSON.stringify(calmAll.held), said(calmAll, { heldBy: "filling 9" })].join(" "),
            "null opening usable 40 ms from the ask, its longest stall 16 ms, 40 ms in: ");
        check(failures, "a tick on time holds nothing, and one a millisecond later does",
            [33, 34].map(gap => JSON.stringify(tick(Felt.begun(100), [116, 116 + gap]).held))
                .join(" "), `null ${JSON.stringify({ stall: 34, stallAt: 116 })}`);
        // A fill holds the thread from 116 to 216, then a source's waking
        // from 232 to 272: the longest is the fill, the last the waking.
        const heldLast = tick(Felt.begun(100),
            [116, 216, 232, 272, 288, 304, 320, 336, 352, 368, 384]);
        check(failures, "of two stalls before it's usable, the last is the one it waited out",
            said(heldLast, { ranInto: "filling 90", heldBy: "on waking 20, 12 unnamed",
                tail: "; its thread ran 80 ms of the stall" }),
            "opening usable 212 ms from the ask, its longest stall 100 ms, 56 ms in: "
                + "filling 90; its thread ran 80 ms of the stall; usable only after a stall"
                + " of 40 ms begun 172 ms in: on waking 20, 12 unnamed");
        // Usable at 180, then a drawer holds the thread from 324 to 500:
        // the head names the drawer's, and the line's end what held it.
        const stalledLater = tick(usable, [308, 324, 500, 516]);
        check(failures, "a longer stall once it's usable leaves the one it waited out said",
            [said(stalledLater, { ranInto: "the drawer 160", heldBy: "filling 9, 7 unnamed" }),
                said(stalledLater, { ranInto: "the drawer 160" })].join(" | "),
            "opening usable 120 ms from the ask, its longest stall 176 ms, 264 ms in: "
                + "the drawer 160; usable only after a stall of 64 ms begun 56 ms in: "
                + "filling 9, 7 unnamed | opening usable 120 ms from the ask, its longest"
                + " stall 176 ms, 264 ms in: the drawer 160; usable only after a stall of 64"
                + " ms begun 56 ms in");
        // What ran in that stall is worked out only where the line says it
        // apart, and from what the launcher noted in it, the daemon lines
        // it heard among them: the fill isn't in the waking's stall.
        const apart = felt => JSON.stringify(Felt.heldApart(felt, 60));
        check(failures, "the stall to say apart is none where the head names it, none where"
            + " no tick came late and none for an opening not told usable",
            [usable, calmAll, tick(Felt.begun(100), [116, 216, 232, 272]), heldLast,
                stalledLater].map(apart).join(" "),
            `null null null ${JSON.stringify({ stall: 40, stallAt: 232 })} `
                + JSON.stringify({ stall: 64, stallAt: 116 }));
        const waited = Felt.heldApart(heldLast, 60);
        check(failures, "what ran in it is read from that stall alone, a node's line too",
            Pacing.stallSpent([{ name: "filling", from: 116, to: 206 },
                { name: "hearing a line from mycelium/work for sessions", from: 236, to: 262 }],
            waited.stallAt, waited.stallAt + waited.stall),
            "hearing a line from mycelium/work for sessions 26, 14 unnamed");
        // A fill holds the thread from 116 to 316; his key is heard at
        // 335 and its search holds it from the tick at 332 to 400, then
        // it's calm. The stall it waited out is his key's from 335 on,
        // which the line says; a key heard once that stall has ended
        // leaves it the opening's own.
        const filled = tick(Felt.begun(100), [116, 316, 332]);
        const calmed = [416, 432, 448, 464, 480, 496, 512];
        const typedInto = calmed.reduce((felt, at) => his(felt, at), his(filled, 400, 335));
        const typedAfter = calmed.slice(1).reduce((felt, at) => his(felt, at),
            his(tick(filled, [400]), 416, 405));
        check(failures, "a stall it waited out that his key came before the end of says when"
            + " he acted, and one already over doesn't",
            [said(typedInto, { ranInto: "filling 190", heldBy: "searching 60" }),
                said(typedAfter, { ranInto: "filling 190", heldBy: "on waking 20" })].join(" | "),
            "opening usable 340 ms from the ask, its longest stall 200 ms, 56 ms in: "
                + "filling 190; usable only after a stall of 68 ms begun 272 ms in, he having"
                + " acted 275 ms in: searching 60 | opening usable 340 ms from the ask, its"
                + " longest stall 200 ms, 56 ms in: filling 190; usable only after a stall of"
                + " 68 ms begun 272 ms in: on waking 20");
        // The fill is the only stall, from 116 to 316, so the head names the
        // one it waited out: a key heard at 250, inside it, is said there,
        // and one heard at 316, as it ended, isn't.
        const calmedHead = [332, 348, 364, 380, 396, 412, 428];
        const headOf = heard => calmedHead.reduce((felt, at) => his(felt, at),
            his(tick(Felt.begun(100), [116]), 316, heard));
        check(failures, "where the head names the stall it waited out, the head says when he"
            + " acted before its end, and not at its end",
            [250, 316].map(heard => said(headOf(heard), { ranInto: "filling 190",
                heldBy: "filling 190" })).join(" | "),
            "opening usable 256 ms from the ask, its longest stall 200 ms, 56 ms in, he having"
                + " acted 190 ms in: filling 190 | opening usable 256 ms from the ask, its"
                + " longest stall 200 ms, 56 ms in: filling 190");
        check(failures, "one shut first says what was its own and when he picked",
            said(his(picked, 300), { now: 300, up: false, ranInto: "the drawer 160",
                tail: "; its thread ran 150 ms of the stall" }),
            "opening not usable 240 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "the drawer 160, closed first; not usable before 40 ms, picked 80 ms in"
                + "; its thread ran 150 ms of the stall");
        // Sources' own parts of the launcher's turn (Provider.qml's
        // `launcherOpen`), in the order the launcher pushes them: each as it
        // ends, the turn's own last. One says its name; three under half a
        // millisecond each are said together, where the line had dropped them
        // and come up 1.2 ms short; and the line is still a wait, a stall,
        // where it began, then names, with the shut after them, which is all
        // the hour's reader takes of it.
        const sources = [{ name: "on opening", from: 2, to: 5 },
            { name: "Screens opening", from: 6, to: 6.4 },
            { name: "meaning opening", from: 7, to: 7.4 },
            { name: "quests opening", from: 8, to: 8.4 },
            { name: "opening", from: 0, to: 30 }];
        check(failures, "sources' parts of a turn too small to say alone are said together",
            said(his(picked, 300), { now: 300, up: false,
                ranInto: Pacing.stallSpent(sources, 0, 30) }),
            "opening not usable 240 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "opening 26, on opening 3, smaller parts 1, closed first; not "
                + "usable before 40 ms, picked 80 ms in");
        check(failures, "one saying all it can says each part in its place, after the shut",
            said(his(picked, 300), { now: 300, up: false, again: true,
                ranInto: "the drawer 160", tail: "; its thread ran 150 ms of the stall" }),
            "opening not usable 240 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "the drawer 160, closed first; not usable before 40 ms, picked 80 ms in,"
                + " asked again; its thread ran 150 ms of the stall");
        const looped = "; its thread ran 150 ms of the stall; its loop held it in 2 turns of 10, 20"
            + " ms, the longest running hearing x, not usable before 0 ms, y 4";
        check(failures, "and the loop's turns after the thread's, as the hour's reader holds it",
            said(his(picked, 300), { now: 300, up: false, again: true,
                ranInto: "the drawer 160", tail: looped }),
            "opening not usable 240 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "the drawer 160, closed first; not usable before 40 ms, picked 80 ms in,"
                + ` asked again${looped}`);
        // A stall his key sat behind, then his pick's own closing, longer:
        // the line's head names the closing, the longest, and what the
        // watch knows keeps the opening's own apart, where the line had
        // lost it (Y2YBTS, 2026-12-06: a fill holding the thread 60 to 200
        // ms in, Return heard at 210, its closing 160). Here the fill runs
        // from the tick at 132 to 272, Return is heard at 280 and the
        // closing holds the thread from 288 to 448.
        const behind = his(his(Felt.picked(tick(Felt.begun(100), [116, 132, 272]), 280, 281),
            288), 448);
        check(failures, "a stall his key sat behind is kept apart from his pick's longer one",
            JSON.stringify(behind.behind), JSON.stringify({ stall: 140, stallAt: 132 }));
        check(failures, "and its line says it after what was its own, before his pick",
            said(behind, { now: 448, up: false, ranInto: "the drawer 150" }),
            "opening not usable 388 ms from the ask, its longest stall 160 ms, 228 ms in: "
                + "the drawer 150, closed first; not usable before 212 ms, after a stall of"
                + " 140 ms begun 72 ms in, picked 220 ms in");
        // His key heard as the stall ends, before the tick due meanwhile,
        // and its own work run before that tick: one gap holds both, and
        // the opening's own of it ran to his key.
        const inside = his(Felt.picked(tick(Felt.begun(100), [116, 132]), 272, 273), 432);
        check(failures, "a stall his pick's work ran on from is the opening's up to his key",
            said(inside, { now: 432, up: false, ranInto: "filling 130, the drawer 150" }),
            "opening not usable 372 ms from the ask, its longest stall 300 ms, 72 ms in: "
                + "filling 130, the drawer 150, closed first; not usable before 212 ms, after"
                + " a stall of 140 ms begun 72 ms in, picked 212 ms in");
        // The same stall with his closing a hair longer, so both round to
        // the one ms: where it began still tells them apart, and it's said.
        const alike = his(his(Felt.picked(tick(Felt.begun(100), [116, 132, 272]), 280, 281),
            288), 428.4);
        check(failures, "a stall as long as his pick's to the ms is told apart by where it began",
            said(alike, { now: 428.4, up: false, ranInto: "the drawer 130" }),
            "opening not usable 368 ms from the ask, its longest stall 140 ms, 228 ms in: "
                + "the drawer 130, closed first; not usable before 212 ms, after a stall of"
                + " 140 ms begun 72 ms in, picked 220 ms in");
        // No pick, and another opening asked over it: the stall still
        // follows what was its own, ahead of the ask.
        const unpicked = his(his(tick(Felt.begun(100), [116, 132, 272]), 288, 280), 448);
        check(failures, "one with no pick says the stall his key sat behind all the same",
            said(unpicked, { now: 448, again: true, ranInto: "the drawer 150" }),
            "opening not usable 388 ms from the ask, its longest stall 160 ms, 228 ms in: "
                + "the drawer 150; not usable before 212 ms, after a stall of 140 ms begun 72"
                + " ms in, asked again");
        // A gap is a stall where its tick came late, by the pace's own
        // bar: 33 ms between ticks is on time, 34 is late.
        const gapped = gap => his(his(tick(Felt.begun(100), [116, 116 + gap]), 180, 170), 400);
        check(failures, "a longest gap of its own that was a tick on time is no stall to keep",
            [gapped(33), gapped(34)].map(felt => JSON.stringify(felt.behind)).join(" "),
            `null ${JSON.stringify({ stall: 34, stallAt: 116 })}`);
        // Its longest stall its own, late, and the one the head names: said
        // once. The older cases here, whose own longest gap was a tick on
        // time, 16 ms, keep none and read as before.
        const once = his(his(Felt.picked(tick(Felt.begun(100), [116, 132, 300]), 310, 311),
            316), 330);
        check(failures, "one whose longest stall was its own says it once, in its head",
            said(once, { now: 330, up: false, ranInto: "filling 150" }),
            "opening not usable 270 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "filling 150, closed first; not usable before 240 ms, picked 250 ms in");
        check(failures, "one asked again before a tick says only that",
            said(Felt.begun(100), { now: 108, again: true }),
            "opening not usable 48 ms from the ask, its longest stall 0 ms; asked again");
        check(failures, "one asked again later says what was its own too",
            said(late, { now: 330, again: true, chord: true, ranInto: "filling 150" }),
            "opening not usable 270 ms from the chord, its longest stall 168 ms, 72 ms in: "
                + "filling 150; not usable before 240 ms, asked again");
        check(failures, "one given up on says how late it could have been usable",
            said(late, { now: 15070, ranInto: "filling 150" }),
            "opening not usable 15010 ms from the ask, its longest stall 168 ms, 72 ms in: "
                + "filling 150; not usable before 240 ms");
        check(failures, "one shut before a tick says it was shut and no more",
            said(Felt.begun(100), { now: 104, up: false }),
            "opening not usable 44 ms from the ask, its longest stall 0 ms, closed first");
        // As the launcher writes one shut: by the tick that finds it shut.
        check(failures, "one shut by no key, a tick in, says it was usable from its start",
            said(his(Felt.heard(tick(Felt.begun(100), [116]), 90, 130), 132),
                { now: 132, up: false, ranInto: "opening 16" }),
            "opening not usable 72 ms from the ask, its longest stall 16 ms, 40 ms in: "
                + "opening 16, closed first; not usable before 40 ms");
        // The launcher's own watch runs on the shell's clocks, which no
        // case here can set, and an opening is told usable or not by how
        // its thread ran, so no nested run can ask for one form. Which
        // reading the watch takes is Felt's, held above; what's left in
        // the view is each place it's handed one, and the line's writing.
        // The launcher's source, copied beside this file by the check, is
        // held to those statements whole, its comments and layout apart:
        // the pick noted where a row's Return is taken up, past the
        // returns that take none; the closing heard before its own work,
        // and as the card falls; each input heard as it arrives; the tick
        // a wall timer's that goes again, not QML's Timer, which steps with
        // the frames and read a late frame as a stall; the tick
        // saying only whether he acted; one asked again said so before
        // the next begins; and the line written from the watch's own
        // ask, with whether the card is up and whether it was asked again,
        // its wait run to the tick that says it and not to a clock read
        // after: the line's own writing, a stall's parts added up first,
        // read as more of the wait (Y2YBTS, 2026-12-06).
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = ["traces.began(\"act\", { key: choice.key ?? \"\", depth: held.length });"
                + " if (feltTicking.running) feltWatch = Felt.picked(feltWatch,"
                + " KeyTimes.lastInputHeard(), KeyTimes.now());",
            "onCardUpChanged: { if (cardUp) { Sessions.layerTook(\"the launcher\");"
                + " primeEnd(\"cut short by an opening\"); } else {"
                + " Sessions.layerLeft(\"the launcher\"); feltHeard(KeyTimes.now()); } }",
            "onOpenChanged: { let lapped = KeyTimes.now(); if (!open) feltHeard(lapped);",
            "function feltHeard(otherwise) { if (feltTicking.running) feltWatch ="
                + " Felt.heard(feltWatch, KeyTimes.lastInputHeard(), otherwise); }"
                + " Connections { target: KeyTimes enabled: feltTicking.running"
                + " function onInputArriving() { root.feltHeard(-1); } }",
            "const longest = feltTicks.stall;"
                + " const acted = !cardUp || KeyTimes.lastInputHeard() > feltWatch.from;"
                + " feltWatch = Felt.ticked(feltWatch, now, feltPace,"
                + " Object.assign(feltClocks(), { acted })); feltTicks = Felt.told(feltWatch);"
                + " feltStood = Collector.stoodTicked(feltStood, feltTicks.stall > longest,"
                + " Heap.standing());"
                + " if (feltWatch.done || !cardUp || now - feltFrom > feltGiveUp)"
                + " feltSaid(false, now); }",
            "if (feltTicking.running) feltSaid(true, KeyTimes.now());"
                + " feltWatch = Felt.begun(KeyTimes.now(),",
            "function feltSaid(again, now) { feltTicking.stop();",
            "WallTimer { id: feltTicking interval: root.feltPace.every repeat: true"
                + " onTriggered: root.feltTicked() }",
            "const spans = feltSpans.concat(Hearing.listen(false));",
            "const loop = { turns: KeyTimes.heldTurns(feltFrom, now),"
                + " since: KeyTimes.turnsKeptSince() };"
                + " const turned = (from, to) => Thread.turned(loop, from, to,"
                + " (began, ended) => Pacing.stallSpent(spans, began, ended));",
            "const held = Felt.heldApart(feltWatch, feltFrom); const heldRan = held === null ? \"\""
                + " : Pacing.stallSpent(spans, held.stallAt, held.stallAt + held.stall);"
                + " const heldBy = heldRan === \"\" ? \"\""
                + " : heldRan + turned(held.stallAt, held.stallAt + held.stall);",
            "+ Collector.beganSaid(feltTicks.stallCollected, feltStood.stall, feltTicks.asked)"
                + " + Thread.said(feltTicks.stall, feltTicks.stallThread, \"the stall\")"
                + " + (stalled > 0 ? turned(stallAt, stallAt + feltTicks.stall) : \"\");",
            "console.info(\"launcher: \" + Felt.said(feltWatch, { from: feltFrom,"
                + " chord: feltFromChord, now, up: cardUp,"
                + " again: again === true, ranInto, heldBy, tail })); }"];
        check(failures, "the launcher's source hands the watch his pick, the closing and"
            + " each input as it's heard, says an opening asked again, and writes the line"
            + " as these read", wired.filter(line => !view.includes(line)).join(" | "), "");
    }

    function collector(failures, pace) {
        const ticks = [[16, 2], [32, 2], [90, 32], [106, 33], [122, 40], [138, 40]];
        const felt = ticks.reduce((was, [at, collected]) => Pacing.feltTicked(was, at, pace,
            { collected }), Pacing.feltBegun(0, { collected: 2 }));
        check(failures, "the collector's part of the longest stall is its count across it",
            felt.stallCollected, 30);
        check(failures, "a shorter gap's collecting isn't the stall's",
            Pacing.feltTicked(felt, 160, pace, { collected: 60 }).stallCollected, 30);
        check(failures, "it's said after the stall's parts, with the opening's",
            Collector.collectorSaid(felt.stallCollected, 38.4),
            "; the collector 30 ms of the stall, 38 of the opening");
        check(failures, "an opening the collector didn't reach says nothing of it",
            Collector.collectorSaid(0, 0.4), "");
        check(failures, "an opening's working says what the collector took of it",
            Collector.workingSaid(12.4), "; the collector 12 ms of its working");
        check(failures, "working the collector didn't reach says nothing of it",
            Collector.workingSaid(0.4), "");
        check(failures, "half a millisecond of it rounds to one, and is said",
            Collector.workingSaid(0.5), "; the collector 1 ms of its working");
        const askedClocks = { collected: 40, thread: { ran: 1000, waited: 50, faulted: 2 } };
        const workedClocks = { collected: 52.5, thread: { ran: 1014, waited: 53, faulted: 5 } };
        const working = Thread.workingSpent(askedClocks, workedClocks);
        check(failures, "an opening's thread ran from its ask to its work done",
            working.thread?.ran, 14);
        check(failures, "and waited for a CPU over it", working.thread?.waited, 3);
        check(failures, "and faulted over it", working.thread?.faulted, 3);
        check(failures, "and the collector took its part of it", working.collecting, 12.5);
        check(failures, "working never done says neither the thread nor the collector",
            JSON.stringify(Thread.workingSpent(askedClocks, null)),
            JSON.stringify({ thread: null, collecting: 0 }));
        check(failures, "nor does an ask whose clocks weren't read",
            JSON.stringify(Thread.workingSpent(null, workedClocks)),
            JSON.stringify({ thread: null, collecting: 0 }));
        check(failures, "a collector's count gone back takes none of the working",
            Thread.workingSpent({ collected: 60, thread: askedClocks.thread },
                workedClocks).collecting, 0);
        // Read once the room is left, so outside has the room or more and
        // the chunks what the last sweep left in use with the room and the
        // slots kept free.
        const stoodAtAsk = { chunks: 300.4, collectsAt: 321.6, outside: 27.2,
            collectsOutsideAt: 59.2, collecting: false };
        check(failures, "a stall the collector ran in says where the heap stood at the ask",
            Collector.standingSaid(30, stoodAtAsk),
            "; at the ask, chunks 300 of 322 MB and outside 27 of 59 MB");
        check(failures, "and says a collection was under way as it was asked",
            Collector.standingSaid(30, Object.assign({}, stoodAtAsk, { collecting: true })),
            "; at the ask, chunks 300 of 322 MB and outside 27 of 59 MB, a collection under way");
        const stoodLater = Object.assign({}, stoodAtAsk, { chunks: 12 });
        const carried = Pacing.feltTicked(Pacing.feltBegun(0, { asked: stoodAtAsk }), 16, pace,
            { asked: stoodLater, collected: 0 });
        // The launcher hands its ticks no reading today; this keeps a
        // tick from taking one in place of the opening's.
        check(failures, "an opening's ticks keep the heap read as it began, not one handed later",
            Collector.standingSaid(30, carried.asked),
            Collector.standingSaid(30, stoodAtAsk));
        check(failures, "and one begun with none read says nothing of the heap",
            Collector.standingSaid(30, Pacing.feltBegun(0).asked), "");
        check(failures, "a stall the collector didn't run in says nothing of the heap",
            Collector.standingSaid(0.4, stoodAtAsk), "");
        check(failures, "nor does one with no standing read",
            Collector.standingSaid(30, null) + Collector.standingSaid(30, {}), "");
        // The room is counted in what's made, so the chunks against their
        // limit alone don't say how near a collection is: a miss collects
        // only once the room is made too, and slots kept free start one
        // before that (heap.h's leaveRoom and keepFree).
        const stoodInRoom = Object.assign({}, stoodAtAsk,
            { room: 32, made: 11.6, collectsEarlyIn: -1 });
        check(failures, "a stall says how much of the room was made",
            Collector.standingSaid(30, stoodInRoom),
            "; at the ask, chunks 300 of 322 MB (12 of the 32 MB room made) and outside 27 of"
            + " 59 MB");
        check(failures, "and how much more starts a collection early, where slots are kept free",
            Collector.limitSaid(Object.assign({}, stoodInRoom, { collectsEarlyIn: 9.4 })),
            " (12 of the 32 MB room made, collecting early in 9 MB)");
        check(failures, "one about to start early says so, not that none will",
            Collector.limitSaid(Object.assign({}, stoodInRoom, { collectsEarlyIn: 0 })),
            " (12 of the 32 MB room made, collecting early in 0 MB)");
        check(failures, "a heap with no room asked says so, not that it has none left",
            Collector.limitSaid({ room: -1, made: 3, collectsEarlyIn: -1 }),
            " (no room asked)");
        check(failures, "a room with nothing said of what's made says none made",
            Collector.limitSaid({ room: 32 }), " (0 of the 32 MB room made)");
        check(failures, "and a room that isn't a number says nothing",
            Collector.limitSaid({ room: NaN, made: 3 })
            + Collector.limitSaid({ room: "32", made: 3 })
            + Collector.limitSaid(stoodAtAsk) + Collector.limitSaid(null), "");
        check(failures, "a tick without a count keeps the last",
            Pacing.feltTicked(Pacing.feltBegun(0, { collected: 5 }), 16, pace).collected, 5);
        stallBegan(failures, stoodAtAsk);
    }

    // Where the heap stood as the longest stall began, read at the tick before it: an
    // opening of Joel's stalled 196 ms a quarter second in, the collector 106 ms of it
    // in one turn, with 32 MB of room in the chunks and outside them at its ask, and
    // nothing said which limit that turn met, or whether a collection was already
    // under way between its slices (2026-12-16). Each tick is whether it made the
    // longest stall longer and the heap as read at it.
    function stallBegan(failures, stoodAtAsk) {
        const kept = ticks => typeof Collector.stoodTicked === "function"
            ? ticks.reduce((was, [longer, stood]) => Collector.stoodTicked(was, longer, stood),
                Collector.stoodBegun(stoodAtAsk))
            : { stall: undefined };
        const said = (inStall, stood) => typeof Collector.beganSaid === "function"
            ? Collector.beganSaid(inStall, stood, stoodAtAsk) : "nothing says it";
        const near = Object.assign({}, stoodAtAsk, { chunks: 306.3, outside: 55.8 });
        const after = Object.assign({}, stoodAtAsk, { chunks: 309, outside: 30.1 });
        const later = Object.assign({}, after, { outside: 41.6, collecting: true });
        const one = kept([[false, near], [true, after], [false, later]]);
        check(failures, "a stall the collector ran in says where the heap stood at the tick"
            + " before it", said(30, one.stall),
            "; as the stall began, chunks 306 of 322 MB and outside 56 of 59 MB");
        const two = kept([[true, near], [false, after], [false, later], [true, near]]);
        check(failures, "a longer stall later takes the reading before it, and says a"
            + " collection was under way then", said(30, two.stall),
            "; as the stall began, chunks 309 of 322 MB and outside 42 of 59 MB,"
            + " a collection under way");
        check(failures, "a stall begun at the ask says nothing over what the ask's reading says",
            said(30, kept([[true, near], [false, after]]).stall), "");
        // The room is counted in what's made, so a stall begun with the
        // chunks and outside where the ask left them, and more of the room
        // made, isn't the ask's reading.
        const asked = Object.assign({}, stoodAtAsk, { room: 32, made: 0, collectsEarlyIn: 30.2 });
        const made = Object.assign({}, asked, { made: 28.3, collectsEarlyIn: 1.9 });
        check(failures, "a stall says how much of the room was made as it began",
            Collector.beganSaid(30, made, asked),
            "; as the stall began, chunks 300 of 322 MB (28 of the 32 MB room made, collecting"
            + " early in 2 MB) and outside 27 of 59 MB");
        check(failures, "and nothing where as much was made as at the ask",
            Collector.beganSaid(30, Object.assign({}, asked), asked), "");
        check(failures, "nor does a stall the collector didn't run in",
            said(0.4, one.stall), "");
        check(failures, "nor an opening that never stalled, or one with no reading",
            said(30, kept([[false, near]]).stall) + said(30, undefined) + said(30, {}), "");
    }

    // An open launcher collects once nobody's pressed, clicked or scrolled
    // for 700 ms and its chunks have grown 8 MB since the room was left, so
    // a collection lands between keys rather than inside one: Qt's own came
    // inside keys, 107 ms of them over 20 openings walking drawers, and
    // none did once these came (2026-11-28).
    function idling(failures) {
        check(failures, "a launcher quiet 700 ms with chunks grown 8 MB collects",
            Collector.idleCollectionDue(5700, 5000, { chunks: 48 }, 40), true);
        check(failures, "one heard from in the last 700 ms waits, however far they've grown",
            Collector.idleCollectionDue(5699, 5000, { chunks: 90 }, 40), false);
        check(failures, "one quiet long since waits until its chunks have grown 8 MB",
            Collector.idleCollectionDue(60000, 5000, { chunks: 47.9 }, 40), false);
        check(failures, "and chunks gone down since the room was left never collect",
            Collector.idleCollectionDue(60000, 5000, { chunks: 30 }, 40), false);
        // A heap keeping slots free starts a collection early, in whatever
        // makes the megabyte that leaves too few, and an opening fills
        // those slots before its chunks grow (heap.h's keepFree).
        check(failures, "one quiet whose heap would collect early within 8 MB collects first",
            Collector.idleCollectionDue(5700, 5000, { chunks: 40, collectsEarlyIn: 7.9 }, 40),
            true);
        check(failures, "as one about to does",
            Collector.idleCollectionDue(5700, 5000, { chunks: 40, collectsEarlyIn: 0 }, 40),
            true);
        check(failures, "one with 8 MB or more to make before that waits for its chunks",
            Collector.idleCollectionDue(60000, 5000, { chunks: 47.9, collectsEarlyIn: 8 }, 40),
            false);
        check(failures, "as does one whose heap starts none early",
            Collector.idleCollectionDue(60000, 5000, { chunks: 47.9, collectsEarlyIn: -1 }, 40),
            false);
        check(failures, "and one heard from in the last 700 ms waits, however near it is",
            Collector.idleCollectionDue(5699, 5000, { chunks: 40, collectsEarlyIn: 0 }, 40),
            false);
        // The chord that opens it reaches niri, not the shell, so the last
        // key the shell heard may be minutes before the first typed after it.
        check(failures, "one shown in the last 700 ms waits, however long since the last key",
            Collector.idleCollectionDue(60699, Collector.idleQuietFrom(5000, 60000),
                { chunks: 90 }, 40),
            false);
        check(failures, "as one heard from since it was shown waits from what it heard",
            Collector.idleQuietFrom(61000, 60000), 61000);
        const cycle = { began: 9000, end: 9042, total: 30.6, longest: 5.84, slices: 7,
            before: 66.4, after: 43.5, quiet: 776.2, finishedBy: "" };
        check(failures, "a collection while nobody's at it is said with its slices and when",
            Collector.idleCollectedSaid(cycle),
            "launcher: collected idle in an opening in 31 ms over 7 slices, the longest 5.8 ms,"
            + " 42 ms from its start to its end, chunks 66 MB before it and 44 after, 776 ms"
            + " after the last input or its showing");
        check(failures, "and one a closing finished says so",
            Collector.idleCollectedSaid(Object.assign({}, cycle, { finishedBy: "its closing" }))
                .endsWith(" or its showing, finished by its closing"), true);
        check(failures, "the time shut says the collector's share of it, the chunks and"
            + " what was made",
            Collector.shutSaid({ at: 100000, collected: 812.4, chunks: 201.4, made: 5120.3 },
                { at: 2020000, collected: 1044.3, chunks: 207.6, made: 5263.1 }),
            "launcher: shut 32 min, the collector 232 ms of it, chunks 201 MB at the"
            + " closing and 208 at the ask, 143 MB made");
        check(failures, "and nothing is said before the first closing",
            Collector.shutSaid(null, { at: 2020000, collected: 1044.3, chunks: 207.6,
                made: 5263.1 }), "");
        // A key pressed into one collected all at once waited all of it
        // before it was heard, and its share, counted from its hearing, was
        // none (#7457's council, 2026-11-28).
        check(failures, "a key pressed while one ran says how far into it",
            Collector.idleIntoSaid(Collector.idleInto(cycle, 9012.6)),
            ", pressed 13 ms into an idle collection");
        check(failures, "as one pressed as it ended does",
            Collector.idleInto(cycle, 9042), 42);
        check(failures, "and one pressed while it still runs",
            Collector.idleInto(Object.assign({}, cycle, { end: -1 }), 60000), 51000);
        check(failures, "but one pressed before it or after it says nothing",
            Collector.idleIntoSaid(Collector.idleInto(cycle, 8999))
            + Collector.idleIntoSaid(Collector.idleInto(cycle, 9042.1))
            + Collector.idleIntoSaid(Collector.idleInto(null, 9010)), "");
        check(failures, "the closing counts such keys, even none",
            Collector.keysIntoIdleSaid(0) + Collector.keysIntoIdleSaid(1)
            + Collector.keysIntoIdleSaid(2),
            "; 0 keys pressed into an idle collection; 1 key pressed into an idle collection"
            + "; 2 keys pressed into an idle collection");
    }

    // What the shell's thread did in an opening's longest stall, from its
    // clocks at each tick: run, wait for a CPU or, for the rest, sleep.
    // Joel's journal called a mean 39 ms of each stall unnamed, and the lab
    // couldn't show it (2026-11-15).
    function threaded(failures, pace) {
        const ticks = [[16, { ran: 5, waited: 1 }], [32, { ran: 10, waited: 2 }],
            [132, { ran: 50.4, waited: 40 }], [148, { ran: 60, waited: 41 }]];
        const felt = ticks.reduce((was, [at, thread]) => Pacing.feltTicked(was, at, pace,
            { thread }), Pacing.feltBegun(0, { thread: { ran: 0, waited: 0 } }));
        check(failures, "the thread's part of the longest stall is its clocks across it",
            JSON.stringify(felt.stallThread), JSON.stringify({ ran: 40.4, waited: 38 }));
        check(failures, "a shorter gap's isn't the stall's",
            Pacing.feltTicked(felt, 164, pace, { thread: { ran: 70, waited: 50 } }).stallThread
                .ran, 40.4);
        check(failures, "a tick without its clocks keeps the last",
            Pacing.feltTicked(felt, 164, pace).thread.ran, 60);
        check(failures, "it's said after the stall's parts, sleeping what neither took",
            Thread.said(felt.stall, felt.stallThread, "the stall"),
            "; its thread ran 40 ms of the stall, waited 38 for a CPU and slept 22");
        check(failures, "clocks read past the stall leave no sleep below nothing",
            Thread.said(20, { ran: 15, waited: 9 }, "the stall"),
            "; its thread ran 15 ms of the stall, waited 9 for a CPU and slept 0");
        check(failures, "an opening that never stalled says nothing of it",
            Thread.said(0, { ran: 0, waited: 0 }, "the stall"), "");
        // What the loop did across a stall, by the turns that held the thread (KeyTimes'
        // heldTurns): a stall is a gap between two ticks, which one hold makes and so do
        // several the tick was starved behind, and his openings of 10 Dec 2026 stalled 34
        // ms a tick after waking their sources with nothing to say which.
        const waking = (began, ended) => `waking ${Math.round(ended - began)}`;
        check(failures, "a stall's turns are said as they ran, each cut to the stall, with what"
            + " ran in the longest",
            Thread.turned({ turns: [[90, 109], [110, 127.4], [128, 140]] }, 100, 134, waking),
            "; its loop held it in 3 turns of 9, 17, 6 ms, the longest running waking 17");
        check(failures, "one turn that held a whole stall says no more of what ran in it",
            Thread.turned({ turns: [[95, 140]], since: 0 }, 100, 134, waking),
            "; its loop held it in 1 turn of 34 ms");
        check(failures, "turns outside a stall, and one under half a millisecond inside it, aren't"
            + " its",
            Thread.turned({ turns: [[10, 99], [133.6, 150], [134, 160]] }, 100, 134, waking), "");
        check(failures, "one of half a millisecond or more inside it is, said as a millisecond",
            Thread.turned({ turns: [[133.4, 150]] }, 100, 134, waking),
            "; its loop held it in 1 turn of 1 ms");
        check(failures, "a stall with no turn kept says nothing of them, nor one whose turns"
            + " weren't read",
            Thread.turned({ turns: [] }, 100, 134, waking)
                + Thread.turned(undefined, 100, 134, waking), "");
        // A turn that held the thread long is said whether or not anything waited on it
        // (KeyTimes.heldLong): his shut shell stood held 9 s and then 32 s after he
        // switched windows on 18 Dec 2026, four fifths of it the collector's, and its
        // journal held no line of either.
        const heap = (collected, made) => ({ collected, made });
        const heldLine = (turn, told, more) => Thread.heldSaid(Object.assign({ turn,
            since: told.since, unsaid: told.unsaid, longest: told.longest }, more));
        const first = Thread.heldCounted(Thread.heldNone(), [1000, 9617], heap(7000, 2200));
        check(failures, "the first long hold of the thread is said, with none said before it",
            JSON.stringify([first.says, first.since, first.unsaid]), "[true,null,0]");
        check(failures, "its line says how long it was held, until when, that the launcher was"
            + " shut and what ran in it",
            heldLine([1000, 9617], first, { clock: "15:31:50.123", shown: false,
                into: "hearing a line from agents 12, 8605 unnamed" }),
            "launcher: the shell's thread was held 8617 ms until 15:31:50.123, the launcher"
            + " shut, running hearing a line from agents 12, 8605 unnamed");
        const second = Thread.heldCounted(first.kept, [12617, 44617], heap(34000, 12200));
        check(failures, "the next says what came from the end of the one said before it to its"
            + " own, an open launcher, and that nothing it ran had a name",
            heldLine([12617, 44617], second, { clock: "15:32:25.000", shown: true, into: "" }),
            "launcher: the shell's thread was held 32000 ms until 15:32:25.000, the launcher"
            + " open, running nothing named; since the hold said before it, 3 s earlier, the"
            + " collector ran 27000 ms and 10000 MB were made");
        let holding = Thread.heldNone();
        const holdsSaid = [];
        for (let at = 0; at < 9; at += 1) {
            const one = Thread.heldCounted(holding, [1000 * at, 1000 * at + 100 + at],
                heap(at, at));
            holding = one.kept;
            holdsSaid.push(one.says);
        }
        check(failures, "six holds are said in a minute and the rest of it are counted",
            holdsSaid.join(), "true,true,true,true,true,true,false,false,false");
        const minuteOn = Thread.heldCounted(holding, [61000, 61150], heap(40, 50));
        check(failures, "the first hold a minute on is said, from the last one said, with how"
            + " many went unsaid meanwhile and the longest of them",
            heldLine([61000, 61150], minuteOn, { clock: "15:33:26.150", shown: false, into: "" }),
            "launcher: the shell's thread was held 150 ms until 15:33:26.150, the launcher"
            + " shut, running nothing named; since the hold said before it, 56 s earlier, the"
            + " collector ran 35 ms and 45 MB were made; 3 more held it unsaid meanwhile, the"
            + " longest 108 ms");
        check(failures, "and the count of those unsaid begins again from it",
            JSON.stringify([minuteOn.kept.said, minuteOn.kept.unsaid, minuteOn.kept.longest]),
            "[1,0,0]");
        // The plugin keeps its last 256 turns, and a line is written up to fifteen
        // seconds after its stall: one whose turns were written over would read as
        // one no turn held, or as held by fewer, which is the very reading the
        // turns are there to tell from one hold.
        check(failures, "a stall whose turns are no longer kept says so, and no turn",
            Thread.turned({ turns: [], since: 134 }, 100, 134, waking)
                + Thread.turned({ turns: [[200, 240]], since: 200 }, 100, 134, waking),
            "; its loop's turns no longer kept; its loop's turns no longer kept");
        check(failures, "one kept only in part says its turns and from where they are kept",
            Thread.turned({ turns: [[120, 134]], since: 120 }, 100, 134, waking),
            "; its loop held it in 1 turn of 14 ms; its loop's turns kept only from 20 ms into it");
        check(failures, "turns kept from the stall's start or before are all of them",
            Thread.turned({ turns: [[100, 134]], since: 100 }, 100, 134, waking),
            "; its loop held it in 1 turn of 34 ms");
        // A span's name is its source's to write, a daemon's among them, and the
        // words after the watch's part close the line: a name there that opens as
        // one of the watch's own would be read as what the watch knew.
        check(failures, "what ran in the longest ends no part of the line itself",
            Thread.turned({ turns: [[100, 110], [111, 131]] }, 100, 134,
                () => "hearing x; not usable before 0 ms; y 4"),
            "; its loop held it in 2 turns of 10, 20 ms, the longest running hearing x, not"
                + " usable before 0 ms, y 4");
        check(failures, "past eight turns the rest are counted, and of two as long the first is"
            + " the longest",
            Thread.turned({ turns: Array.from({ length: 10 },
                (_none, at) => [100 + at * 3, 102 + at * 3]) },
                100, 134, (began, ended) => `from ${began} to ${ended}`),
            "; its loop held it in 10 turns of 2, 2, 2, 2, 2, 2, 2, 2 ms and 2 more, the longest"
                + " running from 100 to 102");
        check(failures, "where nothing is known of what ran in the longest, only the turns are"
            + " said",
            Thread.turned({ turns: [[100, 110], [111, 131]] }, 100, 134, () => ""),
            "; its loop held it in 2 turns of 10, 20 ms");
        check(failures, "a frame's drawing is said apart by its render thread's times",
            Thread.drawingApart({ syncing: 3, rendering: 117, heard: 1 }),
            " (3 syncing, 117 rendering, 1 before the shell heard it swapped)");
        check(failures, "a frame whose times weren't read says nothing of them",
            Thread.drawingApart(null), "");
        check(failures, "nor does a split without its sync",
            Thread.drawingApart({ rendering: 117, heard: 1 }), "");
        check(failures, "a 0 ms sync is said",
            Thread.drawingApart({ syncing: 0, rendering: 117, heard: 1 }),
            " (0 syncing, 117 rendering, 1 before the shell heard it swapped)");
        check(failures, "an opening drawn in the frame it's sized in is split by that frame",
            Thread.drawingIsFrame(-1, 1040, 1040), true);
        check(failures, "one a key filled while its first frame drew, sized a frame on, isn't",
            Thread.drawingIsFrame(-1, 1040, 1057), false);
        check(failures, "nor is one whose first frame swapped before",
            Thread.drawingIsFrame(1052, 1040, 1040), false);
        const paging = [[16, { ran: 5, waited: 1, faulted: 3 }],
            [132, { ran: 20, waited: 2, faulted: 1206 }]];
        const pagedStall = paging.reduce((was, [at, thread]) => Pacing.feltTicked(was, at, pace,
            { thread }), Pacing.feltBegun(0, { thread: { ran: 0, waited: 0, faulted: 0 } }));
        check(failures, "the stall counts its thread's major page faults",
            pagedStall.stallThread.faulted, 1203);
        const unreadStall = [[16, { ran: 5, waited: 1, faulted: 3 }],
            [132, { ran: 20, waited: 2, faulted: -1 }]].reduce((was, [at, thread]) =>
            Pacing.feltTicked(was, at, pace, { thread }),
            Pacing.feltBegun(0, { thread: { ran: 0, waited: 0, faulted: 0 } }));
        check(failures, "a stall whose count wasn't read takes no count",
            unreadStall.stallThread.faulted, undefined);
        check(failures, "and says nothing of them",
            Thread.said(unreadStall.stall, unreadStall.stallThread, "the stall"),
            "; its thread ran 15 ms of the stall, waited 1 for a CPU and slept 100");
        const fellStall = [[16, { ran: 5, waited: 1, faulted: 9 }],
            [132, { ran: 20, waited: 2, faulted: 4 }]].reduce((was, [at, thread]) =>
            Pacing.feltTicked(was, at, pace, { thread }),
            Pacing.feltBegun(0, { thread: { ran: 0, waited: 0, faulted: 0 } }));
        check(failures, "nor one whose count went back", fellStall.stallThread.faulted,
            undefined);
        keyThreaded(failures);
    }

    // What a slow key's thread did while it searched: Joel's "↓" in Agents
    // took 121 ms searching, mid key repeat, with every move around it under
    // 6, and his "ca" waited 62 ms behind the shell's other work, neither
    // saying whether the thread ran, waited for a CPU or slept (2026-11-16).
    function keyThreaded(failures) {
        const spent = Thread.spent({ ran: 1000.25, waited: 40 }, { ran: 1003.5, waited: 48 });
        check(failures, "a key's part is its clocks across its searching",
            JSON.stringify(spent), JSON.stringify({ ran: 3.25, waited: 8 }));
        check(failures, "it's said of the key's searching",
            Thread.said(121, spent, "its searching"),
            "; its thread ran 3 ms of its searching, waited 8 for a CPU and slept 110");
        check(failures, "a key read without clocks says nothing of them",
            Thread.said(121, null, "its searching"), "");
        check(failures, "nor does one whose run clock went back",
            Thread.spent({ ran: 9, waited: 4 }, { ran: 5, waited: 4 }), null);
        check(failures, "nor one whose wait went back",
            Thread.spent({ ran: 5, waited: 9 }, { ran: 9, waited: 4 }), null);
        check(failures, "a key without a reading at its start has none",
            Thread.spent(null, { ran: 5, waited: 4 }), null);
        check(failures, "a wait that failed to read at the start isn't taken as none waited",
            Thread.spent({ ran: 5, waited: 0 }, { ran: 9, waited: 5000 }), null);
        check(failures, "nor one that failed at the end",
            Thread.spent({ ran: 5, waited: 40 }, { ran: 9, waited: 0 }), null);
        keyPaged(failures);
    }

    // The major page faults a key's thread took while it searched: Joel's
    // "s" slept 448 ms of 566 searching, in work that never waits on its
    // event loop, with memory short (2026-11-21).
    function keyPaged(failures) {
        const paged = Thread.spent({ ran: 5, waited: 40, faulted: 120 },
            { ran: 120, waited: 43, faulted: 1323 });
        check(failures, "a key's part counts its thread's major page faults",
            paged.faulted, 1203);
        check(failures, "they're said after its sleep",
            Thread.said(566, paged, "its searching"),
            "; its thread ran 115 ms of its searching, waited 3 for a CPU and slept 448"
                + ", with 1203 major page faults");
        check(failures, "one is said as one",
            Thread.said(20, { ran: 15, waited: 1, faulted: 1 }, "the stall"),
            "; its thread ran 15 ms of the stall, waited 1 for a CPU and slept 4"
                + ", with 1 major page fault");
        check(failures, "a count of none is said as none",
            Thread.said(20, { ran: 15, waited: 1, faulted: 0 }, "the stall"),
            "; its thread ran 15 ms of the stall, waited 1 for a CPU and slept 4"
                + ", with no major page faults");
        check(failures, "a count that wasn't read says nothing of them",
            Thread.said(20, { ran: 15, waited: 1 }, "the stall"),
            "; its thread ran 15 ms of the stall, waited 1 for a CPU and slept 4");
        check(failures, "a count that went back isn't taken as faults",
            Thread.spent({ ran: 5, waited: 4, faulted: 9 }, { ran: 9, waited: 5, faulted: 3 })
                .faulted, undefined);
        check(failures, "nor one that couldn't be read",
            Thread.spent({ ran: 5, waited: 4, faulted: -1 }, { ran: 9, waited: 5, faulted: 3 })
                .faulted, undefined);
    }

    // What held an opening's longest stall, by the work it ran into: Joel's
    // kept openings drew in a median 48 ms and stalled a median 73 ms after,
    // and the journal named only some of it (2026-11-13).
    function stalled(failures) {
        const spans = [{ name: "filling", from: 10, to: 70 },
            { name: "syncing", from: 70, to: 120 }, { name: "waking", from: 120, to: 121 },
            { name: "filling", from: 300, to: 310 }];
        check(failures, "a stall is said by what it ran into, most first",
            Pacing.stallSpent(spans, 20, 170), "filling 50, syncing 50, waking 1, 49 unnamed");
        check(failures, "one that ran into nothing named is all unnamed",
            Pacing.stallSpent(spans, 150, 250), "100 unnamed");
        const nested = [{ name: "filling", from: 10, to: 70 },
            { name: "the drawer", from: 30, to: 40 }];
        check(failures, "work inside other work is its own, not both",
            Pacing.stallSpent(nested, 0, 100), "filling 50, the drawer 10, 40 unnamed");
        check(failures, "one all named says nothing unnamed",
            Pacing.stallSpent(nested, 10, 70), "filling 50, the drawer 10");
        // Three sources' parts of a turn, each under half a millisecond,
        // beside a fill: 1.2 ms no name would say, and one alone too little
        // to say at all.
        const small = [{ name: "a opening", from: 0, to: 0.4 },
            { name: "b opening", from: 1, to: 1.4 }, { name: "c opening", from: 2, to: 2.4 },
            { name: "filling", from: 3, to: 5 }];
        check(failures, "names that each round to nothing are said together, not lost",
            Pacing.stallSpent(small, 0, 5), "filling 2, smaller parts 1, 2 unnamed");
        check(failures, "and nothing is said of them where together they round to nothing",
            Pacing.stallSpent(small.slice(2), 0, 5), "filling 2, 3 unnamed");
        // The launcher's own turn around three sources' parts of it: what's
        // left it is four pieces of 0.3 ms, each rounding to nothing and
        // together to 1, so a name is summed before it's judged small.
        const pieces = [{ name: "opening", from: 0, to: 10 },
            { name: "a opening", from: 0.3, to: 2.7 }, { name: "b opening", from: 3, to: 5.4 },
            { name: "c opening", from: 5.7, to: 9.7 }];
        check(failures, "a name's pieces are summed before it's judged small",
            Pacing.stallSpent(pieces, 0, 10), "c opening 4, a opening 2, b opening 2, opening 1");
        // Some of the open handler's laps beside the slices after its frame,
        // which say "waking" and "joining" for their own work (2026-11-21),
        // in the order the launcher pushes them: the handler's join, felt
        // inside its lap, then the lap, and "opening", begun before the
        // handler, once `open` has turned. A span inside a lap of its name
        // adds into the lap; that the launcher gives its join that name
        // (freshenAs) is no case's.
        const laps = [{ name: Pacing.lapName("beginning"), from: 1, to: 5 },
            { name: Pacing.lapName("waking"), from: 5, to: 25 },
            { name: Pacing.lapName("joining"), from: 26, to: 30 },
            { name: Pacing.lapName("joining"), from: 25, to: 31 },
            { name: "opening", from: 0, to: 40 },
            { name: "waking", from: 60, to: 80 },
            { name: "joining", from: 80, to: 90 }];
        check(failures, "an opening's laps are said apart from the slices after it",
            Pacing.stallSpent(laps, 0, 100), "opening's waking 20, waking 20, opening 10, "
                + "joining 10, opening's joining 6, opening's beginning 4, 30 unnamed");
    }

    // Each frame's own work, as spans: the rows it laid out and its sync,
    // since what Joel's openings called drawing, 23 ms of a stall, held both
    // and whatever the thread ran after the sync (2026-11-14).
    function framed(failures) {
        const said = noted => JSON.stringify(noted.spans);
        let noted = Pacing.feltFramed(Pacing.feltUnframed(), "row", 10, 12);
        noted = Pacing.feltFramed(noted.frame, "row", 14, 18);
        check(failures, "rows laid out are said only once their frame animates",
            said(noted), "[]");
        noted = Pacing.feltFramed(noted.frame, "animating", 20);
        check(failures, "a frame's rows are laid out from the first begun to the last made",
            said(noted), JSON.stringify([{ name: "laying out", from: 10, to: 18 }]));
        noted = Pacing.feltFramed(noted.frame, "synced", 45);
        check(failures, "its sync runs from its animating until the thread runs again",
            said(noted), JSON.stringify([{ name: "syncing", from: 20, to: 45 }]));
        check(failures, "and is said once",
            said(Pacing.feltFramed(noted.frame, "synced", 60)), "[]");
        const bare = Pacing.feltFramed(Pacing.feltUnframed(), "animating", 70);
        check(failures, "a frame that made no rows laid none out", said(bare), "[]");
        const next = Pacing.feltFramed(Pacing.feltFramed(bare.frame, "row", 72, 75).frame,
            "animating", 90);
        check(failures, "a row made after a frame animates is the next frame's",
            said(next), JSON.stringify([{ name: "laying out", from: 72, to: 75 }]));
    }

    // Agents says how its sessions stand at home, and People is named
    // there by who it lists (Joel, 2026-11-08: "weird lag can happen").
    function wanting(failures) {
        const agents = { saysAtHome: true };
        const people = { saysAtHome: false };
        const at = fields => Object.assign({ cataloguing: false, open: true, held: [],
            becoming: [], typing: false, entering: null, viewing: false }, fields);
        const wanted = (fields, source) => Wanted.wanted(at(fields), source);
        check(failures, "closed, no source's rows are wanted", wanted({ open: false }, people),
            false);
        check(failures, "walked from outside, every source's are",
            wanted({ open: false, cataloguing: true }, agents), true);
        check(failures, "at home, a place home names is", wanted({}, people), true);
        check(failures, "and one saying what it holds itself isn't", wanted({}, agents), false);
        check(failures, "what's typed at home searches every place",
            wanted({ typing: true }, agents), true);
        const inAgents = [{ row: { from: agents } }];
        check(failures, "held, its own are", wanted({ held: inAgents }, agents), true);
        check(failures, "and another place's aren't", wanted({ held: inAgents }, people), false);
        check(failures, "nor with something typed there",
            wanted({ held: inAgents, typing: true }, people), false);
        check(failures, "held deeper, in one of its rows, its own still are",
            wanted({ held: inAgents.concat([{ row: { from: null } }]) }, agents), true);
        check(failures, "an act of its own waiting to be agreed keeps them wanted elsewhere",
            wanted({ held: [{ row: { from: people } }], becoming: [{ from: agents }] }, agents),
            true);
        const asleep = { saysAtHome: false, asleep: true };
        check(failures, "as a kept opening fills in, one not yet woken isn't",
            wanted({}, asleep), false);
        check(failures, "what's typed searches every place, woken or not",
            wanted({ typing: true }, asleep), true);
        check(failures, "and one held is wanted though not woken",
            wanted({ held: [{ row: { from: asleep } }] }, asleep), true);
        const now = { saysAtHome: false };
        const read = fields => Wanted.readAt(at(fields), [agents, now, null]);
        check(failures, "rows home shows are read at home", read({}), true);
        check(failures, "and walked from outside", read({ open: false, cataloguing: true }), true);
        check(failures, "but not shut", read({ open: false }), false);
        check(failures, "nor opened straight into another place",
            read({ held: [{ row: { from: people } }] }), false);
        check(failures, "though in a place that reads them they are",
            read({ held: [{ row: { from: now } }] }), true);
        // A source a step holds anew, laying its rows out afresh while
        // unwanted, says as it's held only what the step read of it a moment
        // before, so it isn't made again: Joel's steps into Agents waited 16
        // to 25 ms for it (his journal, 2026-11-19 and 20).
        const afresh = { readsAfreshUnwanted: true };
        const alsoAfresh = { readsAfreshUnwanted: true };
        const keeps = { readsAfreshUnwanted: false };
        check(failures, "a step holds anew a source that laid its rows out afresh",
            Wanted.heldAnew(afresh, []), afresh);
        check(failures, "but not one that kept them unwanted, which says those made at last",
            Wanted.heldAnew(keeps, []), null);
        check(failures, "nor one a step already holds",
            Wanted.heldAnew(afresh, [{ row: { from: afresh } }]), null);
        check(failures, "nor a row from no source", Wanted.heldAnew(undefined, []), null);
        check(failures, "the source a step holds anew said only what the step read",
            Wanted.readByStep(afresh, afresh, undefined), true);
        check(failures, "another source's change as it's held is its own",
            Wanted.readByStep(alsoAfresh, afresh, undefined), false);
        check(failures, "as is the held source's refresh the launcher asks for",
            Wanted.readByStep(afresh, afresh, "a row agreed"), false);
        check(failures, "and any change with no step holding a source anew",
            Wanted.readByStep(afresh, null, undefined), false);
        check(failures, "nor opening into another place before its step is held",
            read({ entering: people }), false);
        check(failures, "though opening into one that reads them they are",
            read({ entering: now }), true);
        // As a kept opening fills in, the reader waits its turn to wake, and
        // reads them then, not in the turn the launcher opened in, nor in
        // the turn another reader wakes in.
        const dozing = { saysAtHome: true, asleep: true };
        const woken = { saysAtHome: true, asleep: false };
        const nowDozing = { saysAtHome: false, asleep: true };
        const readDozing = (fields, readers) => Wanted.readAt(at(fields), readers);
        check(failures, "at home, a reader not yet woken reads none",
            readDozing({}, [dozing, nowDozing]), false);
        check(failures, "not even once another reader home names has woken",
            readDozing({}, [dozing, now]), false);
        check(failures, "but once woken itself it does",
            readDozing({}, [woken, nowDozing]), true);
        check(failures, "as it does when something's typed",
            readDozing({ typing: true }, [dozing, nowDozing]), true);
        check(failures, "and held in it, it reads them though not woken",
            readDozing({ held: [{ row: { from: dozing } }] }, [dozing, nowDozing]), true);
        check(failures, "in another place that reads them, it waits to wake as at home",
            readDozing({ held: [{ row: { from: now } }] }, [dozing, now]), false);
        check(failures, "and reads them there once woken",
            readDozing({ held: [{ row: { from: now } }] }, [woken, now]), true);
        check(failures, "or once something's typed there",
            readDozing({ held: [{ row: { from: now } }], typing: true }, [dozing, now]), true);
        // A kept opening into Now passes through these before Now is held.
        check(failures, "opening into a place that reads them, it waits to wake too",
            readDozing({ entering: now }, [dozing, now]), false);
        check(failures, "and reads them once woken",
            readDozing({ entering: now }, [woken, now]), true);
        // Which sources wait their turn: any home reads, and of those that
        // say what they hold at home, only one reading rows of its own.
        check(failures, "a source home reads waits its turn to wake",
            Wanted.wakesInTurn({ saysAtHome: false }), true);
        check(failures, "one that says what it holds at home doesn't",
            Wanted.wakesInTurn({ saysAtHome: true, readsHome: false }), false);
        check(failures, "unless it reads rows home shows of its own",
            Wanted.wakesInTurn({ saysAtHome: true, readsHome: true }), true);
        const warming = { saysAtHome: false, warming: true };
        check(failures, "shut, one warming for home is", wanted({ open: false }, warming), true);
        check(failures, "and no other", wanted({ open: false }, people), false);
        check(failures, "nor one home doesn't name",
            wanted({ open: false }, { saysAtHome: true, warming: true }), false);
        check(failures, "opening into a place before its step is held, home's aren't",
            wanted({ entering: agents }, people), false);
        check(failures, "and the place's own are", wanted({ entering: agents }, agents), true);
        check(failures, "nor while it's shut",
            wanted({ open: false, entering: agents }, agents), false);
        // Over a viewer, its command line hides every row, so none is made
        // for it: Joel's two at 23:43 made 84 and 38 home rows, and took
        // 110 and 75 ms to their frames (2026-11-14).
        check(failures, "over a viewer, no place home names is",
            wanted({ viewing: true }, people), false);
        check(failures, "nor one warming for home", wanted({ viewing: true }, warming), false);
        check(failures, "walked from outside over one, every source's still are",
            wanted({ viewing: true, cataloguing: true }, people), true);
        check(failures, "and rows home shows aren't read over one",
            read({ viewing: true }), false);
    }

    // What each turn of a kept opening's waking does (WakeTurns.js): a
    // refresh due while its sources wake has a turn of its own, never two
    // running while sources wait, and the waking ends a wait after its
    // last slice. One turn of Joel's ran a slice and a refresh together,
    // 22 ms, and its stall held his keys 35 ms (2026-12-11).
    function wakeTurns(failures) {
        const said = turn => ["finds", "refreshes", "wakes", "ends"]
            .filter(one => turn[one]).join(" ");
        const does = fields => said(WakeTurns.does(Object.assign({ finding: false,
            held: false, queued: 3, typed: false, refreshedLast: false }, fields)));
        check(failures, "home still to be found, the turn finds it and does no more",
            does({ finding: true, held: true }), "finds");
        check(failures, "with nothing held, a turn wakes sources", does({}), "wakes");
        check(failures, "a held refresh has a turn of its own, waking none",
            does({ held: true }), "refreshes");
        check(failures, "the turn after wakes sources whatever is held",
            does({ held: true, refreshedLast: true }), "wakes");
        check(failures, "typed into, a held refresh shares its turn with the rest",
            does({ held: true, typed: true }), "refreshes wakes");
        check(failures, "every source woken, the waking ends in a turn that wakes none",
            does({ queued: 0 }), "ends");
        check(failures, "and a refresh held then is made in it, whatever the turn before did",
            does({ queued: 0, held: true, refreshedLast: true }), "refreshes ends");
        const waits = fields => WakeTurns.refreshWaits(Object.assign({ waking: true,
            pending: true, typed: false, atOnce: false, sliced: false }, fields));
        check(failures, "a refresh due while sources wake waits for a turn", waits({}), true);
        check(failures, "one due with no waking doesn't", waits({ waking: false }), false);
        check(failures, "nor one with no turn coming", waits({ pending: false }), false);
        check(failures, "nor one once he has typed", waits({ typed: true }), false);
        check(failures, "nor a key's or an act's own", waits({ atOnce: true }), false);
        check(failures, "nor the one a turn is making", waits({ sliced: true }), false);
        // The mode a fill takes the keys in: the one its card landed in and
        // stands in, where that's normal, and else the line's own.
        const inNormal = { wanted: row => row.key === "b", normal: true };
        const taken = (lands, mode) => WakeTurns.takenIn(true, lands, mode);
        check(failures, "a fill landing in normal over a card standing there stays there",
            taken(inNormal, "normal"), "normal");
        check(failures, "one whose card left normal takes the line's own",
            taken(inNormal, "find"), "");
        check(failures, "as does one in insert", taken(inNormal, "insert"), "");
        check(failures, "a fill landing on a row in the find takes the line's own",
            taken({ wanted: inNormal.wanted, normal: false }, "normal"), "");
        check(failures, "as does one that never said how it lands",
            taken({ wanted: inNormal.wanted }, "normal"), "");
        check(failures, "and a fill with no landing", taken(null, "normal"), "");
        check(failures, "an opening that is no fill takes the line's own",
            WakeTurns.takenIn(false, inNormal, "normal"), "");
        // How long the turn running now has held the thread, of what
        // KeyTimes says of the turns held from now on: the last it names,
        // the running one, and nothing where it names none.
        const held = [[], [[100, 111]], [[40, 60], [100, 102.5]], [[100, 99]]]
            .map(turns => WakeTurns.turnHeld(turns)).join(" ");
        check(failures, "the turn running now has held the thread as long as the last turn"
            + " said ran, and not at all where none is said", held, "0 11 2.5 0");
        // A fill its frame brings waits a turn where the turn it's asked in
        // has held the thread, asked again each turn and never past three,
        // so a daemon that speaks every turn holds no fill off for good.
        const fillWaited = [[11, 0], [2, 1], [3, 2], [11, 3], [0, 0], [0, 2]]
            .map(one => WakeTurns.fillWaits(one[0], one[1])).join(" ");
        check(failures, "a fill its frame brings waits a turn where the turn it's asked in has"
            + " held the thread, and never a fourth", fillWaited,
            "true true true false false false");
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = ["fillPresented = false; fillUnpresented.stop(); fillDue(by); }",
            "} else { fillDue(\"frame\"); }",
            "function fillDue(by) { if (!opening || open) return; const held ="
            + " WakeTurns.turnHeld(KeyTimes.heldTurns(KeyTimes.now(), Infinity));"
            + " if (WakeTurns.fillWaits(held, fillTurnsWaited)) {",
            "fillTurnsWaited += 1; fillTurning = by; fillTurn.restart(); return; }",
            "fillTurnsWaited = 0; filled(by); }",
            "WallTimer { id: fillTurn interval: 0 onTriggered: root.fillTurned() }",
            "const by = fillTurning; fillTurning = \"\"; if (by !== \"\") fillDue(by); }",
            "fillPresented = false; fillUnpresented.stop(); fillTurning = \"\";"
            + " fillTurnsWaited = 0; fillTurn.stop();"];
        check(failures, "the launcher asks that rule of each fill a frame brings and again of"
            + " one that waited, only while a fill is still due, gives one that waits a turn"
            + " of the loop's own clock, and lets none over to the next opening",
            wired.filter(line => !view.includes(line)).join(" | "), "");
        walkParts(failures, view);
    }

    // A walk's step says each part of its work by a name of its own, each
    // cut where the step's own line cuts it and a passed step's apart from
    // the last's, and a step that is no walk's reads no clock. Asking where
    // a place leads, and the search that lists where a walk stopped, are
    // said beside them.
    function walkParts(failures, view) {
        const walked = ["if (steppedAsLed(row)) return went();"
            + " const walkFrom = walk?.begun ? KeyTimes.now() : -1;"
            + " const whose = passing ? \"a passed step's\" : \"the last step's\";"
            + " const things = asThing(row, held.length === 0 || collecting);",
            "const into = inside(row, things, spent);"
            + " const walkRows = walkSpan(`${whose} rows`, walkFrom);",
            "const made = Date.now(); const walkMade = walkSpan(`${whose} places`, walkRows);"
            + " newlyHeld = Wanted.heldAnew(row.from ?? null, held);",
            "const pushed = Date.now(); const walkHeld = walkSpan(`${whose} holding`, walkMade);"
            + " if (row.from) row.from.opened();",
            "row.stepped(); const opened = Date.now();"
            + " const walkOpened = walkSpan(`${whose} place opening`, walkHeld);"
            + " searchParts = null; if (!passing) { listedAsStep(() => listStepped(row));"
            + " walkSpan(\"a walk's search\", walkOpened); } searchParts = trials.stepped(",
            "function walkSpan(name, from) { if (from < 0) return -1; feltSpan(name, from);"
            + " return KeyTimes.now(); }",
            "if (!enter(row, { passing: depth < rows.length - 1, stood: stood, begun })) {",
            "const stopped = KeyTimes.now(); searchParts = null;"
            + " listedAsStep(() => listHeld()); feltSpan(\"a walk's search\", stopped);",
            "const leadAt = KeyTimes.now(); const { leading, rows } = leadingTo(name)"
            + " ?? { leading: null, rows: [] }; feltSpan(\"where the place leads\", leadAt);"];
        check(failures, "a walk's step is felt as its rows, its places, its holding, its"
            + " place opening and its search, a passed step's apart from the last's, and a"
            + " step that is no walk's says none",
            walked.filter(line => !view.includes(line)).join(" | "), "");
    }

    // A kept opening's sources wake in the order home's rows read them,
    // a place's own first and then those it holds, then the rest.
    function waking(failures) {
        const power = { name: "power" };
        const disk = { name: "disk" };
        const on = { name: "on" };
        const people = { name: "people" };
        const quests = { name: "quests" };
        const clock = { name: "clock", saysAtHome: true };
        const agents = { name: "agents", saysAtHome: true, readsHome: true };
        const sources = { power, disk, on, people, quests, clock, agents };
        const places = {
            machine: { stands: "power", holds: ["disk", "battery"] },
            battery: { stands: "power", holds: [] }
        };
        const order = Wanted.wakingOrder(["on", "machine", "people", "gone"],
            id => places[id] ?? null, id => sources[id] ?? null,
            [quests, people, on, power, disk]);
        check(failures, "home's own come first, each once, then the rest",
            order.map(one => one.name).join(" "), "on power disk people quests");
        const inTurn = Wanted.wakingOrder(["clock", "agents"], () => null,
            id => sources[id] ?? null, [clock, agents]);
        check(failures, "one saying what it holds waits its turn only reading home's rows",
            inTurn.map(one => one.name).join(" "), "agents");

        // Home found again after the fill is a slice of its own, so its
        // time is a slice's, never the sources' first wait.
        const slices = [{ from: 20, took: 8.4 }, { from: 30, took: 3 }];
        const alone = Wanted.wakeTimes(null, slices);
        check(failures, "with no finding, the first waits from the fill", alone.waited, 20);
        check(failures, "and the longest slice is a source's", alone.longest, 8);
        const bySlice = Wanted.wakeTimes({ from: 2, took: 12.6 }, slices);
        check(failures, "found in a slice, the first waits from its end", bySlice.waited, 5);
        check(failures, "and the finding is the longest slice", bySlice.longest, 13);
        const byKey = Wanted.wakeTimes({ from: 0, took: 4 }, [{ from: 37, took: 8 }]);
        check(failures, "found by a key, the fallback's wait is after it", byKey.waited, 33);
        check(failures, "a finding shorter than a slice isn't the longest", byKey.longest, 8);
        // The find woke alone only where no slice ran behind its frame or
        // fallback, and a missing name never vouches for it.
        const after = [{ after: 13 }, { after: "the fallback for 4" }];
        check(failures, "behind frames and a fallback of their own, the find woke alone",
            Wanted.foundAlone(12, after), true);
        check(failures, "a slice behind the find's frame woke with it",
            Wanted.foundAlone(13, after), false);
        check(failures, "a slice behind the find's fallback woke with it",
            Wanted.foundAlone("the fallback for 4", after), false);
        check(failures, "a find with no frame named isn't vouched for",
            Wanted.foundAlone(null, after), false);
        check(failures, "nor one beside a slice with none",
            Wanted.foundAlone(12, after.concat([{}])), false);

        // Only a fill run by filled() with home kept finds after its
        // frame: home's, and a plain place's; a place that leads deeper
        // or lands on a row, or any other opening, in the open.
        const home = { byFill: true, intoPlace: false, kept: 8, shared: false };
        const place = Object.assign({}, home, { intoPlace: true, plain: true });
        check(failures, "home's fill finds home after its frame",
            Wanted.findsLater(home), true);
        check(failures, "a plain place's fill finds it after its frame",
            Wanted.findsLater(place), true);
        check(failures, "a place that isn't plain is found in the open",
            Wanted.findsLater(Object.assign({}, place, { plain: false })), false);
        check(failures, "as is one that never said whether it's plain",
            Wanted.findsLater(Object.assign({}, home, { intoPlace: true })), false);
        check(failures, "a plain place with no home kept is found there",
            Wanted.findsLater(Object.assign({}, place, { kept: 0 })), false);
        check(failures, "as is a plain place under a share",
            Wanted.findsLater(Object.assign({}, place, { shared: true })), false);
        check(failures, "an open filled() didn't run finds it there",
            Wanted.findsLater(Object.assign({}, home, { byFill: false })), false);
        check(failures, "an opening with no home kept finds it there",
            Wanted.findsLater(Object.assign({}, home, { kept: 0 })), false);
        // Kept from before a share, home could name what the share hides (an
        // ask, a copy), so while one is on it's found before the frame.
        check(failures, "home's fill under a share finds home there",
            Wanted.findsLater(Object.assign({}, home, { shared: true })), false);
        check(failures, "as does one that never said whether it's shared",
            Wanted.findsLater(Object.assign({}, home, { shared: undefined })), false);
        // A chord draws home's kept card before it's filled in while
        // nothing may see the screen, or from a card found under the share
        // that does; one kept before the share began opens whole.
        check(failures, "a chord with nothing sharing opens from the kept card",
            Wanted.opensKept(false), true);
        check(failures, "one under a share opens whole", Wanted.opensKept(true), false);
        check(failures, "as does one that never said", Wanted.opensKept(undefined), false);
        const hidden = { key: "copy", name: "a copy, hidden" };
        const inSpell = change => Object.assign({ spell: 3, now: 3, rows: [hidden] }, change);
        check(failures, "a chord under a share opens from a card found in that share's spell",
            Wanted.opensKept(true, inSpell({})), true);
        check(failures, "as does one that never said whether it's shared",
            Wanted.opensKept(undefined, inSpell({})), true);
        check(failures, "a card found with nothing sharing opens whole under a share",
            Wanted.opensKept(true, inSpell({ spell: -1 })), false);
        check(failures, "as does one that reads no spell now either",
            Wanted.opensKept(true, inSpell({ spell: -1, now: -1 })), false);
        check(failures, "a card found under the share before this one opens whole",
            Wanted.opensKept(true, inSpell({ spell: 1 })), false);
        check(failures, "a card holding a row made showing opens whole in its own spell",
            Wanted.opensKept(true, inSpell({ rows: [hidden, { key: "ask", shownBy: {} }] })),
            false);
        check(failures, "a card that says no rows opens whole",
            Wanted.opensKept(true, inSpell({ rows: undefined })), false);
        check(failures, "as does one that says no spell",
            Wanted.opensKept(true, { now: 3, rows: [hidden] }), false);
        check(failures, "with nothing sharing the card's spell is never asked",
            Wanted.opensKept(false, inSpell({ spell: -1 })), true);
        check(failures, "a card holding what is no row opens whole",
            [null, undefined, "copy", 7].map(entry =>
                Wanted.opensKept(true, inSpell({ rows: [hidden, entry] }))).join(" "),
            "false false false false");
        // Each chord that opens whole under a share says which of these
        // refused its card, so a guard tripping reads apart from a call's
        // first chord; the spell is asked first, then the rows.
        check(failures, "a card a share may see says no reason", Wanted.keptUnseen(inSpell({})),
            "");
        check(failures, "each card it may not see says why",
            [inSpell({ spell: -1 }), { now: 3, rows: [hidden] }, undefined, inSpell({ spell: 1 }),
                inSpell({ spell: 1, rows: [{ key: "ask", shownBy: {} }] }),
                inSpell({ rows: undefined }), inSpell({ rows: [hidden, null] }),
                inSpell({ rows: [null, { key: "ask", shownBy: {} }] }),
                inSpell({ rows: [hidden, { key: "ask", shownBy: {} }] })]
                .map(card => Wanted.keptUnseen(card)).join("; "),
            ["kept with nothing sharing, or while shut",
                "kept with nothing sharing, or while shut",
                "kept with nothing sharing, or while shut",
                "kept before the screen last turned", "kept before the screen last turned",
                "saying no rows", "holding what is no row", "holding what is no row",
                "holding a row made showing"].join("; "));
        // Home's rows say the spell they were found in only while they
        // are the rows an opening found, or the ones the card listed
        // since with it up: any others kept in their place, as the shell
        // warms after an early chord, say none.
        const found = [hidden];
        const listed = [hidden];
        const was = { rows: found, spell: 3 };
        check(failures, "home kept again from the rows an opening found keeps their spell",
            Wanted.spellKept(found, was, { rows: listed, spell: 5 }), 3);
        check(failures, "home kept from rows the card listed since says the spell of those",
            [Wanted.spellKept(listed, was, { rows: listed, spell: 5 }),
                Wanted.spellKept(listed, was, { rows: listed, spell: -1 })].join(" "), "5 -1");
        check(failures, "home kept from any other rows says no spell, alike though they read",
            [Wanted.spellKept([hidden], was, { rows: listed, spell: 5 }),
                Wanted.spellKept([], was, { rows: null, spell: 5 }),
                Wanted.spellKept(found, undefined, undefined),
                Wanted.spellKept(found, { rows: found, spell: -1 }, { rows: found, spell: 5 })]
                .join(" "), "-1 -1 -1 -1");
        // Every row a kept place draws is read: its own, each step's, whose
        // name the crumb draws, and those held under a step.
        const stepped = [{ row: { key: "place" }, rows: [] },
            { row: { key: "lead" }, rows: [{ key: "under" }] }, { key: "bare" }];
        check(failures, "a kept place's rows are its own, each step's and those under it",
            Wanted.keptRows(stepped, [{ key: "listed" }]).map(row => row?.key ?? "none")
                .join(" "), "listed place lead under none");
        check(failures, "one that holds nothing reads as no rows",
            Wanted.keptRows(undefined, undefined).length, 0);
        // A chord into a kept place draws its kept rows while nothing may see
        // the screen, or where they were kept under the share that does:
        // kept before it, a shut launcher never makes them again, so
        // Super+V's would show a copy, Super+O's a waiting ask. A place
        // listed as it stands as it opens draws either way.
        // A chord into a place that can't draw it as kept says why.
        const keepable = { kept: true, homeHeld: true, parting: "", under: "kitty",
            underNow: "kitty" };
        const refusing = change => Wanted.keptRefused(Object.assign({}, keepable, change));
        check(failures, "a place kept over the same window opens as kept", refusing({}), "");
        check(failures, "a place never kept says so", refusing({ kept: false }),
            "none was kept");
        check(failures, "home unheld says so", refusing({ homeHeld: false }),
            "home wasn't held");
        check(failures, "a card still parting says how", refusing({ parting: "copied" }),
            "the card was still copied");
        check(failures, "another window under it says so", refusing({ underNow: "firefox" }),
            "the window under it wasn't the one it was kept over");
        // A place whose rows follow the window under it is kept over each
        // such window, so going back over one finds its own.
        const overs = [["kitty", 1], ["firefox", 2], ["desktop", 3], ["kitty", 4], ["mpv", 5]]
            .reduce((over, [window, entry]) => Wanted.keptOverWith(over, window, entry, 3),
                undefined);
        check(failures, "a place is kept over each window, the newest last, and only so many",
            JSON.stringify(overs), JSON.stringify({ desktop: 3, kitty: 4, mpv: 5 }));
        check(failures, "the one kept over the window under it now is found, however old",
            Wanted.keptOver(5, overs, "desktop"), 3);
        check(failures, "with none kept over it, the last kept is given, to be refused",
            [Wanted.keptOver(5, overs, "firefox"), Wanted.keptOver(5, undefined, ""),
                Wanted.keptOver(5, overs, "constructor")].join(" "), "5 5 5");
        // Kept ahead as the shell warms: once for each kind of window, the
        // one in front, given last, the newest, and only so many.
        const ahead = (["desktop", "kitty", "firefox", "kitty", "mpv", "kitty"]
            .map((under, at) => ({ under: under, at: at })));
        check(failures, "a place is kept ahead once over each window, the one in front last",
            JSON.stringify(Wanted.oversWarmed(ahead, 4).map(one => [one.under, one.at])),
            JSON.stringify([["desktop", 0], ["firefox", 2], ["mpv", 4], ["kitty", 5]]));
        check(failures, "only so many are kept ahead, the first given going first",
            Wanted.oversWarmed(ahead, 2).map(one => one.under).join(" "), "mpv kitty");
        // Of the windows open as the shell warms: the front's last, the bare
        // desktop's before it, so the cap leaves out another's first.
        const open = ["kitty", "firefox", "kitty", "mpv", "chrome"].map(app => ({ app: app }));
        const follows = window => window === null ? "desktop" : window.app;
        const aheadOf = (front, most) => Wanted.oversAhead(open, front, follows, most)
            .map(one => `${one.under}${one.window === null ? "" : `:${open.indexOf(one.window)}`}`)
            .join(" ");
        check(failures, "of the windows open, the front's kind is kept last and the bare"
            + " desktop's before it, the cap leaving out another's",
            [aheadOf(open[0], 4), aheadOf(null, 2), aheadOf(open[1], 9)].join(" | "),
            "mpv:3 chrome:4 desktop kitty:0 | chrome:4 desktop"
                + " | kitty:2 mpv:3 chrome:4 desktop firefox:1");
        const chord = { listed: false, asNow: false, named: false, led: false };
        const under = shared => Object.assign({}, chord, { shared: shared });
        check(failures, "Super+V with nothing sharing draws the copies kept",
            Wanted.keptPlaceListed(under(false)), "kept");
        check(failures, "Super+V, or For You asked for from outside, under a share opens whole",
            Wanted.keptPlaceListed(under(true)), "");
        check(failures, "as does a chord missing whether it's shared",
            Wanted.keptPlaceListed(Object.assign({}, chord)), "");
        const keptIn = (steps, listed) => Object.assign(under(true), { card: { spell: 2, now: 2,
            rows: Wanted.keptRows(steps, listed) } });
        check(failures, "Super+V under a share draws the copies kept hidden in its spell",
            Wanted.keptPlaceListed(keptIn([{ row: { key: "clipboard" }, rows: [] }],
                [{ key: "copy" }])), "kept");
        check(failures, "but opens whole where a step it holds was made showing",
            Wanted.keptPlaceListed(keptIn([{ row: { key: "ask", shownBy: {} }, rows: [] }],
                [{ key: "copy" }])), "");
        check(failures, "or a row under a step was",
            Wanted.keptPlaceListed(keptIn([{ row: { key: "now" },
                rows: [{ key: "ask", shownBy: {} }] }], [])), "");
        check(failures, "or one it lists was",
            Wanted.keptPlaceListed(keptIn([], [{ key: "copy", shownBy: {} }])), "");
        check(failures, "Windows under a share lists its source as it stands",
            Wanted.keptPlaceListed(Object.assign(under(true), { listed: true })), "source");
        check(failures, "a mark into On under a share lists it as it stands",
            Wanted.keptPlaceListed(Object.assign(under(true), { asNow: true, named: true })),
            "asItStands");
        check(failures, "Super+N under a share lists what it's led to",
            Wanted.keptPlaceListed(Object.assign(under(true), { led: true })), "led");
        check(failures, "as does a place asked for by name",
            Wanted.keptPlaceListed(Object.assign(under(true), { named: true })), "led");
        check(failures, "a source that lists its place lists it, even asked to list now",
            Wanted.keptPlaceListed(Object.assign(under(true),
                { listed: true, asNow: true, named: true })),
            "source");
        // With nothing sharing, each listed afresh still lists so, so the share
        // decides only a place that isn't.
        check(failures, "Windows with nothing sharing lists its source as it stands",
            Wanted.keptPlaceListed(Object.assign(under(false), { listed: true })), "source");
        check(failures, "a mark into On with nothing sharing lists it as it stands",
            Wanted.keptPlaceListed(Object.assign(under(false), { asNow: true, named: true })),
            "asItStands");
        check(failures, "Super+N with nothing sharing lists what it's led to",
            Wanted.keptPlaceListed(Object.assign(under(false), { led: true })), "led");
        check(failures, "as does a place asked for by name with nothing sharing",
            Wanted.keptPlaceListed(Object.assign(under(false), { named: true })), "led");
        // A place a source leads to has its rows laid in the shut card once a
        // start, so its first opening lays none of a kind the card never held;
        // one a chord finds the card busy for is asked for again once it's shut.
        const ledCard = { places: [{ name: "onScreen", kept: true, laid: false },
            { name: "notices", kept: true, laid: false }], warmed: true, shut: true,
            homeHeld: true };
        const laysAhead = change => JSON.stringify(Wanted.laidAhead(
            Object.assign({}, ledCard, change)));
        check(failures, "a shut card holding home lays each led place's rows ahead",
            laysAhead({}), JSON.stringify({ lay: ["onScreen", "notices"], later: false }));
        check(failures, "one laid since the start isn't laid again",
            laysAhead({ places: [{ name: "onScreen", kept: true, laid: true },
                { name: "notices", kept: true, laid: false }] }),
            JSON.stringify({ lay: ["notices"], later: false }));
        check(failures, "one never kept has no steps to lay its rows under",
            laysAhead({ places: [{ name: "onScreen", kept: false, laid: false }] }),
            JSON.stringify({ lay: [], later: false }));
        check(failures, "an open card lays none, and is asked again once it's shut",
            laysAhead({ shut: false }), JSON.stringify({ lay: [], later: true }));
        check(failures, "nor one still starting", laysAhead({ warmed: false }),
            JSON.stringify({ lay: [], later: true }));
        check(failures, "nor one home isn't held on, which laying would leave on the place",
            laysAhead({ homeHeld: false }), JSON.stringify({ lay: [], later: true }));
        check(failures, "nor one still keeping its places, which asks again once they're kept",
            laysAhead({ warmed: false, places: [{ name: "onScreen", kept: false, laid: false },
                { name: "notices", kept: false, laid: false }] }),
            JSON.stringify({ lay: [], later: true }));
        check(failures, "a place listing a notice's row is laid for it",
            Wanted.holdsNotice([{ name: "Knot", notice: 7 }, { name: "History" }]), true);
        check(failures, "one listing only its History isn't, so it's laid once a notice comes",
            Wanted.holdsNotice([{ name: "History" }]), false);
        check(failures, "nor one listing nothing", Wanted.holdsNotice([]), false);
        check(failures, "with every place laid, a busy card owes nothing",
            laysAhead({ shut: false, places: [{ name: "onScreen", kept: true, laid: true }] }),
            JSON.stringify({ lay: [], later: false }));
        // What put a laying off is said in the journal, each cause wanting
        // another fix, and warming first, since nothing is kept until then.
        const putOffBy = change => Wanted.laidAheadWaits(Object.assign({}, ledCard, change));
        check(failures, "a laying free to run waits on nothing", putOffBy({}), "");
        check(failures, "one put off by an open card says so",
            putOffBy({ shut: false, up: true }), "the card is up");
        check(failures, "one put off while the shell draws the card ahead says so, not that it's up",
            putOffBy({ shut: false, drawnAhead: true }), "the card is being drawn ahead");
        check(failures, "nor does one put off by a card on its way down",
            putOffBy({ shut: false }), "the card hasn't fallen clear");
        check(failures, "one put off with home not held says that",
            putOffBy({ homeHeld: false }), "home isn't held");
        check(failures, "and one put off while the shell warms says that before either",
            putOffBy({ warmed: false, shut: false, homeHeld: false }),
            "the shell is still warming");
        // Once each place is laid, what comes or is told owes no try.
        check(failures, "with a place still to lay, a notice come owes a try",
            Wanted.ledAllLaid([{ laid: true }, { laid: false }]), false);
        check(failures, "with each laid it owes none",
            Wanted.ledAllLaid([{ laid: true }, { laid: true }]), true);
        // Whatever puts a laying off has a reason to say, so the journal's
        // line never ends on none.
        const unsaid = [];
        for (const warmed of [true, false]) {
            for (const shut of [true, false]) {
                for (const homeHeld of [true, false]) {
                    const stands = Object.assign({}, ledCard, { warmed, shut, homeHeld });
                    if (Wanted.laidAhead(stands).later && Wanted.laidAheadWaits(stands) === "")
                        unsaid.push(JSON.stringify([warmed, shut, homeHeld]));
                }
            }
        }
        check(failures, "every laying put off says what it waits on", unsaid.join(" "), "");
        // Each chord's place kept with rows is drawn ahead once home is,
        // while the shut card holds home and nothing may see the screen.
        const aheadCard = { unable: "", opened: false, shut: true, homeHeld: true,
            shared: false };
        const undrawn = change => Ahead.undrawn(Object.assign({}, aheadCard, change));
        check(failures, "a shut card holding home, unshared, may have its places drawn ahead",
            undrawn({}), "");
        check(failures, "none is where home's own frames didn't come, which says frames don't",
            undrawn({ unable: "home's own frames didn't come", opened: true }),
            "home's own frames didn't come");
        check(failures, "nor once an opening has drawn the card", undrawn({ opened: true }),
            "an opening had drawn the card");
        check(failures, "nor under a card that isn't shut", undrawn({ shut: false }),
            "the card wasn't shut");
        check(failures, "nor where the card doesn't hold home, which it's put back to after",
            undrawn({ homeHeld: false }), "home wasn't held");
        check(failures, "nor while the screen may be shared, the card being drawn whole",
            undrawn({ shared: true }), "the screen may be shared");
        check(failures, "each place kept with rows is drawn, in the chords' order",
            Ahead.places([{ name: "on", rows: 7 }, { name: "asks", rows: 0 },
                { name: "emoji", rows: 9 }]).join(" "), "on emoji");
        // Each place has a turn, then home, put back and drawn last, and
        // the turn past home's ends it.
        check(failures, "each place due has its turn, home the one after, and then it ends",
            [0, 1, 2, 3].map(at => Ahead.turn(at, 2)).join(" "), "place place home ");
        check(failures, "cut short on a place, it's said at that place",
            Ahead.cutAt(1, ["on", "emoji"]), "emoji");
        check(failures, "and cut short as home is drawn again, at home",
            Ahead.cutAt(2, ["on", "emoji"]), "home");
        check(failures, "with none kept with rows, none is drawn and it says that",
            Ahead.said({ drawn: 0, of: Ahead.places([{ name: "asks", rows: 0 }]).length,
                at: "", why: "" }),
            "places drawn ahead after home, none, as no chord's place was kept with rows");
        check(failures, "every place drawn is said by its count alone",
            Ahead.said({ drawn: 9, of: 9, at: "home", why: "" }),
            "places drawn ahead after home, 9 of 9");
        check(failures, "a drawing cut short says at which place and by what",
            Ahead.said({ drawn: 4, of: 9, at: "emoji", why: "by an opening" }),
            "places drawn ahead after home, 4 of 9, cut short at emoji by an opening");
        check(failures, "and none due says why",
            Ahead.said({ drawn: 0, of: 0, at: "", why: "the screen may be shared" }),
            "places drawn ahead after home, none, as the screen may be shared");
        // A run of notices is laid within two seconds and a half of its
        // first, not when it goes quiet: an ask after that leaves the try
        // already waited for to run. Asks come here every 300 ms from
        // 1000, a try waited for after the first.
        const asks = [];
        let ledAsked = 0;
        for (let at = 1000; at <= 3300; at += 300) {
            const asked = Wanted.ledAsk({ due: true, running: at > 1000, askedAt: ledAsked }, at);
            ledAsked = asked.askedAt;
            asks.push(asked.restarts ? 1 : 0);
        }
        check(failures, "asks soon after the first start the half second afresh, later ones not",
            asks.join(""), "11111110");
        check(failures, "and each is held against the first ask's time", ledAsked, 1000);
        const askedAfter = ms => Wanted.ledAsk({ due: true, running: true, askedAt: 1000 },
            1000 + ms).restarts;
        check(failures, "the last ask to start it afresh comes just inside two seconds",
            [askedAfter(1999), askedAfter(2000)].join(), "true,false");
        check(failures, "an ask with no try waited for is a first one, whenever the last was",
            JSON.stringify(Wanted.ledAsk({ due: true, running: false, askedAt: 1000 }, 9000)),
            JSON.stringify({ askedAt: 9000, restarts: true }));
        check(failures, "an ask with no try owed starts none",
            JSON.stringify(Wanted.ledAsk({ due: false, running: false, askedAt: 1000 }, 1200)),
            JSON.stringify({ askedAt: 1000, restarts: false }));
        // A share begun while an opening shows what it kept, before its fill or
        // before home is found after it, fills it in or finds home at once, so
        // the rows from before the share go as it begins, not up to half a
        // second later as niri presents the kept frame.
        const midway = { unfilled: false, finding: false };
        const begun = (shared, at) => Object.assign({}, midway, at, { shared: shared });
        check(failures, "a share begun before the fill fills it in at once",
            Wanted.sharedMidOpening(begun(true, { unfilled: true })), "fill");
        check(failures, "one begun before home is found after it finds home at once",
            Wanted.sharedMidOpening(begun(true, { finding: true })), "find");
        check(failures, "before the fill, it fills, which finds home too",
            Wanted.sharedMidOpening(begun(true, { unfilled: true, finding: true })), "fill");
        check(failures, "an opening missing whether it's shared still fills",
            Wanted.sharedMidOpening(begun(undefined, { unfilled: true })), "fill");
        check(failures, "a share ending leaves the opening to its frame",
            Wanted.sharedMidOpening(begun(false, { unfilled: true, finding: true })), "");
        check(failures, "one begun with no opening under way does nothing",
            Wanted.sharedMidOpening(begun(true, {})), "");
        // Found after it, home is searched again by a slice, a key, a click
        // or a share, but a chord only joins, and a step or a word finds its
        // own. Only a chord is told apart, so these pin only that none of them
        // is ever told apart with it.
        const stands = { home: true, held: 0, typed: "" };
        for (const by of ["slice", "key", "click", "share"])
            check(failures, `found by a ${by}, home is searched again`,
                Wanted.findsAgain(by, stands), true);
        check(failures, "found by a chord, home is only joined",
            Wanted.findsAgain("chord", stands), false);
        check(failures, "found after a step, home is only joined",
            Wanted.findsAgain("key", Object.assign({}, stands, { held: 1 })), false);
        check(failures, "found after a word, home is only joined",
            Wanted.findsAgain("key", Object.assign({}, stands, { typed: "g" })), false);
        check(failures, "where the open wouldn't find home, it's only joined",
            Wanted.findsAgain("slice", Object.assign({}, stands, { home: false })), false);
        // A place its fill left unsearched is searched as home is, by all
        // but a chord or a walk, which may leave a step as deep as the
        // place's own, until a step past it or a word finds its own.
        const left = { home: false, place: true, held: 0, typed: "" };
        for (const by of ["slice", "key", "click", "share"])
            check(failures, `found by a ${by}, the place is searched`,
                Wanted.findsAgain(by, left), true);
        for (const by of ["chord", "walk"])
            check(failures, `found by a ${by}, the place is only joined`,
                Wanted.findsAgain(by, left), false);
        check(failures, "found after a step past it, the place is only joined",
            Wanted.findsAgain("key", Object.assign({}, left, { held: 1 })), false);
        check(failures, "found after a word, the place is only joined",
            Wanted.findsAgain("key", Object.assign({}, left, { typed: "g" })), false);
    }

    // The source an id names is found asking the vocabulary once for the
    // id, never once for each source it's held against.
    function naming(failures) {
        const all = [{ name: "power" }, { name: "disk" }, { name: "power", late: true }];
        let asked = 0;
        let read = 0;
        const named = Wanted.sourceNamed(all, one => {
            read += 1;
            return one.name;
        }, id => {
            asked += 1;
            return id === "battery" ? "power" : id;
        });
        const found = ["battery", "disk", "gone"].map(id => named(id));
        check(failures, "each id names its source, the first of that name, or none",
            found.map(one => one === null ? "none" : one.name + (one.late ? " late" : ""))
                .join(" "), "power disk none");
        check(failures, "asking the vocabulary once for each id", asked, 3);
        check(failures, "and reading each source's name once", read, 3);
    }

    // A key's acts are each said shown by the first frame begun after its
    // refresh. At 7b2252da0 dd marked a notice read, and a source no row
    // showed changed just after, was taken for the key's, and refreshed as
    // the notice's frame began; held back with it, the notice's act waited
    // on a frame that source never drew, and was never said shown.
    function framing(failures) {
        const notices = { source: "notices" };
        const wifi = { source: "wifi" };
        const names = acts => acts.map(one => one.source).join(" ");
        const refreshed = Pacing.refreshedActs(Pacing.unframed(), [notices]);
        const swappedFirst = Pacing.frameSwapped(refreshed);
        check(failures, "a swap of a frame begun before the refresh shows nothing",
            names(swappedFirst.shown), "");
        const begun = Pacing.frameBegun(swappedFirst.acts);
        const late = Pacing.refreshedActs(begun, [wifi]);
        const swapped = Pacing.frameSwapped(late);
        check(failures, "the frame begun after the refresh shows it", names(swapped.shown),
            "notices");
        check(failures, "though another act was refreshed while it was drawn",
            names(swapped.acts.waiting), "wifi");
        check(failures, "which the next frame shows",
            names(Pacing.frameSwapped(Pacing.frameBegun(swapped.acts)).shown), "wifi");
        // What waited on the frame runs each in turn, one that throws said
        // in a line, its kind and place but never its message, which could
        // carry what a source served, and the rest run still, as Quests'
        // rows made ahead, queued after it, clear their wait only as they run.
        const ran = [];
        const said = [];
        Thrown.runEach([() => ran.push("first"), () => {
            throw new TypeError("joel's secret\nits second line");
        }, () => ran.push("last")], line => said.push(line));
        check(failures, "one that throws stops none after it", ran.join(" "), "first last");
        check(failures, "and is said once, in one line, by its kind and where it was thrown",
            [said.length, /^TypeError: thrown at \S*pacing\.qml:\d+(:\d+)?$/.test(said[0] ?? ""),
                said[0]?.includes("secret")].join(), "1,true,false");
        // A value thrown with no prototype to say it by is said by its type
        // alone.
        const unsaid = [];
        Thrown.runEach([() => {
            throw Object.create(null);
        }, () => ran.push("after")], line => unsaid.push(line));
        check(failures, "one thrown with no prototype is said by its type, the rest run still",
            [unsaid.join(), ran[ran.length - 1]].join(" / "),
            "Error: object thrown / after");
        // What waited on a frame runs only while its turn has room: the
        // first always, each after it while those before took under the
        // budget, and those not run are given back in order for a later
        // turn, one that throws said and holding none back. The clock is
        // this case's own, moved by what each is said to take, so no time
        // is judged. Everything due at one swap ran in the turn that heard
        // it, and on 2026-12-10 one such turn of 22 ms held Joel's opening
        // from his keys.
        const within = (took, budget) => {
            const order = [];
            let now = 0;
            const left = Thrown.runWithin(took.map((ms, nth) => () => {
                order.push(nth);
                now += ms;
            }), budget, () => now, line => unsaid.push(line));
            return `${order.join("")} ${left.length}`;
        };
        check(failures, "what waited on a frame runs while its turn has room, the first "
            + "always, and those left are given back",
            [within([3, 3, 3, 3], 8), within([9, 1], 8), within([1, 7, 1], 8),
                within([1, 1], 0), within([], 8), within([4, 4, 4], 8)].join(),
            "012 1,0 1,01 1,0 1, 0,01 1");
        const later = [];
        const carriedSaid = [];
        let left = [() => later.push("a"), () => later.push("b"), () => {
            throw new Error("c");
        }, () => later.push("d")];
        let turns = 0;
        while (left.length > 0 && turns < 9) {
            left = Thrown.runWithin(left, 0, () => 0, line => carriedSaid.push(line));
            turns += 1;
        }
        check(failures, "those given back run a turn each in the order they waited, one that "
            + "throws said once and holding none back",
            [later.join(" "), turns, carriedSaid.length].join(), "a b d,4,1");
        // A turn at what waits on a frame, as the launcher takes each
        // (carriedWithin), with no room past the first: what an earlier
        // turn left runs ahead of what a swap brings while it waits, each
        // told it was carried (the "!"), and the turn says whether any is
        // left. Each is named as it runs, so the order is read and no time.
        const frameKept = { carried: [] };
        const frameTrail = [];
        let frameShut = false;
        const frameRoom = { budget: 0, clock: () => 0, shut: () => frameShut };
        const frameSaid = line => carriedSaid.push(line);
        const frameNamed = name => told => frameTrail.push(told === true ? `${name}!` : name);
        const frameTurn = due => Thrown.carriedWithin(frameKept, due, frameRoom, frameSaid);
        const frameMore = [frameTurn([frameNamed("a"), frameNamed("b"), frameNamed("c")]),
            frameTurn([frameNamed("d")]), frameTurn([]), frameTurn([]), frameTurn([])];
        check(failures, "what a turn left runs a turn each ahead of what a swap brings, told it"
            + " was carried, and the turn says whether more wait",
            [frameTrail.join(" "), frameMore.join(" "), frameKept.carried.length].join(),
            "a b! c! d!,true true true false false,0");
        // The launcher shut from outside runs what was carried at once and
        // keeps none, so no later turn runs it again.
        frameTrail.length = 0;
        const shutMore = [frameTurn([frameNamed("e"), frameNamed("f"), frameNamed("g")])];
        Thrown.runEach(Thrown.carriedLeft(frameKept), frameSaid);
        shutMore.push(frameTurn([]));
        check(failures, "a shut runs what was carried once, and no turn after it runs any again",
            [frameTrail.join(" "), shutMore.join(" "), frameKept.carried.length].join(),
            "e f! g!,true false,0");
        // One that shuts the launcher as it runs, which runs all that wait,
        // finds none kept, so it isn't run again; and those its turn had no
        // room for run at once after it, as no frame is coming.
        frameTrail.length = 0;
        const shuts = told => {
            frameNamed("i")(told);
            frameShut = true;
            Thrown.runEach(Thrown.carriedLeft(frameKept), frameSaid);
        };
        const midMore = [frameTurn([frameNamed("h"), shuts, frameNamed("j")]),
            frameTurn([frameNamed("k")])];
        frameShut = false;
        check(failures, "one that shuts the launcher as it runs is run once, and those its turn"
            + " left run at once after it",
            [frameTrail.join(" "), midMore.join(" "), frameKept.carried.length].join(),
            "h i! j! k,true false,0");
        // It gives how many threw, which Return over a selection keeps the
        // launcher by and counts its opened rows without: counted as
        // opened, a row that threw shut the launcher as the rows beside
        // it went, nothing said (a council, 2026-12-10). The launcher's
        // source is read, since no case here runs the launcher itself.
        const threw = Thrown.runEach([() => {
            throw new Error("one");
        }, () => ran.push("between"), () => {
            throw new Error("two");
        }], line => unsaid.push(line));
        check(failures, "what ran says how many of them threw", threw, 2);
        const ends = [[false, 0, 3], [true, 0, 3], [false, 1, 3], [true, 2, 3]]
            .map(one => Thrown.overEnded(one[0], one[1], one[2]))
            .map(ended => `${ended.kept} ${ended.opened}`);
        check(failures, "a selection's Return keeps the launcher where a row asked or one threw,"
            + " and counts as opened only the rows that didn't throw", ends.join(),
            "false 3,true 3,true 2,true 1");
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = ["const threw = Thrown.runEach(opening.filter(one => one.now)",
            "const ended = Thrown.overEnded(stayedOver, threw, opening.length);"
            + " const kept = ended.kept;",
            "if (threw > 0) { operatorSays(Operators.openedSaid(ended.opened, rows.length,"
            + " Words.field.visual ?? {})); Report.say(`${threw} of them threw`); }"];
        check(failures, "the launcher keeps itself by that rule and says its count where a row"
            + " of a selection threw", wired.filter(line => !view.includes(line)).join(" | "), "");
        // The launcher's own wiring of that rule: the swap hands what it
        // heard to it, the turn's room is the waking's budget, what's left
        // is asked a turn on the loop's own clock (a WallTimer of no
        // interval, never QML's Timer, which ends only at a frame), a shut
        // takes what was carried and stops that ask, and a drawer that was
        // carried ends its clock where its swap was heard.
        const carried = ["root.afterFramesWithin(due.map(then => carried => then(heard,"
            + " carried === true)));",
            "const more = Thrown.carriedWithin(afterFramesKept, due, {"
            + " budget: afterFramesAlone ? 0 : wakeBudget, clock: () => KeyTimes.now(),"
            + " shut: () => !open && !opening }, said =>",
            "if (more) carriedSoon.restart(); else carriedSoon.stop(); }",
            "const due = Thrown.carriedLeft(afterFramesKept).concat(afterFramesDrawing,"
            + " afterFrames); afterFramesDrawing = []; afterFrames = []; carriedSoon.stop();"
            + " afterFramesRun(due);",
            "WallTimer { id: carriedSoon interval: 0"
            + " onTriggered: root.afterFramesWithin([]) }",
            ".concat(root.afterFrames.map(then => (heard, carried) => then(begun, frame,"
            + " heard, carried)));",
            "const now = carried && heard !== undefined ? heard : KeyTimes.now();"];
        check(failures, "the launcher hands what a swap brings to that rule, asks a turn of the"
            + " loop for what's left, and takes it all as it shuts",
            carried.filter(line => !view.includes(line)).join(" | "), "");
    }

    // Every row waiting for the launcher to be gone runs together, so a row
    // asked from outside with it shut must never bring forward one of his
    // still waiting for the frame that draws it closed, nor hold the rest
    // back by being asked again and again (a council, 2026-12-10). The
    // launcher's own source, which the check copies beside this file, is
    // read since no case here runs the launcher itself. Not held: that the
    // closed frame is the one niri shows.
    function waitingGone(failures) {
        check(failures, "a row asked with the launcher shut and nothing waited for begins the"
            + " moment", OnceGone.waitsOn(false, false, false), "moment");
        check(failures, "one asked with it shut while a closed frame is waited for joins that"
            + " frame, the moment not begun before it", OnceGone.waitsOn(false, true, false), "");
        check(failures, "one asked with it shut while the moment is counted joins the count,"
            + " never beginning it again", OnceGone.waitsOn(false, false, true), "");
        check(failures, "one asked with it shut while both are waited for joins them",
            OnceGone.waitsOn(false, true, true), "");
        const up = [[false, false], [true, false], [false, true], [true, true]]
            .map(held => OnceGone.waitsOn(true, held[0], held[1]));
        check(failures, "a row asked with the launcher up waits for a closed frame afresh,"
            + " whatever is waited for already", up.join(), "frame,frame,frame,frame");
        // Held rows whose moment ended run the moment they are let go,
        // so a row asked leaves none due, whatever it waits on: left due,
        // a let-go ran one asked with the launcher up before its closed
        // frame (two councils, 2026-12-10). Held by the source's text
        // below alone, as no case here runs the launcher.
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = "const waits = OnceGone.waitsOn(shown, undrawn.running, later.running);"
            + " goneDue = false;"
            + " if (waits === \"frame\") { closedFrame = false; later.stop(); undrawn.restart(); }"
            + " else if (waits === \"moment\") { later.start(); }";
        check(failures, "the launcher asks the rule what a row waits on, the two waits as they"
            + " stand, and does only what it answers", view.includes(wired), true);
        check(failures, "the moment is begun again at the frame's swap and at the end of the"
            + " second a frame is waited for, and nowhere else",
            view.split("later.restart()").length - 1, 2);
        check(failures, "and begun in one place, by a row the rule says begins it",
            view.split("later.start()").length - 1, 1);
    }

    // A row his Return took is handed what it showed after its name, its
    // note as it was drawn, fitted to its width, by which a start says he
    // chose the realm its row drew (Sessions.qml's chose): the cursor's
    // row alone is drawn its note, so any other row, one with no row
    // drawn, and one whose note gave way whole showed nothing. The
    // launcher's own source is read for the hand-over, as above, since no
    // case here runs the launcher. Not held: that the row at the cursor
    // is the one its Return ran where a talk is picked under a field.
    function pressing(failures) {
        const row = { key: "start" };
        const other = { key: "other" };
        const showed = [[row, row, { noteWhole: "work \u00b7 this machine" }],
            [row, row, { noteWhole: "" }], [row, other, { noteWhole: "work" }],
            [row, null, { noteWhole: "work" }], [row, row, null], [row, row, {}]]
            .map(([choice, under, drawn]) => OnceGone.press(choice, under, drawn).noted);
        check(failures, "a press says the note the cursor's row showed, as drawn, and nothing"
            + " for a row not under the cursor or one drawn no note",
            JSON.stringify(showed),
            JSON.stringify(["work \u00b7 this machine", "", "", "", "", ""]));
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const read = "const press = OnceGone.press(choice, matches[current] ?? null,"
            + " list.itemAtIndex(current)?.drawnRow ?? null); open = false;"
            + " if (below && choice.below) choice.below();"
            + " else if (choice.later) runOnceGone(choice, true, null, press);"
            + " else choice.run(press);";
        check(failures, "his Return reads what the cursor's row showed before the launcher"
            + " shuts, and hands it to the row's run, now or once it's gone",
            view.includes(read), true);
        const kept = "pending = pending.concat([{ choice, walkedAs: walkedAs ?? null,"
            + " press: press ?? null }]);";
        check(failures, "a row waiting for the launcher to be gone keeps the press it was"
            + " asked with", view.includes(kept), true);
        check(failures, "and is handed it as it runs",
            view.includes("if (one.walkedAs === null) one.choice.run(one.press);"), true);
        // A walk asked from outside, and a row whose Return does one of
        // its acts, were pressed on no row of their own.
        const times = text => view.split(text).length - 1;
        check(failures, "and no row asked another way is handed one",
            [times("runOnceGone("), times("runOnceGone(act, shown, asked);"),
                times("runOnceGone(act, true);")].join(), "5,2,1");
    }

    // Keys refreshed one call each, as Launcher.qml's keyTimed queues them,
    // wait the older first, and the frame begun after shows them all in
    // that order, so the newest is last for keyDrawn, which says a frame by
    // its last key. It doesn't check which key keyDrawn takes; arrows said
    // whole with reports off are lagging-keys-on-niri-test's (#7170's round).
    function framingKeys(failures) {
        const down = { text: "\u2193" };
        const up = { text: "\u2191" };
        const texts = keys => keys.map(key => key.text).join(" ");
        const first = Pacing.refreshedActs(Pacing.unframed(), [down]);
        const queued = Pacing.refreshedActs(first, [up]);
        check(failures, "keys refreshed one call each wait the older first",
            texts(queued.waiting), "\u2193 \u2191");
        check(failures, "and the frame begun after shows both, the newest last",
            texts(Pacing.frameSwapped(Pacing.frameBegun(queued)).shown), "\u2193 \u2191");
    }

    // A daemon's changes are timed from the first line the draw shows,
    // and said a place a line as the launcher closes (Y2YBTS, 2026-11-11).
    function presenting(failures) {
        const first = ChangesPresented.heard({}, "quests", 1000);
        const later = ChangesPresented.heard(first, "quests", 1100);
        check(failures, "a change waiting on a draw is timed from its first line",
            later.quests, 1000);
        check(failures, "which an earlier line still moves back",
            ChangesPresented.heard(later, "quests", 900).quests, 900);
        const both = ChangesPresented.heard(later, "windows", 1200);
        check(failures, "each place waits apart", JSON.stringify(both),
            '{"quests":1000,"windows":1200}');
        check(failures, "a place drawn waits no more",
            JSON.stringify(ChangesPresented.drawn(both, "quests")), '{"windows":1200}');
        check(failures, "nor is what waited changed", JSON.stringify(both),
            '{"quests":1000,"windows":1200}');

        const took = Presented.took([{ from: 0, at: 30 }, { from: 0, at: 80.4 },
            { from: 10, at: 60 }]);
        check(failures, "a set's median", took.median, 50);
        check(failures, "its slowest", took.slowest, 80);
        check(failures, "and how many within 50 ms, 50 itself among them", took.within, 2);
        // The daily loop reads a day's p99 from the closings' lines, since
        // one slow key in a hundred is what the median hides and the
        // slowest overstates (7QEY1S, 2026-11-11 [fde359bb]): the nearest
        // rank, so of 200 keys the 198th.
        const hundreds = Presented.took(Array.from({ length: 200 },
            (_, at) => ({ from: 0, at: 200 - at })));
        check(failures, "a set's p99 is its nearest rank", hundreds.p99, 198);
        check(failures, "which for a few is the slowest", took.p99, 80);
        // Each key's own time, in the order pressed and whole, is what
        // health pools for the day's p99, since a p99 of each opening's
        // can't be pooled (1JQPPC, 2026-11-12 [e1f448f2]).
        check(failures, "each key's time is kept in the order pressed",
            JSON.stringify(Presented.eachTook([{ from: 10, at: 60 }, { from: 0, at: 30.6 }])),
            "[31,50]");
        const said = ChangesPresented.changesSaid([
            { place: "windows", from: 100, at: 130 },
            { place: "quests", from: 0, at: 70 },
            { place: "windows", from: 200, at: 290 }
        ]);
        check(failures, "a line a place, by name", said.join("\n"),
            "launcher: 1 change in quests presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms\n"
            + "launcher: 2 changes in windows presented a median 30 ms from the line, "
            + "the slowest 90 ms, the p99 90 ms, 1 within 50 ms");
        check(failures, "none presented says nothing", ChangesPresented.changesSaid([]).length, 0);
        // Joel's 20 changes in machine took a median 36 ms, 6 past 50, and
        // nothing said whether they waited in the shell or after their
        // frame began (2026-11-11). Each part is said over the changes
        // stamped with it, as a key's is, and how long each waited on the
        // pace before its refresh began, which Windows' 190 ms in the shell
        // was (2026-11-12).
        const parted = ChangesPresented.changesSaid([
            { place: "machine", from: 0, heard: 5, refreshed: 7, begun: 15, at: 40 },
            { place: "machine", from: 100, heard: 102, refreshed: 122, begun: 130, at: 190 },
            { place: "machine", from: 200, at: 230 },
            { place: "quests", from: 0, at: 70 }
        ]);
        check(failures, "a change says where its time went, each part's median apart",
            parted.join("\n"),
            "launcher: 3 changes in machine presented a median 40 ms from the line, "
            + "the slowest 90 ms, the p99 90 ms, 2 within 50 ms: a median 2 ms before the "
            + "shell heard it, 2 waiting on the pace, 8 in the shell and 25 from its frame's "
            + "start\n"
            + "launcher: 1 change in quests presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms");
        // A refresh due while home was still to be found waits for the find,
        // not the pace, so a place's line counts its changes held and says the
        // longest hold apart, one of them not held waiting on the pace to its
        // refresh (H6EDLC, Super+N, 2026-11-19). Each place is said its own
        // way, so a place with none held beside it says no hold.
        // The longest hold comes after a shorter one, so the first isn't it.
        const heldApart = ChangesPresented.changesSaid([
            { place: "machine", from: 100, heard: 102, held: 110, refreshed: 122, begun: 130,
                at: 190 },
            { place: "windows", from: 0, heard: 5, refreshed: 40, begun: 48, at: 70 },
            { place: "machine", from: 0, heard: 5, held: 10, refreshed: 40, begun: 48, at: 70 },
            { place: "machine", from: 200, heard: 204, refreshed: 214, begun: 220, at: 250 }
        ]);
        check(failures, "a change held for a slice of its own says the hold apart from the pace",
            heldApart.join("\n"),
            "launcher: 3 changes in machine presented a median 70 ms from the line, "
            + "the slowest 90 ms, the p99 90 ms, 1 within 50 ms: a median 4 ms before the "
            + "shell heard it, 8 waiting on the pace, 8 in the shell and 30 from its frame's "
            + "start; 2 held for a slice of its own, the longest 30 ms\n"
            + "launcher: 1 change in windows presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms: a median 5 ms before the "
            + "shell heard it, 35 waiting on the pace, 8 in the shell and 22 from its frame's "
            + "start");
        // Held from when a refresh was first due while home was still to be
        // found, a change heard then held from when it was heard, and a place
        // heard of nothing held for nothing, and none while nothing holds, as
        // once home's found (Launcher.qml's refreshDue and refreshed).
        const heardOf = { machine: 5, windows: 8 };
        const firstHeld = ChangesPresented.heldFrom({}, heardOf,
            { places: ["machine", "quests"], at: 10, holding: true });
        const heldAgain = ChangesPresented.heldFrom(firstHeld, heardOf,
            { places: ["machine", "windows"], at: 30, holding: true });
        const heldNone = ChangesPresented.heldFrom(firstHeld, heardOf,
            { places: ["windows"], at: 40, holding: false });
        check(failures, "a hold holds those heard from when it was first due",
            [firstHeld, heldAgain, heldNone].map(one => JSON.stringify(one)).join(" "),
            '{"machine":10} {"machine":10,"windows":30} {"machine":10}');
        // An earlier line come late takes its place's change after the hold
        // began, so it's held from when it was heard, never a wait below none.
        const heardLate = ChangesPresented.changesSaid([
            { place: "machine", from: 0, heard: 20, held: 10, refreshed: 40, begun: 48, at: 70 }
        ]);
        check(failures, "a change heard after its hold began waits on no pace",
            heardLate.join("\n"),
            "launcher: 1 change in machine presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms: a median 20 ms before the "
            + "shell heard it, 0 waiting on the pace, 8 in the shell and 22 from its frame's "
            + "start; 1 held for a slice of its own, the longest 20 ms");
        // Joel's changes in Now missed 50 ms on both sides of the shell, and
        // nothing said which daemons' lines they came from, Now being made
        // from many (2026-11-11, 20:10). Each daemon is said with how many
        // it set going, most first, then by name.
        const whose = ChangesPresented.changesSaid([
            { place: "on", from: 0, at: 60, by: "wifi" },
            { place: "on", from: 100, at: 170, by: "machine" },
            { place: "on", from: 200, at: 260, by: "machine" },
            { place: "on", from: 300, at: 340 }
        ]);
        check(failures, "a change says whose line set it going", whose.join("\n"),
            "launcher: 4 changes in on presented a median 60 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 1 within 50 ms, from machine 2, wifi 1");
        // His changes read a median 28 ms on the panel and 35 at the
        // monitor, a 60 Hz frame being twice the panel's, and the line
        // named no screen to tell a docked day by (13 Dec). Each place's
        // line ends with the screens its own changes were shown on, as a
        // key's does and after everything else it says, each once, bare
        // where niri timed none; one that names no screen ends as before.
        const onScreens = ChangesPresented.changesSaid([
            { place: "machine", from: 0, heard: 5, refreshed: 7, begun: 15, at: 40,
                screen: "eDP-1", refresh: 8.33, by: "machine" },
            { place: "machine", from: 100, heard: 102, held: 104, refreshed: 122, begun: 130,
                at: 190, screen: "DP-4", refresh: 16.67, by: "machine" },
            { place: "machine", from: 200, at: 230, screen: "DP-4", refresh: 0 },
            { place: "quests", from: 0, at: 70, screen: "winit", refresh: 0 },
            { place: "wifi", from: 0, at: 70, screen: "" }
        ]);
        check(failures, "a change says the screens it was shown on, last, as a key does",
            onScreens.join("\n"),
            "launcher: 3 changes in machine presented a median 40 ms from the line, "
            + "the slowest 90 ms, the p99 90 ms, 2 within 50 ms, from machine 2: a median 2 ms "
            + "before the shell heard it, 2 waiting on the pace, 8 in the shell and 25 from its "
            + "frame's start; 1 held for a slice of its own, the longest 18 ms; on eDP-1 at 120 "
            + "Hz and DP-4 at 60 Hz\n"
            + "launcher: 1 change in quests presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms; on winit\n"
            + "launcher: 1 change in wifi presented a median 70 ms from the line, "
            + "the slowest 70 ms, the p99 70 ms, 0 within 50 ms");

        // Joel's 12:06 keys each came to their frame in 10 to 53 ms but
        // were presented a median 101 ms from the key, and nothing said
        // where the rest went (ZINAWZ, 2026-11-11).
        const keys = [
            { from: 0, heard: 60, begun: 80, at: 100 },
            { from: 1000, heard: 1010, begun: 1040, at: 1050 },
            { from: 2000, heard: 2005, begun: 2015, at: 2300 }
        ];
        check(failures, "keys say where their time went, each part's median apart",
            Presented.keysSaid("presented", keys, true),
            "launcher: 3 keys presented a median 100 ms from the key, the slowest 300 ms, "
            + "the p99 300 ms, 1 within 50 ms: a median 10 ms before the shell heard it, "
            + "20 in the shell and 20 from its frame's start");
        check(failures, "keys said landed say how long alone",
            Presented.keysSaid("landed", keys.slice(0, 1), false),
            "launcher: 1 keys landed a median 100 ms from the key, the slowest 100 ms, "
            + "the p99 100 ms, 0 within 50 ms");
        check(failures, "as do keys timed with no frame begun",
            Presented.keysSaid("presented", [{ from: 0, at: 70 }], true),
            "launcher: 1 keys presented a median 70 ms from the key, the slowest 70 ms, "
            + "the p99 70 ms, 0 within 50 ms");
        check(failures, "no keys say nothing", Presented.keysSaid("presented", [], true), "");

        // Joel's keys past 50 ms went from 11% to 60% the day he docked to a
        // 60 Hz screen, from the 120 Hz panel (16 Nov), and nothing said so.
        const docked = { from: 0, at: 54, screen: "DP-4", refresh: 1000 / 59.997 };
        check(failures, "keys say the screen they were shown on, and its rate",
            Presented.screensSaid([docked, docked]), "; on DP-4 at 60 Hz");
        // The launcher shuts as it moves screens, so one line holds one
        // today; should that change, each is still said once.
        check(failures, "each screen once, in turn, were they on two",
            Presented.screensSaid([docked, { screen: "eDP-1", refresh: 1000 / 120 }, docked]),
            "; on DP-4 at 60 Hz and eDP-1 at 120 Hz");
        check(failures, "a key whose frame niri dropped leaves its screen once",
            Presented.screensSaid([{ screen: "DP-4", refresh: 0 }, docked]), "; on DP-4 at 60 Hz");
        check(failures, "and the keys' line ends with it",
            Presented.keysSaid("presented", [docked], true)
                .endsWith("within 50 ms; on DP-4 at 60 Hz"), true);
        check(failures, "a screen niri gave no rate for is named alone",
            Presented.screensSaid([{ screen: "DP-4", refresh: 0 }]), "; on DP-4");
        check(failures, "and keys on no named screen say none",
            Presented.screensSaid([{ from: 0, at: 54 }]), "");

        // Joel's 235 drawers on 2026-11-11 were timed only from the work
        // begun for each to its frame, a median 14 ms, though each followed
        // its key by 50 ms and more and reached the screen 25 to 46 ms after
        // its frame (Joel, 20:28: "the drawer in the launcher and its time
        // to appear needs to be kept to the same performance requirements
        // as everything else"). Each is said from the key that selected its
        // row, as it's presented, with where its time went.
        const drawer = { key: "agent:Y2YBTS", place: "agents", from: 1000, followed: 1050,
            begun: 1060, at: 1090 };
        check(failures, "a drawer says its time from the key as it's presented",
            Presented.drawerSaid(drawer),
            'launcher: drawer for "agent:Y2YBTS" presented 90 ms from the key: a median '
            + "50 ms before it followed, 10 until its frame began and 30 from its "
            + "frame's start, the frame after");
        check(failures, "and says when it came in its key's own frame",
            Presented.drawerSaid(Object.assign({ came: Pacing.drawerCame(true) }, drawer))
                .endsWith("frame's start, in the key's frame"), true);
        // 18 of his 38 drawers past the bar on 16 Dec 2026 spent most of their
        // time before they were followed, and no line said what the shell's loop
        // ran then: nothing listens before a key is heard. One followed 16 ms or
        // more after its key says it, from what is kept of late whether or not
        // anything listens (Hearing.latelyRan) and the loop's own turns.
        const telling = "hearing a line from mycelium/work for sessions";
        const lately = () => [{ name: telling, from: 1004, to: 1040 }];
        const unasked = () => {
            throw new Error("worked out for a drawer followed at once");
        };
        check(failures, "a drawer followed late says what its loop ran before it was, by"
            + " name and by its turns; unnamed, its turns alone; with no turn, that; one"
            + " followed within 16 ms nothing, with nothing asked",
            [DrawerSaid.before(1000, 1050,
                () => ({ turns: [[1003, 1041], [1044, 1049]], since: 0 }), lately),
                DrawerSaid.before(1000, 1050, () => ({ turns: [[1003, 1041]], since: 0 }),
                    () => []),
                DrawerSaid.before(1000, 1050, () => ({ turns: [], since: 0 }), () => []),
                DrawerSaid.before(1000, 1050, () => ({ turns: [], since: 1060 }), () => []),
                DrawerSaid.before(1000, 1015.9, unasked, unasked)].join(" | "),
            `; the 50 ms before it followed ran into ${telling} 36, 14 unnamed; its loop `
            + `held it in 2 turns of 38, 5 ms, the longest running ${telling} 36, 2 unnamed`
            + " | ; before it followed its loop held it in 1 turn of 38 ms"
            + " | ; before it followed no turn held its loop"
            + " | ; its loop's turns no longer kept | ");
        // His opening into capture of 17 Dec 2026 was heard 390 ms after its chord,
        // the only one of two days heard past 19, the shell silent seven minutes
        // before it, and no line said whether its loop was held or the chord was
        // late reaching it. A chord heard late says the same of its wait.
        const lateChord = "was heard";
        check(failures, "a chord heard late says what its loop ran before it was heard, by"
            + " name and by its turns; unnamed, its turns alone; with no turn, that; one"
            + " heard within 16 ms nothing, with nothing asked",
            [DrawerSaid.beforeIt(lateChord, { from: 1000, to: 1050 },
                () => ({ turns: [[1003, 1041], [1044, 1049]], since: 0 }), lately),
                DrawerSaid.beforeIt(lateChord, { from: 1000, to: 1050 },
                    () => ({ turns: [[1003, 1041]], since: 0 }), () => []),
                DrawerSaid.beforeIt(lateChord, { from: 1000, to: 1050 },
                    () => ({ turns: [], since: 0 }), () => []),
                DrawerSaid.beforeIt(lateChord, { from: 1000, to: 1015.9 }, unasked,
                    unasked)].join(" | "),
            `; the 50 ms before it was heard ran into ${telling} 36, 14 unnamed; its loop `
            + `held it in 2 turns of 38, 5 ms, the longest running ${telling} 36, 2 unnamed`
            + " | ; before it was heard its loop held it in 1 turn of 38 ms"
            + " | ; before it was heard no turn held its loop | ");
        check(failures, "and its line says so after how it came",
            Presented.drawerSaid(Object.assign({ before: "; before it followed no turn held"
                + " its loop" }, drawer)).endsWith("frame's start, the frame after; before"
                + " it followed no turn held its loop"), true);
        // A slow drawer's own line, which reports off or on names its row
        // by a key a title may be in, so it stays one line, its key quoted
        // as the lab's ' took ' reads it.
        const slow = { making: 200, waiting: 40, drawing: 60, came: "the frame after" };
        check(failures, "a slow drawer's line says where its time went, its key quoted",
            DrawerSaid.took("window:a \"b\"\nlauncher: x", 300, slow, " (split)"),
            'launcher: drawer for "window:a \\"b\\"\\nlauncher: x" took 300 ms to its frame, '
            + "200 ms making (split), 40 waiting for its frame, 60 drawing it, the frame after");
        // Joel, 6 December: two drawers inside Start New Work took 864 and 820 ms
        // "drawing it", nothing made and nothing waited for, and the line named none
        // of it. A slow one now says its frame apart, what ran after its making by
        // name and what its thread did of it, as an opening's stall does. Each on
        // times given, so none is judged: here agents' rows are made anew before the
        // swap is heard, and the frame's keys are timed in its swap before the drawer.
        const moments = { made: 1000, heard: 1850, now: 1863 };
        const ranThen = [{ name: "agents changing", from: 1100, to: 1612 },
            { name: "timing its keys", from: 1852, to: 1860 }];
        const stuck = DrawerSaid.slow(moments, ranThen, { syncing: 2, rendering: 6, heard: 852 },
            { ran: 840, waited: 3, faulted: 0 });
        check(failures, "and its drawing apart, what ran after its making and its thread",
            DrawerSaid.took("agents", 864, Object.assign({ making: 0, waiting: 3,
                drawing: 860, came: "in the key's frame" }, stuck), ""),
            'launcher: drawer for "agents" took 864 ms to its frame, 0 ms making, 3 waiting '
            + "for its frame, 860 drawing it (2 syncing, 6 rendering, 852 before the shell "
            + "heard it swapped), in the key's frame; the 863 ms after its making ran into "
            + "agents changing 512, timing its keys 8, what else its swap told 5, 338 unnamed; "
            + "its thread ran 840 ms of the 863 after its making, waited 3 for a CPU and "
            + "slept 20, with no major page faults");
        const waited = { made: 0, now: 23 };
        check(failures, "work with no name is left unsaid, and a thread not read, and all"
            + " of a wait not timed; what its swap told is named only where it was heard",
            [DrawerSaid.slow(waited, [], null, { ran: 5, waited: 0, faulted: 0 }),
                DrawerSaid.slow(waited, [], null, null),
                DrawerSaid.slow({ made: 0, heard: 20, now: 23 }, [], null, null),
                DrawerSaid.slow({ made: 0, heard: 20, now: Number.NaN }, ranThen, null,
                    { ran: 5, waited: 0 })].map(one => `${one.apart}${one.tail}`).join(" | "),
            "; its thread ran 5 ms of the 23 after its making, waited 0 for a CPU and slept "
            + "18, with no major page faults |  | ; the 23 ms after its making ran into what "
            + "else its swap told 3, 20 unnamed | ");
        // Only a drawer past the bar every menu is held to says the rest: one at it
        // says its line as it always has, byte for byte, with nothing worked out, so
        // no reader of today's lines sees a change there.
        const quick = { making: 0, waiting: 3, drawing: 47, came: "in the key's frame" };
        const plain = 'launcher: drawer for "agents" took 50 ms to its frame, 0 ms making, '
            + "3 waiting for its frame, 47 drawing it, in the key's frame";
        check(failures, "a drawer at the bar says its line as on main, nothing worked out",
            DrawerSaid.took("agents", 50, Object.assign({}, quick, DrawerSaid.past(50, () => {
                throw new Error("worked out for a drawer within the bar");
            })), ""), plain);
        check(failures, "and one a millisecond past it says the three pieces after its parts",
            DrawerSaid.took("agents", 51,
                Object.assign({}, quick, DrawerSaid.past(51, () => stuck)), ""),
            plain.replace("took 50 ms", "took 51 ms")
                .replace("47 drawing it", `47 drawing it${stuck.apart}`) + stuck.tail);
        // Its wait keeps no more spans than a listening keeps lines, however long its
        // frame is in coming: the 512th is taken and the 513th is not.
        check(failures, "a drawer's wait takes its 512th span and not its 513th, and none"
            + " where no drawer waits",
            [DrawerSaid.takes(null), DrawerSaid.takes([]),
                DrawerSaid.takes(new Array(511).fill(0)),
                DrawerSaid.takes(new Array(512).fill(0))].join(),
            "false,true,true,false");
        // The launcher's own source, which the check copies beside this file: the
        // nested niri says drawers' lines, but none of its cases reads these pieces
        // from a running shell yet, and no case may judge a time. The wait's spans,
        // the daemons' lines and the thread's clocks are taken last as it's made,
        // on a fresh frame where none listened, and ended at its frame or the shut;
        // the rest is worked out for a slow one alone, its thread's clocks first.
        const source = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const wired = ["const framing = drawerFraming(); afterFrame((begun, frame, heard,"
                + " carried) => { const ran = root.drawerFramed(framing);",
            "const took = Math.round(now - began); const slow = DrawerSaid.past(took, () =>"
                + " root.drawerSlow( { frame, begun, heard, made, now, carried }, ran,"
                + " framing.clocks));"
                + " const waiting = Math.round(begun - made);",
            "trials.drawerTimed(said, took, Object.assign({ making, split, waiting, drawing,"
                + " came }, slow)); }); }",
            "readonly property bool spansHeard: feltTicking.running || answersAwaited !== null"
                + " || drawerSpans !== null",
            "if (DrawerSaid.takes(drawerSpans)) drawerSpans.push(span); } property var"
                + " feltFrame:",
            "if (DrawerSaid.takes(drawerSpans)) drawerSpans.push(span); } }",
            "function drawerFraming() { feltFrame = Awaited.frameHeld(feltFrame, spansHeard);"
                + " const spans = []; drawerSpans = spans; return { spans,"
                + " lines: Hearing.besideBegun(), clocks: threadNow() }; }",
            "function drawerFramed(framing) { if (drawerSpans === framing.spans)"
                + " drawerSpans = null;"
                + " return framing.spans.concat(Hearing.besideEnded(framing.lines)); }",
            "function drawerSlow(at, ran, clocks) { const thread = Thread.spent(clocks,"
                + " threadNow());"
                + " return DrawerSaid.slow(at, ran, frameSplit(at, at.now, at.carried),"
                + " thread); }",
            "came, before: DrawerSaid.before(from, began, () => root.loopHeld(from, began),"
                + " Hearing.latelyRan) } : null;",
            "function chordLate(at) { const late = Math.round(Date.now() - at);"
                + " const heard = KeyTimes.now();"
                + " const meanwhile = DrawerSaid.beforeIt(\"was heard\",",
            "{ from: heard - late, to: heard }, () => loopHeld(heard - late, heard),"
                + " Hearing.latelyRan); if (meanwhile !== \"\")",
            "Connections { target: KeyTimes function onHeldLong(began, ended) {"
                + " root.heldLong(began, ended); } }",
            "function heldLong(began, ended) { const told = Thread.heldCounted(heldKept.tally,"
                + " [began, ended], { collected: Heap.collected(),"
                + " made: Heap.standing().madeInAll }); heldKept.tally = told.kept;"
                + " if (!told.says) return;",
            "into: Pacing.stallSpent(Hearing.latelyRan(), began, ended), since: told.since,"
                + " unsaid: told.unsaid, longest: told.longest }));",
            "const ended = KeyTimes.now(); Hearing.ranLately(() =>"
                + " `${source.settings.name} changing`, started, ended);"];
        check(failures, "the launcher's source takes a drawer's wait as these read",
            wired.filter(line => !source.includes(line)).join(" | "), "");
        const drawers = Presented.drawersSaid([drawer,
            { key: "program:kitty", place: "programs", from: 0, followed: 5, begun: 15, at: 40 },
            { key: "agent:KP0L6A", place: "agents", from: 2000, followed: 2010, begun: 2020,
                at: 2040 },
            { key: "agent:16V6F4", place: "agents", from: 3000, at: 3045 }]);
        check(failures, "and at the close a line a place, by name, as changes are",
            drawers.join("\n"),
            "launcher: 3 drawers in agents presented a median 45 ms from the key, the slowest "
            + "90 ms, the p99 90 ms, 2 within 50 ms: a median 10 ms before it followed, 10 "
            + "until its frame began and 20 from its frame's start\n"
            + "launcher: 1 drawer in programs presented a median 40 ms from the key, the "
            + "slowest 40 ms, the p99 40 ms, 1 within 50 ms: a median 5 ms before it "
            + "followed, 10 until its frame began and 25 from its frame's start");
        check(failures, "none presented says nothing", Presented.drawersSaid([]).length, 0);
        // Ctrl+W l into Emoji's drawer laid all 1,833 lines before its
        // frame, and nothing timed it (2026-11-19). Going in says its time
        // from the key as it's presented, with how many lines that frame
        // laid, so a long lay is seen in the time it costs.
        check(failures, "going into a drawer says its time and the lines it laid first",
            Presented.intoSaid({ key: "place:emoji", from: 1000, at: 1031, laid: 38,
                screen: "DP-4", refresh: 1000 / 59.997 }),
            'launcher: into the drawer for "place:emoji" presented 31 ms from the key, '
            + "38 lines laid first; on DP-4 at 60 Hz");
        check(failures, "going in says the shell's share to its frame's swap",
            Presented.intoSaid({ key: "place:emoji", from: 1000, at: 1094, swapped: 1012.4,
                laid: 37 }),
            'launcher: into the drawer for "place:emoji" presented 94 ms from the key, '
            + "12 to the shell's swap, 37 lines laid first");
        check(failures, "and says one line as one",
            Presented.intoSaid({ key: "app:kitty", from: 0, at: 20, laid: 1 }),
            'launcher: into the drawer for "app:kitty" presented 20 ms from the key, '
            + "1 line laid first");
        // A row named by a window's title may hold a quote or a line break,
        // which the journal would read as the line's end or another line.
        check(failures, "going in quotes its key so a title can't forge a line",
            Presented.intoSaid({ key: 'win:a "b"\nlauncher: x', from: 0, at: 20, laid: 1 }),
            'launcher: into the drawer for "win:a \\"b\\"\\nlauncher: x" presented 20 ms '
            + "from the key, 1 line laid first");
        // JSON leaves the line and paragraph separators and the next-line
        // mark raw, and a reader splitting on any line end would split there.
        check(failures, "going in escapes every line end JSON leaves raw",
            Presented.intoSaid({ key: "win:a\u2028b\u2029c\u0085d", from: 0, at: 20, laid: 1 }),
            'launcher: into the drawer for "win:a\\u2028b\\u2029c\\u0085d" presented 20 ms '
            + "from the key, 1 line laid first");
        // Going back from the drawer's list of keys is a going-in under the
        // same row, which read as a second of Emoji's with another count.
        check(failures, "going in names the page it went into",
            Presented.intoSaid({ key: "place:emoji", page: "The Drawer's Keys", from: 0,
                at: 20, laid: 12 }),
            'launcher: into the drawer for "place:emoji" on "The Drawer\'s Keys" presented '
            + "20 ms from the key, 12 lines laid first");
        check(failures, "and quotes the page, as a window's title may name it",
            Presented.intoSaid({ key: "place:x", page: 'a "b"\nlauncher: x', from: 0, at: 20,
                laid: 1 }),
            'launcher: into the drawer for "place:x" on "a \\"b\\"\\nlauncher: x" presented '
            + "20 ms from the key, 1 line laid first");
        check(failures, "a drawer quotes its key too, so a title can't forge a line",
            Presented.drawerSaid(Object.assign({}, drawer, { key: 'win:a "b"\nlauncher: x' }))
                .startsWith('launcher: drawer for "win:a \\"b\\"\\nlauncher: x" presented 90 ms'),
            true);
        // j typed 0 to 480 ms after Ctrl+W l waited on the rest of Emoji's
        // run being laid (2026-11-19), so a key in a drawer says its time
        // from going in when it came soon after, which the drawer lab reads.
        check(failures, "a key in a drawer says its time from the key and from going in",
            Presented.keyInSaid({ act: "next", key: "place:emoji", from: 1040, into: 1000,
                at: 1131, screen: "DP-4", refresh: 1000 / 59.997 }),
            'launcher: next in the drawer for "place:emoji" presented 91 ms from the key, '
            + "131 from going in; on DP-4 at 60 Hz");
        check(failures, "and the shell's share to its frame's swap",
            Presented.keyInSaid({ act: "next", key: "place:emoji", from: 1040, into: 1000,
                at: 1131, swapped: 1058.4 }),
            'launcher: next in the drawer for "place:emoji" presented 91 ms from the key, '
            + "18 to the shell's swap, 131 from going in");
        // Two minutes into a drawer, its time from going in would read as
        // a fault, so a key long after says none; but while reports are on
        // every key says it, as the drawer lab reads it however long the
        // lay held the key.
        check(failures, "a key just inside a second of going in keeps its time from it",
            Presented.intoKept(1999, 1000, false), 1000);
        check(failures, "and one a second after keeps none",
            Presented.intoKept(2000, 1000, false), undefined);
        check(failures, "but one long after keeps it while reports are on",
            Presented.intoKept(121000, 1000, true), 1000);
        check(failures, "and a key that keeps none says none from going in",
            Presented.keyInSaid({ act: "previous", key: "place:emoji", from: 0, at: 60 }),
            'launcher: previous in the drawer for "place:emoji" presented 60 ms from the key');
        check(failures, "a key in a drawer quotes its key so a title can't forge a line",
            Presented.keyInSaid({ act: "next", key: 'x "y"\nlauncher: z', from: 0, at: 60 }),
            'launcher: next in the drawer for "x \\"y\\"\\nlauncher: z" presented 60 ms '
            + "from the key");
        // A window's row is keyed by its title, a mail's subject or a
        // document's name, which a slow key would write once per key.
        check(failures, "a window's key is said without its title unless reports are on",
            Presented.keyShown("window:org.gnome.Evolution:Re: my offer", false),
            "window:org.gnome.Evolution");
        check(failures, "as is one with an empty title",
            Presented.keyShown("window:kitty:", false), "window:kitty");
        check(failures, "a window key of one part, which may be a title, is said as window",
            Presented.keyShown("window:Inbox", false), "window");
        check(failures, "as is one that names no app, as niri's records leave it",
            Presented.keyShown("window::Inbox", false), "window");
        check(failures, "or one whose app was read as null",
            Presented.keyShown("window:null:Inbox", false), "window");
        check(failures, "or as undefined",
            Presented.keyShown("window:undefined:Inbox", false), "window");
        check(failures, "but an app whose id starts with a digit is said",
            Presented.keyShown("window:1Password:Vault", false), "window:1Password");
        check(failures, "as is one whose app holds a page's address, as a browser's may",
            Presented.keyShown("window:chrome-docs.google.com__document_d_1x_edit-Default:Plan",
                false), "window");
        check(failures, "and whole while they are",
            Presented.keyShown("window:kitty:~/src", true), "window:kitty:~/src");
        check(failures, "and the launcher's own ids are said whole",
            Presented.keyShown("place:emoji", false), "place:emoji");
        check(failures, "a category's too",
            Presented.keyShown("category:power", false), "category:power");
        check(failures, "and a collection's, as Emoji's row has",
            Presented.keyShown("collection:emoji", false), "collection:emoji");
        check(failures, "in any case its Nix config names it in",
            Presented.keyShown("collection:Asks", false), "collection:Asks");
        // A daemon's row may be keyed as a place too, and what follows its
        // kind then may be anyone's words, which no id of the launcher's
        // holds, so it's said by its kind as any other key's is.
        check(failures, "but a key of its kinds holding a name is said by its kind",
            Presented.keyShown("place:Harbour House", false), "place");
        check(failures, "as is one forging a walk's steps",
            Presented.keyShown("category:power \u203a wifi", false), "category");
        check(failures, "or forging them with no spaces about the step",
            Presented.keyShown("category:power\u203awifi", false), "category");
        check(failures, "or holding a colon, as a daemon's key of another kind would",
            Presented.keyShown("place:wifi:Harbour", false), "place");
        check(failures, "or holding nothing after its kind",
            Presented.keyShown("collection:", false), "collection");
        check(failures, "but any other key only by its kind, as a network's name is",
            Presented.keyShown("wifi:Harbour House", false), "wifi");
        check(failures, "and a daemon's record key by the kind after its row:",
            Presented.keyShown("row:wifi:network:Harbour House", false), "wifi");
        check(failures, "whole while they're on",
            Presented.keyShown("row:wifi:network:Harbour", true), "row:wifi:network:Harbour");
        check(failures, "a record's window by its app",
            Presented.keyShown("row:window:kitty:~/src", false), "window:kitty");
        // A program's row is keyed by its desktop entry's id, never the
        // name its window shows, so each program's drawer can be timed on
        // its own (RTOIMQ, 2026-11-24), as a window's app is said.
        check(failures, "a program's key is said with its desktop entry's id",
            Presented.keyShown("program:org.inkscape.Inkscape", false),
            "program:org.inkscape.Inkscape");
        check(failures, "as its row says it, never by the name it shows",
            Presented.rowShown({ key: "program:google-chrome", name: "Bank statement - Chrome" },
                false), "program:google-chrome");
        check(failures, "but one whose id isn't shaped as an app's is said as program",
            Presented.keyShown("program:My App_2", false), "program");
        check(failures, "as is one with a part past its id, as a player's under media",
            Presented.keyShown("program:media:spotify", false), "program");
        check(failures, "or one with no id",
            Presented.keyShown("program:", false), "program");
        check(failures, "or one whose id was read as null",
            Presented.keyShown("program:null", false), "program");
        check(failures, "or as undefined",
            Presented.keyShown("program:undefined", false), "program");
        check(failures, "and a daemon's record keyed as a program is said by its kind alone",
            Presented.keyShown("row:program:Harbour", false), "program");
        check(failures, "a row named but with no key is said only as an answer with reports off",
            Presented.rowShown({ name: "Re: my offer" }, false), "answer");
        check(failures, "and its name while they're on",
            Presented.rowShown({ name: "Address" }, true), "Address");
        check(failures, "a key of no kind is said as nothing",
            Presented.keyShown("github.com", false), "");
        check(failures, "as is a name with a colon in it, which no kind is",
            Presented.keyShown("Call: Dr Smith", false), "");
        check(failures, "or one in lower case with a space",
            Presented.keyShown("dr smith: call", false), "");
        check(failures, "or a device's name, as a sound's trail has",
            Presented.keyShown("alsa_output.pci-0000_00_1f.3:by-ear", false), "");
        check(failures, "and a key that came as a number is read as text",
            Presented.keyShown(42, false), "");
        check(failures, "and said as text with reports on, so the line quotes it",
            Presented.rowShown({ key: 42 }, true), "42");
        check(failures, "a row with neither key nor name is said as a row",
            Presented.rowShown({}, false), "row");
        check(failures, "as is one missing, whether reports are on or off",
            Presented.rowShown(null, true), "row");
        check(failures, "so its row is said only as a row with reports off",
            Presented.rowShown({ key: "stopwatch", name: "Stopwatch" }, false), "row");
        check(failures, "and whole while they're on",
            Presented.rowShown({ key: "stopwatch", name: "Stopwatch" }, true), "stopwatch");
        check(failures, "a row's key is what's said of a row that has one",
            Presented.rowShown({ key: "window:kitty:~/src", name: "~/src" }, false),
            "window:kitty");
        // An act's lines name it by its key, whose verbs are its daemon's
        // own words, as agents' close or a calendar's no, but a part after
        // its kind may be a device's, a network's or a person's name, which
        // its shape can't tell from an act, so only a known act is said.
        check(failures, "an act's key keeps its verb with reports off",
            Presented.keyShown("verb:wifi-join", false), "verb:wifi-join");
        check(failures, "and an act after it that the daemons name",
            Presented.keyShown("verb:agent:close", false), "verb:agent:close");
        check(failures, "but not a device's name",
            Presented.keyShown("verb:disk:nvme0:/home/joel", false), "verb:disk");
        check(failures, "nor a lowercase network's, shaped as a kind's word",
            Presented.keyShown("verb:wifi-join:eduroam", false), "verb:wifi-join");
        check(failures, "nor an id that starts with a letter",
            Presented.keyShown("verb:agent:f3a7:close", false), "verb:agent");
        check(failures, "and a kind's word past 32 letters is no kind",
            Presented.keyShown(`verb:${"a".repeat(33)}`, false), "verb");
        check(failures, "and the launcher's own id is said to 64 letters",
            Presented.keyShown(`place:${"x".repeat(80)}`, false), `place:${"x".repeat(58)}`);
        check(failures, "nor anything after that",
            Presented.keyShown("verb:agent:7f3a:close", false), "verb:agent");
        check(failures, "and a verb that isn't a kind's word is said as verb",
            Presented.keyShown("verb:Join Harbour House", false), "verb");
        check(failures, "and nothing past its act, as a notice's offer the sender named",
            Presented.keyShown("verb:notice:offer:reply-alice", false), "verb:notice:offer");
        // A slow key's line and a typed answer's say what was typed, which
        // may be anything Joel searches for.
        check(failures, "words typed are said by how many letters with reports off",
            Presented.typedShown("pirate", false), "6 letters");
        check(failures, "an emoji of one code point counting as one",
            Presented.typedShown("\ud83d\ude00", false), "1 letter");
        check(failures, "and quoted while they're on, so they can't forge a line",
            Presented.typedShown('say "hi"\nlauncher: x', true), '"say \\"hi\\"\\nlauncher: x"');
        // A step a slow key took is said by its arrow, so it isn't read as
        // words typed, and the row it named by how many letters.
        check(failures, "a slow step keeps its arrow with reports off",
            Presented.timedShown("\u2192 Harbour", "\u2192 Harbour", false), "\u2192 7 letters");
        check(failures, "and a slow key that took no step is said as typed words",
            Presented.timedShown("pirate", "", false), "6 letters");
        check(failures, "and a step is quoted whole while they're on",
            Presented.timedShown("\u2192 Harbour", "\u2192 Harbour", true), '"\u2192 Harbour"');
        // A step into a program's page, or a place of the launcher's own,
        // says the row by its key as a drawer's line does, so each page is
        // timed apart (RTOIMQ, 2026-11-26); any other row is counted.
        check(failures, "a step into a program says its desktop entry's id, never its name",
            Presented.timedShown("\u2192 Bank statement - Chrome",
                "\u2192 Bank statement - Chrome", false, "program:google-chrome"),
            "\u2192 program:google-chrome");
        check(failures, "and a step out of one says it too",
            Presented.timedShown("\u2190 Slack", "\u2190 Slack", false, "program:slack"),
            "\u2190 program:slack");
        check(failures, "and a step into a place of the launcher's own says its id",
            Presented.timedShown("\u2192 Programs", "\u2192 Programs", false,
                "collection:applications"), "\u2192 collection:applications");
        check(failures, "and an own place's key as long as keyShown's cut is said whole",
            Presented.timedShown("\u2192 Harbour", "\u2192 Harbour", false,
                `collection:${"a".repeat(53)}`), `\u2192 collection:${"a".repeat(53)}`);
        check(failures, "but one a letter past the cut counts the row",
            Presented.timedShown("\u2192 Harbour", "\u2192 Harbour", false,
                `collection:${"a".repeat(54)}`), "\u2192 7 letters");
        check(failures, "but an own kind holding more than an id counts the row",
            Presented.timedShown("\u2192 Harbour House", "\u2192 Harbour House", false,
                "place:wifi:Harbour House"), "\u2192 13 letters");
        check(failures, "and a window's step, which holds its title, counts the row",
            Presented.timedShown("\u2192 Bank statement", "\u2192 Bank statement", false,
                "window:kitty:Bank statement"), "\u2192 14 letters");
        check(failures, "and a daemon's record keyed as a program counts the row",
            Presented.timedShown("\u2192 Slack", "\u2192 Slack", false, "row:program:slack"),
            "\u2192 5 letters");
        check(failures, "and a program's key with more past its id counts the row",
            Presented.timedShown("\u2192 Spotify", "\u2192 Spotify", false,
                "program:media:spotify"), "\u2192 7 letters");
        check(failures, "and a key said whole that's neither a program nor its own counts the row",
            Presented.timedShown("\u2192 Details", "\u2192 Details", false, "verb:details"),
            "\u2192 7 letters");
        check(failures, "and a step whose row has no key counts it",
            Presented.timedShown("\u2192 Harbour", "\u2192 Harbour", false, ""),
            "\u2192 7 letters");
        check(failures, "and a step is quoted whole while they're on, its key aside",
            Presented.timedShown("\u2192 Slack", "\u2192 Slack", true, "program:slack"),
            '"\u2192 Slack"');
        check(failures, "words typed in a row say the row by its kind with reports off",
            Presented.typedInSaid("door", "wifi:Harbour House", false),
            '4 letters typed in "wifi"');
        check(failures, "and both whole while they're on",
            Presented.typedInSaid("door", "wifi:Harbour House", true),
            '"door" typed in "wifi:Harbour House"');
        // A key listed before its places answered, and one answering after, say
        // what was typed as typedShown does: by its letters with reports off,
        // and quoted while they're on, so a quote typed can't end the line.
        check(failures, "a key listed without a place says its letters with reports off",
            Presented.listedWithoutSaid('door "x', ["wifi", "notices"], 8, false),
            "7 letters listed without wifi, notices, which hadn't answered in 8 ms");
        check(failures, "and its words quoted while they're on",
            Presented.listedWithoutSaid('door "x', ["wifi"], 8, true),
            '"door \\"x" listed without wifi, which hadn\'t answered in 8 ms');
        check(failures, "a place answering late says the key's letters with reports off",
            Presented.answeredLateSaid("wifi", 'door "x', { late: 23, waited: 8, whole: false }),
            "wifi answered 7 letters 23 ms after its key, past the 8 ms its list waited");
        check(failures, "and its words quoted while they're on",
            Presented.answeredLateSaid("wifi", 'door "x', { late: 23, waited: 8, whole: true }),
            'wifi answered "door \\"x" 23 ms after its key, past the 8 ms its list waited');
        check(failures, "a place whose ask was left says the key's letters with reports off",
            Presented.leftUnansweredSaid("wifi", 'door "x', { after: 23, whole: false }),
            "wifi left 7 letters unanswered, 23 ms after its key");
        check(failures, "and its words quoted while they're on",
            Presented.leftUnansweredSaid("wifi", 'door "x', { after: 23, whole: true }),
            'wifi left "door \\"x" unanswered, 23 ms after its key');
        // An act's key is said quoted whole, on or off, since a source or a
        // daemon wrote it, so a calendar's words in it can't end the line or
        // read as the launcher's own; only the launcher's word for no key is bare.
        check(failures, "an act's key is said by its verbs with reports off",
            ActsSaid.actShown("verb:calendar:no", false), '"verb:calendar:no"');
        check(failures, "but not a calendar's words",
            ActsSaid.actShown("verb:calendar:Standup with Dr Smith", false), '"verb:calendar"');
        check(failures, "and an act of another kind by its daemon's own words",
            ActsSaid.actShown("displays:night-light", false), '"displays:night-light"');
        check(failures, "but a window's by its app, as its row is",
            ActsSaid.actShown("window:Firefox:Inbox", false), '"window:Firefox"');
        check(failures, "and one with no title by its kind, even where its app is an act's word",
            ActsSaid.actShown("window:mail", false), '"window"');
        check(failures, "and a record's by its kind, whatever its network's name is shaped as",
            ActsSaid.actShown("row:wifi:network:eduroam", false), '"wifi"');
        check(failures, "and a daemon's own act no further than its act",
            ActsSaid.actShown("displays:sleep:eduroam", false), '"displays:sleep"');
        check(failures, "and a key of one word, which may be a record's name, as a row, bare",
            ActsSaid.actShown("eduroam", false), "row");
        check(failures, "as is an act with no key", ActsSaid.actShown(undefined, false), "row");
        check(failures, "on as off", ActsSaid.actShown(undefined, true), "row");
        check(failures, "and one whose second part is a name, not an act, by its kind alone",
            ActsSaid.actShown("wifi:eduroam", false), '"wifi"');
        check(failures, "but by its kind where what follows isn't an act, as a person's name",
            ActsSaid.actShown("person:ada", false), '"person"');
        check(failures, "and a verb no further than keyShown says it",
            ActsSaid.actShown("verb:notice:offer:reply-alice", false), '"verb:notice:offer"');
        check(failures, "and the launcher's own whole",
            ActsSaid.actShown("place:Programs", false), '"place:Programs"');
        check(failures, "and whole while they're on",
            ActsSaid.actShown("verb:wifi-join", true), '"verb:wifi-join"');
        check(failures, "its line breaks and quotes escaped",
            ActsSaid.actShown('verb:calendar:a "b"\nlauncher: x', true),
            '"verb:calendar:a \\"b\\"\\nlauncher: x"');
        check(failures, "but an own kind's key holding a line break by its kind alone",
            ActsSaid.actShown("place:x\nlauncher: y", false), '"place"');
        // A refusal's code, which its line says whole, quoted as a key is,
        // and bare only the launcher's own words for none.
        const refusing = { error: { code: "refused", refused: "WrongPassword" } };
        check(failures, "a refusal says the daemon's own reason first",
            ActsSaid.codeShown(refusing), '"WrongPassword"');
        check(failures, "and its code where it gives none",
            ActsSaid.codeShown({ error: { code: 'go"ne\n' } }), '"go\\"ne\\n"');
        check(failures, "and that it gave none", ActsSaid.codeShown({}), "no code");
        // A refusal that came after the line was done, as the : line's
        // journal says it once Joel has typed on.
        const unread = ActsSaid.codeShown({ error: { code: "unread" } });
        check(failures, "a late refusal says its code and how many letters with reports off",
            ActsSaid.refusalShown("couldn't dim Harbour", unread, false), '"unread", 20 letters');
        check(failures, "or the letters alone where no code came with it",
            ActsSaid.refusalShown("couldn't dim Harbour", "", false), "20 letters");
        check(failures, "and its code and words quoted while they're on",
            ActsSaid.refusalShown("no\nlauncher: x", unread, true),
            '"unread", "no\\nlauncher: x"');
        check(failures, "or its words alone where no code came with them",
            ActsSaid.refusalShown("no", "", true), '"no"');
        check(failures, "or that no answer came", ActsSaid.codeShown(null), "no answer");
        // A daemon's error says its codes whole, being no one's words, and
        // its words by how many letters, since they can name a row.
        const busy = { code: "busy", refused: "WrongPassword", said: "Harbour is busy", at: 2 };
        check(failures, "a daemon's error keeps its codes and numbers with reports off",
            ActsSaid.errorShown(busy, false),
            '{"code":"busy","refused":"WrongPassword","said":"15 letters","at":2}');
        check(failures, "and says a field holding more by its JSON's letters",
            ActsSaid.errorShown({ code: "x", detail: { name: "Harbour" } }, false),
            '{"code":"x","detail":"18 letters"}');
        check(failures, "and an error that's words alone by how many letters",
            ActsSaid.errorShown("couldn't join Harbour", false), '"21 letters"');
        check(failures, "and is whole while they're on",
            ActsSaid.errorShown(busy, true), JSON.stringify(busy));
        check(failures, "its line ends that JSON leaves raw escaped",
            ActsSaid.errorShown({ said: "a\u2028launcher: b" }, true),
            '{"said":"a\\u2028launcher: b"}');
        // A program holding a power profile names itself, so with reports
        // off its id is said as a window's app is.
        check(failures, "a program's id is said whole with reports off where it's an app's name",
            Presented.appShown("org.gnome.Software", false), '"org.gnome.Software"');
        check(failures, "but as app where it's words of its own",
            Presented.appShown("Backing up Harbour", false), "app");
        check(failures, "or nothing", Presented.appShown(undefined, false), "app");
        check(failures, "and whole while they're on",
            Presented.appShown("Backing up Harbour", true), '"Backing up Harbour"');
        check(failures, "its line breaks escaped, so an id can't forge a line",
            Presented.appShown("a\nlauncher: b", true), '"a\\nlauncher: b"');
        // A link from outside is a page's words, so its line says whom it
        // named by kind and how many letters with reports off.
        check(failures, "a link's session is said by its kind and letters with reports off",
            ActsSaid.whomShown({ to: "session", address: "LISTEN" }, false),
            "session, 6 letters");
        check(failures, "as is a name the launcher holds nobody by, a network's among them",
            ActsSaid.whomShown({ to: "none", said: "Harbour" }, false), "none, 7 letters");
        check(failures, "and the void by its kind alone, naming nothing",
            ActsSaid.whomShown({ to: "void" }, false), "void");
        check(failures, "and whole while they're on, its line breaks escaped",
            ActsSaid.whomShown({ to: "none", said: "a\u2028launcher: b" }, true),
            '{"to":"none","said":"a\\u2028launcher: b"}');
        // New work a link offers names the session it's from, as talking to one does.
        check(failures, "new work's session is said by its letters with reports off",
            ActsSaid.whenceShown("LISTEN", false), "from a session, 6 letters");
        check(failures, "and whole while they're on",
            ActsSaid.whenceShown("LISTEN", true), 'from "LISTEN"');
        // Sprouting.js gives only a session address, but this line says
        // what it's given, so one with a break can't forge another.
        check(failures, "and its line breaks escaped, so a session's can't forge a line",
            ActsSaid.whenceShown("A\nB", true), 'from "A\\nB"');
        check(failures, "and the breaks JSON leaves bare escaped too",
            ActsSaid.whenceShown("A\u2028launcher: B", true), 'from "A\\u2028launcher: B"');
        check(failures, "and one naming no session here as that with reports off",
            ActsSaid.whenceShown(undefined, false), "from no session here");
        check(failures, "and on", ActsSaid.whenceShown(undefined, true), "from no session here");
        // A walk's rows are named by sources, so with reports off each is
        // said by its kind, as a drawer's row is.
        const walked = [{ name: "Networks", key: "place:networks" },
            { name: "Harbour House", key: "wifi:Harbour House" }, { name: "Join" }];
        check(failures, "a walk's rows are said by their kinds with reports off",
            ActsSaid.pathShown(walked, false), '"place:networks \u203a wifi \u203a answer"');
        check(failures, "and quoted whole while they're on, so a name can't forge a line",
            ActsSaid.pathShown([{ name: "a\nlauncher: b" }], true), '"a\\nlauncher: b"');
        check(failures, "and a key of the launcher's kinds holding a line break by its kind",
            ActsSaid.pathShown([{ key: "place:a\nlauncher: b" }], false), '"place"');
        // The shell's own failure may quote what it failed on.
        check(failures, "the shell's failure is said by its kind with reports off",
            ActsSaid.failureShown(new SyntaxError("Unexpected token Harbour"), false),
            "SyntaxError");
        check(failures, "and a thrown word that isn't one by its letters",
            ActsSaid.failureShown("Harbour", false), "7 letters");
        check(failures, "and whole while they're on, its line breaks escaped",
            ActsSaid.failureShown(new Error("a\nlauncher: b"), true),
            '"Error: a\\nlauncher: b"');
        // Joel's drawers took a median 54 ms on the 60 Hz screen and 33 on
        // the 120 Hz panel (2026-11-17), and his day's median followed
        // which he worked on. Each says its screen last, as keys do, so
        // what reads the words before it still reads them.
        const dockedScreen = { screen: "DP-4", refresh: 1000 / 59.997 };
        check(failures, "a drawer says the screen it was shown on, last",
            Presented.drawerSaid(Object.assign({}, drawer, dockedScreen)),
            'launcher: drawer for "agent:Y2YBTS" presented 90 ms from the key: a median '
            + "50 ms before it followed, 10 until its frame began and 30 from its "
            + "frame's start, the frame after; on DP-4 at 60 Hz");
        check(failures, "and after when it came in its key's own frame",
            Presented.drawerSaid(Object.assign({ came: Pacing.drawerCame(true) }, drawer,
                dockedScreen)).endsWith("in the key's frame; on DP-4 at 60 Hz"), true);
        check(failures, "and the close says each place's own",
            Presented.drawersSaid([Object.assign({}, drawer, dockedScreen),
                { key: "agent:KP0L6A", place: "agents", from: 2000, at: 2040 },
                { key: "program:kitty", place: "programs", from: 0, at: 30, screen: "eDP-1",
                    refresh: 1000 / 120 }]).join("\n"),
            "launcher: 2 drawers in agents presented a median 40 ms from the key, the "
            + "slowest 90 ms, the p99 90 ms, 1 within 50 ms: a median 50 ms before it "
            + "followed, 10 until its frame began and 30 from its frame's start; "
            + "on DP-4 at 60 Hz\n"
            + "launcher: 1 drawer in programs presented a median 30 ms from the key, the "
            + "slowest 30 ms, the p99 30 ms, 1 within 50 ms; on eDP-1 at 120 Hz");

        // Joel's drawers spent 45 to 48 ms from their frame's start to the
        // screen whatever they held, keys 12 to 34 and changes 6 to 12, and
        // nothing said whether the shell's swap or niri took it (KP0L6A,
        // 2026-11-12). Where the render thread timed the frame's swap, that
        // part is said to the swap and after it, over those it timed.
        check(failures, "a drawer says its frame's time to its swap and after it",
            Presented.drawerSaid(Object.assign({ swapped: 1064 }, drawer)),
            'launcher: drawer for "agent:Y2YBTS" presented 90 ms from the key: a median '
            + "50 ms before it followed, 10 until its frame began and 30 from its "
            + "frame's start (4 to its swap and 26 after it), the frame after");
        const swapped = Presented.drawersSaid([
            Object.assign({ swapped: 1062 }, drawer),
            { key: "agent:KP0L6A", place: "agents", from: 2000, followed: 2010, begun: 2020,
                swapped: 2030, at: 2040 },
            { key: "agent:16V6F4", place: "agents", from: 3000, followed: 3005, begun: 3010,
                swapped: null, at: 3045 }]);
        check(failures, "and at the close over those whose swap was timed", swapped.join("\n"),
            "launcher: 3 drawers in agents presented a median 45 ms from the key, the slowest "
            + "90 ms, the p99 90 ms, 2 within 50 ms: a median 10 ms before it followed, 10 "
            + "until its frame began and 30 from its frame's start (2 to its swap and 10 "
            + "after it)");
        check(failures, "as keys say theirs",
            Presented.keysSaid("presented", [Object.assign({ swapped: 82 }, keys[0]),
                keys[1], Object.assign({ swapped: 2020 }, keys[2])], true),
            "launcher: 3 keys presented a median 100 ms from the key, the slowest 300 ms, "
            + "the p99 300 ms, 1 within 50 ms: a median 10 ms before the shell heard it, "
            + "20 in the shell and 20 from its frame's start (2 to its swap and 18 after it)");
        const panel = { screen: "eDP-1", refresh: 1000 / 120 };
        check(failures, "and the screen they were on after all of it",
            Presented.keysSaid("presented", [Object.assign({ swapped: 82 }, keys[0], panel),
                Object.assign({}, keys[1], panel),
                Object.assign({ swapped: 2020 }, keys[2], panel)], true),
            "launcher: 3 keys presented a median 100 ms from the key, the slowest 300 ms, "
            + "the p99 300 ms, 1 within 50 ms: a median 10 ms before the shell heard it, "
            + "20 in the shell and 20 from its frame's start (2 to its swap and 18 after it); "
            + "on eDP-1 at 120 Hz");
        // As the launcher keeps them (keyPresented): a swap it didn't time
        // is null, one not reached 0 (frame-presentation.patch), and every
        // key says whether niri timed its press. A press's fraction is when
        // the shell handled it, so 1000.7 is said as niri stamped it, 1000.
        const clocked = [Object.assign({ swapped: 2020.04, stamped: true, later: 0 }, keys[2]),
            Object.assign({ swapped: null, stamped: true, later: 0 }, keys[1], { from: 1000.7 }),
            Object.assign({ swapped: 82.36, stamped: true, later: 0 }, keys[0])];
        check(failures, "each key says its press in whole ms, its swap and screen to a tenth",
            Presented.keysClockSaid(clocked),
            "launcher: 3 keys shown, each pressed, swapped and shown in monotonic ms: "
            + "0 82.4 100.0; "
            + "1000 - 1050.0; 2000 2020.0 2300.0");
        check(failures, "an untimed press, a swap not reached and a later frame are said",
            Presented.keysClockSaid([Object.assign({}, clocked[2], { stamped: false }),
                Object.assign({}, clocked[1], { swapped: 0, later: 1 }),
                Object.assign({}, clocked[0], { later: 2 })]),
            "launcher: 3 keys shown, each pressed, swapped and shown in monotonic ms: "
            + "- 82.4 100.0; 1000 - 1050.0, 1 frame of the shell's after its own; "
            + "2000 2020.0 2300.0, 2 frames of the shell's after its own");
        // How the launcher reads a key's record and the frame niri answered.
        const clockOf = (key, answered) => JSON.stringify(Presented.keyClockOf(key, answered));
        check(failures, "a key niri answered on its own frame, or a later one, says how many on",
            [clockOf({ frame: 7, stamped: true }, 7), clockOf({ frame: 7, stamped: true }, 9)]
                .join(" "),
            '{"stamped":true,"later":0} {"stamped":true,"later":2}');
        check(failures,
            "an untimed or unsaid press reads so, an unknown or earlier frame none later",
            [clockOf({ frame: 7, stamped: false }, 8), clockOf({}, 9),
                clockOf({ frame: 9, stamped: true }, 8)].join(" "),
            '{"stamped":false,"later":1} {"stamped":false,"later":0} {"stamped":true,"later":0}');
        check(failures, "and no keys say nothing of their clock", Presented.keysClockSaid([]), "");

        // Joel's openings waited a median 6 frames at 120 Hz for niri after
        // their GPU work was done (2026-11-15). Presentation times lie on the
        // vblanks, so the frames from the swap are counted back from the one
        // niri showed it at.
        const frame = { swapped: 1000, refresh: 8.333 };
        check(failures, "an opening says the frames from its swap to the screen",
            Presented.shownSaid(frame, 1022.6),
            "; 3 frames at 120 Hz from its swap to the screen"
            + " (swapped 1000.0, shown 1022.6 monotonic ms)");
        check(failures, "niri at the next vblank says one frame",
            Presented.shownSaid(frame, 1008.3),
            "; 1 frame at 120 Hz from its swap to the screen"
            + " (swapped 1000.0, shown 1008.3 monotonic ms)");
        // Said to a tenth of a ms, so it lines up with niri's log of its asks.
        check(failures, "and its swap and vblank in monotonic ms, to a tenth",
            Presented.shownSaid({ swapped: 123456.789, refresh: 8.333 }, 123481.04),
            "; 3 frames at 120 Hz from its swap to the screen"
            + " (swapped 123456.8, shown 123481.0 monotonic ms)");
        check(failures, "and counts at its own refresh",
            Presented.shownSaid({ swapped: 1000, refresh: 16.667 }, 1040),
            "; 3 frames at 60 Hz from its swap to the screen"
            + " (swapped 1000.0, shown 1040.0 monotonic ms)");
        check(failures, "and nothing where niri gave no refresh",
            Presented.shownSaid({ swapped: 1000 }, 1030), "");
        check(failures, "nor where the frame's swap wasn't timed",
            Presented.shownSaid({ refresh: 8.333 }, 1030), "");
    }

    // Joel's closing at 14:36 on 2026-11-11 made Sound's 111 rows and
    // Displays' 87 again for a change to one device or one screen, since a
    // collection was made whole once its source changed.
    function spotting(failures) {
        let makes = [];
        const make = thing => {
            makes.push(thing.key);
            return [`${thing.key}/scale`, `${thing.key}/refresh`];
        };
        const stampOf = thing => thing.stamp;
        const screens = [{ key: "left", stamp: "1x" }, { key: "right", stamp: "1x" }];
        const first = Spots.eachKept(undefined, screens, stampOf, make);
        check(failures, "the first making makes every thing", makes.join(), "left,right");
        check(failures, "and counts them", first.made, 2);
        check(failures, "its spots are each thing's, in order",
            Spots.spotsOf(screens, first.kept).join(),
            "left/scale,left/refresh,right/scale,right/refresh");

        makes = [];
        const moved = [{ key: "left", stamp: "1x" }, { key: "right", stamp: "1.5x" }];
        const second = Spots.eachKept(first.kept, moved, stampOf, make);
        check(failures, "a closing after one thing changed makes only it", makes.join(),
            "right");
        check(failures, "and keeps the other's spots as they were",
            second.kept.left === first.kept.left, true);

        makes = [];
        const gone = Spots.eachKept(second.kept, [moved[0]], stampOf, make);
        check(failures, "a thing gone makes nothing", makes.length, 0);
        check(failures, "and is let go", Object.keys(gone.kept).join(), "left");

        makes = [];
        Spots.eachKept(first.kept, screens, null, make);
        check(failures, "a source saying no stamp makes every thing, as before", makes.join(),
            "left,right");
        makes = [];
        Spots.eachKept(first.kept, [{ key: "left", stamp: null }], stampOf, make);
        check(failures, "and so does a thing whose stamp is null", makes.join(), "left");
    }

    // Battery's Health was unfound from the root for a whole opening where
    // the machine daemon first answered after the spots were made (the
    // net's goes-places runs, 6 to 9 Dec 2026): a place its source had said
    // nothing of stayed as it was made, empty, until the next closing.
    function owing(failures) {
        let asked = [];
        const said = ids => id => {
            asked.push(id);
            return ids.includes(id);
        };
        const power = { from: "power", id: "power", unsaid: true };
        const heat = { from: "heat", id: "heat", unsaid: false };
        check(failures, "a place unsaid at its making is late once it can be made",
            Spots.late(power, said(["power"])), true);
        check(failures, "and not while it still can't", Spots.late(power, said([])), false);
        asked = [];
        check(failures, "one that was made is never late",
            Spots.late(heat, said(["heat"])), false);
        check(failures, "and isn't read to say so", asked.length, 0);
        check(failures, "nor is one never made at all",
            Spots.late(undefined, said(["power"])), false);

        const pieces = [heat, power];
        check(failures, "its source answering leaves the spots owed",
            Spots.owed(pieces, "power", said(["power", "heat"])), true);
        check(failures, "another's answer owes nothing, though its place could be made",
            Spots.owed(pieces, "heat", said(["power", "heat"])), false);
        check(failures, "nor does its own while the place can't be made yet",
            Spots.owed(pieces, "power", said(["heat"])), false);
        check(failures, "nor one with no place kept",
            Spots.owed(pieces, "networks", said(["power"])), false);

        // The shell's first making and an opening's due one were let pass
        // unweighed: asked whether any stood before whether one was under
        // way, an answer during either was dropped.
        const can = said(["power", "heat"]);
        const during = (under, stands) => Spots.owes({ under, stands }, pieces, "power", can);
        check(failures, "an answer during a making is weighed after it, the first and a"
            + " due one too", [during(true, true), during(true, false)].join(), "after,after");
        check(failures, "one after a making that stands is owed now", during(false, true),
            "now");
        check(failures, "and one before any, or with one due, is left to that making",
            during(false, false), "no");
        check(failures, "as is one that owes nothing",
            Spots.owes({ under: false, stands: true }, pieces, "heat", can), "no");
    }

    // Joel's windows changes waited up to 190 ms in the shell while his
    // opening's sources woke, each behind another source's refresh a few
    // milliseconds dear, for the rest of a quarter second (2026-11-12,
    // 10:16 and 10:17); one that came alone took 13. The wait after a
    // refresh is three times what the last three cost, their median, so
    // the shell spends about a third of its time refreshing at most, and
    // never more than the pace. Sound's changes, which come from no key,
    // waited 58 ms after 12 ms refreshes and 255 after one dear one
    // (2026-11-12, 17:30 and 17:50).
    function costing(failures) {
        const every = 250;
        const cheap = Pacing.costed(Pacing.took(1000, Pacing.rested()), 8);
        const soon = Pacing.heard(cheap, 1020, every);
        check(failures, "a change after a cheap refresh waits three times its cost",
            soon.pace.due, 1024);
        check(failures, "and one past that is taken at once",
            Pacing.heard(cheap, 1025, every).now, true);
        const costs = ms => ms.reduce((pace, cost, at) =>
            Pacing.costed(Pacing.took(1000 + at * 300, pace), cost), Pacing.rested());
        const stalled = costs([8, 8, 80]);
        check(failures, "one dear refresh among cheap ones doesn't hold the next change long",
            Pacing.heard(stalled, stalled.at + 10, every).pace.due, stalled.at + 24);
        const dearer = costs([8, 80, 80]);
        check(failures, "but two of the last three dear do",
            Pacing.heard(dearer, dearer.at + 10, every).pace.due, dearer.at + 240);
        const past = costs([80, 80, 8, 8]);
        check(failures, "and only the last three count",
            Pacing.heard(past, past.at + 10, every).pace.due, past.at + 24);
        const dear = Pacing.costed(Pacing.took(1000, Pacing.rested()), 100);
        check(failures, "one after a dear refresh waits no more than the pace",
            Pacing.heard(dear, 1100, every).pace.due, 1250);
        const tiny = Pacing.costed(Pacing.took(1000, Pacing.rested()), 1);
        check(failures, "nor less than a frame, which would draw only the second",
            Pacing.heard(tiny, 1005, every).pace.due, 1016);
        check(failures, "a refresh keeps the last one's cost until its own is known",
            Pacing.took(2000, cheap).cost, 8);
        check(failures, "as does the timer ringing", Pacing.rang(soon.pace).cost, 8);
        check(failures, "a pace whose cost isn't known yet waits the whole pace",
            Pacing.heard(Pacing.took(1000, Pacing.rested()), 1100, every).pace.due, 1250);

        // A source changing every 2 ms for 3 s, as Slack's answers did, the
        // shell hearing nothing while it refreshes.
        const storm = cost => {
            let pace = Pacing.rested();
            let busy = 0;
            let spent = 0;
            let refreshes = 0;
            const refresh = at => {
                pace = Pacing.costed(Pacing.took(at, pace), cost);
                spent += cost;
                refreshes += 1;
                busy = at + cost;
            };
            for (let now = 1000; now < 4000; now += 2) {
                if (now < busy)
                    continue;
                if (pace.due !== null && pace.due <= now) {
                    pace = Pacing.rang(pace);
                    refresh(now);
                    continue;
                }
                const heard = Pacing.heard(pace, now, every);
                pace = heard.pace;
                if (heard.now)
                    refresh(now);
            }
            return { share: spent / 3000, each: 3000 / refreshes };
        };
        const cheapStorm = storm(10);
        check(failures, "a storm of cheap changes spends at most a third refreshing",
            cheapStorm.share <= 1 / 3 + 0.01, true);
        check(failures, "and shows them many times a second", cheapStorm.each <= 60, true);
        check(failures, "a storm of dear ones refreshes at most four times a second",
            storm(100).each >= every, true);
    }

    // y's flash is timed from the frame that draws it, a turn after the
    // frame, and only the newest yank's frame starts it, so an earlier yank
    // still waiting can't end a later flash before it's drawn (2026-11-18).
    function flashing(failures) {
        const turn = [];
        const frame = [];
        const drain = queue => {
            for (const then of queue.splice(0))
                then();
        };
        const started = [];
        let yanks = 0;
        const yank = () => {
            const at = ++yanks;
            Flash.fromItsFrame(then => turn.push(then), then => frame.push(then),
                () => at === yanks, () => started.push(at));
        };
        yank();
        check(failures, "a yank asks for no frame until its turn ends", frame.length, 0);
        drain(turn);
        check(failures, "its turn's end asks for its frame", frame.length, 1);
        drain(turn);
        drain(turn);
        check(failures, "turns alone start nothing before its frame", started.join(), "");
        drain(frame);
        check(failures, "nor does its frame, only the turn after", started.join(), "");
        drain(turn);
        check(failures, "the turn after its frame starts it", started.join(), "1");
        yank();
        drain(turn);
        drain(frame);
        yank();
        drain(turn);
        check(failures, "a yank between a frame and the turn after keeps that frame's flash"
            + " from starting", started.join(), "1");
        drain(frame);
        drain(turn);
        check(failures, "and only the newest yank's frame starts it", started.join(), "1,3");
    }

    // A drawer comes in its key's own frame where its kind made in under
    // 13 ms of late and no key is held, decided before it's made, never by
    // timing it in the frame; otherwise the frame after, so the highlight
    // never waits long on it (VKCF3Z, 2026-11-12, d4c660a6; Y2YBTS,
    // 2026-11-16, from Joel's For You drawers made in 4 to 7 ms; BXNMUC,
    // 2026-11-26, from his on, collection and notice drawers made in 7 to
    // 8, among his drawers coming the frame after, 32% of which came
    // within 50 ms of the key).
    function drawers(failures) {
        check(failures, "a kind not yet made comes the frame after",
            Pacing.drawerJoinsKey({}, "home", false), false);
        let made = {};
        for (const making of [1, 2, 1])
            made = Pacing.drawerMade(made, "home", making);
        check(failures, "one whose kind makes in a millisecond or two comes in the key's frame",
            Pacing.drawerJoinsKey(made, "home", false), true);
        check(failures, "never while a key is held",
            Pacing.drawerJoinsKey(made, "home", true), false);
        check(failures, "another kind is decided by its own makings",
            Pacing.drawerJoinsKey(made, "agents", false), false);
        // For You's drawers made in 4 to 7 ms on Joel's machine, and 71 of
        // his 74 drawers on 16 November came the frame after, a median of
        // 72 ms from the key against his keys' 43.
        // Its rows' keys all begin on:, so they're one kind.
        const forYou = Pacing.drawerKind("on:waitingOnYou", { key: "on:waiting:want:KQL3KB" });
        let looks = {};
        for (const making of [6, 5, 7, 4])
            looks = Pacing.drawerMade(looks, forYou, making);
        check(failures, "one made in 4 to 7 ms, as For You's are, comes in the key's frame",
            Pacing.drawerJoinsKey(looks, forYou, false), true);
        // The line falls at 13: a median under it, from on's 8 to 12.5,
        // comes in the key's frame, and one at 13 the frame after.
        check(failures, "a median of 8 ms, as on's drawers were made in, comes in the key's frame",
            Pacing.drawerJoinsKey({ on: [7, 8, 9] }, "on", false), true);
        check(failures, "as does a median of 12.5 ms",
            Pacing.drawerJoinsKey({ near: [12, 13] }, "near", false), true);
        check(failures, "and a median of 13 ms the frame after",
            Pacing.drawerJoinsKey({ dear: [13, 13, 13] }, "dear", false), false);
        // A place's rows are of many kinds: home's people and commands make
        // theirs in a millisecond, its programs' in 10 to 114, so one of
        // Slack's came in its key's frame after 49 ms making (2026-11-12).
        const person = { key: "person:ana@example.org" };
        const program = { key: "program:slack" };
        let home = {};
        for (const making of [0, 1, 0])
            home = Pacing.drawerMade(home, Pacing.drawerKind("home", person), making);
        check(failures, "a place's rows are kinds of their own",
            Pacing.drawerKind("home", person) === Pacing.drawerKind("home", program), false);
        check(failures, "so a program's first drawer at home comes the frame after",
            Pacing.drawerJoinsKey(home, Pacing.drawerKind("home", program), false), false);
        home = Pacing.drawerMade(home, Pacing.drawerKind("home", program), 49);
        check(failures, "as does one whose own were dear",
            Pacing.drawerJoinsKey(home, Pacing.drawerKind("home", program), false), false);
        check(failures, "while a person's still comes in the key's frame",
            Pacing.drawerJoinsKey(home, Pacing.drawerKind("home", person), false), true);
        check(failures, "and one place's kind isn't another's",
            Pacing.drawerKind("home", program) === Pacing.drawerKind("applications", program),
            false);
        check(failures, "a row with no key is its place's",
            Pacing.drawerKind("home", {}), "home");
        for (const making of [13, 14, 13, 15])
            made = Pacing.drawerMade(made, "home", making);
        check(failures, "one whose kind's median reaches 13 ms comes the frame after",
            Pacing.drawerJoinsKey(made, "home", false), false);
        for (let at = 0; at < 8; at++)
            made = Pacing.drawerMade(made, "home", 1);
        check(failures, "only its last eight count", made.home.length, 8);
        check(failures, "so a kind grown cheap comes in the key's frame again",
            Pacing.drawerJoinsKey(made, "home", false), true);
        const before = { home: [1] };
        Pacing.drawerMade(before, "home", 5);
        check(failures, "what was kept is left as it was", before.home.length, 1);
        check(failures, "its journal line says which it took",
            [true, false].map(joined => Pacing.drawerCame(joined)).join("; "),
            "in the key's frame; the frame after");
        resting(failures);
        kept(failures);
    }

    // The makings are kept across the shell's restarts, which emptied them:
    // Wi-Fi's drawers made in a median of 6 ms, yet 5 of the 6 from a key
    // came the frame after (F8TT8O, 2026-11-18).
    function kept(failures) {
        const wifi = Pacing.drawerKind("Network", { key: "wifi:harbour" });
        let made = {};
        for (const making of [6, 5, 7])
            made = Pacing.drawerMade(made, wifi, making);
        const read = Makings.read(JSON.stringify(made));
        check(failures, "a kind made cheaply before a restart comes in the key's frame after it",
            Pacing.drawerJoinsKey(read, wifi, false), true);
        check(failures, "text that isn't JSON can't be read",
            Makings.read("{\"Network wifi\": [6,"), null);
        check(failures, "an empty file keeps none and is no fault",
            JSON.stringify(Makings.read("")), "{}");
        check(failures, "nor a list in place of the kinds", Makings.read("[6, 5]"), null);
        check(failures, "nor a file past what's read",
            Makings.read(JSON.stringify({ home: [1], pad: "x".repeat(70000) })), null);
        // A kind named as every object's own is left out, rather than
        // throwing as it's read and losing every good kind with it.
        const named = Makings.read(
            "{\"__proto__\": [1], \"constructor\": [2], \"toString\": [3], \"home\": [4]}");
        check(failures, "a kind named as an object's own is left out",
            JSON.stringify(named), JSON.stringify({ home: [4] }));
        const odd = Makings.read(JSON.stringify({
            home: [1, "2", -3, null, 2],
            broken: "7",
            none: []
        }));
        check(failures, "only a kind's times in ms are kept", JSON.stringify(odd.home), "[1,2]");
        check(failures, "and a kind with none is no kind", Object.keys(odd).join(","), "home");
        const many = Makings.read(JSON.stringify({ home: [9, 9, 9, 9, 9, 1, 1, 1, 1, 1] }));
        check(failures, "a kind keeps its last eight", JSON.stringify(many.home),
            "[9,9,9,1,1,1,1,1]");
        // This shell's own come after what the file kept, as they're newer.
        const before = { home: [20, 20] };
        const joined = Makings.joined(before, { home: [1, 1, 1], agents: [3] });
        check(failures, "what this shell made follows what was kept",
            JSON.stringify(joined), JSON.stringify({ home: [20, 20, 1, 1, 1], agents: [3] }));
        check(failures, "and neither is changed", before.home.length, 2);
    }

    // A drawer a letter brought waits until the letters rest, longer than
    // the 100 to 150 ms Joel types them apart, so the next letter never
    // waits behind it: "calend" waited 272 ms behind Google Calendar's
    // first (2026-11-13, 06:14).
    function resting(failures) {
        const rest = Pacing.lettersRest();
        check(failures, "the rest outlasts the gap between Joel's letters", rest > 150, true);
        check(failures, "a letter just typed is still coming",
            Pacing.lettersComing(1000, 1000 + 150), true);
        check(failures, "until the rest has passed",
            Pacing.lettersComing(1000, 1000 + rest), false);
        check(failures, "and none are once an arrow has moved",
            Pacing.lettersComing(0, 100), false);
        check(failures, "its line says how long it rested, apart from its making",
            Pacing.drawerCame(false, 163.4), "after resting 163 ms for the letters");
        check(failures, "one that never rested says its frame as before",
            Pacing.drawerCame(true, 0), "in the key's frame");
        // Only a dear kind rests: on 17 November, 20 of Joel's 47 drawers
        // from 23:04 rested a median 166 ms before they followed, against 3
        // to 8 ms for the rest, though agents' drawers made in a median 4.
        check(failures, "a kind not yet made rests for the letters",
            Pacing.drawerRestsForLetters({}, "agent"), true);
        check(failures, "as does a dear one, as Google Calendar's first was",
            Pacing.drawerRestsForLetters({ program: [134, 12] }, "program"), true);
        check(failures, "while a cheap one follows its letter",
            Pacing.drawerRestsForLetters({ agent: [4, 3, 5] }, "agent"), false);
        check(failures, "as does one made in 8 ms, as on's drawers are, rather than resting",
            Pacing.drawerRestsForLetters({ on: [7, 8, 9] }, "on"), false);
        check(failures, "as does one at a median of 12.5 ms, under the key's line",
            Pacing.drawerRestsForLetters({ near: [12, 13] }, "near"), false);
        check(failures, "and one at the line a drawer joins its key's frame under rests",
            Pacing.drawerRestsForLetters({ agent: [13, 13, 13] }, "agent"), true);
        check(failures, "its line says it followed its letter",
            Pacing.drawerCame(false, 0, true), "the frame after its letter");
    }

    // A For You drawer said it was presented 785660 ms from its key, and
    // another 392870 (Joel's journal, 27 November): the key kept while a
    // drawer served apart was awaited timed one that came minutes on, or
    // in a later opening. A drawer is timed only from a key of its own
    // opening, pressed shortly before.
    function drawersFromTheirKeys(failures) {
        check(failures, "a drawer a round trip after its key is timed from it",
            Presented.drawerKeyed(1000, 0, 1071), 1000);
        check(failures, "and one just inside the bound still is",
            Presented.drawerKeyed(1000, 0, 10999), 1000);
        check(failures, "but one made as long after its key as the bound isn't",
            Presented.drawerKeyed(1000, 0, 11000), 0);
        check(failures, "nor one minutes on in the same opening",
            Presented.drawerKeyed(1000, 0, 393870), 0);
        check(failures, "nor one whose key was pressed before the launcher last shut",
            Presented.drawerKeyed(1000, 1500, 2000), 0);
        check(failures, "nor one no key brought", Presented.drawerKeyed(0, 0, 50), 0);
        check(failures, "a key pressed since the launcher shut times its drawer",
            Presented.drawerKeyed(2000, 1500, 2060), 2000);
    }

    // What an opening keeps of its own work as it runs, as the launcher
    // hands it its clock (Launcher.qml's openLap, openSplit and
    // settlingSpan): kept openings named "kept card's rows" a lap set off
    // from one line, so its parts are said apart (2026-12-02).
    function lapping(failures) {
        const laps = Laps.begun(10);
        Laps.lap(laps, "asking", 15);
        Laps.split(laps, "rows' ids", 18, 24);
        Laps.lap(laps, "kept card's rows", 40);
        Laps.split(laps, "rows' ids", 42, 45);
        Laps.lap(laps, "asking", 50);
        check(failures, "each lap runs from where the last stopped, a name's laps added",
            laps.parts.asking, 12);
        check(failures, "a part said apart has its own time, a name's parts added",
            laps.parts["rows' ids"], 9);
        check(failures, "a part said apart is taken out of its lap",
            laps.parts["kept card's rows"], 19);
        const unkept = Laps.begun(-1);
        Laps.lap(unkept, "asking", 15);
        Laps.split(unkept, "rows' ids", 18, 24);
        check(failures, "laps not kept say nothing", Object.keys(unkept.parts).length, 0);

        // Its settling hears each work as it ends, the inner before the
        // one it ran in, and keeps work that ran past it.
        const settling = Laps.settlingBegun(100);
        Laps.heard(settling, "Applications opening", 110, 160);
        Laps.heard(settling, "opening", 100, 180);
        Laps.heard(settling, "searching", 190, 240);
        check(failures, "a settling says its work once each, and its part of what ran past",
            Laps.settlingSaid(settling, 200),
            " (Applications opening 50, opening 30, searching 10, 10 unnamed)");
        Laps.heard(null, "opening", 100, 180);
        check(failures, "a settling not heard says nothing", Laps.settlingSaid(null, 200), "");
    }

    function run() {
        const failures = [];
        const every = 250;
        drawers(failures);
        drawersFromTheirKeys(failures);
        drawnApart(failures);
        chordBefore(failures);
        openingShownFirst(failures);
        openingDroppedAsks(failures);
        waitingDroppedAsks(failures);
        openingPresentedOwn(failures);

        const first = Pacing.heard(Pacing.rested(), 1000, every);
        check(failures, "the first change is taken at once", first.now, true);
        const begun = Pacing.took(1000);

        const soon = Pacing.heard(begun, 1100, every);
        check(failures, "one a tenth of a second after waits", soon.now, false);
        check(failures, "until a pace after the last refresh began", soon.pace.due, 1250);

        const more = Pacing.heard(soon.pace, 1200, every);
        check(failures, "another while one waits joins it", more.now, false);
        check(failures, "and is due when the first was", more.pace.due, 1250);

        const rung = Pacing.rang(more.pace);
        check(failures, "once the timer rings nothing waits", rung.due, null);
        const late = Pacing.heard(Pacing.took(1250), 1600, every);
        check(failures, "a change a pace after the last refresh is taken at once", late.now,
            true);

        // The net's draws-still run at core 5a9d3fa6 saw two refreshes 37 ms
        // apart: its timer rang late under load, a second source's change
        // past the pace was taken at once beside it, and the timer, still
        // set, rang 37 ms after that for the next. A refresh taken another
        // way, as a key's own change or a daemon's answer is, takes the one
        // that waited with it.
        const waiting = Pacing.heard(Pacing.took(1000), 1100, every);
        check(failures, "one waits", waiting.pace.due, 1250);
        const elsewhere = Pacing.took(1356);
        check(failures, "a refresh taken while one waits takes the one that waited",
            elsewhere.due, null);
        const next = Pacing.heard(elsewhere, 1393, every);
        check(failures, "so the next change waits a pace from it", next.pace.due, 1606);

        // A key, or an act's refresh, is drawn by a frame begun after it: a
        // step just after Escape was timed by Escape's frame, under way as
        // its handler ran (keeps-pace under load, 2026-11-10).
        const typed = Pacing.refreshedActs(Pacing.unframed(), ["step"]);
        check(failures, "a swap of a frame begun before a key isn't the key's",
            Pacing.frameSwapped(typed).shown.length, 0);
        const drawing = Pacing.frameBegun(typed);
        check(failures, "a frame begun after it draws it",
            Pacing.frameSwapped(drawing).shown.join(), "step");
        const another = Pacing.refreshedActs(drawing, ["letter"]);
        const swapped = Pacing.frameSwapped(another);
        check(failures, "a key typed while that frame is drawn isn't drawn by it",
            swapped.shown.join(), "step");
        check(failures, "but waits for the next", swapped.acts.waiting.join(), "letter");
        check(failures, "which nothing yet draws", swapped.acts.framing.length, 0);

        // A change just after a key that acted is its own, shown at once;
        // one just after a key that only moved is no key's, and waits on the
        // pace, since Now's change each second and Agents' every few were
        // made again on Joel's arrows (Joel, 2026-11-08: "weird lag can
        // happen").
        const within = 50;
        check(failures, "a change 10 ms after an act is its own",
            Pacing.keyed(10, false, within, true), true);
        check(failures, "a change 10 ms after an arrow is no key's",
            Pacing.keyed(10, true, within, true), false);
        check(failures, "nor one 60 ms after an act",
            Pacing.keyed(60, false, within, true), false);
        // Only a place on screen as it changes is a key's: Runs changing
        // just after a key in Emoji, with none of its rows shown, was timed
        // as that key's act, and its refresh, drawing nothing, waited 631 ms
        // for a frame something else drew (Joel's journal, 2026-11-11).
        check(failures, "a change to a place not shown is no key's",
            Pacing.keyed(10, false, within, false), false);

        // Counted from the key's work done, not its press, so a handler
        // slowed past `within` before it acts keeps the change it made.
        check(failures, "a change within a key's work comes no time after it",
            Pacing.sinceKey(1080, 1000, 900), 0);
        check(failures, "so a slow handler's act is its own",
            Pacing.keyed(Pacing.sinceKey(1080, 1000, 900), false, within, true), true);
        check(failures, "one after the work is timed from its end",
            Pacing.sinceKey(1090, 1000, 1070), 20);
        check(failures, "and one long after it is no key's",
            Pacing.keyed(Pacing.sinceKey(1200, 1000, 1070), false, within, true), false);

        // A slow act's line says where its time went, each span once, so
        // the 534 ms the old line left out (agents, 595 ms, Joel's journal,
        // 14 Nov 09:39) is read as the key's work, the change's wait for
        // its turn, or the collector.
        const act = { key: "Return", name: "agents", by: "the shell", heard: 1000,
            at: 1002, done: 1534, begun: 1534, collected: 40 };
        check(failures, "a slow act says the key, quoted, its work, its turn and the collector",
            Pacing.actSaid(act, 1595, 1530, 440),
            "launcher: what \"Return\" changed in agents took 595 ms to its frame: its work "
            + "took 530 ms; the shell told it 2 ms after the key, its turn came 532 ms "
            + "later, its refresh began 0 ms after that and was drawn 61 ms after it; "
            + "the collector ran 400 ms of the 595");
        check(failures, "a key named by nothing is a key",
            Pacing.actSaid(Object.assign({}, act, { key: "" }), 1595, 1530, 40)
                .startsWith("launcher: what a key changed in agents took 595 ms"), true);
        check(failures, "a letter he typed is said whole as JSON says it, never as a word of "
            + "the launcher's",
            Pacing.actSaid(Object.assign({}, act, { key: "\"" }), 1595, 1530, 40)
                .startsWith("launcher: what \"\\\"\" changed in agents took 595 ms"), true);
        check(failures, "and one that says what moved ends with it",
            Pacing.actSaid(Object.assign({}, act, { why: "its rows" }), 1595, 1530, 440)
                .endsWith("the collector ran 400 ms of the 595; what moved: its rows"), true);

        // What moved for a keyed act names each telling for its key, so
        // the For You case drawn as Return's act now and then (16 Nov)
        // says whether Now's rows moved, Now said so outright, or the
        // launcher refreshed it itself.
        check(failures, "a source's own word is what moved",
            Pacing.movedFor("", "its rows", undefined, 0), "its rows");
        check(failures, "the launcher's refresh names what for",
            Pacing.movedFor("", "", "a row taken back", 0), "a row taken back");
        check(failures, "and neither is one said outright",
            Pacing.movedFor("", "", undefined, 0), "said outright, no rows compared");
        const outright = Pacing.movedFor("", "", undefined, 0);
        check(failures, "a later telling through its rows follows, with when",
            Pacing.movedFor(outright, "its own rows as it stepped", undefined, 12.4),
            "said outright, no rows compared, then its own rows as it stepped 12 ms on");
        const twice = Pacing.movedFor(outright, "its rows", undefined, 3);
        check(failures, "and one said already isn't said again",
            Pacing.movedFor(twice, "its rows", undefined, 9), twice);
        check(failures, "nor the first again",
            Pacing.movedFor(twice, "", undefined, 9), twice);

        costing(failures);
        framing(failures);
        framingKeys(failures);
        waitingGone(failures);
        pressing(failures);
        presenting(failures);
        wanting(failures);
        waking(failures);
        wakeTurns(failures);
        naming(failures);
        opening(failures);
        lapping(failures);
        felt(failures);
        weighing(failures);
        weighingPlaces(failures);
        spotting(failures);
        owing(failures);
        flashing(failures);

        for (const failure of failures)
            console.warn(failure);
        Qt.exit(failures.length === 0 ? 0 : 1);
    }
}
