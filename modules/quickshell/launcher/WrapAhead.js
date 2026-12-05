// Which of Agents' rows a frame wraps ahead of the key that would pay for
// them, a few a frame, and how the run of frames is said once it ends.
// Wrapped all in the one frame after home was drawn, the rows that moved
// while the launcher was shut held 20 to 86 ms of eight of Joel's openings
// (his journal, 2026-12-03 and 04). Agents.qml gives the ways a run asks
// the launcher and makes a row; nothing here makes one or reads a clock, so
// a case steps the frames itself and holds counts.
.pragma library

// How many rows a frame wraps: the tree's took 0.12 to 0.30 ms each and the
// top level's 0.20 to 0.39 with 170 sessions laid, on a machine Joel's is
// about three and a half times slower than (2026-12-05), so eight keep a
// frame's share near what ReadyRows makes ahead a turn.
const EACH = 8;

// The tree's keys still to wrap, all but those `done`, which are wrapped or
// can't be yet: a session's before any fold's, since a fold wraps the
// members it holds that aren't yet, which would be a frame's whole count
// and more.
function owed(keys, done, fold) {
    const rows = keys.filter(key => !done(key));
    return rows.filter(key => !fold(key)).concat(rows.filter(key => fold(key)));
}

// One frame's share of what's owed: at most `most` taken from the lists in
// their order, each list's own in `now`, and whether any is left. Asked
// again each frame of what's owed then, so a row a placing let go since is
// taken once more and none wrapped is taken twice.
function sliced(lists, most) {
    let room = Math.max(1, most);
    const now = lists.map(list => {
        const took = list.slice(0, room);
        room -= took.length;
        return took;
    });
    return { now, more: lists.some((list, at) => list.length > now[at].length) };
}

// A run of frames not begun: whether its next frame is asked, who asked for
// it, and how many rows each frame wrapped.
function none() {
    return { asked: false, shown: false, typing: false, counts: [] };
}

// What a frame of `run` still wraps, asked as it begins: the tree's rows
// while Agents is shown or home is, and the closed orchestrators' and the
// top level's (`home`) only at home, where typing finds them; null once
// neither who asked still stands, the launcher shut or gone elsewhere.
function still(run, shown, home) {
    const typing = run.typing && home;
    return typing || (run.shown && shown) ? { home: typing } : null;
}

// Asks a run for `way`, "shown" as a placing does while Agents is shown or
// "typing" as an opening at home does. One run serves both: asked while
// its next frame waits, it only notes who asked, so a placing or an opening
// mid-run begins no second and nothing again from the top. A run begun is
// begun anew, so one a throwing row ended leaves nothing behind it.
function ask(run, way, ways) {
    if (!run.asked) {
        Object.assign(run, none());
    }
    run[way] = true;
    if (run.asked) {
        return;
    }
    run.asked = true;
    ways.soon();
}

// One frame of a run, with the launcher's `ways`: `shown()` and `home()`
// say whether who asked still stands, `owed(home)` gives the lists owed now,
// `wrap(now)` wraps a frame's share of each, `soon()` asks the next frame
// and `ended(said, counts, left)` hears the run's end. The run ends with
// the rest left once nobody who asked stands, and whole with the frame that
// takes the last row owed.
function frame(run, ways, most) {
    run.asked = false;
    const wraps = still(run, ways.shown(), ways.home());
    if (wraps === null) {
        ways.ended(said(run.counts, most, true), run.counts, true);
        return;
    }
    const slice = sliced(ways.owed(wraps.home), most);
    ways.wrap(slice.now);
    const rows = slice.now.reduce((sum, each) => sum + each.length, 0);
    if (rows > 0) {
        run.counts.push(rows);
    }
    if (!slice.more) {
        ways.ended(said(run.counts, most, false), run.counts, false);
        return;
    }
    run.asked = true;
    ways.soon();
}

// How a run is said in the journal, null where it wrapped nothing: the rows
// and frames it took, and with `left` true that it stopped as the launcher
// shut or left what asked for it, the rest left to the key.
function said(counts, most, left) {
    const rows = counts.reduce((sum, count) => sum + count, 0);
    if (rows === 0) {
        return null;
    }
    const frames = counts.length === 1 ? "1 frame" : `${counts.length} frames`;
    const wrapped = rows === 1 ? "1 row" : `${rows} rows`;
    return `agents wrapped ${wrapped} ahead in ${frames}, at most ${most} a frame`
        + (left ? ", the rest left as the launcher moved on" : "");
}
