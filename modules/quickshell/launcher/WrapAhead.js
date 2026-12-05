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

// A list owed, worked out where it's given as what works it out.
function listed(list) {
    return typeof list === "function" ? list() : list;
}

// One frame's share of what's owed: at most `most` taken from the lists in
// their order, each list's own in `now`, and whether any is left. Asked
// again each frame of what's owed then, so while Agents' rows are seen a
// row a placing let go since is taken once more and none wrapped is taken
// twice (`frame` says what an unseen run is given). A list given as what
// works it out is worked out only once the lists before it left none, so a
// frame the tree's rows more than fill reads nothing of the lists after.
// No count, or one under a row, still takes a row, so a run always ends.
function sliced(lists, most) {
    let room = Math.max(1, most || 1);
    let more = false;
    const now = lists.map(list => {
        if (more) {
            return [];
        }
        const all = listed(list);
        const took = all.slice(0, room);
        room -= took.length;
        more = all.length > took.length;
        return took;
    });
    return { now, more };
}

// The fills that come once a kept opening's first frame is drawn: by that
// frame, once niri says it presented it, or once niri has said nothing of
// it for long enough (Launcher.qml's filled).
const DRAWN_FILLS = ["frame", "presented", "unpresented"];

// How the launcher stands as it opens, for the run it asks: "drawn" where
// home is on screen already, a kept opening filled (`filledBy`) once its
// first frame was drawn, and "undrawn" where the opening's own frame is
// still to come, one made whole (no fill, "") or filled by a key, a click
// or a share before that frame.
function opened(filledBy) {
    return DRAWN_FILLS.includes(filledBy) ? "drawn" : "undrawn";
}

// The addresses of the sessions held, in a map with no prototype, so no
// address reads as held by a name every object has. Only an address that
// is a string is, as a row is made from one by that test alone
// (Agents.qml's sessionAt): one that isn't would be owed every turn and
// never wrapped.
function addressed(sessions) {
    const here = Object.create(null);
    for (const session of sessions) {
        if (typeof session?.address === "string") {
            here[session.address] = true;
        }
    }
    return here;
}

// A run of turns not begun: whether its next turn is asked, who asked for
// it and how the launcher stood if its opening did (`opened`, "" for a
// placing), how many turns it ran, how many rows it owed as its first
// began, none yet, and which, each list's by name (`first`), how often
// it has taken each (`given`), and how many each turn wrapped and where
// it ran, a frame's number or "timer".
function none() {
    return { asked: false, shown: false, typing: false, opening: "", turns: 0, owed: -1,
        first: [], given: [], counts: [], at: [] };
}

// What a turn of `run` still wraps, asked as it begins: the tree's rows
// and the closed orchestrators' while Agents is shown or home is, and the
// top level's (`home`) only at home, where typing finds them; null once
// neither who asked still stands, the launcher shut or gone elsewhere.
// `seen` says Agents' rows are on screen, where a row told again is one
// Joel reads.
function still(run, shown, home) {
    const typing = run.typing && home;
    const seen = run.shown && shown;
    return typing || seen ? { home: typing, seen } : null;
}

// The names in a list owed, each a string, in a map with no prototype.
function named(list) {
    const names = Object.create(null);
    for (const name of list) {
        names[name] = true;
    }
    return names;
}

// How often a run hands a row out while nobody sees it: once as it was
// owed, and once more where it's told again, as an opening's catch-up
// tells the rows that moved in the last of the time it was shut, a frame
// after the run's first turn wrapped some from what it held (Agents.qml's
// shutPace). Left there, those went to the first letter.
const UNSEEN_MOST = 2;

// A list as a turn takes it while nobody sees Agents' rows, as at home:
// only what the run owed as it first read the list, each at most
// UNSEEN_MOST times. Each turn took "what is owed then", so a row a change
// told again mid-run was wrapped again however often and one that came
// was taken too: with 300 sessions changing every beat a run at home
// wrapped 706 rows for the 414 it owed, over 89 turns and some three
// seconds, under whatever key was held then (a VM of
// vm-desktop-launcher-keeps-up, 2026-12-05), where before these runs
// nothing was made at home for a change. A row that came since, or
// is told a third time, is left to the key that reads it, as all of them
// were, so a run ends in the turns its first rows need twice over,
// however the sessions change. Still worked out only where a turn
// reaches it, and a list the run first reads unseen, as the top level's
// is by one begun in Agents, is what it owed there from then.
function unseen(run, list, nth) {
    return () => {
        const all = listed(list);
        run.first[nth] = run.first[nth] ?? named(all);
        const given = run.given[nth] ?? Object.create(null);
        return all.filter(name => run.first[nth][name] && (given[name] ?? 0) < UNSEEN_MOST);
    };
}

