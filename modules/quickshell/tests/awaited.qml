// What a search does about the answers it waits for, run in Qt's own
// JavaScript engine, the one the shell runs it in. The
// `the-launcher-holds-a-key-for-its-answers` check copies
// modules/quickshell/launcher/Awaited.js, with what it imports, into
// launcher/, tests/lib/Expect.js, tests/lib/Beside.js and the launcher's
// own source, as launcher-view.txt, beside this file, and runs it
// offscreen. A key typed and Return pressed inside the few milliseconds a
// key is held can't be timed on niri, so each case here is the state
// Launcher.qml's searchNow finds as a key or a setter comes.
import QtQuick
import "Beside.js" as Beside
import "Expect.js" as Expect
import "launcher/Awaited.js" as Awaited

QtObject {
    // A case that doesn't hold throws, and ends the test as a failure.
    Component.onCompleted: Expect.run(cases)

    // A key as Launcher.qml's keysDue holds it, named by what it typed.
    function key(text) {
        return { text: text, began: 0 };
    }

    // The sources a search waits on, counted as they're asked.
    property int asked: 0
    function waitingOn(sources) {
        return () => {
            asked += 1;
            return sources;
        };
    }
    readonly property var notices: ["notices"]

    // The launcher as a search comes, with none of its keys searched yet
    // (`due`), the key held for answers or null, whether typing asked, and
    // whether a question is open.
    function at(due, held, typing, asking) {
        return { due: due, held: held, typing: typing, asking: asking };
    }

    // What's shown is listed again under the words listed last, which a
    // held key's aren't yet. The window is the key's few milliseconds, so
    // what the launcher does in it is read from its own source, which the
    // check copies beside this file: each place that lists the words
    // listed last asks first whether it may, and there are no others. A
    // source's answer asked again out at the top makes the rows again by
    // another road, composing them with no search, and asks the same.
    function listedAgain() {
        Expect.same("with no key held what's shown is listed again; with one held, never",
            [Awaited.listsAgain(null), Awaited.listsAgain({ text: "fo", sources: [] }),
                Awaited.listsAgain({ text: "fo", sources: notices })], [true, false, false]);
        const view = Beside.viewed(Qt.resolvedUrl("launcher-view.txt"));
        const asks = "if (!Awaited.listsAgain(answersAwaited)) return;";
        Expect.same("the launcher's source lists nothing again under a held key: reshow asks"
            + " before it reads a row, a late answer's taking in before it lists either way",
            [view.includes(`function reshow(count, ordered) { ${asks} const was =`),
                view.includes(`${asks} if (fresh && !holdingRows) search(typed); else reshow(`)],
            [true, true]);
        Expect.same("and lists the words listed last nowhere but in those two",
            view.split("search(typed)").length - 1, 2);
        const drawsNothing = "{ updateDrawn(place, false, refreshedAt); return; }";
        Expect.same("an answer asked again out at the top makes no rows again under a held key,"
            + " and is let go as one that showed nothing new",
            view.includes(`if (!Awaited.listsAgain(answersAwaited)) ${drawsNothing} const at =`
                + " current; steadying = true; try { compose(false); }"), true);
        Expect.same("and rows are composed with no search nowhere but there",
            view.split("compose(false)").length - 1, 1);
    }

    function cases() {
        listedAgain();
        const fo = { due: [key("f"), key("o")], hold: notices };

        Expect.same("a key whose search awaits an answer is held",
            Awaited.next(at([key("f")], null, true, false), waitingOn(notices)),
            { hold: notices, due: [key("f")] });
        Expect.same("a key none waits on is searched at once",
            Awaited.next(at([key("f")], null, true, false), waitingOn([])),
            { due: [key("f")], waited: null });

        // A held key's bound runs out after the launcher closes only when a
        // closing lands inside its few milliseconds, which niri can't time.
        const ran = { text: "fo", sources: notices, began: 5, due: [key("f")] };
        Expect.same("a wait run out while open leaves its key late for its sources",
            Awaited.lateOf(ran, true), { text: "fo", sources: notices, began: 5 });
        Expect.same("a wait run out after a closing leaves nothing late",
            Awaited.lateOf(ran, false), null);

        // Typed over a held key, the held one's search is dropped, and its
        // key timed by the search of the one typed over it.
        Expect.same("a key typed while one is held holds both, searching neither",
            Awaited.next(at([key("r")], fo, true, false), waitingOn(notices)),
            { hold: notices, due: [key("f"), key("o"), key("r")] });
        Expect.same("a key typed over a held one with nothing to wait on searches now",
            Awaited.next(at([key("r")], fo, true, false), waitingOn([])),
            { due: [key("f"), key("o"), key("r")], waited: null });

        // Return, or anything else that reads what was found, searches the
        // held key at once, what has answered and no more.
        Expect.same("Return while a key is held searches it now, ending its wait",
            Awaited.next(at([], fo, false, false), waitingOn(notices)),
            { due: [key("f"), key("o")], waited: fo });
        Expect.same("Return with keys unsearched searches them without holding",
            Awaited.next(at([key("f")], null, false, false), waitingOn(notices)),
            { due: [key("f")], waited: null });

        // Nothing due and nothing held, nothing is searched; a turn's end
        // with nothing new typed leaves the held key waiting.
        const before = asked;
        Expect.same("nothing typed and nothing held searches nothing",
            Awaited.next(at([], null, false, false), waitingOn(notices)), null);
        Expect.same("a turn ending with nothing new leaves the held key held",
            Awaited.next(at([], fo, true, false), waitingOn(notices)), null);
        Expect.same("a question open waits on no answer",
            Awaited.next(at([key("y")], null, true, true), waitingOn(notices)),
            { due: [key("y")], waited: null });
        Expect.expect("the sources are asked only when a key could be held",
            asked === before, `asked ${asked - before} times`);

        // Who a key waits on, at home, inside a place and inside a row of
        // one. Each source, and a row that finds what's typed itself, says
        // whether what's typed awaits its answer, and keeps what it heard.
        const source = (name, waits) => {
            const one = { name, heard: [] };
            one.awaits = text => {
                one.heard.push(text);
                return waits;
            };
            return one;
        };
        const names = found => found.map(one => one.name);
        const [slow, quick, emoji, outer] = [source("notices", true), source("files", false),
            source("emoji", false), source("desktop", true)];
        const silent = { name: "calculator" };
        const home = [slow, quick, silent];
        Expect.same("at home one letter waits on none, and none is asked",
            [Awaited.awaitedOf([], home, "f "), slow.heard], [[], []]);
        Expect.same("at home two letters wait on each source that says so",
            [names(Awaited.awaitedOf([], home, "fo")), slow.heard, quick.heard],
            [["notices"], ["fo"], ["fo"]]);
        Expect.same("inside a place a key waits on the place's own source alone, one letter too",
            [names(Awaited.awaitedOf([{ row: { from: outer } }], home, "f")), slow.heard.length],
            [["desktop"], 1]);
        Expect.same("and on none where the place's search doesn't wait",
            Awaited.awaitedOf([{ row: { from: quick } }], home, "f"), []);
        // A group of Emoji: the row says whether what's typed in it waits,
        // and the source waited on is its place's, the one that says when
        // the answer came (foundMore). Waited on another, the answer ended
        // no hold, and every key in a group waited its whole bound.
        const group = waits => source("smileys", waits);
        const waiting = group(true);
        const inGroup = [{ row: { from: outer } }, { row: { from: emoji } }, { row: waiting }];
        Expect.same("inside a row that says it waits, the key waits on its place's source",
            [Awaited.awaitedOf(inGroup, home, "g")[0] === emoji, waiting.heard, emoji.heard],
            [true, ["g"], []]);
        Expect.same("the deepest step's source is the place held",
            [Awaited.deepestSource(inGroup) === emoji, Awaited.deepestSource([])], [true, null]);
        Expect.same("a row that waits on nothing holds no key",
            Awaited.awaitedOf([{ row: { from: emoji } }, { row: group(false) }], home, "g"), []);
        Expect.same("nor does a row that finds what's typed and says nothing of waiting",
            Awaited.awaitedOf([{ row: { from: emoji } }, { row: { finds: () => [] } }], home,
                "g"), []);
        const placeless = group(true);
        Expect.same("a row with no place above it isn't asked, as none would say it's answered",
            [Awaited.awaitedOf([{ row: placeless }], home, "g"), placeless.heard], [[], []]);
        const sourced = Object.assign(group(true), { from: quick });
        Expect.same("a row with a source of its own is its source's to say",
            [Awaited.awaitedOf([{ row: sourced }], home, "g"), sourced.heard], [[], []]);

        // What an answer does about the key held and the key listed late.
        const lateG = { text: "g", sources: [emoji], began: 100 };
        Expect.same("an answer with no key held or late does nothing",
            Awaited.answerTakes(null, null, emoji), { late: null, lateLeft: null,
                waiting: null });
        Expect.same("a late key's source answering says it, and its mark is let go",
            Awaited.answerTakes(null, lateG, emoji), { late: { text: "g", began: 100 },
                lateLeft: null, waiting: null });
        Expect.same("another source's answer leaves the mark standing",
            Awaited.answerTakes(null, lateG, slow).lateLeft === lateG, true);
        const lateTwo = { text: "fo", sources: [slow, emoji], began: 7 };
        Expect.same("one of two late sources answering leaves the other late",
            Awaited.answerTakes(null, lateTwo, slow).lateLeft, { text: "fo", sources: [emoji],
                began: 7 });
        // The late key typed over and the next one's answer come inside
        // its hold: the mark stood, and a later answer was said late by
        // all the time since.
        const heldGr = { text: "gr", sources: [emoji] };
        Expect.same("an answer ending the next key's hold lets the late key's mark go too",
            Awaited.answerTakes(heldGr, lateG, emoji), { late: { text: "g", began: 100 },
                lateLeft: null, waiting: [] });
        Expect.same("a held key waits on, less the source that answered",
            Awaited.answerTakes({ text: "fo", sources: [slow, emoji] }, null, slow).waiting,
            [emoji]);
        Expect.same("an answer from a source the held key doesn't wait on changes nothing",
            Awaited.answerTakes(heldGr, null, slow), { late: null, lateLeft: null,
                waiting: null });

        // What the end of an ask let go does about the marked key: dropped
        // as it came, it's late to it; never come, its daemon gone or
        // refusing it, it's late for nothing and the key's ask is left.
        Expect.same("an answer dropped as it came is late to the marked key",
            Awaited.droppedTakes(lateG, emoji, true), { late: { text: "g", began: 100 },
                left: null, lateLeft: null });
        Expect.same("one of two late sources' answers dropped as it came leaves the other late",
            Awaited.droppedTakes(lateTwo, slow, true), { late: { text: "fo", began: 7 },
                left: null, lateLeft: { text: "fo", sources: [emoji], began: 7 } });
        Expect.same("one let go that never came is late for nothing: the marked key's is left",
            Awaited.droppedTakes(lateG, emoji, false), { late: null,
                left: { text: "g", began: 100 }, lateLeft: null });
        Expect.same("one of two late sources' asks let go that never came leaves the other late",
            Awaited.droppedTakes(lateTwo, slow, false), { late: null,
                left: { text: "fo", began: 7 },
                lateLeft: { text: "fo", sources: [emoji], began: 7 } });
        Expect.same("one let go that never came with no key marked does nothing",
            Awaited.droppedTakes(null, emoji, false), { late: null, left: null,
                lateLeft: null });
        // A key held waits on its own ask, never on one let go, so neither
        // end of one says what it waits on: said, a refusal of an older ask
        // listed a key whose own answer was still coming.
        Expect.same("an ask let go, come or not, says nothing of what a held key waits on",
            [true, false].map(came => "waiting" in Awaited.droppedTakes(lateG, emoji, came)),
            [false, false]);

        // What an ask left unanswered does about them, its daemon gone or
        // refusing with the ask for what's typed awaited: it's late for
        // nothing, the marked key's ask is left, and a held key waits on
        // that source no longer.
        Expect.same("an ask left is late for nothing: the marked key's is left, the held key let go",
            Awaited.leftTakes(heldGr, lateG, emoji), { left: { text: "g", began: 100 },
                lateLeft: null, waiting: [] });
        Expect.same("one left with no key marked or held does nothing",
            Awaited.leftTakes(null, null, emoji), { left: null, lateLeft: null,
                waiting: null });
        Expect.same("another source's going leaves the mark standing and the held key waiting",
            [Awaited.leftTakes(heldGr, lateG, slow).lateLeft === lateG,
                Awaited.leftTakes(heldGr, lateG, slow).waiting], [true, null]);
        // A daemon gone inside a key's hold finds no mark yet: the key is let go of
        // that source there, or its bound ran out, marked it late for a source with
        // nothing on its way, and the hello's answer was said late by the restart.
        Expect.same("a key held for two sources, one gone unmarked, waits on the other alone",
            Awaited.leftTakes({ text: "fo", sources: [slow, emoji] }, null, emoji),
            { left: null, lateLeft: null, waiting: [slow] });

        // What either ending does next about the held key: listed once it
        // waits on none, never before, and nothing where none is held. The
        // launcher's handler does only what this says.
        const heldTwo = { text: "fo", sources: [slow, emoji] };
        const lastGone = Awaited.answerTakes(heldGr, null, emoji).waiting;
        Expect.same("the last source a held key waits on answering lists it",
            Awaited.heldTakes(heldGr, lastGone), { held: true, sources: [], lists: true });
        Expect.same("its ask left lists it the same",
            Awaited.heldTakes(heldGr, Awaited.leftTakes(heldGr, null, emoji).waiting),
            { held: true, sources: [], lists: true });
        Expect.same("one still to answer holds it, waiting on that one alone",
            Awaited.heldTakes(heldTwo, Awaited.answerTakes(heldTwo, null, slow).waiting),
            { held: true, sources: [emoji], lists: false });
        Expect.same("a source it doesn't wait on changes nothing of a key held",
            Awaited.heldTakes(heldGr, Awaited.answerTakes(heldGr, null, slow).waiting),
            { held: true, sources: null, lists: false });
        Expect.same("with no key held nothing is held or listed",
            [Awaited.heldTakes(null, null), Awaited.heldTakes(null, [])],
            [{ held: false, sources: null, lists: false },
                { held: false, sources: null, lists: false }]);

        // What the end of one of a source's asks says, several being out at once and
        // only the words searched last wanted: one wait is ended once.
        const endOf = (wanted, asked, out, told, came) =>
            Awaited.endSays({ wanted, asked, out, told }, came);
        Expect.same("the wanted words' answer is found, and spoken for",
            endOf("ab", "ab", 1, null, true), { says: "found", told: "ab" });
        Expect.same("their ask the daemon went from is left, and spoken for",
            endOf("ab", "ab", 0, null, false), { says: "left", told: "ab" });
        Expect.same("an ending for words typed over says nothing, an ask still out",
            [endOf("abc", "ab", 1, null, true), endOf("abc", "ab", 1, null, false)],
            [{ says: null, told: null }, { says: null, told: null }]);
        Expect.same("one for words typed back from, the last out, is dropped or left,"
            + " and speaks for the words wanted",
            [endOf("a", "ab", 0, null, true), endOf("a", "ab", 0, null, false)],
            [{ says: "dropped", told: "a" }, { says: "left", told: "a" }]);
        // An ask past its bound counts as out no longer, so its answer can come once
        // the last out has spoken: it says nothing, the wait ended once already.
        const spoken = endOf("a", "ab", 0, null, true).told;
        Expect.same("an ending come after the last out spoke says nothing more",
            [endOf("a", "abc", 0, spoken, true), endOf("a", "abc", 0, spoken, false)],
            [{ says: null, told: "a" }, { says: null, told: "a" }]);
        Expect.same("the last out says nothing once the wanted words' own ending spoke",
            [endOf("ab", "abc", 0, "ab", true), endOf("ab", "abc", 0, "ab", false)],
            [{ says: null, told: "ab" }, { says: null, told: "ab" }]);
        Expect.same("but speaks where an ending spoke for other words than those wanted now",
            endOf("a", "abc", 0, "ab", false), { says: "left", told: "a" });
        // The wanted words' own ending speaks though something spoke for them already:
        // an ask left says so with its ask out still, and its answer, come late, is
        // theirs all the same. Held here by no case, only a later one's count in the
        // shell's own run said so (a council, 2026-12-09).
        Expect.same("the wanted words' own ending speaks though one spoke for them already",
            [endOf("a", "a", 0, "a", true), endOf("a", "a", 0, "a", false),
                endOf("a", "a", 1, "a", true)],
            [{ says: "found", told: "a" }, { says: "left", told: "a" },
                { says: "found", told: "a" }]);

        // A key is counted from what the field read before it, a held key's
        // text too, though it isn't searched yet: from what was last
        // searched, the held key's letters were counted again, eight
        // letters for kitty's five (80ECO2, 2026-11-12).
        Expect.same("a key comes after the held one",
            Awaited.before(at([], { due: [key("ki")] }, true, false), "k"), "ki");
        Expect.same("or after the last one due",
            Awaited.before(at([key("kit")], { due: [key("ki")] }, true, false), "k"), "kit");
        Expect.same("or, with none, after what was searched",
            Awaited.before(at([], null, true, false), "k"), "k");

        // A wait its bound ended is said apart from the time past that
        // bound, when the shell's thread was busy with other work and its
        // timer couldn't fire: "ca" said 98 ms on answers against a bound
        // of 8, behind two drawers drawing (Y2YBTS, 2026-11-12, 15:46).
        const asked98 = { began: 1000 };
        Expect.same("a wait its bound ended late says how far past it",
            Awaited.waitedOf(asked98, 1098, 8, true), { waited: 98, behind: 90 });
        Expect.same("a wait its bound ended on time is behind nothing",
            Awaited.waitedOf(asked98, 1008, 8, true), { waited: 8, behind: 0 });
        Expect.same("a wait an answer ended is behind nothing, however long",
            Awaited.waitedOf(asked98, 1030, 8, false), { waited: 30, behind: 0 });

        // What held the shell's thread past the bound is named by the work
        // noted while the key was held, by the shell's own clock: Joel's
        // "mut" waited 77 ms on answers, 69 of it behind the shell's other
        // work, unnamed (RTOIMQ, 2026-11-17). Where two run at once, the
        // one begun last has the time, so none counts twice; the collector
        // is said of the whole wait, since it may run inside any of them.
        const held = { from: 1000, collected: 50 };
        const noted = [
            { name: "agents changing", from: 1000, to: 1012 },
            { name: "syncing", from: 1010, to: 1050 },
            { name: "laying out", from: 1050, to: 1080 }
        ];
        Expect.same("a wait past its bound names what ran past it, most first",
            Awaited.behindOn(held, { at: 1098, spans: noted, collected: 60 }, 8),
            "syncing 40, laying out 30, agents changing 2, 18 unnamed;"
                + " collecting 10 over the whole wait");
        Expect.same("work done before the bound isn't what the key waited behind,"
            + " nor a collector that took none",
            Awaited.behindOn(held, { at: 1098, collected: 50,
                spans: [{ name: "showing", from: 1000, to: 1008 }] }, 8),
            "90 unnamed");
        Expect.same("a wait ended on its bound names nothing",
            Awaited.behindOn(held, { at: 1008, spans: noted, collected: 60 }, 8), "");

        // A bound can end on the timer queued behind a frame's sync, ahead
        // of the call that notes it, as Pacing.feltFramed's frame then holds
        // it: begun, not yet heard to end.
        Expect.same("a sync not yet heard to end runs to the time asked, beside rows laid out",
            Awaited.frameOpen({ rows: { from: 30, to: 34 }, syncFrom: 20 }, 50), [
                { name: "syncing", from: 20, to: 50 }, { name: "laying out", from: 30, to: 34 }]);
        Expect.same("a frame all said has nothing open",
            Awaited.frameOpen({ rows: null, syncFrom: -1 }, 50), []);
        const syncing = { rows: null, syncFrom: 1010 };
        Expect.same("a sync still open when the bound fired is what the key waited behind",
            Awaited.heldFor({ began: 0, from: 1000, collected: 50, timedOut: true },
                { at: 1060, collected: 50, spans: Awaited.frameOpen(syncing, 1050) }, 8),
            { waited: 60, behind: 52, behindOn: "syncing 40, 12 unnamed" });
        Expect.same("a held key's open sync ends where its bound's timer fired",
            Awaited.heldOpen(syncing, { firedAt: 1050 }, 1060),
            [{ name: "syncing", from: 1010, to: 1050 }]);
        Expect.same("a held key all answered has its open sync run to the listing",
            Awaited.heldOpen(syncing, {}, 1060), [{ name: "syncing", from: 1010, to: 1060 }]);

        // A key typed over a held one, or an opening felt while a key is
        // held, goes on noting the frame in flight; one held with nothing
        // listening notes a fresh one.
        Expect.same("a hold begun while another listened keeps the frame in flight",
            Awaited.frameHeld(syncing, true), syncing);
        Expect.same("a hold begun with nothing listening notes a fresh frame",
            Awaited.frameHeld(syncing, false), { rows: null, syncFrom: -1 });

        // A held key's line is timed from when it was held by the shell's
        // clock, never the wall clock's, which reads another time: timed
        // apart, one said 2 ms behind and named 1 (the keys lab,
        // 2026-11-18).
        const late = { began: 1712000000000, from: 1000, collected: 50, timedOut: true };
        Expect.same("a key its bound ended says its wait and what held it, on one clock",
            Awaited.heldFor(late, { at: 1098, spans: noted, collected: 50 }, 8),
            { waited: 98, behind: 90, behindOn: "syncing 40, laying out 30, agents changing 2,"
                + " 18 unnamed" });
        // The shell's thread is said syncing from its frame's animating,
        // after its polish, to the sync letting it go, which holds its wait
        // for a render thread still drawing the frame before. The render
        // thread's own times say which, as "sta" said syncing 68 where its
        // frame's sync took 1 (Joel, 2026-11-18).
        const sta = [{ name: "syncing", from: 1338, to: 1406 }];
        const swapHeld = [{ frame: 7, synchronizing: 1328, synchronized: 1330, rendering: 1330,
            rendered: 1336, swapped: 1395 }, { frame: 8, synchronizing: 1398, synchronized: 1400,
            rendering: 1400, rendered: 1404, swapped: 1405 }];
        Expect.same("a sync behind the last frame's swap says it waited on the swap",
            Awaited.syncsSplit(sta, swapHeld), [
                { name: "waiting on the last swap", from: 1338, to: 1395 },
                { name: "before the sync", from: 1395, to: 1398 },
                { name: "the sync itself", from: 1398, to: 1400 },
                { name: "after the sync", from: 1400, to: 1406 }]);
        const renderHeld = [{ name: "syncing", from: 1338, to: 1380 }];
        Expect.same("a sync behind the last frame's render says it waited on the render",
            Awaited.syncsSplit(renderHeld, [
                { frame: 7, synchronizing: 1330, synchronized: 1335, rendering: 1335,
                    rendered: 1360, swapped: 1362 },
                { frame: 8, synchronizing: 1370, synchronized: 1372, rendering: 1372,
                    rendered: 1376, swapped: 1378 }]), [
                { name: "waiting on the last render", from: 1338, to: 1360 },
                { name: "waiting on the last swap", from: 1360, to: 1362 },
                { name: "before the sync", from: 1362, to: 1370 },
                { name: "the sync itself", from: 1370, to: 1372 },
                { name: "after the sync", from: 1372, to: 1380 }]);
        // On a loop rendering on the shell's thread, as in a sandbox, the
        // frame's own render and swap run inside the span, after its sync,
        // so they fall past the wait and are said with what came after.
        Expect.same("a frame's own render on the shell's thread, after its sync, is after it",
            Awaited.syncsSplit(renderHeld, [{ frame: 8, synchronizing: 1340,
                synchronized: 1342, rendering: 1342, rendered: 1360, swapped: 1375 }]), [
                { name: "before the sync", from: 1338, to: 1340 },
                { name: "the sync itself", from: 1340, to: 1342 },
                { name: "after the sync", from: 1342, to: 1380 }]);
        // The patch sets both sync times at once, so a sync with no end
        // is only a read gone wrong; it still doesn't take the rest.
        Expect.same("a sync with no end, which the patch never gives, takes none",
            Awaited.syncsSplit(renderHeld, [{ frame: 8, synchronizing: 1370,
                rendering: 1372, rendered: 1376, swapped: 1378 }]), [
                { name: "before the sync", from: 1338, to: 1370 },
                { name: "after the sync", from: 1370, to: 1380 }]);
        // A held key's span is cut at its bound, which can come before the
        // render thread says the sync ended.
        const pastSpan = [{ frame: 8, synchronizing: 1370, synchronized: 1390 }];
        Expect.same("a sync ending past its span is said only to the span's end",
            Awaited.syncsSplit(renderHeld, pastSpan), [
                { name: "before the sync", from: 1338, to: 1370 },
                { name: "the sync itself", from: 1370, to: 1380 }]);
        const atOpen = [{ frame: 8, synchronizing: 1338, synchronized: 1340 }];
        Expect.same("a sync taken as its span opens waited on nothing",
            Awaited.syncsSplit(renderHeld, atOpen), [
                { name: "the sync itself", from: 1338, to: 1340 },
                { name: "after the sync", from: 1340, to: 1380 }]);
        // A render wholly inside another's is said once, with the longer.
        const inside = [{ frame: 6, rendering: 1340, rendered: 1390, swapped: 1392 },
            { frame: 7, rendering: 1350, rendered: 1355, swapped: 1360 }, swapHeld[1]];
        Expect.same("a step wholly inside one already said isn't said again",
            Awaited.syncsSplit(sta, inside), [
                { name: "before the sync", from: 1338, to: 1340 },
                { name: "waiting on the last render", from: 1340, to: 1390 },
                { name: "waiting on the last swap", from: 1390, to: 1392 },
                { name: "before the sync", from: 1392, to: 1398 },
                { name: "the sync itself", from: 1398, to: 1400 },
                { name: "after the sync", from: 1400, to: 1406 }]);
        // A frame its window wasn't ready to render, or whose slot a newer
        // frame took, comes back with its number alone, so a sync whose own
        // frame has no times says what's left untimed.
        Expect.same("a sync whose own frame isn't timed says what nothing told apart",
            Awaited.syncsSplit(sta, [swapHeld[0], { frame: 8 }]), [
                { name: "waiting on the last swap", from: 1338, to: 1395 },
                { name: "untimed syncing", from: 1395, to: 1406 }]);
        // One render thread draws a frame at a time, so steps never cross;
        // given newest first, with a frame gone, one begun after the span
        // and steps that cross the span's start and each other anyway, each
        // millisecond is still said once, in order.
        const jumbled = [swapHeld[1], { frame: 10, synchronizing: 1410, synchronized: 1411,
            rendering: 1412, rendered: 1414, swapped: 1415 }, { frame: 9 },
            { frame: 6, synchronizing: 1290, synchronized: 1300, rendering: 1300,
                rendered: 1340, swapped: 1342 },
            { frame: 7, synchronizing: 1320, synchronized: 1322, rendering: 1341,
                rendered: 1390, swapped: 1395 }];
        Expect.same("frames out of order, gone or crossing are each said once, in order",
            Awaited.syncsSplit(sta, jumbled), [
                { name: "waiting on the last render", from: 1338, to: 1340 },
                { name: "waiting on the last swap", from: 1340, to: 1342 },
                { name: "waiting on the last render", from: 1342, to: 1390 },
                { name: "waiting on the last swap", from: 1390, to: 1395 },
                { name: "before the sync", from: 1395, to: 1398 },
                { name: "the sync itself", from: 1398, to: 1400 },
                { name: "after the sync", from: 1400, to: 1406 }]);
        const tiles = (span, parts) => parts.length > 0 && parts[0].from === span.from
            && parts[parts.length - 1].to === span.to
            && parts.every((part, at) => part.to > part.from
                && (at === 0 || part.from === parts[at - 1].to));
        Expect.same("a sync's parts cover it, end to end, each once",
            [Awaited.syncsSplit(sta, swapHeld), Awaited.syncsSplit(sta, jumbled),
                Awaited.syncsSplit(sta, [swapHeld[0]]), Awaited.syncsSplit(sta, [{ frame: 8 }]),
                Awaited.syncsSplit(sta, inside)]
                .map(parts => tiles(sta[0], parts)), [true, true, true, true, true]);
        Expect.same("a span cut before its sync ends is still covered once",
            [Awaited.syncsSplit(renderHeld, pastSpan), Awaited.syncsSplit(renderHeld, atOpen)]
                .map(parts => tiles(renderHeld[0], parts)), [true, true]);
        const others = [{ name: "laying out", from: 1300, to: 1320 }];
        Expect.same("work other than a sync is said as it was",
            Awaited.syncsSplit(others, swapHeld), others);
        Expect.same("a held key's line names the render thread's steps it waited behind",
            Awaited.behindSplit({ held: { from: 1330, timedOut: true, collected: 50 },
                listed: { at: 1407, spans: sta, collected: 50 } }, swapHeld, 8),
            "waiting on the last swap 57, after the sync 6, before the sync 3,"
                + " the sync itself 2, 1 unnamed");
        // A burst held over several frames syncs in each: one span's own
        // frame is the frame before of the next span, whose wait on its
        // swap is told apart there.
        const burst = [{ name: "syncing", from: 1338, to: 1350 },
            { name: "syncing", from: 1355, to: 1406 }];
        const burstFrames = [{ frame: 7, synchronizing: 1340, synchronized: 1342,
            rendering: 1342, rendered: 1350, swapped: 1395 }, swapHeld[1]];
        Expect.same("a burst's syncs each name their own frame and wait on the one before",
            Awaited.syncsSplit(burst, burstFrames), [
                { name: "before the sync", from: 1338, to: 1340 },
                { name: "the sync itself", from: 1340, to: 1342 },
                { name: "after the sync", from: 1342, to: 1350 },
                { name: "waiting on the last swap", from: 1355, to: 1395 },
                { name: "before the sync", from: 1395, to: 1398 },
                { name: "the sync itself", from: 1398, to: 1400 },
                { name: "after the sync", from: 1400, to: 1406 }]);
        Expect.same("a burst's line adds its syncs' parts by name",
            Awaited.behindSplit({ held: { from: 1330, timedOut: true, collected: 50 },
                listed: { at: 1407, spans: burst, collected: 50 } }, burstFrames, 8),
            "waiting on the last swap 40, after the sync 14, before the sync 5,"
                + " the sync itself 4, 6 unnamed");

        // FramePresentation keeps the last sixteen frames' times, none for
        // the newest while it's begun and not yet rendered, and none for a
        // frame whose slot a newer one took, whatever older frame answers.
        const kept = frame => frame >= 7 && frame <= 19 && frame !== 9
            ? { rendered: frame * 10 } : {};
        Expect.same("the frames read are those still timed, oldest first, to the first gone",
            Awaited.framesTimed(20, kept).map(frame => frame.frame),
            [10, 11, 12, 13, 14, 15, 16, 17, 18, 19]);
        Expect.same("only the newest untimed frame is passed over; the next ends the read",
            Awaited.framesTimed(21, kept), []);
        Expect.same("a read whose every frame answers ends at the ring's sixteen",
            Awaited.framesTimed(1000, frame => ({ rendered: frame })).length, 16);
        // While the newest is begun and not rendered, its slot still holds
        // the frame sixteen before it, which the read still reaches.
        const unrendered = Awaited.framesTimed(1000,
            frame => frame === 1000 ? {} : { rendered: frame });
        Expect.same("a newest frame not yet rendered leaves the ring's sixteen before it",
            [unrendered.length, unrendered[0].frame], [16, 984]);

        // A key typed before an earlier held key's frame is swapped keeps
        // the earlier one's wait for it.
        const first = { lists: 1 };
        const second = { lists: 2 };
        const both = Awaited.heldKept(Awaited.heldKept([], first, { held: 1 }), second,
            { held: 2 });
        Expect.same("a held key's wait is found by its own parts, and let go",
            [Awaited.heldDrawn(both, first).behind.held, Awaited.heldDrawn(both, first).kept
                .map(one => one.held)], [1, [2]]);
        Expect.same("a held key's wait is found behind an older one still kept",
            [Awaited.heldDrawn(both, second).behind.held, Awaited.heldDrawn(both, second).kept
                .map(one => one.held)], [2, [1]]);
        Expect.same("a key with no wait kept finds none, and keeps the rest",
            [Awaited.heldDrawn(both, { lists: 1 }).behind,
                Awaited.heldDrawn(both, { lists: 1 }).kept.length], [null, 2]);
        let many = [];
        for (let key = 0; key < 10; key++)
            many = Awaited.heldKept(many, { key }, { held: key });
        Expect.same("only the newest eight held keys' waits are kept",
            many.map(one => one.held), [2, 3, 4, 5, 6, 7, 8, 9]);

        // A source's one row at home, while its answer is asked and once it comes.
        const lat1990 = "cell:LAT1990";
        const lat1998 = "cell:LAT1998";
        Expect.same("a row that stands for an answer is kept as having stood, its own row",
            Awaited.stoodTakes(undefined, true, lat1990), { stood: lat1990, as: null });
        Expect.same("the answer's row takes the place of the one that stood for it",
            Awaited.stoodTakes(lat1990, false, lat1998), { stood: lat1990, as: lat1998 === lat1990
                ? null : lat1990 });
        Expect.same("said again, it still takes that place, by what stood at the key",
            Awaited.stoodTakes(lat1990, false, lat1998).as, lat1990);
        Expect.same("an answer that finds what stood for it is its own row",
            Awaited.stoodTakes(lat1990, false, lat1990), { stood: lat1990, as: null });
        Expect.same("an answer come inside the key's wait takes no row's place",
            Awaited.stoodTakes(undefined, false, lat1998), { stood: undefined, as: null });
        Expect.same("another row standing for the answer takes the first one's place",
            Awaited.stoodTakes(lat1990, true, lat1998), { stood: lat1990, as: lat1990 });
        const paired = row => row.steadyAs ?? row.key;
        const landed = { key: "agents:landed" };
        const stoodRow = { key: lat1990, stands: true };
        Expect.same("a row that stood goes once its source answers with nothing",
            Awaited.stoodLeft([landed, stoodRow], [landed], paired), [landed]);
        Expect.same("a row that stood stays for the answer's row to take its place",
            Awaited.stoodLeft([landed, stoodRow], [landed, { key: lat1998, steadyAs: lat1990 }],
                paired), [landed, stoodRow]);
        Expect.same("a row that stood stays while it still stands",
            Awaited.stoodLeft([stoodRow], [stoodRow], paired), [stoodRow]);
        const shown = [landed, { key: "gone", gone: true }];
        Expect.same("rows that never stood for an answer are left as they are, gone or not",
            Awaited.stoodLeft(shown, [], paired) === shown, true);

        Expect.same("a key its answers ended was behind nothing, whatever ran",
            Awaited.heldFor({ began: 1712000000000, from: 1000, collected: 50 },
                { at: 1030, spans: noted, collected: 60 }, 8), { waited: 30, behind: 0,
                behindOn: "" });
    }
}