// Counts what a turn took of each list, so an unseen turn of the run
// knows how often it has.
function handed(run, now) {
    now.forEach((each, nth) => {
        const given = run.given[nth] ?? Object.create(null);
        for (const name of each) {
            given[name] = (given[name] ?? 0) + 1;
        }
        run.given[nth] = given;
    });
}

// Asks a run for `way`, "shown" as a placing does while Agents is shown or
// "typing" as an opening at home does, `opening` how the launcher stands
// where its opening is what asks (`opened`) and nothing for a placing. One
// run serves both: asked while its next turn waits, it only notes who
// asked, so a placing or an opening mid-run begins no second and nothing
// again from the top. A run begun is begun anew, so one a throwing row
// ended leaves nothing behind it.
function ask(run, way, ways, opening) {
    if (!run.asked) {
        Object.assign(run, none(), { opening: opening || "" });
    }
    run[way] = true;
    if (run.asked) {
        return;
    }
    run.asked = true;
    later(run, ways);
}

// A run's turns asked for and run, none yet: each ask is a turn of its
// own.
function turns() {
    return { asked: 0, ran: 0 };
}

// The turn newly asked for.
function turned(taken) {
    taken.asked += 1;
    return taken.asked;
}

// Whether `turn` is still to run, noting that it now is: the last asked
// and not run, so a frame and the fallback beside it run a turn once
// between them, and a frame come after the fallback ran its turn, or after
// a later one was asked, runs nothing.
function due(taken, turn) {
    if (turn !== taken.asked || turn === taken.ran) {
        return false;
    }
    taken.ran = turn;
    return true;
}

// Asks a run's next turn of the launcher: of the frame it draws next
// (`ways.frame(then)`, `then` given the frame's times and then its number)
// and of the fallback beside it (`ways.wait(true)`), which stands in for a
// frame niri doesn't send and judges no time. Each ask is a turn of
// `ways.turns`, so the two run it once between them. The first turn of a
// run asked by an opening not yet drawn waits on its frame alone: that
// frame is the opening's own, which comes, and a fallback beside it would
// wrap rows before a slow opening drew home (89 ms to a first frame,
// Launcher.qml's wakeLater), the wait these frames are here to keep rows
// out of. An opening drawn already, as one kept is by the time it fills,
// has the fallback from its first turn: home is on screen, and the frame
// after a fill is the one niri held 6,962 ms. The fallback is asked
// first, so a frame run at once stops it.
function later(run, ways) {
    const turn = turned(ways.turns);
    ways.wait(!(run.opening === "undrawn" && run.turns === 0));
    ways.frame((...times) => turnDue(run, ways, turn, times[1]));
}

// Runs `turn` of a run where it's still due, `at` a frame's number or
// "timer": the fallback stopped, and the work felt (`ways.felt`) where an
// opening's stall can hold it.
function turnDue(run, ways, turn, at) {
    if (!due(ways.turns, turn)) {
        return;
    }
    ways.wait(false);
    ways.felt(() => frame(run, ways, at));
}

// The fallback's turn: the one last asked, where no frame ran it.
function timed(run, ways) {
    turnDue(run, ways, ways.turns.asked, "timer");
}

// The turns a run may take past twice what its rows need, for the rows
// placings bring while it runs.
const SPARE_TURNS = 8;

// How many turns a run that owed `rows` as it began may take, at `most` a
// turn: twice what they need and a few more. A run past it is handing out
// rows its wrapping leaves owed, and would turn for as long as home stood.
function bound(rows, most) {
    return 2 * Math.ceil(rows / Math.max(1, most || 1)) + SPARE_TURNS;
}

// One turn of a run, with the launcher's `ways`: `shown()` and `home()` say
// whether who asked still stands, `owed()` gives the lists owed now, those
// wrapped wherever Agents' rows are read (`shown`) and those only home
// reads (`home`), each row named by a string, `wrap(now)` wraps a turn's
// share of each, at most `most`, a list for each owed in their order, and
// `ended(said, run, left)` hears the run's end. While Agents' rows are
// seen a turn takes what is owed then; unseen, only what the run owed as
// it began, each twice at most (`unseen`). The run ends with the rest
// left once nobody
// who asked stands (`left` true) or once it has turned past its bound
// ("stuck"), and whole with the turn that takes the last row owed. Its
// first turn works out every list, to count what the run owes; each after
// it only the lists it has room for. Its next turn is no longer asked
// before anything here can throw, and asked again before the launcher
// is, which may run that turn at once.
function frame(run, ways, at) {
    run.asked = false;
    run.turns += 1;
    const wraps = still(run, ways.shown(), ways.home());
    if (wraps === null) {
        ways.ended(said(run, ways.most, true), run, true);
        return;
    }
    const owes = ways.owed();
    const every = owes.shown.concat(owes.home);
    let lists = wraps.home ? every : owes.shown;
    if (run.owed < 0) {
        lists = lists.map(listed);
        run.owed = lists.reduce((sum, list) => sum + list.length, 0);
        run.first = lists.map(named);
    }
    if (!wraps.seen) {
        lists = lists.map((list, nth) => unseen(run, list, nth));
    }
    if (run.turns > bound(run.owed, ways.most)) {
        ways.ended(said(run, ways.most, "stuck"), run, "stuck");
        return;
    }
    const slice = sliced(lists, ways.most);
    handed(run, slice.now);
    ways.wrap(slice.now.concat(every.slice(slice.now.length).map(() => [])));
    const rows = slice.now.reduce((sum, each) => sum + each.length, 0);
    if (rows > 0) {
        run.counts.push(rows);
        run.at.push(at ?? "?");
    }
    if (!slice.more) {
        ways.ended(said(run, ways.most, false), run, false);
        return;
    }
    run.asked = true;
    later(run, ways);
}

// The rows a run wrapped, in words: of how many owed where it wrapped
// fewer, as when a key read the rest first.
function rowsSaid(rows, owedAtFirst) {
    if (rows < owedAtFirst) {
        return `${rows} of ${owedAtFirst} rows owed`;
    }
    return rows === 1 ? "1 row" : `${rows} rows`;
}

// How a run is said in the journal, null where it wrapped nothing: the rows
// it wrapped and the frames it took, said as turns where any ran with no
// frame drawn, the fallback's or one run at once, with how many, so a
// stall naming "agents wrapping" says whether niri held frames back; with
// `left` true that it stopped as the launcher shut or left what asked for
// it, the rest left to the key; and with `left` "stuck" that it stopped
// past its bound, saying its turns and nothing of rows, which it handed
// out and can't say it wrapped.
function said(run, most, left) {
    const rows = run.counts.reduce((sum, count) => sum + count, 0);
    if (rows === 0) {
        return null;
    }
    if (left === "stuck") {
        return `agents stopped wrapping ahead after ${run.turns} turns for ${run.owed} rows owed,`
            + " some still owed however often they were wrapped";
    }
    const undrawn = run.at.filter(at => typeof at !== "number").length;
    const turn = undrawn > 0 ? "turn" : "frame";
    const took = run.counts.length === 1 ? `1 ${turn}` : `${run.counts.length} ${turn}s`;
    return `agents wrapped ${rowsSaid(rows, run.owed)} ahead in ${took}`
        + (undrawn > 0 ? `, ${undrawn} with no frame drawn` : "")
        + `, at most ${most} a ${turn}`
        + (left ? ", the rest left as the launcher moved on" : "");
}

// Whether a run that ended is written in the journal: one an opening
// asked, or of more than a turn. A placing's one turn while Agents is
// shown isn't, a row turning every few seconds being no opening's.
function written(run) {
    return run.opening !== "" || run.counts.length > 1;
}

// How a run is said to a case: each turn's count at where it ran, "none"
// where no turn wrapped any, how many were owed, none for a run left
// before it counted them, how many a turn takes, who began it ("placed",
// or how the launcher stood as its opening asked), and how it ended where
// not whole.
function reported(run, most, left) {
    const shares = run.counts.map((count, nth) => `${count}@${run.at[nth]}`).join(" ") || "none";
    let ending = "";
    if (left === "stuck") {
        ending = " and stuck";
    } else if (left) {
        ending = " and left";
    }
    const counted = Math.max(0, run.owed);
    return `${shares} of ${counted} at most ${most} ${run.opening || "placed"}${ending}`;
}
